//! Random sequences of what several threads do, against a [simulated GPU](simulated) that refuses all
//! that a driver would leave undefined; then the cases that chance seldom brings, each by itself.
//!
//! A [`Worker`] is one thread: it creates, writes, draws, reads and drops. The same workers run one
//! step at a time in an order drawn from a seed, which a failure names, so that it can be run again;
//! then on threads of the system.

use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, mpsc};
use std::time::Duration;

use self::simulated::{BufferName, CELL, Failure, Gpu, ImageName, Object, Pass, ROWS, Simulated};
use super::memory::{Allocation, Kind, Limits, Memory, Refused, Request};
use super::staging::Staging;
use super::states::{Access, Barrier, Recorded, States, Use};
use super::submissions::{Lost, Next, Number, Recording, Released, Sizes, Submissions, ended};
use super::writes::{Blank, Copied};
use crate::texture::Band;

mod simulated;

/// Numbers that follow from a seed (splitmix64).
pub struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// A number below `end`.
    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    /// Whether something that happens once in `times` does.
    fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    /// One of `choices`, taken out.
    fn take<T>(&mut self, choices: &mut Vec<T>) -> Option<T> {
        (!choices.is_empty()).then(|| choices.swap_remove(self.below(choices.len())))
    }
}

/// The GPU's own memory, and that which the CPU writes.
const VIDEO: u32 = 0;
const WRITTEN: u32 = 1;

/// The bytes of an image.
const IMAGE: u64 = ROWS as u64 * CELL;

/// Whether what a thread does may submit, as it may not while the driver receives a submission of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MaySubmit {
    Yes,
    No,
}

/// What the threads share. A lock of `memory` is taken before one of `gpu`, and neither around a call
/// of `submissions`, which takes that of `gpu` within its own.
struct Shared {
    submissions: Submissions<Simulated>,
    memory: Mutex<Memory<u32>>,
    gpu: Mutex<Gpu>,
    /// Targets that every worker draws into and reads.
    targets: Mutex<Vec<Target>>,
}

fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().expect("no other thread failed")
}

#[derive(Debug)]
struct Target {
    name: ImageName,
    born: u64,
    memory: Allocation<u32>,
}

impl Shared {
    fn new(seed: u64, limits: Limits, sizes: Sizes) -> Self {
        let shared = Self {
            submissions: Submissions::new(sizes),
            memory: Mutex::new(Memory::new(limits)),
            gpu: Mutex::new(Gpu::new(Random(seed))),
            targets: Mutex::default(),
        };
        for _ in 0..2 {
            let target = shared.create_target().expect("the GPU has memory for two");
            lock(&shared.targets).push(target);
        }
        shared
    }

    /// Finds memory as a backend does: when it lacks, and if it may submit, what waits is submitted, the
    /// GPU waited for, and what nothing uses any more given back, before one more try.
    fn allocate(&self, request: Request, may: MaySubmit) -> Result<Allocation<u32>, Failure> {
        let attempt = || {
            let create = |size| lock(&self.gpu).create_block(size);
            lock(&self.memory).allocate(request, create)
        };
        if may == MaySubmit::Yes {
            self.collect();
            if let Ok(memory) = attempt() {
                return Ok(memory);
            }
            let _ = self.submit(self.submissions.record(), Vec::new());
            self.run_all();
            self.collect();
            self.destroy(Released {
                objects: Vec::new(),
                chunks: self.submissions.take_free_chunks(),
                next: Next::Wait,
            });
            let mut memory = lock(&self.memory);
            for block in memory.take_empty() {
                lock(&self.gpu).free_block(block);
            }
        }
        attempt().map_err(|_| Failure::Memory)
    }

    fn run_all(&self) {
        while lock(&self.gpu).late() > 0 {
            lock(&self.gpu).run_one();
        }
    }

    /// Waits for a device given up, and says whether it could.
    fn wait_for_all(&self) -> bool {
        let waits = lock(&self.gpu).waits();
        if waits {
            self.run_all();
        }
        waits
    }

    fn create_buffer(
        &self,
        size: u64,
        memory_type: u32,
        may: MaySubmit,
    ) -> Result<(BufferName, u64, Allocation<u32>), Failure> {
        let request = Request {
            size,
            // The widest that known cards ask.
            alignment: 256,
            kind: Kind::Buffer,
            memory_type,
        };
        let memory = self.allocate(request, may)?;
        let (name, born) = lock(&self.gpu).create_buffer(&memory, size);
        Ok((name, born, memory))
    }

    fn create_image(&self, kind: Kind) -> Result<(ImageName, u64, Allocation<u32>), Failure> {
        let memory = self.allocate(request(IMAGE, 65_536, kind), MaySubmit::Yes)?;
        let (name, born) = lock(&self.gpu).create_image(&memory);
        self.submissions.follow(name);
        Ok((name, born, memory))
    }

    fn create_target(&self) -> Result<Target, Failure> {
        let (name, born, memory) = self.create_image(Kind::Target)?;
        Ok(Target { name, born, memory })
    }

    fn drop_image(&self, name: ImageName, memory: Allocation<u32>) {
        let object = Object::Image(name, memory);
        self.submissions.drop_later(object, IMAGE, Some(name));
    }

    fn drop_buffer(&self, name: BufferName, memory: Allocation<u32>, size: u64) {
        let object = Object::Buffer(name, memory);
        self.submissions.drop_later(object, size, None);
    }

    /// Writes `cells` into `to` from byte `offset`, as a small write.
    fn write_bytes(
        &self,
        (to, offset): (BufferName, u64),
        cells: &[u64],
        may: MaySubmit,
    ) -> Result<Next, Failure> {
        let create = |size| {
            let (chunk, _, memory) = self.create_buffer(size, WRITTEN, may)?;
            lock(&self.gpu).chunks.insert(chunk, memory);
            Ok(chunk)
        };
        let size = cells.len() as u64 * CELL;
        (self.submissions).write_bytes((to, offset, size), create, |place| {
            lock(&self.gpu).fill(place.buffer, place.offset, cells);
        })
    }

