//! Buffers, and the memory of buffers and images: which kind each needs, asked of the driver and given
//! back.

use std::sync::Arc;

use ash::vk;

use super::device::{Device, lock};
use super::{Buffer, Held, Object};
use crate::buffer::BufferKind;
use crate::native::Failure;
use crate::native::memory::{Allocation, Kind, Memory, Refused, Request};
use crate::native::staging::Place;
use crate::native::submissions::Lost;
use crate::native::writes::{Blank, Copied};
use crate::staged::StagedCopy;

/// A block of memory that the driver gave.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Block {
    pub(super) memory: vk::DeviceMemory,
    /// Where the processor sees it, if it does: from its start to its end, for as long as it lives.
    mapped: Option<Mapped>,
}

/// Where the processor sees a block.
#[derive(Clone, Copy, Debug)]
struct Mapped(*mut u8);

// SAFETY: an address, which any thread may use. Who writes there or reads is told by the owner of each
// part of the block.
#[expect(unsafe_code, reason = "a pointer into the memory shared with the GPU")]
unsafe impl Send for Mapped {}
// SAFETY: as above.
#[expect(unsafe_code, reason = "a pointer into the memory shared with the GPU")]
unsafe impl Sync for Mapped {}

/// What a buffer's memory is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    /// The GPU alone uses it.
    Gpu,
    /// The processor writes it once, for the GPU to copy.
    Written,
    /// The GPU copies into it, for the processor to read.
    Read,
}

/// The kinds of memory of a device, as its driver numbers them, and the heaps that they share.
#[derive(Clone, Debug)]
pub(super) struct MemoryTypes {
    /// What each kind can do, and the number of its heap.
    kinds: Vec<(vk::MemoryPropertyFlags, usize)>,
    /// The bytes of each heap.
    heaps: Vec<u64>,
    /// The share of each heap, in percent, that objects may take, if the environment asks one
    /// ([`MEMORY_BUDGET_ENV_VAR`](crate::MEMORY_BUDGET_ENV_VAR)).
    budget: Option<u8>,
}

/// Memory that the processor sees, coherent: what one side writes, the other sees without a call.
const SEEN: vk::MemoryPropertyFlags = vk::MemoryPropertyFlags::from_raw(
    vk::MemoryPropertyFlags::HOST_VISIBLE.as_raw()
        | vk::MemoryPropertyFlags::HOST_COHERENT.as_raw(),
);

impl MemoryTypes {
    pub(super) fn new(properties: &vk::PhysicalDeviceMemoryProperties, budget: Option<u8>) -> Self {
        let kinds = properties.memory_types_as_slice().iter();
        let heaps = properties.memory_heaps_as_slice().iter();
        Self {
            kinds: kinds
                .map(|kind| (kind.property_flags, kind.heap_index as usize))
                .collect(),
            heaps: heaps.map(|heap| heap.size).collect(),
            budget,
        }
    }

    /// The kind for `wanted`, among those that `allowed` has the bits of: what `wanted` asks for, then as
    /// much as possible of what makes it fast; the driver orders those alike by their speed.
    fn find(&self, allowed: u32, wanted: Purpose) -> Option<u32> {
        use vk::MemoryPropertyFlags as Flags;
        let (needed, preferred, avoided) = match wanted {
            Purpose::Gpu => (Flags::empty(), Flags::DEVICE_LOCAL, Flags::HOST_VISIBLE),
            // A card's own memory that the processor writes is little on many computers.
            Purpose::Written => (
                SEEN,
                Flags::empty(),
                Flags::DEVICE_LOCAL | Flags::HOST_CACHED,
            ),
            // Read without the processor's cache, a megabyte takes milliseconds.
            Purpose::Read => (SEEN, Flags::HOST_CACHED, Flags::DEVICE_LOCAL),
        };
        // Those that ask for a feature of their own, or hold nothing by themselves.
        let special = Flags::PROTECTED
            | Flags::LAZILY_ALLOCATED
            | Flags::DEVICE_COHERENT_AMD
            | Flags::DEVICE_UNCACHED_AMD
            | Flags::RDMA_CAPABLE_NV;
        let score = |flags: Flags| {
            u32::from(flags.contains(preferred)) * 2 + u32::from(!flags.intersects(avoided))
        };
        let usable = self
            .kinds
            .iter()
            .enumerate()
            .filter(|&(index, (flags, _))| {
                allowed & (1 << index) != 0 && flags.contains(needed) && !flags.intersects(special)
            });
        // The first of the best: `max_by_key` alone would give the last.
        let (index, _) = usable.rev().max_by_key(|&(_, &(flags, _))| score(flags))?;
        u32::try_from(index).ok()
    }

