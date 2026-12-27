//! What one draw reads with Vulkan, in the slot that the shared rule gives it
//! ([`Slots`](crate::canvas::slots::Slots)).

use std::ptr::NonNull;
use std::sync::Arc;
use std::time::Duration;

use ash::vk::{self, Handle};

use super::atlas::Uploads;
use super::device::{Device, Near, Owned, WRITTEN_IN_PLACE, refused};
use super::image::whole_image;
use super::pipeline::{Layouts, Passes};
use super::{ImageView, Target};
use crate::canvas::slots::{Hold, fits};
use crate::canvas::{FRAME_SIZE, ImageId, grown_size};
use crate::error::Error;

/// Where the store starts in a slot's buffers, after the frame's values: the largest alignment that
/// Vulkan lets a device ask of either. The glyphs that the draw uploads come right after the store.
const STORE_OFFSET: u64 = 256;
const _: () = assert!(FRAME_SIZE <= STORE_OFFSET);

/// The names of a slot's buffers, in an error.
pub(super) const LABEL: &str = "canvas items and the glyphs uploaded with them";
const COPY_LABEL: &str = "canvas items, copied into the GPU's own memory";

/// What a draw asks of its slot.
pub(super) struct Needs {
    /// The bytes of its store.
    store: u64,
    /// The bytes that the processor writes after the frame's values: the store, and the texels of the
    /// glyphs that it uploads.
    pub(super) written: u64,
    /// The images that it names.
    images: usize,
}

impl Needs {
    /// What a draw asks whose store holds `store` bytes, which uploads `uploads` and names `images`
    /// images.
    pub(super) fn new(store: usize, uploads: &Uploads<'_>, images: usize) -> Self {
        let store = store as u64;
        Self {
            store,
            written: store + uploads.size(),
            images,
        }
    }
}

/// What one draw reads: a buffer of its own that the processor writes, with, on a GPU
/// [apart](Device::apart), another in the GPU's own memory, into which the draw copies what its shader
/// reads; the sets that name what the shader reads; and its two timestamps.
///
/// Each buffer holds the frame's values at its start, then the store at [`STORE_OFFSET`]; the first
/// holds the texels of the draw's uploads after it, which are copied from there into their pages.
pub(super) struct Held {
    device: Arc<Device>,
    written: Written,
    /// A pixel reads its item several times: from here, none of these reads crosses the bus.
    copy: Option<Buffer>,
    sets: Sets,
    /// The timestamps of its pass's start and end; none where the queue counts no time.
    pub(super) times: Option<Owned<vk::QueryPool>>,
}

impl Hold for Held {
    type Kept = TargetView;

    fn size(&self) -> u64 {
        self.written.buffer.size
    }

    fn time(&self) -> Result<Option<Duration>, Error> {
        let (Some(times), Some(clock)) = (&self.times, self.device.clock) else {
            return Ok(None);
        };
        let mut ticks = [0_u64; 2];
        // SAFETY: the device and the queries are live, and there are two of them. The slot was in
        // flight, and is freed because the host says that its frame is finished: by the contract of
        // the module, the command buffer that reset and wrote them was submitted, or the slot would
        // have been abandoned, which asks no time.
        let read = unsafe {
            self.device.functions().get_query_pool_results(
                times.get(),
                0,
                &mut ticks,
                vk::QueryResultFlags::TYPE_64,
            )
        };
        match read {
            Ok(()) => {
                let nanoseconds = clock.nanoseconds(ticks[0], ticks[1]);
                Ok(Some(Duration::from_nanos(nanoseconds as u64)))
            }
            Err(vk::Result::ERROR_DEVICE_LOST) => Err(Error::DeviceLost),
            Err(result) => {
                tracing::debug!(%result, "a canvas's time could not be read back");
                Ok(None)
            }
        }
    }
}