    /// Submits the writes waiting, if they are many.
    fn follow_up(&self, next: Next) {
        if next == Next::Submit {
            let _ = self.submit(self.submissions.record(), Vec::new());
        }
    }

    fn submit(
        &self,
        recording: Recording<'_, Simulated>,
        passes: Vec<Pass>,
    ) -> Result<Number, Lost> {
        recording.submit(&self.submissions.alone(), |number, commands| {
            lock(&self.gpu).submit(number, commands, passes)
        })
    }

    /// Destroys what the GPU no longer uses, once the device is given up if it is lost.
    fn collect(&self) {
        let released = ended(|| lock(&self.gpu).fence(), || lock(&self.gpu).lost)
            .and_then(|last| self.submissions.collect(last))
            .unwrap_or_else(|Lost| self.submissions.lose(|| self.wait_for_all()));
        let next = released.next;
        self.destroy(released);
        self.follow_up(next);
    }

    fn destroy(&self, released: Released<Simulated>) {
        for object in released.objects {
            let memory = lock(&self.gpu).destroy(object);
            self.free(memory);
        }
        for chunk in released.chunks {
            let mut gpu = lock(&self.gpu);
            let memory = gpu.chunks.remove(&chunk).expect("a chunk is given once");
            let memory = gpu.destroy(Object::Buffer(chunk, memory));
            drop(gpu);
            self.free(memory);
        }
    }

    fn free(&self, memory: Allocation<u32>) {
        let mut memories = lock(&self.memory);
        if let Some(block) = memories.free(memory) {
            lock(&self.gpu).free_block(block);
        }
    }

    /// Ends the run: checks that nothing dropped is kept, then that nothing at all is left.
    fn end(self) {
        for target in lock(&self.targets).drain(..) {
            self.drop_image(target.name, target.memory);
        }
        // The first takes the writes waiting, which hold what they name; the others, the time after
        // which a chunk that nothing uses goes.
        let mut sent = Ok(Number(0));
        for _ in 0..70 {
            sent = self.submit(self.submissions.record(), Vec::new());
            self.run_all();
        }
        // Of a device lost, until a wait goes through.
        for _ in 0..40 {
            self.collect();
        }
        let chunks = lock(&self.gpu).chunks.len();
        assert!(sent.is_err() || chunks == 0, "{chunks} chunks are kept");
        assert_eq!(lock(&self.gpu).alive(), (0, chunks), "kept once dropped");

        let Self {
            mut submissions,
            memory,
            gpu,
            targets,
        } = self;
        let released = submissions.close();
        let rest = Shared {
            submissions: Submissions::new(Sizes::default()),
            memory,
            gpu,
            targets,
        };
        rest.destroy(released);
        assert_eq!(lock(&rest.gpu).alive(), (0, 0), "kept past the device");
        for block in lock(&rest.memory).take_empty() {
            lock(&rest.gpu).free_block(block);
        }
        let blocks = &lock(&rest.gpu).blocks;
        assert!(blocks.is_empty(), "blocks are never freed: {blocks:?}");
    }
}

/// A buffer or a texture of a worker's, and what it holds.
#[derive(Debug)]
struct Owned<N> {
    name: N,
    born: u64,
    memory: Allocation<u32>,
    /// The rows of a texture written so far; the bands left come later.
    rows: usize,
}

/// What a thread does. Its buffers and textures are its own, so that it knows what each holds.
struct Worker<'a> {
    shared: &'a Shared,
    random: Random,
    recording: Option<Recording<'a, Simulated>>,
    passes: Vec<Pass>,
    buffers: Vec<Owned<BufferName>>,
    textures: Vec<Owned<ImageName>>,
    targets: Vec<Target>,
    /// What each buffer or texture holds for the next submission, dropped or not.
    held: HashMap<u64, Vec<u64>>,
    /// The last submission of this worker.
    last: Option<Number>,
}

impl<'a> Worker<'a> {
    fn new(shared: &'a Shared, seed: u64) -> Self {
        Self {
            shared,
            random: Random(seed),
            recording: None,
            passes: Vec::new(),
            buffers: Vec::new(),
            textures: Vec::new(),
            targets: Vec::new(),
            held: HashMap::new(),
            last: None,
        }
    }

    fn step(&mut self) {
        match self.random.below(16) {
            0 | 1 => self.create(),
            2 | 3 => self.write_buffer(MaySubmit::Yes),
            4 => self.write_texture(),
            5 if self.random.once_in(4) => self.replace_shared_target(),
            5 => self.drop_something(),
            6..=9 => self.pass(),
            10 | 11 => self.submit(),
            12 if self.random.once_in(4) => self.give_up(),
            13 => self.check_last(),
            14 => self.shared.collect(),
            _ => lock(&self.shared.gpu).run_one(),
        }
    }

    fn cells(&mut self, count: usize) -> Vec<u64> {
        (0..count).map(|_| self.random.next()).collect()
    }

    /// Creates something. When memory lacks, nothing is there.
    fn create(&mut self) {
        let _ = match self.random.below(3) {
            0 => self.create_buffer(),
            1 => self.create_texture(),
            _ => (self.shared.create_target()).map(|target| self.targets.push(target)),
        };
    }

    /// A buffer, given with what it holds, or of zeros.
    fn create_buffer(&mut self) -> Result<(), Failure> {
        let count = [1, 4, 40][self.random.below(3)];
        let size = count as u64 * CELL;
        let (name, born, memory) = self.shared.create_buffer(size, VIDEO, MaySubmit::Yes)?;
        let (cells, next) = if self.random.once_in(2) {
            let blanks = vec![Blank::Buffer(name)];
            let next = self.shared.submissions.write(size, blanks, Vec::new());
            (vec![0; count], next.map_err(Failure::from))
        } else {
            let cells = self.cells(count);
            let next = self.shared.write_bytes((name, 0), &cells, MaySubmit::Yes);
            (cells, next)
        };
        match next {
            Ok(next) => self.shared.follow_up(next),
            Err(failure) => {
                self.shared.drop_buffer(name, memory, size);
                return Err(failure);
            }
        }
        self.held.insert(born, cells);
        self.buffers.push(Owned {
            name,
            born,
            memory,
            rows: 0,
        });
        Ok(())
    }