    /// Whether the processor sees the memory of the kind `index`.
    fn are_seen(&self, index: u32) -> bool {
        self.kinds[index as usize].0.contains(SEEN)
    }

    /// The bytes that the device has of the kind `index`.
    fn size(&self, index: u32) -> u64 {
        self.heaps[self.kinds[index as usize].1]
    }

    /// Whether `asked` bytes more of the kind `index` stay within the budget of its heap, where `memory`
    /// holds what the objects take.
    fn allow(&self, index: u32, asked: u64, memory: &Memory<Block>) -> bool {
        let Some(percent) = self.budget else {
            return true;
        };
        let heap = |index: u32| self.kinds[index as usize].1;
        let taken = memory.in_use_of(|other| heap(other) == heap(index));
        taken.saturating_add(asked) <= self.size(index) / 100 * u64::from(percent)
    }
}

/// What an object asks of memory, once the driver told it.
pub(super) struct Wanted {
    pub(super) needs: vk::MemoryRequirements,
    pub(super) kind: Kind,
    pub(super) purpose: Purpose,
    /// The image that has the memory for itself, which the driver may then lay out better.
    pub(super) alone: Option<vk::Image>,
}

impl Device {
    /// Makes a buffer of `size` bytes, not 0, of the kind `kind`, which holds anything: the caller fills it.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    pub(crate) fn create_buffer(
        self: &Arc<Self>,
        label: &str,
        size: u64,
        kind: BufferKind,
    ) -> Result<Buffer, Failure> {
        let read = match kind {
            BufferKind::Vertices => vk::BufferUsageFlags::VERTEX_BUFFER,
            BufferKind::Indices => vk::BufferUsageFlags::INDEX_BUFFER,
            BufferKind::Uniforms => vk::BufferUsageFlags::UNIFORM_BUFFER,
            BufferKind::Storage => vk::BufferUsageFlags::STORAGE_BUFFER,
        };
        let usage = read | vk::BufferUsageFlags::TRANSFER_DST;
        self.create_buffer_for(label, size, usage, Purpose::Gpu)
    }

    /// Makes a buffer for `usage`, in the memory that `purpose` asks.
    pub(super) fn create_buffer_for(
        self: &Arc<Self>,
        label: &str,
        size: u64,
        usage: vk::BufferUsageFlags,
        purpose: Purpose,
    ) -> Result<Buffer, Failure> {
        let (raw, memory) = self.make_buffer(label, size, usage, purpose)?;
        let seen = memory.memory.mapped.map(|Mapped(block)| Seen {
            block: Mapped(block),
            offset: memory.offset,
        });
        Ok(Buffer {
            raw,
            size,
            seen,
            _held: Held::new(self, Object::Buffer(raw, memory), size, None),
        })
    }

    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn make_buffer(
        &self,
        label: &str,
        size: u64,
        usage: vk::BufferUsageFlags,
        purpose: Purpose,
    ) -> Result<(vk::Buffer, Allocation<Block>), Failure> {
        if size > self.largest_buffer {
            // What the public functions let pass is smaller; a chunk rounded up may not be, and is then
            // asked for again as it is.
            return Err(Failure::OutOfMemory);
        }
        let info = vk::BufferCreateInfo::default().size(size).usage(usage);
        // SAFETY: the size is within the device's largest, and not 0, as the caller checked.
        let buffer = unsafe { self.raw.create_buffer(&info, None) }
            .map_err(|error| self.refused("creating a buffer", error))?;
        self.name(buffer, label);
        let wanted = Wanted {
            // SAFETY: the buffer was just made.
            needs: unsafe { self.raw.get_buffer_memory_requirements(buffer) },
            kind: Kind::Buffer,
            purpose,
            alone: None,
        };
        let bound = self.allocate(&wanted).and_then(|memory| {
            // SAFETY: the memory is as the buffer asks, is its alone, and is given once.
            let bound = unsafe {
                self.raw
                    .bind_buffer_memory(buffer, memory.memory.memory, memory.offset)
            };
            match bound {
                Ok(()) => Ok(memory),
                Err(error) => {
                    self.free(memory);
                    Err(self.refused("giving a buffer its memory", error))
                }
            }
        });
        if bound.is_err() {
            // SAFETY: nothing used it.
            unsafe { self.raw.destroy_buffer(buffer, None) };
        }
        bound.map(|memory| (buffer, memory))
    }

    /// Finds the memory of an object. When it lacks, the writes that wait are submitted, the GPU waited
    /// for, and all that nothing uses given back, before one more try.
    pub(super) fn allocate(&self, wanted: &Wanted) -> Result<Allocation<Block>, Failure> {
        let needs = wanted.needs;
        let Some(memory_type) = self
            .memory_types
            .find(needs.memory_type_bits, wanted.purpose)
        else {
            // Vulkan promises one for each use of the engine's.
            return Err(self.refused("finding memory", vk::Result::ERROR_FEATURE_NOT_PRESENT));
        };
        let request = Request {
            size: needs.size,
            alignment: needs.alignment,
            kind: wanted.kind,
            memory_type,
        };
        let attempt = || {
            let mut memory = lock(&self.memory);
            if !self.memory_types.allow(memory_type, needs.size, &memory) {
                return Err(Failure::OutOfMemory);
            }
            let allocated = memory.allocate(request, |size| {
                // Told here: `Memory` asks again for less, whatever the error is.
                self.create_block(size, memory_type, wanted)
                    .map_err(|error| self.refused("asking for memory", error))
            });
            allocated.map_err(|refused| match refused {
                Refused::TooLarge | Refused::TooMany => Failure::OutOfMemory,
                Refused::Driver(failure) => failure,
            })
        };
        self.collect();
        match attempt() {
            Err(Failure::OutOfMemory) => {}
            made => return made,
        }
        self.make_room()?;
        attempt()
    }

    /// The bytes that the objects take, those dropped included until they are destroyed.
    pub(crate) fn memory_in_use(&self) -> u64 {
        lock(&self.memory).in_use()
    }

    /// Gives back to the driver all the memory that nothing needs.
    pub(super) fn make_room(&self) -> Result<(), Lost> {
        self.wait_idle()?;
        self.destroy_chunks(self.submissions.take_free_chunks());
        let mut memory = lock(&self.memory);
        for block in memory.take_empty() {
            self.free_block(block);
        }
        Ok(())
    }

    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn create_block(
        &self,
        size: u64,
        memory_type: u32,
        wanted: &Wanted,
    ) -> Result<Block, vk::Result> {
        if size > self.memory_types.size(memory_type) {
            return Err(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY);
        }
        let mut dedicated = vk::MemoryDedicatedAllocateInfo::default();
        let mut info = vk::MemoryAllocateInfo::default()
            .allocation_size(size)
            .memory_type_index(memory_type);
        if let Some(image) = wanted.alone {
            dedicated = dedicated.image(image);
            info = info.push_next(&mut dedicated);
        }
        // SAFETY: the size is within the device's largest block, which `Memory` keeps, as it does the count
        // of blocks, and within all that there is of that kind, seen above; it is that of the image
        // when the block is for it alone; the kind is one of the device's.
        let memory = unsafe { self.raw.allocate_memory(&info, None) }?;
        // Whatever the first buffer is for: where all memory is of one kind, as on many computers without a
        // card, those that the processor writes or reads share the block.
        if wanted.kind != Kind::Buffer || !self.memory_types.are_seen(memory_type) {
            return Ok(Block {
                memory,
                mapped: None,
            });
        }
        // SAFETY: the processor sees this kind of memory, and the block is mapped once, whole.
        let mapped = unsafe {
            self.raw
                .map_memory(memory, 0, vk::WHOLE_SIZE, vk::MemoryMapFlags::empty())
        };
        match mapped {
            Ok(start) => Ok(Block {
                memory,
                mapped: Some(Mapped(start.cast())),
            }),
            Err(error) => {
                // SAFETY: nothing was put there.
                unsafe { self.raw.free_memory(memory, None) };
                Err(error)
            }
        }
    }

    /// Fills with zeros the first `size` bytes of `memory`, that of a buffer just made, which the processor
    /// sees.
    #[expect(unsafe_code, reason = "a write into the memory shared with the GPU")]
    pub(super) fn write_zeros(&self, memory: &Allocation<Block>, size: u64) {
        let block = memory.memory.mapped;
        let seen = Seen {
            block: block.expect("such memory is seen by the processor"),
            offset: memory.offset,
        };
        // SAFETY: the memory is that of a buffer of as many bytes at least, which nothing uses yet.
        unsafe { seen.fill(&[], size) };
    }

    /// Gives back the memory of an object that was destroyed.
    pub(super) fn free(&self, allocation: Allocation<Block>) {
        let mut memory = lock(&self.memory);
        if let Some(block) = memory.free(allocation) {
            // Under the lock: another thread would otherwise pass the driver's count of blocks.
            self.free_block(block);
        }
    }

    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn free_block(&self, block: Block) {
        // SAFETY: `Memory` gives a block once, when no object is left there; that ends its mapping.
        unsafe { self.raw.free_memory(block.memory, None) };
    }

    /// Fills `buffer`, just made, with zeros before anything reads it.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is lost.
    pub(crate) fn zero(&self, buffer: &Buffer) -> Result<(), Lost> {
        let blank = vec![Blank::Buffer(buffer.raw)];
        let next = self.submissions.write(buffer.size, blank, Vec::new())?;
        self.follow_up(next);
        Ok(())
    }

    /// Writes `contents`, not empty, into `buffer` from byte `offset`, for the work submitted next. A
    /// length that is no multiple of 4 is filled up with zeros.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is written.
    #[expect(unsafe_code, reason = "a write into the memory shared with the GPU")]
    pub(crate) fn write(
        self: &Arc<Self>,
        buffer: &Buffer,
        offset: u64,
        contents: &[u8],
    ) -> Result<(), Failure> {
        let size = (contents.len() as u64).next_multiple_of(4);
        let create = |size| {
            let usage = vk::BufferUsageFlags::TRANSFER_SRC;
            let (chunk, memory) = self.make_buffer("writes", size, usage, Purpose::Written)?;
            lock(&self.chunks).insert(chunk, memory);
            Ok::<_, Failure>(chunk)
        };
        let fill = |place: Place<vk::Buffer>| {
            let chunks = lock(&self.chunks);
            let memory = chunks.get(&place.buffer);
            let memory = memory.expect("a chunk is kept from its creation to its end");
            let block = memory.memory.mapped;
            let seen = Seen {
                block: block.expect("the memory of a chunk is seen by the processor"),
                offset: memory.offset + place.offset,
            };
            // SAFETY: `Staging` gave these bytes of a chunk that lives to this write alone, once the GPU had
            // read what was there.
            unsafe { seen.fill(contents, size) };
        };
        let to = (buffer.raw, offset, size);
        let next = self.submissions.write_bytes(to, create, fill)?;
        self.follow_up(next);
        Ok(())
    }

    /// Fills `buffer`, just made, with `contents`, as [`write`](Self::write) does, without making the
    /// other threads wait for a long copy.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is written.
    pub(crate) fn fill(self: &Arc<Self>, buffer: &Buffer, contents: &[u8]) -> Result<(), Failure> {
        if contents.len() <= LONG {
            return self.write(buffer, 0, contents);
        }
        let mut staging = self.create_staging("writes", buffer.size)?;
        staging.put(0, contents);
        // What is past the contents, up to a multiple of 4 bytes.
        let end = contents.len() as u64;
        staging.put(end, &[0; 4][..(buffer.size - end) as usize]);
        let copy = Copied::Range {
            from: staging.0.raw,
            start: 0,
            to: buffer.raw,
            offset: 0,
            size: buffer.size,
        };
        let next = self
            .submissions
            .write(buffer.size, Vec::new(), vec![copy])?;
        // Kept by the write that waits.
        drop(staging);
        self.follow_up(next);
        Ok(())
    }

    /// Makes a buffer of `size` bytes, not 0, that the processor writes once, for the GPU to copy. It holds
    /// anything: what is not written is not to be copied.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    pub(crate) fn create_staging(
        self: &Arc<Self>,
        label: &str,
        size: u64,
    ) -> Result<Staging, Failure> {
        let usage = vk::BufferUsageFlags::TRANSFER_SRC;
        self.create_buffer_for(label, size, usage, Purpose::Written)
            .map(Staging)
    }

    /// Runs `copies`, each within what `staging` holds, with the next submission. It holds what they name
    /// until the GPU has run them.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is lost: nothing is copied.
    pub(crate) fn copy(&self, staging: Staging, copies: &[StagedCopy]) -> Result<(), Lost> {
        let size = copies.iter().map(StagedCopy::bytes).sum();
        let from = staging.0.raw;
        let copies = copies.iter().map(|copy| match copy {
            StagedCopy::Band { texture, band, .. } => Copied::Band {
                from,
                band: *band,
                to: texture.own().image,
            },
            StagedCopy::Range {
                to,
                from: start,
                offset,
                size,
            } => Copied::Range {
                from,
                start: *start,
                to: to.own().raw,
                offset: *offset,
                size: *size,
            },
        });
        let next = self.submissions.write(size, Vec::new(), copies.collect())?;
        // Kept by the write that waits, from here on.
        drop(staging);
        self.follow_up(next);
        Ok(())
    }
}

