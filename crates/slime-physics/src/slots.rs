//! Names that last, for what is held in tight arrays.
//!
//! What is held has a *rank*, its place in the arrays, which changes when another is removed: the last takes its place. Its *slot* does not change,
//! and names it for as long as it is there; the *generation* of the slot then tells it from the next that has the slot.

use crate::contact::WALL;
use crate::hash::Hash;

/// The rank of a slot that nothing has.
const NOTHING: u32 = u32::MAX;

/// Which slot is of which rank.
#[derive(Debug, Default)]
pub(crate) struct Slots {
    slots: Vec<Slot>,
    /// Those that nothing has, the last freed at the end, taken first.
    free: Vec<u32>,
    /// By rank, the slot.
    of: Vec<u32>,
}

/// A place that something has, had, or may have.
#[derive(Clone, Copy, Debug)]
struct Slot {
    /// How many had it before.
    generation: u32,
    /// [`NOTHING`] if it is free.
    rank: u32,
}

impl Slots {
    /// Whether as many more would still have a number below [`WALL`].
    pub fn has_room_for(&self, more: usize) -> bool {
        more <= self.free.len() + (WALL as usize - self.slots.len())
    }

    /// Gives a slot to what is put at the end of the arrays.
    pub fn add(&mut self) -> u32 {
        let slot = self.free.pop().unwrap_or_else(|| {
            self.slots.push(Slot {
                generation: 0,
                rank: NOTHING,
            });
            self.slots.len() as u32 - 1
        });
        self.slots[slot as usize].rank = self.of.len() as u32;
        self.of.push(slot);
        slot
    }

    /// Frees the slot of what is taken out of the arrays by `swap_remove`.
    pub fn remove(&mut self, rank: usize) {
        let slot = self.of.swap_remove(rank);
        if let Some(&moved) = self.of.get(rank) {
            self.slots[moved as usize].rank = rank as u32;
        }
        let freed = &mut self.slots[slot as usize];
        freed.rank = NOTHING;
        freed.generation = freed.generation.wrapping_add(1);
        self.free.push(slot);
    }

    /// The rank of what has this slot, which is not free.
    #[inline]
    pub fn rank(&self, slot: u32) -> usize {
        self.slots[slot as usize].rank as usize
    }

    #[inline]
    pub fn slot(&self, rank: usize) -> u32 {
        self.of[rank]
    }

    pub fn generation(&self, slot: u32) -> u32 {
        self.slots[slot as usize].generation
    }

    /// The rank of what had this slot at that generation, unless it was removed.
    pub fn find(&self, slot: u32, generation: u32) -> Option<usize> {
        let found = self.slots.get(slot as usize)?;
        (found.generation == generation && found.rank != NOTHING).then_some(found.rank as usize)
    }

    /// Makes these the same as `other`, in the memory that they have.
    pub fn copy(&mut self, other: &Self) {
        let Self { slots, free, of } = self;
        slots.clone_from(&other.slots);
        free.clone_from(&other.free);
        of.clone_from(&other.of);
    }

    pub fn write(&self, hash: &mut Hash) {
        let Self { slots, free, of } = self;
        // The counts too: a number may not pass from the end of a list to the start of the next.
        hash.word(slots.len() as u64);
        for Slot { generation, rank } in slots {
            hash.word(u64::from(*generation) << 32 | u64::from(*rank));
        }
        for slots in [free, of] {
            hash.word(slots.len() as u64);
            for slot in slots {
                hash.word(u64::from(*slot));
            }
        }
    }
}