    /// A texture whose rows come at once, or later in bands, zeros until then.
    fn create_texture(&mut self) -> Result<(), Failure> {
        let (name, born, memory) = self.shared.create_image(Kind::Texture)?;
        self.held.insert(born, vec![0; ROWS]);
        let mut texture = Owned {
            name,
            born,
            memory,
            rows: 0,
        };
        let written = if self.random.once_in(2) {
            self.write_rows(&mut texture, ROWS)
        } else {
            let blanks = vec![Blank::Texture(name)];
            let next = self.shared.submissions.write(IMAGE, blanks, Vec::new());
            next.map(|next| self.shared.follow_up(next))
                .map_err(Failure::from)
        };
        if written.is_err() {
            self.shared.drop_image(name, texture.memory);
            return written;
        }
        self.textures.push(texture);
        Ok(())
    }

    /// Writes the next `rows` of a texture, in one band or two, from a buffer dropped at once.
    fn write_rows(&mut self, texture: &mut Owned<ImageName>, rows: usize) -> Result<(), Failure> {
        let size = rows as u64 * CELL;
        let (from, _, memory) = self.shared.create_buffer(size, WRITTEN, MaySubmit::Yes)?;
        let cells = self.cells(rows);
        lock(&self.shared.gpu).fill(from, 0, &cells);
        let band = |first: usize, rows: usize| Copied::Band {
            from,
            band: Band {
                level: 0,
                layer: 0,
                first_row: (texture.rows + first) as u32,
                rows: rows as u32,
                buffer: 0,
                offset: first as u64 * CELL,
                pitch: CELL as u32,
            },
            to: texture.name,
        };
        let bands = match rows {
            1 => vec![band(0, 1)],
            _ => vec![band(0, 1), band(1, rows - 1)],
        };
        let next = self.shared.submissions.write(size, Vec::new(), bands);
        self.shared.drop_buffer(from, memory, size);
        self.shared.follow_up(next?);
        let held = self.held.get_mut(&texture.born).expect("held since made");
        held[texture.rows..texture.rows + rows].copy_from_slice(&cells);
        texture.rows += rows;
        Ok(())
    }

    fn write_texture(&mut self) {
        let unfinished = self.textures.iter().position(|texture| texture.rows < ROWS);
        let Some(index) = unfinished else {
            return;
        };
        let mut texture = self.textures.swap_remove(index);
        let rows = 1 + self.random.below(ROWS - texture.rows);
        // Without memory, its rows stay as they were.
        let _ = self.write_rows(&mut texture, rows);
        self.textures.push(texture);
    }

    /// Writes a part of a buffer, sometimes several that overlap.
    fn write_buffer(&mut self, may: MaySubmit) {
        if self.buffers.is_empty() {
            return;
        }
        let index = self.random.below(self.buffers.len());
        let (name, born) = (self.buffers[index].name, self.buffers[index].born);
        let count = self.held[&born].len();
        for _ in 0..=self.random.below(3) {
            let first = self.random.below(count);
            let cells = self.random.below(count - first) + 1;
            let cells = self.cells(cells);
            let at = (name, first as u64 * CELL);
            let Ok(next) = self.shared.write_bytes(at, &cells, may) else {
                return;
            };
            self.held.get_mut(&born).expect("held since made")[first..first + cells.len()]
                .copy_from_slice(&cells);
            if may == MaySubmit::Yes {
                self.shared.follow_up(next);
            }
        }
    }

    /// Drops one of its objects, which the recording open may use.
    fn drop_something(&mut self) {
        match self.random.below(3) {
            0 => {
                if let Some(buffer) = self.random.take(&mut self.buffers) {
                    let size = self.held[&buffer.born].len() as u64 * CELL;
                    self.shared.drop_buffer(buffer.name, buffer.memory, size);
                }
            }
            1 => {
                if let Some(texture) = self.random.take(&mut self.textures) {
                    self.shared.drop_image(texture.name, texture.memory);
                }
            }
            _ => {
                if let Some(target) = self.random.take(&mut self.targets) {
                    self.shared.drop_image(target.name, target.memory);
                }
            }
        }
    }

    /// Replaces a target that the other workers use too.
    fn replace_shared_target(&mut self) {
        if let Ok(new) = self.shared.create_target() {
            let mut targets = lock(&self.shared.targets);
            let old = self.random.take(&mut targets).expect("two are there");
            targets.push(new);
            self.shared.drop_image(old.name, old.memory);
        }
    }

    /// Records a pass, or the copy of a target.
    fn pass(&mut self) {
        let recording = self
            .recording
            .get_or_insert_with(|| self.shared.submissions.record());
        // Held until the uses are recorded: a target cannot be dropped before who names it ends.
        let shared = lock(&self.shared.targets);
        let mut images: Vec<_> = (self.targets.iter().chain(shared.iter()))
            .map(|target| (target.name, target.born))
            .collect();
        let mut uses = Vec::new();
        if self.random.once_in(5) {
            if let Some((image, born)) = self.random.take(&mut images) {
                let used = Use {
                    image,
                    access: Access::CopiedFrom,
                    replaces: false,
                };
                uses.push((used, born, [0; ROWS]));
            }
        } else {
            for drawn in [true, true, false, false] {
                let Some((image, born)) = self.random.take(&mut images) else {
                    break;
                };
                if self.random.once_in(3) {
                    continue;
                }
                let used = Use {
                    image,
                    access: if drawn { Access::Drawn } else { Access::Read },
                    replaces: drawn && self.random.once_in(2),
                };
                uses.push((used, born, [0; ROWS]));
                if !drawn && self.random.once_in(3) {
                    // Declared twice, as two groups that hold it may.
                    uses.push((used, born, [0; ROWS]));
                }
            }
        }
        let used: Vec<_> = uses.iter().map(|&(used, ..)| used).collect();
        let barriers = recording.uses(&used);
        drop(shared);
        // What they hold is known once the recording is submitted.
        let buffers = self.buffers.iter().map(|buffer| (buffer.name, buffer.born));
        let buffers: Vec<_> = buffers
            .map(|(name, born)| (name, born, Vec::new()))
            .collect();
        let textures = self.textures.iter();
        let textures = textures.map(|texture| (texture.name, texture.born, [0; ROWS]));
        let textures: Vec<_> = textures.collect();
        self.passes.push(Pass {
            barriers,
            uses,
            buffers: (buffers.into_iter())
                .filter(|_| self.random.once_in(2))
                .collect(),
            textures: (textures.into_iter())
                .filter(|_| self.random.once_in(2))
                .collect(),
            color: self.random.next(),
        });
    }