impl Held {
    /// What a draw that asks for `needs` reads.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold it.
    pub(super) fn new(
        device: &Arc<Device>,
        layouts: &Layouts,
        needs: &Needs,
    ) -> Result<Self, Error> {
        Ok(Self {
            written: Written::new(device, needs.written)?,
            copy: match device.apart {
                true => Some(copy(device, needs.store)?),
                false => None,
            },
            sets: Sets::new(device, layouts, needs.images)?,
            times: match device.clock {
                Some(_) => Some(times(device)?),
                None => None,
            },
            device: Arc::clone(device),
        })
    }

    /// Makes each of its buffers again if it is not of a [size](fits) for what `needs` asks, and its
    /// sets if they do not name as many images. No draw in flight reads it.
    ///
    /// # Errors
    ///
    /// As [`Held::new`].
    pub(super) fn fit(&mut self, layouts: &Layouts, needs: &Needs) -> Result<(), Error> {
        if !fits(self.written.buffer.size, needs.written) {
            self.written = Written::new(&self.device, needs.written)?;
        }
        if let Some(held) = &mut self.copy
            && !fits(held.size, needs.store)
        {
            *held = copy(&self.device, needs.store)?;
        }
        if self.sets.images.len() <= needs.images {
            self.sets = Sets::new(&self.device, layouts, needs.images)?;
        }
        Ok(())
    }

    /// Writes what its draw reads: the frame's `values`, the `store`, the texels of `uploads` right
    /// after it, and the sets that name the first two, `images`, and `blank`, the image of the items
    /// that read none.
    ///
    /// # Safety
    ///
    /// Its slot is free, and fits that store, those uploads and those images; the images and `blank`
    /// are live views of the device's.
    pub(super) unsafe fn fill(
        &mut self,
        values: &[u8],
        store: &[u8],
        uploads: &Uploads<'_>,
        images: &[ImageView],
        blank: vk::ImageView,
    ) {
        let texels = uploads.texels(STORE_OFFSET + store.len() as u64);
        let parts = [(0, values), (STORE_OFFSET, store)];
        for (offset, bytes) in parts.into_iter().chain(texels) {
            // SAFETY: the slot is free: the GPU reads nothing of its buffers.
            unsafe { self.written.write(offset, bytes) };
        }
        let read = self.copy.as_ref().unwrap_or(&self.written.buffer);
        let buffer = |offset, bytes: &[u8]| {
            [vk::DescriptorBufferInfo {
                buffer: read.buffer.get(),
                offset,
                // What was written alone: the shader reads nothing past it.
                range: bytes.len() as u64,
            }]
        };
        let (values, store) = (buffer(0, values), buffer(STORE_OFFSET, store));
        let views: Vec<_> = std::iter::once(blank)
            .chain(images.iter().map(|view| vk::ImageView::from_raw(view.0)))
            .map(|view| {
                [vk::DescriptorImageInfo::default()
                    .image_view(view)
                    .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)]
            })
            .collect();
        let write = |set, binding, kind| {
            vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(binding)
                .descriptor_type(kind)
        };
        let frame = self.sets.frame;
        let writes: Vec<_> =
            [
                write(frame, 0, vk::DescriptorType::UNIFORM_BUFFER).buffer_info(&values),
                write(frame, 1, vk::DescriptorType::STORAGE_BUFFER).buffer_info(&store),
            ]
            .into_iter()
            .chain(self.sets.images.iter().zip(&views).map(|(&set, view)| {
                write(set, 0, vk::DescriptorType::SAMPLED_IMAGE).image_info(view)
            }))
            .collect();
        // SAFETY: the slot is free, so that no command buffer in flight reads its sets; the buffer
        // is live and holds both ranges, at offsets that any device takes, and the caller's word:
        // the views are live.
        unsafe { self.device.functions().update_descriptor_sets(&writes, &[]) };
    }

    /// Records what its draw asks before its pass, once it is [filled](Held::fill): on a GPU
    /// [apart](Device::apart), the copy of the frame's values and of the store into the GPU's own
    /// memory, no further than they were written, and what makes the draw wait for it; then the
    /// `uploads` ([`Uploads::record`]).
    ///
    /// The copy waits for nothing: the slot's draw before is of a frame that the host saw finished.
    ///
    /// # Safety
    ///
    /// `commands` is live and being recorded, outside a pass, of a queue that draws graphics, and is
    /// submitted after those of the draws before. The slot was filled with `uploads`, for `needs`; it
    /// stays as it is, and the pages of `uploads` live, until the GPU has finished `commands`.
    pub(super) unsafe fn record(
        &self,
        commands: vk::CommandBuffer,
        needs: &Needs,
        uploads: &Uploads<'_>,
    ) {
        let functions = self.device.functions();
        let written = self.written.buffer.buffer.get();
        let texels = STORE_OFFSET + needs.store;
        if let Some(copy) = &self.copy {
            let read = [vk::BufferCopy {
                size: texels,
                ..vk::BufferCopy::default()
            }];
            let turned = [vk::BufferMemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::UNIFORM_READ | vk::AccessFlags::SHADER_READ)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .buffer(copy.buffer.get())
                .size(texels)];
            // SAFETY: the caller's word for the command buffer, whose queue draws graphics and so
            // copies too. Both buffers are the slot's, hold the bytes copied, and were made for it; no
            // command in flight uses them, since the slot was free.
            unsafe {
                functions.cmd_copy_buffer(commands, written, copy.buffer.get(), &read);
                functions.cmd_pipeline_barrier(
                    commands,
                    vk::PipelineStageFlags::TRANSFER,
                    vk::PipelineStageFlags::VERTEX_SHADER | vk::PipelineStageFlags::FRAGMENT_SHADER,
                    vk::DependencyFlags::empty(),
                    &[],
                    &turned,
                    &[],
                );
            }
        }
        // SAFETY: the caller's word. The slot holds the texels right after the store, which is of whole
        // vectors of 16 bytes.
        unsafe { uploads.record(functions, commands, written, texels) };
    }

    /// The set of the frame's values and of the store.
    pub(super) fn frame_set(&self) -> vk::DescriptorSet {
        self.sets.frame
    }

    /// The set of `image`, or of the blank one.
    pub(super) fn image_set(&self, image: Option<ImageId>) -> vk::DescriptorSet {
        self.sets.images[image.map_or(0, |ImageId(index)| index as usize + 1)]
    }
}

