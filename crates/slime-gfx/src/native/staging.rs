//! The memory that the CPU writes and copies read, shared by the small writes.

use std::collections::VecDeque;

use super::submissions::Number;

/// Where the bytes of a write go, for a copy to read them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place<B> {
    pub(crate) buffer: B,
    pub(crate) offset: u64,
}

/// Where a write starts in its chunk: a multiple that the processor copies to at its fastest.
const ALIGNMENT: u64 = 16;

/// How many submissions a chunk stays unused before it is destroyed: many times more than are on their
/// way at once, so that a program which writes at each frame creates none, unless its chunks pass
/// what is kept.
const KEPT: u64 = 64;

/// A buffer that writes fill one after another.
#[derive(Debug)]
struct Chunk<B> {
    buffer: B,
    size: u64,
    /// The bytes given, from the start.
    used: u64,
    /// Whether a write waiting for its submission has bytes there.
    waiting: bool,
    /// The last submission whose copies read it, or the last sent when it was made.
    read_by: Number,
}

impl<B> Chunk<B> {
    /// Where the next write starts.
    fn end(&self) -> u64 {
        self.used.next_multiple_of(ALIGNMENT)
    }

    /// Whether no copy still to run reads it, the submissions up to `finished` having ended.
    fn is_over(&self, finished: Number) -> bool {
        !self.waiting && self.read_by <= finished
    }
}

/// The chunks, each reused from its start once the last submission that reads it has ended, and never
/// by counting frames: a load, or a program without a window, has none.
///
/// Small writes share chunks of one size, or of a write's own where memory lacks. A larger write has a chunk alone, which no small one takes:
/// they would hold it for as long as they go on.
#[derive(Debug)]
pub(crate) struct Staging<B> {
    /// The size of a chunk that writes share.
    shared: u64,
    /// The bytes of the free chunks kept at most, so that a program at rest holds little.
    kept: u64,
    /// The one that small writes fill.
    current: Option<Chunk<B>>,
    /// Those filled, the first filled first.
    full: VecDeque<Chunk<B>>,
    /// Those that nothing uses.
    free: Vec<Chunk<B>>,
}

impl<B: Copy> Staging<B> {
    pub(crate) fn new(shared: u64, kept: u64) -> Self {
        Self {
            shared,
            kept,
            current: None,
            full: VecDeque::new(),
            free: Vec::new(),
        }
    }

    /// The size of the chunk to [`add`](Self::add) when none has room for `size` bytes. A power of two
    /// for a large write, so that the next one, of about its size, finds it; a chunk of `size` bytes
    /// does too, where the driver has no larger one.
    pub(crate) fn chunk_for(&self, size: u64) -> u64 {
        if size <= self.shared {
            self.shared
        } else {
            size.next_power_of_two()
        }
    }

    /// Room for `size` bytes, which a write of the next submission fills, or `None` when a chunk is to
    /// be added.
    pub(crate) fn place(&mut self, size: u64) -> Option<Place<B>> {
        if size > self.shared {
            let mut chunk = self.take_free(size)?;
            chunk.used = size;
            chunk.waiting = true;
            let buffer = chunk.buffer;
            self.full.push_back(chunk);
            return Some(Place { buffer, offset: 0 });
        }
        let fits = |chunk: &Chunk<B>| chunk.end() + size <= chunk.size;
        if !self.current.as_ref().is_some_and(fits) {
            let next = self.take_free(size)?;
            self.full.extend(self.current.replace(next));
        }
        let chunk = self.current.as_mut()?;
        let offset = chunk.end();
        chunk.used = offset + size;
        chunk.waiting = true;
        Some(Place {
            buffer: chunk.buffer,
            offset,
        })
    }

    /// The smallest free chunk for a write of `size` bytes: one to share, or one that it has alone.
    fn take_free(&mut self, size: u64) -> Option<Chunk<B>> {
        let small = size <= self.shared;
        let free = self.free.iter().enumerate();
        let (smallest, _) = free
            .filter(|(_, chunk)| chunk.size >= size && (chunk.size <= self.shared) == small)
            .min_by_key(|(_, chunk)| chunk.size)?;
        // In order: the last used serves first, and those that a burst left get old.
        Some(self.free.remove(smallest))
    }

    /// Adds a chunk of `size` bytes, made after the submission `last`.
    pub(crate) fn add(&mut self, buffer: B, size: u64, last: Number) {
        self.free.push(Chunk {
            buffer,
            size,
            used: 0,
            waiting: false,
            read_by: last,
        });
    }

    /// Says that the writes waiting go with the submission `number`.
    pub(crate) fn submitted(&mut self, number: Number) {
        for chunk in self.full.iter_mut().chain(&mut self.current) {
            if chunk.waiting {
                chunk.waiting = false;
                chunk.read_by = number;
            }
        }
    }

    /// Takes back what the submissions up to `finished` read, and gives the chunks to destroy: those
    /// that no write used for [`KEPT`] submissions, and the oldest of those beyond what is kept.
    pub(crate) fn finished(&mut self, finished: Number) -> Vec<B> {
        let over = |chunk: &mut Chunk<B>| chunk.is_over(finished);
        while let Some(chunk) = self.full.pop_front_if(over) {
            self.free.push(Chunk { used: 0, ..chunk });
        }
        if let Some(chunk) = self.current.take_if(over) {
            self.free.push(Chunk { used: 0, ..chunk });
        }
        // The last used first, so that what is beyond is the oldest.
        self.free
            .sort_by_key(|chunk| std::cmp::Reverse(chunk.read_by));
        let mut bytes = 0;
        let surplus = self.free.extract_if(.., |chunk| {
            bytes += chunk.size;
            bytes > self.kept || chunk.read_by.0 + KEPT < finished.0
        });
        surplus.map(|chunk| chunk.buffer).collect()
    }

    /// Every free chunk, to destroy when memory lacks.
    pub(crate) fn take_all_free(&mut self) -> Vec<B> {
        self.free.drain(..).map(|chunk| chunk.buffer).collect()
    }

    /// Every chunk, to destroy with the device.
    pub(crate) fn take_all(&mut self) -> Vec<B> {
        let chunks = self.full.drain(..).chain(self.current.take());
        let chunks = chunks.chain(self.free.drain(..));
        chunks.map(|chunk| chunk.buffer).collect()
    }
}