    fn submit(&mut self) {
        let Some(recording) = self.recording.take() else {
            return;
        };
        let mut passes = std::mem::take(&mut self.passes);
        for pass in &mut passes {
            for (_, born, wanted) in &mut pass.buffers {
                wanted.clone_from(&self.held[born]);
            }
            for (_, born, wanted) in &mut pass.textures {
                wanted.copy_from_slice(&self.held[born]);
            }
        }
        let shared = self.shared;
        let sent = recording.submit(&shared.submissions.alone(), |number, commands| {
            // As another thread may, while the driver takes its time.
            if self.random.once_in(3) {
                self.write_buffer(MaySubmit::No);
                self.drop_something();
            }
            lock(&shared.gpu).submit(number, commands, passes)
        });
        if let Ok(number) = sent {
            assert!(self.last.is_none_or(|last| last < number));
            self.last = Some(number);
        }
    }

    /// Drops the recording, as a panic does.
    fn give_up(&mut self) {
        self.recording = None;
        self.passes.clear();
    }

    /// Checks that its last submission is told as ended only once it is.
    fn check_last(&mut self) {
        if let Some(last) = self.last {
            let told = self.shared.submissions.has_ended(last);
            let gpu = lock(&self.shared.gpu);
            assert!(told != Ok(true) || gpu.fence() >= last.0);
        }
    }

    fn end(&mut self) {
        if self.random.once_in(2) {
            self.submit();
        } else {
            self.give_up();
        }
        while !(self.buffers.is_empty() && self.textures.is_empty() && self.targets.is_empty()) {
            self.drop_something();
        }
    }
}

const WORKERS: u64 = 3;

/// Runs the workers of `seed`, one step of one of them at a time.
fn run_in_turn(shared: Shared, seed: u64, steps: usize) {
    let mut order = Random(!seed);
    let mut workers: Vec<_> = (0..WORKERS)
        .map(|worker| Worker::new(&shared, seed * WORKERS + worker))
        .collect();
    for _ in 0..steps {
        let next = order.below(workers.len());
        workers[next].step();
    }
    workers.iter_mut().for_each(Worker::end);
    drop(workers);
    shared.end();
}

/// Sizes so small that every limit is reached: a chunk holds a few writes, and some are larger.
const NARROW: Sizes = Sizes {
    chunk: 128,
    waiting: 512,
};

/// The narrowest limits of known cards: 4,096 blocks, of 983,236,096 bytes at most (vulkan.gpuinfo.org,
/// read on 2026-12-31).
fn narrowest() -> Limits {
    Limits::of_device(983_236_096, 4096)
}

/// So little memory that it lacks again and again.
fn scarce() -> Limits {
    Limits {
        largest_allocation: 1 << 18,
        allocations: 24,
        smallest_block: 1 << 16,
        largest_block: 1 << 18,
    }
}

/// Runs `test` with each seed, and names the one that fails.
fn with_seeds(count: u64, test: impl Fn(u64)) {
    for seed in 0..count {
        if let Err(failure) = panic::catch_unwind(AssertUnwindSafe(|| test(seed))) {
            eprintln!("with the seed {seed}");
            panic::resume_unwind(failure);
        }
    }
}

#[test]
fn threads_in_any_order_break_no_rule() {
    with_seeds(300, |seed| {
        run_in_turn(Shared::new(seed, narrowest(), NARROW), seed, 400);
    });
}

#[test]
fn threads_in_any_order_break_no_rule_with_the_engines_sizes() {
    with_seeds(50, |seed| {
        let shared = Shared::new(seed, narrowest(), Sizes::default());
        run_in_turn(shared, seed, 400);
    });
}

/// The blocks run out, or the bytes: what was dropped comes back in time, and a creation that fails
/// leaves nothing.
#[test]
fn threads_short_of_memory_break_no_rule() {
    with_seeds(100, |seed| {
        let shared = Shared::new(seed, scarce(), NARROW);
        if seed % 2 == 0 {
            lock(&shared.gpu).capacity = 1 << 20;
        }
        run_in_turn(shared, seed, 400);
    });
}

/// The driver refuses a submission: all that follows is refused, and nothing is kept nor destroyed too
/// soon.
#[test]
fn a_device_lost_at_any_submission_leaves_nothing() {
    with_seeds(200, |seed| {
        let shared = Shared::new(seed, narrowest(), NARROW);
        lock(&shared.gpu).refuses = Some(1 + seed % 40);
        run_in_turn(shared, seed, 400);
    });
}

#[test]
fn threads_of_the_system_break_no_rule() {
    with_seeds(30, |seed| {
        let limits = if seed % 2 == 0 { narrowest() } else { scarce() };
        let shared = Shared::new(seed, limits, NARROW);
        if seed % 3 == 0 {
            lock(&shared.gpu).refuses = Some(20 + seed);
        }
        std::thread::scope(|scope| {
            for worker in 0..WORKERS {
                let shared = &shared;
                scope.spawn(move || {
                    let mut worker = Worker::new(shared, seed * WORKERS + worker);
                    (0..400).for_each(|_| worker.step());
                    worker.end();
                });
            }
        });
        shared.end();
    });
}

fn used<I>(image: I, access: Access) -> Use<I> {
    Use {
        image,
        access,
        replaces: false,
    }
}

fn cleared<I>(image: I) -> Use<I> {
    Use {
        image,
        access: Access::Drawn,
        replaces: true,
    }
}

