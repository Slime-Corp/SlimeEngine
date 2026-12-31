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

/// A buffer that writes fill one after another.
#[derive(Debug)]
struct Chunk<B> {
    buffer: B,
    size: u64,
    /// The bytes given, from the start.
    used: u64,
    /// Whether a write waiting for its submission has bytes there.
    waiting: bool,
    /// The last submission whose copies read it.
    read_by: Option<Number>,
}

impl<B> Chunk<B> {
    /// Whether no copy still to run reads it, the submissions up to `finished` having ended.
    fn is_over(&self, finished: Number) -> bool {
        !self.waiting && self.read_by.is_none_or(|number| number <= finished)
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
    /// One to fill next, so that a program which writes at each frame creates none.
    spare: Option<Chunk<B>>,
    /// Those that two threads added at once, and that nothing used.
    unused: Vec<B>,
}

impl<B: Copy> Staging<B> {
    pub(crate) fn new(chunk: u64) -> Self {
        Self {
            chunk,
            current: None,
            full: VecDeque::new(),
            spare: None,
            unused: Vec::new(),
        }
    }

    /// The size of the chunk to [`add`](Self::add) when none has room for `size` bytes.
    pub(crate) fn chunk_for(&self, size: u64) -> u64 {
        size.max(self.chunk)
    }

    /// Room for `size` bytes, which a write of the next submission fills, or `None` when a chunk is to
    /// be added.
    pub(crate) fn place(&mut self, size: u64) -> Option<Place<B>> {
        let start = |chunk: &Chunk<B>| chunk.used.next_multiple_of(ALIGNMENT);
        let fits = |chunk: &Chunk<B>| start(chunk) + size <= chunk.size;
        if !self.current.as_ref().is_some_and(fits) {
            let next = self.spare.take_if(|spare| fits(spare))?;
            self.full.extend(self.current.replace(next));
        }
        let chunk = self.current.as_mut()?;
        let offset = start(chunk);
        chunk.used = offset + size;
        chunk.waiting = true;
        Some(Place {
            buffer: chunk.buffer,
            offset,
        })
    }

    /// Adds a chunk of `size` bytes, to fill next.
    pub(crate) fn add(&mut self, buffer: B, size: u64) {
        let added = Chunk {
            buffer,
            size,
            used: 0,
            waiting: false,
            read_by: None,
        };
        let unused = self.spare.replace(added);
        self.unused.extend(unused.map(|chunk| chunk.buffer));
    }

    /// Says that the writes waiting go with the submission `number`.
    pub(crate) fn submitted(&mut self, number: Number) {
        for chunk in self.full.iter_mut().chain(&mut self.current) {
            if chunk.waiting {
                chunk.waiting = false;
                chunk.read_by = Some(number);
            }
        }
    }

    /// Takes back what the submissions up to `finished` read, and gives the chunks to destroy: a
    /// program that wrote much once does not keep them.
    pub(crate) fn finished(&mut self, finished: Number) -> Vec<B> {
        let mut surplus = std::mem::take(&mut self.unused);
        while let Some(mut chunk) = self.full.pop_front_if(|chunk| chunk.is_over(finished)) {
            chunk.used = 0;
            if self.spare.is_none() && chunk.size == self.chunk {
                self.spare = Some(chunk);
            } else {
                surplus.push(chunk.buffer);
            }
        }
        if let Some(current) = self
            .current
            .as_mut()
            .filter(|chunk| chunk.is_over(finished))
        {
            current.used = 0;
        }
        surplus
    }

    /// Every chunk, to destroy with the device.
    pub(crate) fn into_buffers(self) -> impl Iterator<Item = B> {
        let chunks = self.full.into_iter().chain(self.current).chain(self.spare);
        chunks.map(|chunk| chunk.buffer).chain(self.unused)
    }
}