/// The buffer into which a slot of `device` copies the frame's values and a store of `store` bytes.
fn copy(device: &Arc<Device>, store: u64) -> Result<Buffer, Error> {
    let usage = READ_BY_THE_SHADER | vk::BufferUsageFlags::TRANSFER_DST;
    let any = vk::MemoryPropertyFlags::empty();
    Buffer::new(device, COPY_LABEL, store, usage, any, Near::Gpu)
}

/// How the shader reads a buffer: the frame's values, and the store.
const READ_BY_THE_SHADER: vk::BufferUsageFlags = vk::BufferUsageFlags::from_raw(
    vk::BufferUsageFlags::UNIFORM_BUFFER.as_raw() | vk::BufferUsageFlags::STORAGE_BUFFER.as_raw(),
);

/// A buffer of a slot, and its memory.
///
/// The memory is an allocation of its own, not a part of a block shared with others: a renderer makes
/// two for each draw in flight, `MAX_DRAWS_IN_FLIGHT` at most, where any device allows 4096, and
/// makes no other in a steady frame.
struct Buffer {
    /// The bytes that it holds after the frame's values.
    size: u64,
    buffer: Owned<vk::Buffer>,
    memory: Owned<vk::DeviceMemory>,
}

impl Buffer {
    /// A buffer that holds `length` bytes at least after the frame's values, used as `usage` says, in a
    /// memory of the flags `kind`, `near` the one that is named.
    fn new(
        device: &Arc<Device>,
        label: &str,
        length: u64,
        usage: vk::BufferUsageFlags,
        kind: vk::MemoryPropertyFlags,
        near: Near,
    ) -> Result<Self, Error> {
        let size = grown_size(length);
        let info = vk::BufferCreateInfo::default()
            .size(STORE_OFFSET + size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        // SAFETY: the device is live, and the buffer goes to its owner alone.
        let (buffer, needs) = unsafe {
            let made = device.functions().create_buffer(&info, None);
            let buffer = device.own(label, made, ash::Device::destroy_buffer)?;
            let needs = device
                .functions()
                .get_buffer_memory_requirements(buffer.get());
            (buffer, needs)
        };
        let memory = device.allocate(label, needs, kind, near)?;
        // SAFETY: the memory is of a type and a size that the buffer asks for, bound to nothing yet.
        unsafe {
            device
                .functions()
                .bind_buffer_memory(buffer.get(), memory.get(), 0)
        }
        .map_err(|result| refused(label, result))?;
        Ok(Self {
            size,
            buffer,
            memory,
        })
    }
}

/// The buffer of a slot that the processor writes: in the machine's memory on a GPU
/// [apart](Device::apart), which copies it; else in the one that they share, where the shader reads
/// it.
struct Written {
    /// Where the buffer's memory is mapped, as long as it lives.
    mapped: NonNull<u8>,
    buffer: Buffer,
}

// SAFETY: `mapped` points into memory that this value alone owns, and that no thread is bound to: it
// is written through `&mut self` alone, and never read.
unsafe impl Send for Written {}
// SAFETY: a shared reference gives no way to `mapped`.
unsafe impl Sync for Written {}

impl Written {
    /// A buffer that holds `length` bytes at least after the frame's values.
    fn new(device: &Arc<Device>, length: u64) -> Result<Self, Error> {
        let copied = vk::BufferUsageFlags::TRANSFER_SRC;
        let (usage, near) = if device.apart {
            (copied, Near::Processor)
        } else {
            (copied | READ_BY_THE_SHADER, Near::Gpu)
        };
        let buffer = Buffer::new(device, LABEL, length, usage, WRITTEN_IN_PLACE, near)?;
        // SAFETY: the memory is the processor's to reach, and not mapped yet.
        let mapped = unsafe {
            device.functions().map_memory(
                buffer.memory.get(),
                0,
                vk::WHOLE_SIZE,
                vk::MemoryMapFlags::empty(),
            )
        };
        let mapped = mapped.map_err(|result| refused(LABEL, result))?;
        let mapped = NonNull::new(mapped.cast())
            .ok_or_else(|| refused(LABEL, vk::Result::ERROR_MEMORY_MAP_FAILED))?;
        Ok(Self { mapped, buffer })
    }