#[test]
fn two_reads_need_no_barrier_and_two_draws_need_one() {
    let mut recorded = Recorded::default();
    assert_eq!(recorded.add(&[cleared("shadows")]), [], "known once sent");
    let to_read = Barrier {
        image: "shadows",
        before: Some(Access::Drawn),
        after: Access::Read,
        keeps: true,
    };
    let read = [used("shadows", Access::Read), used("shadows", Access::Read)];
    assert_eq!(recorded.add(&read), [to_read]);
    assert_eq!(recorded.add(&read), []);
    let again = Barrier {
        before: Some(Access::Read),
        after: Access::Drawn,
        keeps: false,
        ..to_read
    };
    assert_eq!(recorded.add(&[cleared("shadows")]), [again]);
    let over = Barrier {
        before: Some(Access::Drawn),
        keeps: true,
        ..again
    };
    assert_eq!(recorded.add(&[used("shadows", Access::Drawn)]), [over]);
}

#[test]
fn a_target_that_nothing_drew_is_zeroed_unless_it_is_replaced() {
    let mut states = States::default();
    states.follow("read");
    states.follow("cleared");
    let mut recorded = Recorded::default();
    recorded.add(&[used("read", Access::Read), cleared("cleared")]);
    let opening = states.open(recorded);
    assert_eq!(opening.zeroed, ["read"]);
    assert_eq!(opening.barriers.len(), 2);
    assert_eq!(opening.after_zeros.len(), 1);

    let mut recorded = Recorded::default();
    recorded.add(&[used("read", Access::Read)]);
    let opening = states.open(recorded);
    assert_eq!((opening.zeroed.len(), opening.barriers.len()), (0, 0));
}

/// A window lends the same image again and again, each time under a new name: the first use of each loan loses
/// what the image held, and one that nothing draws is black.
#[test]
fn an_image_that_a_window_shows_starts_anew_at_each_loan() {
    let mut states = States::default();
    let barrier = |image, before, after, keeps| Barrier {
        image,
        before,
        after,
        keeps,
    };
    let frame = |states: &mut States<u32>, uses: &[Use<u32>]| {
        let mut recorded = Recorded::default();
        let within: Vec<_> = uses
            .iter()
            .flat_map(|used| recorded.add(&[*used]))
            .collect();
        (states.open(recorded), within)
    };

    states.follow(1);
    let shown = used(1, Access::Shown);
    let (opening, within) = frame(&mut states, &[cleared(1), shown]);
    assert_eq!(opening.barriers, [barrier(1, None, Access::Drawn, false)]);
    assert!(opening.zeroed.is_empty());
    let drawn = Some(Access::Drawn);
    assert_eq!(within, [barrier(1, drawn, Access::Shown, true)]);
    // A second submission of the same frame draws over the first.
    let (opening, _) = frame(&mut states, &[used(1, Access::Drawn), shown]);
    let was_shown = Some(Access::Shown);
    assert_eq!(
        opening.barriers,
        [barrier(1, was_shown, Access::Drawn, true)]
    );
    states.forget(1);

    states.follow(2);
    let (opening, _) = frame(&mut states, &[used(2, Access::Shown)]);
    assert_eq!(opening.barriers, [barrier(2, None, Access::Drawn, false)]);
    assert_eq!(opening.zeroed, [2]);
    assert_eq!(
        opening.after_zeros,
        [barrier(2, drawn, Access::Shown, true)]
    );
}

/// Its state would be lost, and the next barrier start from a layout that it does not have.
#[test]
fn an_image_followed_twice_is_refused_and_keeps_its_state() {
    let mut states = States::default();
    states.follow("target");
    states.change(cleared("target"));
    let again = panic::catch_unwind(AssertUnwindSafe(|| states.follow("target")));
    assert!(again.is_err());
    let read = states.change(used("target", Access::Read));
    assert_eq!(read.and_then(|read| read.before), Some(Access::Drawn));
}

/// Direct3D 12's fence of a device removed reads as the highest number.
#[test]
fn a_device_removed_ends_nothing() {
    let removed = std::cell::Cell::new(false);
    let fence = || {
        // It goes just after the fence is read, then before.
        if removed.replace(true) { u64::MAX } else { 7 }
    };
    assert_eq!(ended(fence, || removed.get()), Err(Lost));
    assert_eq!(ended(|| 7, || false), Ok(Number(7)));

    // And one that goes once the loss was asked.
    let shared = Shared::new(0, narrowest(), NARROW);
    let sent = shared.submit(shared.submissions.record(), Vec::new());
    let number = sent.expect("the device works");
    assert_eq!(shared.submissions.has_ended(number), Ok(false));
    let given = shared.submissions.collect(Number(u64::MAX));
    assert_eq!(given.err(), Some(Lost));
    assert_eq!(shared.submissions.has_ended(number), Err(Lost));
    let refused =
        (shared.submissions.record()).submit(&shared.submissions.alone(), |_, _| panic!("sent"));
    assert_eq!(refused, Err(Lost));
}

/// Its number was taken: without the loss, who waits for it would wait for ever.
#[test]
fn a_panic_of_the_driver_s_call_loses_the_device() {
    let submissions = Submissions::<Simulated>::new(NARROW);
    let recording = submissions.record();
    let sent = panic::catch_unwind(AssertUnwindSafe(|| {
        recording.submit(&submissions.alone(), |_, _| panic!("in the driver"))
    }));
    assert!(sent.is_err());
    assert_eq!(submissions.has_ended(Number(1)), Err(Lost));
    assert_eq!(
        submissions
            .record()
            .submit(&submissions.alone(), |_, _| Ok(())),
        Err(Lost)
    );
}

/// As one of the driver: the number is taken by then.
#[test]
fn a_panic_as_the_states_are_resolved_loses_the_device() {
    let shared = Shared::new(0, narrowest(), NARROW);
    let target = shared.create_target().expect("there is memory");
    let name = target.name;
    shared.drop_image(name, target.memory);
    shared.collect();
    let mut recording = shared.submissions.record();
    recording.uses(&[used(name, Access::Read)]);
    let sent = panic::catch_unwind(AssertUnwindSafe(|| shared.submit(recording, Vec::new())));
    assert!(sent.is_err(), "an image that is destroyed is refused");
    assert_eq!(shared.submissions.has_ended(Number(1)), Err(Lost));
    shared.end();
}

