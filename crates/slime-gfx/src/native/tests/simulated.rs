//! A GPU that runs what it is given late, and refuses what a driver would leave undefined: a use that
//! no barrier orders, a layout that is not the one said, memory never written, an object destroyed.

use std::collections::{HashMap, VecDeque};

use super::Random;
use crate::native::Handles;
use crate::native::memory::Allocation;
use crate::native::states::{Access, Barrier, Use};
use crate::native::submissions::{Lost, Number};
use crate::native::writes::{Command, Copied};

/// The names of the simulated GPU's objects, which serve again once free.
#[derive(Clone, Copy, Debug)]
pub struct Simulated;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageName(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BufferName(usize);

impl Handles for Simulated {
    type Image = ImageName;
    type Buffer = BufferName;
    type Object = Object;
}

/// An object with its memory, as its owner drops it.
#[derive(Debug)]
pub enum Object {
    Image(ImageName, Allocation<u32>),
    Buffer(BufferName, Allocation<u32>),
}

/// The bytes of a cell of memory, the smallest thing that is written.
pub const CELL: u64 = 4;

/// The rows of each image, a cell each.
pub const ROWS: usize = 4;

/// What memory holds before anything is written there.
const GARBAGE: u64 = 0xdead_dead_dead_dead;

/// Never the same twice, where a name is.
pub type Born = u64;

/// Where an object lies: its block, and its first byte there.
type Place = (u32, u64);

struct Image {
    at: Place,
    born: Born,
    access: Option<Access>,
    /// Since the last barrier: whether something read it, and the rows written.
    read: bool,
    written: [bool; ROWS],
}

struct Buffer {
    at: Place,
    born: Born,
    /// Whether something read it that no barrier orders before the copies to come.
    read: bool,
    /// The cells copied that no barrier orders before the copies to come.
    copied: Vec<bool>,
    /// Whether a copy wrote it that no barrier orders before the reads to come.
    unseen: bool,
}

/// A pass, or the copy of an image, as a thread recorded it.
#[derive(Debug)]
pub struct Pass {
    pub barriers: Vec<Barrier<ImageName>>,
    /// The images declared, and what a use that reads must find there, once it is submitted.
    pub uses: Vec<(Use<ImageName>, Born, [u64; ROWS])>,
    /// The buffers and the textures that it reads, and what they must hold.
    pub buffers: Vec<(BufferName, Born, Vec<u64>)>,
    pub textures: Vec<(ImageName, Born, [u64; ROWS])>,
    /// What it draws.
    pub color: u64,
}

struct Submission {
    number: Number,
    commands: Vec<Command<Simulated>>,
    passes: Vec<Pass>,
}

/// Why a creation or a write fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Lost,
    Memory,
}

impl From<Lost> for Failure {
    fn from(_: Lost) -> Self {
        Self::Lost
    }
}

pub struct Gpu {
    random: Random,
    cells: HashMap<Place, u64>,
    /// The blocks of memory given, and their sizes.
    pub blocks: HashMap<u32, u64>,
    blocks_made: u32,
    images: Vec<Option<Image>>,
    buffers: Vec<Option<Buffer>>,
    born: Born,
    /// The buffers of small writes, which the submissions give back by name.
    pub chunks: HashMap<BufferName, Allocation<u32>>,
    /// What each target holds, as if each submission ran whole as it was sent.
    promised: HashMap<Born, [u64; ROWS]>,
    sent: VecDeque<Submission>,
    last: u64,
    ended: u64,
    pub lost: bool,
    /// The submission that the driver refuses, if any: it loses the device, or lacks memory and goes on.
    pub refuses: Option<u64>,
    /// The bytes that the driver gives in all.
    pub capacity: u64,
}

/// What drawing `color` over `below` gives.
fn over(below: u64, color: u64) -> u64 {
    below.rotate_left(7) ^ color
}