/// A buffer that the processor writes, which the GPU does not use as long as this lives: a copy from it
/// [takes it](Device::copy).
#[derive(Debug)]
pub(crate) struct Staging(Buffer);

impl Staging {
    /// Writes `contents` from byte `offset`.
    ///
    /// # Panics
    ///
    /// If they go past its end.
    #[expect(unsafe_code, reason = "a write into the memory shared with the GPU")]
    pub(crate) fn put(&mut self, offset: u64, contents: &[u8]) {
        let size = contents.len() as u64;
        let within = offset
            .checked_add(size)
            .is_some_and(|end| end <= self.0.size);
        assert!(within, "{size} bytes from {offset} in {}", self.0.size);
        let seen = self.0.seen.expect("such memory is seen by the processor");
        let seen = Seen {
            offset: seen.offset + offset,
            ..seen
        };
        // SAFETY: the bytes are within the buffer, which lives, seen just above; the GPU knows nothing of
        // it yet, and nobody else writes there, since it is borrowed alone.
        unsafe { seen.fill(contents, size) };
    }
}

/// The bytes that take long enough to copy for the other threads to feel it: a tenth of a millisecond.
const LONG: usize = 1 << 20;

/// Where the processor sees the memory of a buffer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seen {
    block: Mapped,
    offset: u64,
}