/// Those queued before the wrong one go with the next submission, which still reads what they name.
#[test]
fn a_write_refused_half_way_holds_what_it_names() {
    let shared = Shared::new(0, narrowest(), NARROW);
    let created = shared.create_buffer(CELL, WRITTEN, MaySubmit::Yes);
    let (from, _, from_memory) = created.expect("there is memory");
    let created = shared.create_buffer(CELL, VIDEO, MaySubmit::Yes);
    let (to, _, to_memory) = created.expect("there is memory");
    lock(&shared.gpu).fill(from, 0, &[1]);
    let copy = |size| Copied::Range {
        from,
        start: 0,
        to,
        offset: 0,
        size,
    };
    let copies = vec![copy(CELL), copy(0)];
    let written = panic::catch_unwind(AssertUnwindSafe(|| {
        shared.submissions.write(CELL, Vec::new(), copies)
    }));
    assert!(written.is_err(), "a copy of nothing is refused");
    shared.drop_buffer(from, from_memory, CELL);
    shared.drop_buffer(to, to_memory, CELL);
    shared.collect();
    assert_eq!(lock(&shared.gpu).alive().1, 2, "given back too soon");
    shared.end();
}

/// Its writes leave it as every pass reads it: a pass that declared it would move it from there.
#[test]
fn a_texture_declared_while_its_write_waits_is_refused() {
    let shared = Shared::new(0, narrowest(), NARROW);
    let texture = shared.create_target().expect("there is memory");
    let blanks = vec![Blank::Texture(texture.name)];
    let written = shared.submissions.write(IMAGE, blanks, Vec::new());
    assert!(written.is_ok());
    let mut recording = shared.submissions.record();
    recording.uses(&[used(texture.name, Access::Read)]);
    let sent = panic::catch_unwind(AssertUnwindSafe(|| shared.submit(recording, Vec::new())));
    assert!(sent.is_err());
    shared.drop_image(texture.name, texture.memory);
    shared.end();
}

/// What a thread is giving to the driver may name what a loss gives back.
#[test]
fn a_loss_waits_for_the_submission_under_way() {
    let submissions = Submissions::<Simulated>::new(NARROW);
    let (begun, begins) = mpsc::channel();
    let over = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            submissions.record().submit(&submissions.alone(), |_, _| {
                begun.send(()).expect("the test listens");
                // Long enough for the loss to be told meanwhile: a slow machine can only make the test
                // pass, never fail.
                std::thread::sleep(Duration::from_millis(100));
                over.store(true, Ordering::Relaxed);
                Ok(())
            })
        });
        begins.recv().expect("the submission begins");
        submissions.lose(|| {
            assert!(over.load(Ordering::Relaxed), "the driver is in use");
            // Nor is anything given back before the wait is over.
            assert!(submissions.collect(Number(0)).is_err());
            true
        });
    });
}

#[test]
fn an_older_progress_does_not_undo_a_later_one() {
    let shared = Shared::new(0, narrowest(), NARROW);
    for _ in 0..2 {
        let sent = shared.submit(shared.submissions.record(), Vec::new());
        assert!(sent.is_ok());
    }
    for ended in [2, 1] {
        assert!(shared.submissions.collect(Number(ended)).is_ok());
    }
    assert_eq!(shared.submissions.has_ended(Number(2)), Ok(true));
}

/// A program that loads without drawing would pile them up otherwise.
#[test]
fn many_writes_ask_to_be_submitted() {
    let submissions = Submissions::<Simulated>::new(NARROW);
    for _ in 0..2 {
        let write = |size| submissions.write(size, Vec::new(), Vec::new());
        assert_eq!(write(NARROW.waiting - 1), Ok(Next::Wait));
        assert_eq!(write(1), Ok(Next::Submit));
        assert!(
            submissions
                .record()
                .submit(&submissions.alone(), |_, _| Ok(()))
                .is_ok()
        );
    }
}

/// The drop of an object waits for the recordings open then, not for those begun since.
#[test]
fn a_dropped_object_does_not_wait_for_later_recordings() {
    let shared = Shared::new(0, narrowest(), NARROW);
    let target = shared.create_target().expect("there is memory");
    let first = shared.submissions.record();
    shared.drop_image(target.name, target.memory);
    let _second = shared.submissions.record();
    let given = |shared: &Shared| {
        let released = shared.submissions.collect(Number(0));
        released.expect("the device works").objects.len()
    };
    assert_eq!(given(&shared), 0);
    drop(first);
    assert_eq!(given(&shared), 1);
}

/// A small write that waits, as of a program whose window is hidden, holds all that is dropped after
/// it.
#[test]
fn a_waiting_write_does_not_hold_what_is_dropped_without_bound() {
    let shared = Shared::new(0, narrowest(), NARROW);
    let created = shared.create_buffer(CELL, VIDEO, MaySubmit::Yes);
    let (name, _, memory) = created.expect("there is memory");
    let written = shared.write_bytes((name, 0), &[7], MaySubmit::Yes);
    assert_eq!(written, Ok(Next::Wait));
    let mut most = 0;
    for _ in 0..500 {
        let target = shared.create_target().expect("there is memory");
        shared.drop_image(target.name, target.memory);
        lock(&shared.gpu).run_one();
        most = most.max(lock(&shared.gpu).alive().0);
    }
    assert!(most as u64 <= 2 * NARROW.waiting / IMAGE, "{most} images");
    shared.drop_buffer(name, memory, CELL);
    shared.end();
}