impl Gpu {
    pub fn new(random: Random) -> Self {
        Self {
            random,
            cells: HashMap::new(),
            blocks: HashMap::new(),
            blocks_made: 0,
            images: Vec::new(),
            buffers: Vec::new(),
            born: 0,
            chunks: HashMap::new(),
            promised: HashMap::new(),
            sent: VecDeque::new(),
            last: 0,
            ended: 0,
            lost: false,
            refuses: None,
            capacity: u64::MAX,
        }
    }

    pub fn create_block(&mut self, size: u64) -> Result<u32, Failure> {
        if self.blocks.values().sum::<u64>() + size > self.capacity {
            return Err(Failure::Memory);
        }
        self.blocks_made += 1;
        self.blocks.insert(self.blocks_made, size);
        Ok(self.blocks_made)
    }

    pub fn free_block(&mut self, block: u32) {
        assert!(self.blocks.remove(&block).is_some(), "freed twice");
    }

    pub fn create_image(&mut self, memory: &Allocation<u32>) -> (ImageName, Born) {
        self.born += 1;
        self.promised.insert(self.born, [0; ROWS]);
        let image = Image {
            at: (memory.memory, memory.offset),
            born: self.born,
            access: None,
            read: false,
            written: [false; ROWS],
        };
        (ImageName(insert(&mut self.images, image)), self.born)
    }

    pub fn create_buffer(&mut self, memory: &Allocation<u32>, size: u64) -> (BufferName, Born) {
        self.born += 1;
        let buffer = Buffer {
            at: (memory.memory, memory.offset),
            born: self.born,
            read: false,
            copied: vec![false; (size / CELL) as usize],
            unseen: false,
        };
        (BufferName(insert(&mut self.buffers, buffer)), self.born)
    }

    /// The bytes of a buffer.
    pub fn size(&self, name: BufferName) -> u64 {
        let buffer = self.buffers[name.0].as_ref();
        buffer.expect("the buffer exists").copied.len() as u64 * CELL
    }

    /// Destroys an object, and gives its memory back.
    pub fn destroy(&mut self, object: Object) -> Allocation<u32> {
        match object {
            Object::Image(name, memory) => {
                let image = self.images[name.0].take().expect("destroyed twice");
                self.promised.remove(&image.born);
                memory
            }
            Object::Buffer(name, memory) => {
                assert!(self.buffers[name.0].take().is_some(), "destroyed twice");
                memory
            }
        }
    }

    /// The images and the buffers that exist.
    pub fn alive(&self) -> (usize, usize) {
        (
            self.images.iter().flatten().count(),
            self.buffers.iter().flatten().count(),
        )
    }

    /// Writes `cells` as the CPU does, at once, whatever the GPU still reads there.
    pub fn fill(&mut self, buffer: BufferName, offset: u64, cells: &[u64]) {
        let (block, start) = self.buffer(buffer).at;
        for (index, &cell) in cells.iter().enumerate() {
            let at = start + offset + index as u64 * CELL;
            self.cells.insert((block, at), cell);
        }
    }

    pub fn submit(
        &mut self,
        number: Number,
        commands: Vec<Command<Simulated>>,
        mut passes: Vec<Pass>,
    ) -> Result<(), Lost> {
        assert_eq!(number, Number(self.last + 1), "numbers follow one another");
        if self.refuses == Some(number.0) {
            self.lost |= self.random.once_in(2);
            return Err(Lost);
        }
        if self.lost {
            return Err(Lost);
        }
        self.last = number.0;
        for pass in &mut passes {
            for (used, born, wanted) in &mut pass.uses {
                let held = self.promised.get_mut(born).expect("the image exists");
                *wanted = *held;
                if used.access == Access::Drawn {
                    *held = held.map(|held| match used.replaces {
                        true => pass.color,
                        false => over(held, pass.color),
                    });
                }
            }
        }
        self.sent.push_back(Submission {
            number,
            commands,
            passes,
        });
        Ok(())
    }

