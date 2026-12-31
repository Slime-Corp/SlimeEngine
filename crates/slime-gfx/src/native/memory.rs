//! Which part of the GPU's memory each object gets: arithmetic, the same for each driver.

use std::collections::{BTreeMap, BTreeSet};

/// What a device allows, and how its memory is cut. Given as values, so that a test runs with the
/// narrowest of known cards.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    /// The largest block that the driver gives.
    pub(crate) largest_allocation: u64,
    /// The most blocks that it gives at once.
    pub(crate) allocations: usize,
    /// The first block shared by objects, a power of two. The next ones double what a pool holds,
    /// so that a small program takes little and a large one few blocks.
    pub(crate) smallest_block: u64,
    /// The largest block shared by objects, a power of two. An object of more than half of it has a
    /// block alone.
    pub(crate) largest_block: u64,
}

impl Limits {
    /// The engine's blocks, on a device that gives `allocations` blocks of `largest_allocation` bytes at
    /// most.
    pub(crate) fn of_device(largest_allocation: u64, allocations: usize) -> Self {
        Self {
            largest_allocation,
            allocations,
            smallest_block: 1 << 20,
            largest_block: 64 << 20,
        }
    }
}

/// What shares no block with the others. A buffer and an image side by side would have to lie up to
/// 64 KiB apart on some cards, and Direct3D 12 forbids it on others: they never share one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Buffer,
    Texture,
    /// An image that passes draw into, always alone: drivers compress it best so, and Direct3D 12 asks
    /// for blocks of their own kind.
    Target,
}

/// What an object asks of memory.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Request {
    pub(crate) size: u64,
    /// A power of two.
    pub(crate) alignment: u64,
    pub(crate) kind: Kind,
    /// The driver's number of the kind of memory: the GPU's own, or one that the CPU writes or reads.
    pub(crate) memory_type: u32,
}

/// The memory of one object. Neither cloned nor copied, so that it is given back once.
#[derive(Debug)]
pub(crate) struct Allocation<M> {
    /// The driver's block, and where the object starts in it.
    pub(crate) memory: M,
    pub(crate) offset: u64,
    size: u64,
    pool: usize,
    block: usize,
}

/// Why an object gets no memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused<E> {
    /// It is larger than any block that the driver gives.
    TooLarge,
    /// The driver gives no more blocks.
    TooMany,
    /// The driver's own error, for the smallest block that would do.
    Driver(E),
}

/// The blocks that the driver gave, `M` being its name of one, and the objects that share them.
#[derive(Debug)]
pub(crate) struct Memory<M> {
    limits: Limits,
    pools: Vec<Pool<M>>,
    /// The blocks held.
    blocks: usize,
}

/// The blocks of one kind of objects, in one kind of memory.
#[derive(Debug)]
struct Pool<M> {
    kind: Kind,
    memory_type: u32,
    /// `None` where a block was given back: an allocation names its block by its place.
    blocks: Vec<Option<Block<M>>>,
    /// The bytes of the objects that they hold.
    in_use: u64,
}

#[derive(Debug)]
struct Block<M> {
    memory: M,
    size: u64,
    /// Whether it was made for one object, and goes with it.
    alone: bool,
    holes: Holes,
}

impl<M> Block<M> {
    fn is_empty(&self) -> bool {
        self.holes.largest() == self.size
    }
}

impl<M> Pool<M> {
    fn held(&self) -> impl Iterator<Item = &Block<M>> {
        self.blocks.iter().flatten()
    }
}

impl<M: Copy> Memory<M> {
    pub(crate) fn new(limits: Limits) -> Self {
        Self {
            limits,
            pools: Vec::new(),
            blocks: 0,
        }
    }

    /// The bytes that objects take, without what the blocks have free.
    pub(crate) fn in_use(&self) -> u64 {
        self.in_use_of(|_| true)
    }

    /// As [`in_use`](Self::in_use), in the kinds of memory that `counted` says yes to, by their numbers.
    pub(crate) fn in_use_of(&self, counted: impl Fn(u32) -> bool) -> u64 {
        let pools = self.pools.iter().filter(|pool| counted(pool.memory_type));
        pools.map(|pool| pool.in_use).sum()
    }

    /// Finds memory for an object, in a block that `create` makes, of so many bytes, when none has room.
    /// What it holds is whatever was there.
    ///
    /// # Errors
    ///
    /// [`Refused`]. The caller may then submit the writes waiting, wait for the GPU, give back what it
    /// no longer uses, the free chunks of writes included, and the [empty blocks](Self::take_empty),
    /// then ask again.
    pub(crate) fn allocate<E>(
        &mut self,
        request: Request,
        mut create: impl FnMut(u64) -> Result<M, E>,
    ) -> Result<Allocation<M>, Refused<E>> {
        let Request {
            size,
            alignment,
            kind,
            memory_type,
        } = request;
        let pool = self.pool(kind, memory_type);
        let alone = kind == Kind::Target || size > self.limits.largest_block / 2;
        if !alone {
            // One made for an object alone is full of it.
            let Pool { blocks, in_use, .. } = &mut self.pools[pool];
            for (index, block) in blocks.iter_mut().enumerate() {
                if let Some(block) = block
                    && let Some(offset) = block.holes.take(size, alignment)
                {
                    *in_use += size;
                    return Ok(Allocation {
                        memory: block.memory,
                        offset,
                        size,
                        pool,
                        block: index,
                    });
                }
            }
        }
        if size > self.limits.largest_allocation {
            return Err(Refused::TooLarge);
        }
        if self.blocks == self.limits.allocations {
            return Err(Refused::TooMany);
        }
        let mut block_size = if alone {
            size
        } else {
            self.next_block(pool, size)
        };
        let memory = loop {
            match create(block_size) {
                Ok(memory) => break memory,
                // Memory may be left for a smaller block.
                Err(_) if block_size / 2 >= size => block_size /= 2,
                Err(error) => return Err(Refused::Driver(error)),
            }
        };
        let mut holes = Holes::new(block_size);
        let offset = holes
            .take(size, alignment)
            .expect("a new block holds the object that it is made for, at its start");
        self.blocks += 1;
        self.pools[pool].in_use += size;
        let block = Block {
            memory,
            size: block_size,
            alone,
            holes,
        };
        let blocks = &mut self.pools[pool].blocks;
        let index = match blocks.iter().position(Option::is_none) {
            Some(index) => {
                blocks[index] = Some(block);
                index
            }
            None => {
                blocks.push(Some(block));
                blocks.len() - 1
            }
        };
        Ok(Allocation {
            memory,
            offset,
            size,
            pool,
            block: index,
        })
    }