/// Writes of `sizes` cells at each frame, the GPU `late` frames behind: gives the chunks made in all, and
/// the bytes that they hold, after each frame.
fn chunks_of_frames(
    late: usize,
    frames: usize,
    sizes: impl Fn(usize) -> Vec<usize>,
) -> Vec<(usize, u64)> {
    let shared = Shared::new(0, narrowest(), NARROW);
    let created = shared.create_buffer(4096 * CELL, VIDEO, MaySubmit::Yes);
    let (name, _, memory) = created.expect("there is memory");
    let made = std::cell::Cell::new(0);
    let mut after = Vec::new();
    for frame in 0..frames {
        for cells in sizes(frame) {
            let create = |size| {
                made.set(made.get() + 1);
                let (chunk, _, memory) = shared.create_buffer(size, WRITTEN, MaySubmit::No)?;
                lock(&shared.gpu).chunks.insert(chunk, memory);
                Ok::<_, Failure>(chunk)
            };
            let write = (name, 0, cells as u64 * CELL);
            let written = shared.submissions.write_bytes(write, create, |place| {
                lock(&shared.gpu).fill(place.buffer, place.offset, &vec![1; cells]);
            });
            assert!(written.is_ok());
        }
        let sent = shared.submit(shared.submissions.record(), Vec::new());
        assert!(sent.is_ok());
        if lock(&shared.gpu).late() > late {
            lock(&shared.gpu).run_one();
        }
        shared.collect();
        let gpu = lock(&shared.gpu);
        after.push((
            made.get(),
            gpu.chunks.keys().map(|&chunk| gpu.size(chunk)).sum(),
        ));
    }
    shared.drop_buffer(name, memory, 0);
    shared.end();
    after
}

#[test]
fn a_program_that_writes_at_each_frame_makes_no_chunk_after_the_first_frames() {
    // Of 32 cells a chunk: less than one, more than one, several, and one write that grows a little.
    let programs: [fn(usize) -> Vec<usize>; 4] = [
        |_| vec![16],
        |_| vec![48],
        |_| vec![28, 28, 28, 28],
        |frame| vec![40 + frame % 20],
    ];
    for sizes in programs {
        for late in 0..3 {
            let after = chunks_of_frames(late, 200, sizes);
            assert_eq!(after[10].0, after[199].0, "made late");
        }
    }
}

#[test]
fn a_large_write_done_once_is_not_kept() {
    // It fills its chunk, leaves room there that small writes would take, or has one that is kept.
    for large in [4096, 3000, 200] {
        for late in 0..3 {
            let sizes = |frame| vec![if frame == 5 { large } else { 4 }];
            let after = chunks_of_frames(late, 200, sizes);
            assert!(after[5].0 > after[4].0, "it has a chunk of its own");
            assert!(after[199].1 <= 4 * NARROW.chunk, "{} bytes", after[199].1);
        }
    }
}

#[test]
fn the_chunks_of_a_burst_are_not_kept() {
    for late in 0..3 {
        let sizes = |frame| vec![32; if frame == 5 { 14 } else { 2 }];
        let after = chunks_of_frames(late, 200, sizes);
        assert!(after[199].1 <= 8 * NARROW.chunk, "{} bytes", after[199].1);
    }
}

/// Nothing is submitted any more, so that no chunk gets old.
#[test]
fn a_program_at_rest_keeps_few_chunks_and_none_when_memory_lacks() {
    let mut staging = Staging::new(NARROW.chunk, 4 * NARROW.waiting);
    for chunk in 0..100 {
        assert!(staging.place(NARROW.chunk).is_none());
        staging.add(chunk, NARROW.chunk, Number(0));
        assert!(staging.place(NARROW.chunk).is_some());
    }
    staging.submitted(Number(1));
    assert!(staging.finished(Number(0)).is_empty());
    let kept = (4 * NARROW.waiting / NARROW.chunk) as usize;
    assert_eq!(staging.finished(Number(1)).len(), 100 - kept);
    assert!(staging.finished(Number(1)).is_empty());
    assert_eq!(staging.take_all_free().len(), kept);
}

#[test]
fn the_smallest_chunk_serves_and_the_oldest_goes_first() {
    let mut staging = Staging::new(128, 1024);
    staging.add("large", 1024, Number(0));
    staging.add("smaller", 512, Number(0));
    let place = staging.place(300).expect("two have room");
    assert_eq!(place.buffer, "smaller");
    staging.submitted(Number(1));
    // Together they pass what is kept.
    assert_eq!(staging.finished(Number(1)), ["large"]);
}

/// A chunk larger than its write, to share or of a size rounded up, may pass what the driver gives.
#[test]
fn a_write_takes_a_chunk_of_its_size_when_no_larger_one_can_be_made() {
    for (cells, larger) in [(40, 256), (3, NARROW.chunk)] {
        let own = cells as u64 * CELL;
        let shared = Shared::new(0, narrowest(), NARROW);
        let created = shared.create_buffer(own, VIDEO, MaySubmit::Yes);
        let (name, _, memory) = created.expect("there is memory");
        let mut asked = Vec::new();
        let create = |size| {
            asked.push(size);
            if size > own {
                return Err(Failure::Memory);
            }
            let (chunk, _, memory) = shared.create_buffer(size, WRITTEN, MaySubmit::No)?;
            lock(&shared.gpu).chunks.insert(chunk, memory);
            Ok(chunk)
        };
        let written = (shared.submissions).write_bytes((name, 0, own), create, |place| {
            lock(&shared.gpu).fill(place.buffer, place.offset, &vec![1; cells]);
        });
        assert!(written.is_ok(), "{cells} cells");
        assert_eq!(asked, [larger, own]);
        shared.drop_buffer(name, memory, own);
        shared.end();
    }
}

/// A chunk that cannot be made is told, and leaves nothing behind.
#[test]
fn a_write_without_memory_writes_nothing() {
    let shared = Shared::new(0, narrowest(), NARROW);
    let created = shared.create_buffer(CELL, VIDEO, MaySubmit::Yes);
    let (name, _, memory) = created.expect("there is memory");
    let refuse = |_| Err::<BufferName, Lost>(Lost);
    let written = (shared.submissions).write_bytes((name, 0, CELL), refuse, |_| panic!("filled"));
    assert_eq!(written, Err(Lost));
    shared.drop_buffer(name, memory, CELL);
    shared.end();
}

fn request(size: u64, alignment: u64, kind: Kind) -> Request {
    Request {
        size,
        alignment,
        kind,
        memory_type: VIDEO,
    }
}