    /// The number of the last submission that ended, or the highest once the device is lost.
    pub fn fence(&self) -> u64 {
        if self.lost { u64::MAX } else { self.ended }
    }

    /// Whether a wait for all its work goes through: it may lack memory, on a device that still works.
    pub fn waits(&mut self) -> bool {
        !self.random.once_in(3)
    }

    /// How many submissions wait to run.
    pub fn late(&self) -> usize {
        self.sent.len()
    }

    /// Runs the next submission, if there is one.
    pub fn run_one(&mut self) {
        let Some(submission) = self.sent.pop_front() else {
            return;
        };
        // What no barrier orders runs in any order.
        let mut unordered = Vec::new();
        for command in submission.commands {
            if let Command::Barrier { images, buffers } = command {
                self.run_unordered(&mut unordered);
                self.image_barriers(&images);
                if let Some(barrier) = buffers {
                    self.buffer_barrier(barrier);
                }
            } else {
                unordered.push(command);
            }
        }
        self.run_unordered(&mut unordered);
        for pass in submission.passes {
            self.run_pass(pass);
        }
        self.ended = submission.number.0;
    }

    fn run_unordered(&mut self, commands: &mut Vec<Command<Simulated>>) {
        while !commands.is_empty() {
            let next = self.random.below(commands.len());
            match commands.swap_remove(next) {
                Command::Barrier { .. } => unreachable!("run apart"),
                Command::ZeroBuffer(buffer) => {
                    let cells = self.buffer(buffer).copied.len();
                    self.copy_into_buffer(buffer, 0, &vec![0; cells]);
                }
                Command::ZeroImage(image, access) => {
                    self.write_image(image, access, 0, &[0; ROWS]);
                }
                Command::Copy(Copied::Range {
                    from,
                    start,
                    to,
                    offset,
                    size,
                }) => {
                    assert!(size > 0, "a copy of nothing");
                    let cells = self.staged(from, start, size / CELL);
                    self.copy_into_buffer(to, offset, &cells);
                }
                Command::Copy(Copied::Band { from, band, to }) => {
                    assert_eq!(u64::from(band.pitch), CELL);
                    let cells = self.staged(from, band.offset, band.rows.into());
                    self.write_image(to, Access::CopiedInto, band.first_row as usize, &cells);
                }
            }
        }
    }

    fn run_pass(&mut self, pass: Pass) {
        self.image_barriers(&pass.barriers);
        for (name, born, wanted) in pass.buffers {
            let buffer = self.buffer(name);
            assert_eq!(buffer.born, born, "{name:?} was destroyed too soon");
            assert!(!buffer.unseen, "{name:?} is read beside a copy into it");
            buffer.read = true;
            let at = buffer.at;
            assert_eq!(self.read(at, wanted.len()), wanted, "in {name:?}");
        }
        let textures = pass.textures.into_iter().map(|(image, born, wanted)| {
            let used = Use {
                image,
                access: Access::Read,
                replaces: false,
            };
            (used, born, wanted)
        });
        for (used, born, wanted) in pass.uses.into_iter().chain(textures) {
            let name = used.image;
            let image = self.image(name);
            assert_eq!(image.born, born, "{name:?} was destroyed too soon");
            let at = image.at;
            if !used.replaces {
                assert_eq!(self.read(at, ROWS), wanted, "in {name:?}");
            }
            if used.access == Access::Drawn {
                let drawn = wanted.map(|held| match used.replaces {
                    true => pass.color,
                    false => over(held, pass.color),
                });
                self.write_image(name, Access::Drawn, 0, &drawn);
            } else {
                let image = self.image(name);
                assert_eq!(image.access, Some(used.access), "of {name:?}");
                assert_eq!(image.written, [false; ROWS], "{name:?} is read too soon");
                image.read = true;
            }
        }
    }

    fn image_barriers(&mut self, barriers: &[Barrier<ImageName>]) {
        for (index, &barrier) in barriers.iter().enumerate() {
            let mut before = barriers[..index].iter();
            let again = before.any(|other| other.image == barrier.image);
            assert!(!again, "two barriers of one image at once have no order");
            self.image_barrier(barrier);
        }
    }