    /// Gives back the memory of an object, once it is destroyed; the block that it leaves empty is
    /// returned, for the driver to free before another thread [allocates](Self::allocate), or it would
    /// hold one more than its limit. One empty block is kept in each pool, so that an object made
    /// again and again does not ask the driver each time.
    pub(crate) fn free(&mut self, allocation: Allocation<M>) -> Option<M> {
        let pool = &mut self.pools[allocation.pool];
        pool.in_use -= allocation.size;
        let block = pool.blocks[allocation.block]
            .as_mut()
            .expect("an allocation keeps its block");
        block.holes.give(allocation.offset, allocation.size);
        let empty = |block: &&Block<M>| block.is_empty();
        let leaves = block.alone || (block.is_empty() && pool.held().filter(empty).count() > 1);
        if !leaves {
            return None;
        }
        self.blocks -= 1;
        pool.blocks[allocation.block]
            .take()
            .map(|block| block.memory)
    }

    /// Takes the empty blocks, for the driver to free, as [`free`](Self::free) says: when memory runs
    /// out, and before the device goes.
    pub(crate) fn take_empty(&mut self) -> Vec<M> {
        let blocks = self.pools.iter_mut().flat_map(|pool| &mut pool.blocks);
        let empty: Vec<M> = blocks
            .filter_map(|block| block.take_if(|block| block.is_empty()))
            .map(|block| block.memory)
            .collect();
        self.blocks -= empty.len();
        empty
    }

    /// The place of the pool of `kind` and `memory_type`.
    fn pool(&mut self, kind: Kind, memory_type: u32) -> usize {
        let same = |pool: &Pool<M>| pool.kind == kind && pool.memory_type == memory_type;
        self.pools.iter().position(same).unwrap_or_else(|| {
            self.pools.push(Pool {
                kind,
                memory_type,
                blocks: Vec::new(),
                in_use: 0,
            });
            self.pools.len() - 1
        })
    }

    /// The size of the next block that objects share in `pool`, one of which takes `size` bytes.
    fn next_block(&self, pool: usize, size: u64) -> u64 {
        let shared = self.pools[pool].held().filter(|block| !block.alone);
        let held: u64 = shared.map(|block| block.size).sum();
        held.clamp(self.limits.smallest_block, self.limits.largest_block)
            .max(size)
            .next_power_of_two()
            .min(self.limits.largest_allocation)
    }
}

/// The free parts of a block. No two touch: they would be one.
#[derive(Debug)]
struct Holes {
    /// The size of each, by its start.
    by_start: BTreeMap<u64, u64>,
    /// Each as its size, then its start.
    by_size: BTreeSet<(u64, u64)>,
}

impl Holes {
    fn new(size: u64) -> Self {
        let mut holes = Self {
            by_start: BTreeMap::new(),
            by_size: BTreeSet::new(),
        };
        holes.insert(0, size);
        holes
    }

    fn insert(&mut self, start: u64, size: u64) {
        if size > 0 {
            self.by_start.insert(start, size);
            self.by_size.insert((size, start));
        }
    }

    fn remove(&mut self, start: u64, size: u64) {
        self.by_start.remove(&start);
        self.by_size.remove(&(size, start));
    }

    fn largest(&self) -> u64 {
        self.by_size.last().map_or(0, |&(size, _)| size)
    }

    /// Takes `size` bytes at a multiple of `alignment` from the smallest hole that has them, and gives
    /// where they start.
    fn take(&mut self, size: u64, alignment: u64) -> Option<u64> {
        let (hole, start, at) = self.by_size.range((size, 0)..).find_map(|&(hole, start)| {
            let at = start.next_multiple_of(alignment);
            (at + size <= start + hole).then_some((hole, start, at))
        })?;
        self.remove(start, hole);
        self.insert(start, at - start);
        self.insert(at + size, start + hole - (at + size));
        Some(at)
    }

    /// Gives back `size` bytes from `start`, as one hole with those that they touch.
    fn give(&mut self, start: u64, size: u64) {
        let (mut first, mut end) = (start, start + size);
        if let Some((&before, &length)) = self.by_start.range(..start).next_back()
            && before + length == start
        {
            self.remove(before, length);
            first = before;
        }
        if let Some(&length) = self.by_start.get(&end) {
            self.remove(end, length);
            end += length;
        }
        self.insert(first, end - first);
    }
}