    /// Writes `bytes` from its byte `offset`. The GPU sees them at the next submission: the memory is
    /// coherent.
    ///
    /// # Safety
    ///
    /// The GPU reads nothing of the buffer.
    unsafe fn write(&mut self, offset: u64, bytes: &[u8]) {
        assert!(
            offset + bytes.len() as u64 <= STORE_OFFSET + self.buffer.size,
            "a slot holds what it was asked for"
        );
        // SAFETY: the mapping holds `STORE_OFFSET + size` bytes, and what is written lies within it,
        // as checked above; it is this value's alone, no memory of the program's lies in it, and the
        // caller's word: the GPU does not read it now.
        unsafe {
            self.mapped
                .as_ptr()
                .add(offset as usize)
                .copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
        }
    }
}

/// The sets of a slot, which name what its draw reads, written again at each.
struct Sets {
    frame: vk::DescriptorSet,
    /// The blank image's, then one for each image that the draw is given.
    images: Vec<vk::DescriptorSet>,
    /// Holds the sets, which go with it.
    _pool: Owned<vk::DescriptorPool>,
}

impl Sets {
    /// Sets that name `images` images at least.
    fn new(device: &Arc<Device>, layouts: &Layouts, images: usize) -> Result<Self, Error> {
        let label = "canvas images";
        let count = (images + 1).next_power_of_two().max(4);
        let too_many = |_| refused(label, vk::Result::ERROR_OUT_OF_POOL_MEMORY);
        let descriptors = u32::try_from(count).map_err(too_many)?;
        let size = |ty, descriptor_count| vk::DescriptorPoolSize {
            ty,
            descriptor_count,
        };
        let sizes = [
            size(vk::DescriptorType::UNIFORM_BUFFER, 1),
            size(vk::DescriptorType::STORAGE_BUFFER, 1),
            size(vk::DescriptorType::SAMPLED_IMAGE, descriptors),
            size(vk::DescriptorType::SAMPLER, descriptors),
        ];
        let info = vk::DescriptorPoolCreateInfo::default()
            .max_sets(descriptors.saturating_add(1))
            .pool_sizes(&sizes);
        // SAFETY: the device is live, and the pool goes to its owner alone.
        let pool = unsafe {
            let made = device.functions().create_descriptor_pool(&info, None);
            device.own(label, made, ash::Device::destroy_descriptor_pool)?
        };
        let mut wanted = vec![layouts.image.get(); count];
        wanted.push(layouts.frame.get());
        let info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(pool.get())
            .set_layouts(&wanted);
        // SAFETY: the pool and the layouts are live, and the pool holds that many sets.
        let made = unsafe { device.functions().allocate_descriptor_sets(&info) };
        let mut images = made.map_err(|result| refused(label, result))?;
        let frame = images.pop().expect("one set a layout");
        Ok(Self {
            frame,
            images,
            _pool: pool,
        })
    }
}

/// The two timestamps of a draw's pass.
fn times(device: &Arc<Device>) -> Result<Owned<vk::QueryPool>, Error> {
    let info = vk::QueryPoolCreateInfo::default()
        .query_type(vk::QueryType::TIMESTAMP)
        .query_count(2);
    // SAFETY: the device is live, its queue counts time, and the pool goes to its owner alone.
    unsafe {
        let made = device.functions().create_query_pool(&info, None);
        device.own("canvas timestamps", made, ash::Device::destroy_query_pool)
    }
}

/// A target as a pass draws into it: without its sRGB encoding if it has one, the shader encoding
/// the colors, so that they mix as sRGB values.
pub(super) struct TargetView {
    // Before the view that it names.
    framebuffer: Owned<vk::Framebuffer>,
    _view: Owned<vk::ImageView>,
}

impl TargetView {
    /// `target` as `passes` draw into it.
    ///
    /// # Safety
    ///
    /// The target's image is live, the device's own, and as [`Target`] says.
    pub(super) unsafe fn new(
        device: &Arc<Device>,
        passes: &Passes,
        target: &Target,
    ) -> Result<Self, Error> {
        let label = "canvas target";
        let info = vk::ImageViewCreateInfo::default()
            .image(vk::Image::from_raw(target.image))
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(super::drawn_format(target.format))
            .subresource_range(whole_image());
        // SAFETY: the device is live, and the caller's word: so is the image, of a format that the
        // view may read so. The view goes to its owner alone.
        let view = unsafe {
            let made = device.functions().create_image_view(&info, None);
            device.own(label, made, ash::Device::destroy_image_view)?
        };
        let views = [view.get()];
        let info = vk::FramebufferCreateInfo::default()
            // The other pass draws into it too: they differ by what they load alone.
            .render_pass(passes.keep.get())
            .attachments(&views)
            .width(target.width)
            .height(target.height)
            .layers(1);
        // SAFETY: the device, the pass and the view are live, the view is of the pass's format, and
        // the caller's word: the target has that size. The framebuffer goes to its owner alone.
        let framebuffer = unsafe {
            let made = device.functions().create_framebuffer(&info, None);
            device.own(label, made, ash::Device::destroy_framebuffer)?
        };
        Ok(Self {
            framebuffer,
            _view: view,
        })
    }

    pub(super) fn framebuffer(&self) -> vk::Framebuffer {
        self.framebuffer.get()
    }
}
