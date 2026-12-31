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
/// way at once, so that a program which writes at each frame creates none.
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
#[derive(Debug)]
pub(crate) struct Staging<B> {
    /// The size of a chunk, but for a write that is larger.
    chunk: u64,
    /// The one being filled.
    current: Option<Chunk<B>>,
    /// Those filled, the first filled first.
    full: VecDeque<Chunk<B>>,
    /// Those that nothing uses.
    free: Vec<Chunk<B>>,
}

impl<B: Copy> Staging<B> {
    pub(crate) fn new(chunk: u64) -> Self {
        Self {
            chunk,
            current: None,
            full: VecDeque::new(),
            free: Vec::new(),
        }
    }

    /// The size of the chunk to [`add`](Self::add) when none has room for `size` bytes. A power of two
    /// for a large write, so that the next one, of about its size, finds it.
    pub(crate) fn chunk_for(&self, size: u64) -> u64 {
        if size <= self.chunk {
            self.chunk
        } else {
            size.next_power_of_two()
        }
    }

    /// Room for `size` bytes, which a write of the next submission fills, or `None` when a chunk is to
    /// be added.
    pub(crate) fn place(&mut self, size: u64) -> Option<Place<B>> {
        let fits = |chunk: &Chunk<B>| chunk.end() + size <= chunk.size;
        if !self.current.as_ref().is_some_and(fits) {
            let free = self.free.iter().enumerate();
            let (smallest, _) = free
                .filter(|(_, chunk)| fits(chunk))
                .min_by_key(|(_, chunk)| chunk.size)?;
            let next = self.free.swap_remove(smallest);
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
    /// that no write used for [`KEPT`] submissions.
    pub(crate) fn finished(&mut self, finished: Number) -> Vec<B> {
        let over = |chunk: &mut Chunk<B>| chunk.is_over(finished);
        while let Some(chunk) = self.full.pop_front_if(over) {
            self.free.push(Chunk { used: 0, ..chunk });
        }
        // The one being filled too, or a large one would stay for as long as small writes fill it.
        if let Some(chunk) = self.current.take_if(over) {
            self.free.push(Chunk { used: 0, ..chunk });
        }
        let old = |chunk: &mut Chunk<B>| chunk.read_by.0 + KEPT < finished.0;
        let old = self.free.extract_if(.., old);
        old.map(|chunk| chunk.buffer).collect()
    }

    /// Every chunk, to destroy with the device.
    pub(crate) fn into_buffers(self) -> impl Iterator<Item = B> {
        let chunks = self.full.into_iter().chain(self.current).chain(self.free);
        chunks.map(|chunk| chunk.buffer)
    }
}