/// Every kind and size, at random: no two objects share a byte, each lies where it asked, within a
/// block of its kind, and the blocks stay within the limits.
#[test]
fn memory_is_shared_without_overlap_within_the_limits() {
    let kinds = [Kind::Buffer, Kind::Texture, Kind::Target];
    with_seeds(100, |seed| {
        let mut random = Random(seed);
        let limits = Limits {
            allocations: 12,
            smallest_block: 1 << 16,
            largest_block: 1 << 20,
            largest_allocation: 1 << 21,
        };
        let mut memory = Memory::new(limits);
        // Each block's size, and what it holds, by its name; the objects, each with its size.
        let mut blocks: HashMap<usize, (u64, Option<(Kind, u32)>)> = HashMap::new();
        let mut objects: Vec<(Allocation<usize>, u64)> = Vec::new();
        let mut made = 0;
        let mut refused = 0;
        for _ in 0..600 {
            if random.once_in(3) {
                if let Some((object, _)) = random.take(&mut objects)
                    && let Some(block) = memory.free(object)
                {
                    assert!(blocks.remove(&block).is_some(), "freed twice");
                    let used = objects.iter().any(|(object, _)| object.memory == block);
                    assert!(!used, "freed while an object is there");
                }
                continue;
            }
            let size = 1 + random.next() % (1 << (4 + random.below(18)));
            let alignment = 1 << random.below(17);
            let kind = kinds[random.below(3)];
            let memory_type = [VIDEO, WRITTEN][random.below(2)];
            let asked = Request {
                memory_type,
                ..request(size, alignment, kind)
            };
            let allocated = memory.allocate(asked, |size| {
                assert!(size <= limits.largest_allocation);
                // Now and then the driver has no memory left for so much.
                if size > 1 << 18 && random.once_in(4) {
                    return Err("out of memory");
                }
                made += 1;
                blocks.insert(made, (size, None));
                Ok(made)
            });
            assert!(blocks.len() <= limits.allocations);
            let object = match allocated {
                Ok(object) => object,
                Err(Refused::TooMany) => {
                    refused += 1;
                    assert_eq!(blocks.len(), limits.allocations);
                    continue;
                }
                Err(Refused::Driver(_)) => continue,
                Err(Refused::TooLarge) => panic!("{size} bytes are too large"),
            };
            let (block, holds) = blocks
                .get_mut(&object.memory)
                .expect("a block that is held");
            let held = *holds.get_or_insert((kind, memory_type));
            assert_eq!(held, (kind, memory_type), "two kinds in one block");
            assert!(object.offset.is_multiple_of(alignment));
            let end = object.offset + size;
            assert!(end <= *block, "past the end of the block");
            for (other, length) in &objects {
                let apart = other.memory != object.memory
                    || other.offset + length <= object.offset
                    || end <= other.offset;
                assert!(apart, "{other:?} and {object:?} overlap");
                let alone = other.memory != object.memory || kind != Kind::Target;
                assert!(alone, "a target shares its block");
            }
            objects.push((object, size));
        }
        assert!(refused > 0, "the limit of blocks is never reached");
        for (object, _) in objects {
            if let Some(block) = memory.free(object) {
                blocks.remove(&block);
            }
        }
        // One of each kind that shares at most, in each type of memory.
        assert!(blocks.len() <= 4, "{} empty blocks are kept", blocks.len());
        for block in memory.take_empty() {
            blocks.remove(&block);
        }
        assert!(blocks.is_empty(), "{blocks:?} are never freed");
    });
}

#[test]
fn blocks_start_small_and_grow_with_what_they_hold() {
    let mut memory = Memory::new(narrowest());
    let mut sizes = Vec::new();
    let mut objects = Vec::new();
    for _ in 0..200 {
        let object = memory.allocate(request(1 << 20, 256, Kind::Texture), |size| {
            sizes.push(size >> 20);
            Ok::<_, ()>(())
        });
        objects.push(object.expect("there is memory"));
    }
    assert_eq!(sizes, [1, 1, 2, 4, 8, 16, 32, 64, 64, 64]);

    // More than half of the largest has a block of its size.
    let mut alone = 0;
    let large = memory.allocate(request((32 << 20) + 1, 256, Kind::Texture), |size| {
        alone = size;
        Ok::<_, ()>(())
    });
    assert!(large.is_ok());
    assert_eq!(alone, (32 << 20) + 1);
}

#[test]
fn an_object_made_again_and_again_asks_the_driver_once() {
    let mut memory = Memory::new(Limits {
        allocations: 1,
        ..narrowest()
    });
    let mut asked = 0;
    let mut make = |memory: &mut Memory<()>| {
        let made = memory.allocate(request(64, 16, Kind::Buffer), |_| {
            asked += 1;
            Ok::<_, ()>(())
        });
        assert_eq!(memory.free(made.expect("one block is allowed")), None);
        asked
    };
    assert_eq!((make(&mut memory), make(&mut memory)), (1, 1));
    // Its block given back, the one that the limit allows can be made anew.
    assert_eq!(memory.take_empty().len(), 1);
    assert_eq!(make(&mut memory), 2);
}

#[test]
fn a_smaller_block_is_asked_when_memory_lacks_for_a_large_one() {
    let mut memory = Memory::new(narrowest());
    for _ in 0..20 {
        let allocated = memory.allocate(request(1 << 20, 1, Kind::Buffer), |_| Ok::<_, u64>(()));
        assert!(allocated.is_ok());
    }
    let mut asked = Vec::new();
    let mut create = |size| {
        asked.push(size >> 20);
        Err::<(), _>(size)
    };
    let mut refused = None;
    // The room left in the last block goes first.
    while refused.is_none() {
        let allocated = memory.allocate(request(3 << 20, 1, Kind::Buffer), &mut create);
        refused = allocated.err();
    }
    assert_eq!(refused, Some(Refused::Driver(4 << 20)));
    assert_eq!(asked, [32_u64, 16, 8, 4]);
    let size = narrowest().largest_allocation + 1;
    let too_large = memory.allocate(request(size, 1, Kind::Buffer), |_| Ok::<_, ()>(()));
    assert_eq!(too_large.err(), Some(Refused::TooLarge));
}