impl Seen {
    /// Puts `contents` there, then zeros up to `size` bytes, no fewer.
    ///
    /// # Safety
    ///
    /// `size` bytes from there are in a block that lives, and nothing reads nor writes them meanwhile, the
    /// GPU included.
    #[expect(unsafe_code, reason = "a write into the memory shared with the GPU")]
    unsafe fn fill(self, contents: &[u8], size: u64) {
        let Mapped(block) = self.block;
        let zeros = usize::try_from(size).expect("it is mapped") - contents.len();
        // SAFETY: the bytes are within the block, which stays mapped as long as it lives, and nothing else
        // uses them, as the caller promises; `contents` is elsewhere, in Rust's own memory.
        unsafe {
            let start = block.add(usize::try_from(self.offset).expect("it is mapped"));
            start.copy_from_nonoverlapping(contents.as_ptr(), contents.len());
            start.add(contents.len()).write_bytes(0, zeros);
        }
    }

    /// The `size` bytes there.
    ///
    /// # Safety
    ///
    /// They are in a block that lives; the GPU has written them all, in work that ended and that made them
    /// visible to the processor; and nothing writes them meanwhile.
    #[expect(unsafe_code, reason = "a read of the memory shared with the GPU")]
    pub(super) unsafe fn read(self, size: u64) -> Vec<u8> {
        let Mapped(block) = self.block;
        let size = usize::try_from(size).expect("it is mapped");
        let mut bytes = Vec::with_capacity(size);
        // SAFETY: the bytes are within the block, written, and not being written, as the caller promises;
        // the vector has room for them, apart.
        unsafe {
            let start = block.add(usize::try_from(self.offset).expect("it is mapped"));
            start.copy_to_nonoverlapping(bytes.as_mut_ptr(), size);
            bytes.set_len(size);
        }
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::memory::Limits;
    use vk::MemoryPropertyFlags as Flags;

    /// Kinds of memory that can do `kinds`: a card's own from a heap of 1,000 bytes, the others from one of
    /// 500.
    fn types(kinds: &[Flags]) -> MemoryTypes {
        let heap = |flags: &Flags| usize::from(!flags.contains(Flags::DEVICE_LOCAL));
        MemoryTypes {
            kinds: kinds.iter().map(|flags| (*flags, heap(flags))).collect(),
            heaps: vec![1000, 500],
            budget: None,
        }
    }

    /// Two kinds of memory of one heap share its budget, and another heap has its own.
    #[test]
    fn a_budget_is_a_share_of_each_heap() {
        let mut types = types(&[Flags::DEVICE_LOCAL, Flags::DEVICE_LOCAL | SEEN, SEEN]);
        let mut memory = Memory::new(Limits::of_device(1 << 30, 100));
        let mut take = |size, memory_type| {
            let request = Request {
                size,
                alignment: 1,
                kind: Kind::Target,
                memory_type,
            };
            let block = Block {
                memory: vk::DeviceMemory::null(),
                mapped: None,
            };
            let taken = memory.allocate(request, |_| Ok::<_, ()>(block));
            taken.expect("nothing refuses it");
        };
        take(200, 0);
        take(100, 1);
        assert!(types.allow(0, u64::MAX, &memory), "no budget is asked");
        types.budget = Some(40);
        assert!(types.allow(0, 100, &memory) && types.allow(1, 100, &memory));
        assert!(!types.allow(0, 101, &memory) && !types.allow(1, 101, &memory));
        assert!(types.allow(2, 200, &memory) && !types.allow(2, 201, &memory));
    }

    /// As RADV gives them on a card whose memory the processor sees whole, its special ones last.
    #[test]
    fn each_use_gets_its_kind_of_memory_on_a_card() {
        let types = types(&[
            Flags::DEVICE_LOCAL,
            SEEN,
            Flags::DEVICE_LOCAL | SEEN,
            SEEN | Flags::HOST_CACHED,
            Flags::DEVICE_LOCAL | Flags::DEVICE_COHERENT_AMD,
            SEEN | Flags::DEVICE_COHERENT_AMD,
        ]);
        assert_eq!(types.find(u32::MAX, Purpose::Gpu), Some(0));
        assert_eq!(types.find(u32::MAX, Purpose::Written), Some(1));
        assert_eq!(types.find(u32::MAX, Purpose::Read), Some(3));
        // An object may refuse some.
        assert_eq!(types.find(0b110100, Purpose::Gpu), Some(2));
        assert_eq!(types.find(0b100, Purpose::Written), Some(2));
        assert_eq!(
            types.find(0b110000, Purpose::Read),
            None,
            "a feature of their own"
        );
    }

    /// As lavapipe gives it, and near what integrated cards do.
    #[test]
    fn one_kind_of_memory_does_for_all() {
        let types = types(&[Flags::DEVICE_LOCAL | SEEN | Flags::HOST_CACHED]);
        for wanted in [Purpose::Gpu, Purpose::Written, Purpose::Read] {
            assert_eq!(types.find(1, wanted), Some(0), "{wanted:?}");
        }
        assert_eq!(types.find(0, Purpose::Gpu), None);
    }
}