    fn image_barrier(&mut self, barrier: Barrier<ImageName>) {
        let image = self.image(barrier.image);
        assert_eq!(image.access, barrier.before, "of {:?}", barrier.image);
        image.access = Some(barrier.after);
        image.read = false;
        image.written = [false; ROWS];
        if !barrier.keeps {
            let (block, start) = image.at;
            for row in 0..ROWS as u64 {
                self.cells.insert((block, start + row * CELL), GARBAGE);
            }
        }
    }

    fn buffer_barrier(&mut self, barrier: (Access, Access)) {
        for buffer in self.buffers.iter_mut().flatten() {
            match barrier {
                (Access::Read, Access::CopiedInto) => {
                    buffer.read = false;
                    // Copies that a barrier ordered before these reads come before too.
                    if !buffer.unseen {
                        buffer.copied.fill(false);
                    }
                }
                (Access::CopiedInto, Access::CopiedInto) => buffer.copied.fill(false),
                (Access::CopiedInto, Access::Read) => buffer.unseen = false,
                _ => panic!("no buffer needs {barrier:?}"),
            }
        }
    }

    fn write_image(&mut self, name: ImageName, access: Access, row: usize, cells: &[u64]) {
        let image = self.image(name);
        assert_eq!(image.access, Some(access), "of {name:?}");
        assert!(!image.read, "{name:?} is written beside a read");
        for written in &mut image.written[row..row + cells.len()] {
            assert!(!*written, "{name:?} is written twice at once");
            *written = true;
        }
        let (block, start) = image.at;
        self.write((block, start + row as u64 * CELL), cells);
    }

    fn copy_into_buffer(&mut self, name: BufferName, offset: u64, cells: &[u64]) {
        let buffer = self.buffer(name);
        assert!(!buffer.read, "{name:?} is written beside a read");
        let first = (offset / CELL) as usize;
        for copied in &mut buffer.copied[first..first + cells.len()] {
            assert!(!*copied, "{name:?} is written twice at once");
            *copied = true;
        }
        buffer.unseen = true;
        let (block, start) = buffer.at;
        self.write((block, start + offset), cells);
    }

    /// What the CPU wrote in the buffer `name`.
    fn staged(&mut self, name: BufferName, offset: u64, cells: u64) -> Vec<u64> {
        let (block, start) = self.buffer(name).at;
        self.read((block, start + offset), cells as usize)
    }

    fn read(&self, (block, start): Place, cells: usize) -> Vec<u64> {
        assert!(self.blocks.contains_key(&block), "its memory is freed");
        let at = (0..cells as u64).map(|cell| (block, start + cell * CELL));
        at.map(|at| self.cells.get(&at).copied().unwrap_or(GARBAGE))
            .collect()
    }

    fn write(&mut self, (block, start): Place, cells: &[u64]) {
        assert!(self.blocks.contains_key(&block), "its memory is freed");
        for (index, &cell) in cells.iter().enumerate() {
            self.cells
                .insert((block, start + index as u64 * CELL), cell);
        }
    }

    fn image(&mut self, name: ImageName) -> &mut Image {
        let image = self.images[name.0].as_mut();
        image.unwrap_or_else(|| panic!("{name:?} was destroyed too soon"))
    }

    fn buffer(&mut self, name: BufferName) -> &mut Buffer {
        let buffer = self.buffers[name.0].as_mut();
        buffer.unwrap_or_else(|| panic!("{name:?} was destroyed too soon"))
    }
}

/// Puts `object` at the first free place, whose number is its name.
fn insert<T>(objects: &mut Vec<Option<T>>, object: T) -> usize {
    let free = objects.iter().position(Option::is_none);
    let name = free.unwrap_or_else(|| {
        objects.push(None);
        objects.len() - 1
    });
    objects[name] = Some(object);
    name
}
