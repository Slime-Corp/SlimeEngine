//! Canvases and display lists drawn with Vulkan itself, on a device that a host lends
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): with the feature
//! `vulkan`, beside wgpu's path or without wgpu in the build at all. [`CanvasRenderer`] draws the same
//! [`Canvas`] with the same shader, whose WGSL is turned into SPIR-V as the crate is built.
//! [`UiRenderer`] draws the display lists of `uwui` through one, the glyphs of their texts from an
//! atlas of its own. A host makes the one that it needs: what follows holds for both.
//!
//! The host opens Vulkan, the device and its windows; the renderer opens nothing. What passes
//! between them are Vulkan's raw handles, as numbers, so that a host may use any bindings of
//! Vulkan's, or none: a handle's number is its pointer's or its integer's value.
//!
//! # The contract
//!
//! Vulkan checks nothing: what the host gives must be as this says, or the behaviour is undefined.
//! That is why making a renderer, drawing and abandoning a frame are `unsafe`.
//!
//! **Who submits.** The host. It numbers its frames, each number above the last, as the values of a
//! timeline semaphore go. It gives [`CanvasRenderer::draw`] a command buffer and the number of its
//! frame, then submits the command buffer, once. It submits to one queue, in the order in which the
//! draws were recorded, those of one frame among them: a frame may hold several draws of one renderer,
//! in one command buffer or several.
//! The renderer never submits, and takes no queue.
//!
//! **Who waits.** The host, if anyone must. It says at each draw, in [`DrawContext::finished`], the
//! last frame that the GPU has finished, by a fence, a semaphore or any other means. The renderer
//! never waits: while frames are in flight, a draw takes other memory.
//!
//! **When memory is used again.** Each draw writes what it reads, its items, the glyphs that it
//! uploads, its images' names and its timestamps, in a slot of its own, and keeps the view of its
//! target in it. The slot is used again once its frame is finished. There are thus as many slots as
//! draws in flight, whatever the length of the run: a steady frame allocates no memory of the GPU's. A
//! slot grows as canvases do, and shrinks once it is many times what a draw asks. Past [`MAX_DRAWS_IN_FLIGHT`], a draw is refused.
//! On a GPU that has a memory of its own, as a discrete card has, the processor writes a slot in the
//! machine's memory, and the commands of the draw copy what the shader reads into the GPU's, before the
//! pass; on one that shares the machine's, the shader reads it where it was written.
//!
//! **The glyphs' atlas.** Its pages are images of the renderer's own, made as glyphs need them. A
//! glyph's texels are copied into its page by the commands of the draw that asks for it first, before
//! its pass, though a frame in flight may still read what lay there: the copies wait for the draws
//! before, and the draws after for the copies, by barriers that count on the order of submission
//! above. Until a frame that copied them is finished, each frame copies them again, since the first
//! may never be submitted. A page let go for another is destroyed at a later draw, once the frame that
//! let go of it is finished or abandoned: until then, its memory adds to the budget's.
//!
//! **What the host keeps.** The images and the target of a draw live until its frame is finished, and
//! nothing writes the images meanwhile: the renderer keeps none of them.
//!
//! **What follows a draw.** What the host then does with the target, reads it, copies it or gives it
//! to a presentation engine, waits for the draw: for the writes of the color attachment
//! (`VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT`) at the stage
//! `VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT`.
//!
//! **A panic.** A draw panics where its caller is at fault, and says when. A host that lets the panic
//! unwind drops its renderer as below: it waits for the GPU first.
//!
//! **A frame that is not submitted.** The host says so with [`CanvasRenderer::abandon`], or
//! [`UiRenderer::abandon`], before it says that a later frame is finished. The frames recorded after
//! it draw whole without it, and the glyphs that it was to copy are copied again, not rasterized
//! again.
//!
//! **A renderer dropped.** The GPU has finished every frame that it drew in, and the device is still
//! open. `vkDeviceWaitIdle` makes sure of it, on a lost device too: it ends there in a finite time,
//! and an answer of `VK_ERROR_DEVICE_LOST` counts as `VK_SUCCESS`, for Vulkan holds that the device
//! uses nothing anymore.
//!
//! **A device lost.** The driver tells it to who submits or waits: the host, first. A draw gives
//! [`Error::DeviceLost`] if the driver tells it there; otherwise it records as before, and nothing is
//! drawn.
//!
//! # What it asks of the device
//!
//! Vulkan 1.1, asked for as the instance is created and given by the device. No extension and no
//! feature. The limits that every device has are enough.
//!
//! # What it does not do yet
//!
//! A shader replaced while the program runs, which `canvas::CanvasRenderer::set_shader` does with
//! wgpu alone: the crate holds no compiler of WGSL here. Names on its objects for the tools that
//! capture a frame.

#![expect(unsafe_code, reason = "Vulkan's calls, through ash")]

mod atlas;
mod device;
mod display_list;
mod image;
mod pipeline;
mod slots;

use std::ffi::{c_char, c_void};
use std::sync::Arc;

use ash::vk::{self, Handle};

use crate::canvas::slots::Slots;
use crate::canvas::{Canvas, CanvasStats, Drawn, ITEM_VERTICES, MAX_CANVAS_ITEMS, check_target};
use crate::error::Error;
use atlas::Uploads;
use device::{Device, Owned};
use image::Image;
use pipeline::{Layouts, Passes, pipeline};
use slots::{Held, LABEL, Needs, TargetView};

pub use crate::canvas::TargetFormat;
pub use crate::canvas::slots::MAX_DRAWS_IN_FLIGHT;
pub use display_list::UiRenderer;

/// `vkGetInstanceProcAddr`, by which every other function of Vulkan's is found.
pub type GetInstanceProcAddr = unsafe extern "system" fn(
    instance: *mut c_void,
    name: *const c_char,
) -> Option<unsafe extern "system" fn()>;

/// A device that a host lends, by Vulkan's raw handles. The queue stays the host's, which alone
/// submits.
#[derive(Clone, Copy, Debug)]
pub struct LentDevice {
    /// How the functions of Vulkan's are found: the library's own, or the host's, which may put
    /// functions of its own in the place of some.
    pub get_instance_proc_addr: GetInstanceProcAddr,
    /// The `VkInstance`, made for Vulkan 1.1 at least.
    pub instance: u64,
    /// The `VkPhysicalDevice` of the device.
    pub physical_device: u64,
    /// The `VkDevice`.
    pub device: u64,
    /// The family of the queue that the host submits to, which draws graphics.
    pub queue_family: u32,
}

/// The format in which the canvas sees a target: its own, without its sRGB encoding.
fn drawn_format(format: TargetFormat) -> vk::Format {
    match format {
        TargetFormat::Rgba8Unorm | TargetFormat::Rgba8UnormSrgb => vk::Format::R8G8B8A8_UNORM,
        TargetFormat::Bgra8Unorm | TargetFormat::Bgra8UnormSrgb => vk::Format::B8G8R8A8_UNORM,
        TargetFormat::Rgba16Float => vk::Format::R16G16B16A16_SFLOAT,
    }
}

/// What a canvas is drawn into: the first level and layer of an image of the device's, of two
/// dimensions.
///
/// The image allows `VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT`, and, of an sRGB format, views in that
/// format without sRGB (`VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT`). It is in the layout
/// `VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL` when the draw's pass begins, and is left in it.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    /// The `VkImage`.
    pub image: u64,
    /// The format that it was made in: `VK_FORMAT_R8G8B8A8_UNORM` for [`TargetFormat::Rgba8Unorm`],
    /// and so on.
    pub format: TargetFormat,
    /// Its width, in pixels.
    pub width: u32,
    /// Its height, in pixels.
    pub height: u32,
    /// Its samples a pixel: the canvas draws into one alone.
    pub samples: u32,
    /// Whether it holds nothing to keep, as an image that a host has just taken from its window: the
    /// draw's pass clears it first, to opaque black, or to its window's color for a canvas that draws a
    /// window. Otherwise the canvas is drawn over what it holds. One pass that clears and draws spares
    /// a GPU that draws by tiles from writing the whole target, then reading it back.
    pub fresh: bool,
}

/// A `VkImageView` that a canvas reads as an image: of two dimensions, of a format of floats that the
/// device filters, in the layout `VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL` when the draw's pass
/// begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageView(pub u64);

/// What a draw records with.
#[derive(Clone, Copy, Debug)]
pub struct DrawContext {
    /// The `VkCommandBuffer`, a primary one, being recorded, outside any pass, of the family lent.
    /// The draw leaves its own pipeline, sets, viewport and scissor bound in it.
    pub commands: u64,
    /// The number of the frame that the command buffer is submitted in, above that of the last frame
    /// finished.
    pub frame: u64,
    /// The last frame that the GPU has finished, with all those before it but the ones abandoned; 0
    /// before the first.
    pub finished: u64,
}

/// What draws canvases into targets of one format, with Vulkan: its pipelines, a slot for each draw
/// in flight, a sampler, and an image for the items that read none. This module says what its host
/// owes it.
pub struct CanvasRenderer {
    slots: Slots<Held>,
    over: Owned<vk::Pipeline>,
    /// The same shader, its items replacing what lies under them: a window's margins; made at the
    /// first canvas that draws a window, so that a program that draws none pays nothing for it.
    replacing: Option<Owned<vk::Pipeline>>,
    passes: Passes,
    layouts: Layouts,
    blank: Blank,
    format: TargetFormat,
    warned_of_items: bool,
    device: Arc<Device>,
}

impl CanvasRenderer {
    /// What draws canvases into targets of `format`, on the device `lent`. Its passes are timed where
    /// the queue family lent has timestamps.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the device cannot hold its objects, [`Error::Pipeline`] if the
    /// driver refuses its shader or its pipeline, [`Error::DeviceLost`], and [`Error::Refused`] if
    /// the device is of Vulkan 1.0 or refuses an object for another reason.
    ///
    /// # Panics
    ///
    /// If the device has no queue family [`LentDevice::queue_family`].
    ///
    /// # Safety
    ///
    /// The handles of `lent` are live, made from one another, and of Vulkan 1.1 at least; its
    /// function is Vulkan's, or gives functions that do as Vulkan's.
    ///
    /// The host keeps the contract of this [module](self) as long as the renderer lives. When it
    /// drops the renderer, the device is still open, and the GPU has finished every frame that the
    /// renderer drew in, as `vkDeviceWaitIdle` makes sure of.
    pub unsafe fn new(lent: &LentDevice, format: TargetFormat) -> Result<Self, Error> {
        // SAFETY: the caller's word, which is the same.
        let device = unsafe { Device::load(lent)? };
        let layouts = Layouts::new(&device)?;
        let passes = Passes::new(&device, drawn_format(format))?;
        Ok(Self {
            slots: Slots::new(),
            over: pipeline(&device, &layouts, &passes, false)?,
            replacing: None,
            passes,
            layouts,
            blank: Blank::new(&device)?,
            format,
            warned_of_items: false,
            device,
        })
    }

    /// Records `canvas`, drawn over what `target` holds, into `context`'s command buffer, in a pass
    /// of its own; a canvas that draws a window clears the target first, as every canvas does a target
    /// that holds nothing to keep ([`Target::fresh`]). `images` are the images that
    /// its quads name by their index ([`ImageId`]): of one channel, how much of each texel a shape
    /// covers, drawn in a color ([`ImageKind::Coverage`]); of colors, drawn as they are
    /// ([`ImageKind::Color`]), not multiplied by their alpha, decoded first if the view is sRGB.
    /// Texels are filtered before they are multiplied by their alpha: a transparent texel beside an
    /// opaque one should hold its color, or the edge between them darkens. [`TargetFormat`] says how
    /// colors mix in each format.
    ///
    /// Returns what it drew, and the GPU time of an earlier canvas, the latest of the frames finished.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold what the draw reads, or once
    /// [`MAX_DRAWS_IN_FLIGHT`] draws are in flight; [`Error::DeviceLost`] if the driver says so;
    /// [`Error::Refused`] if the target is larger than the device draws into;
    /// [`Error::Pipeline`] if it refuses the pipeline whose items replace what the target holds, made
    /// at the first canvas that draws a window; [`Error::Refused`] if it refuses an object for
    /// another reason. Nothing is recorded then, and the renderer draws again once the cause is gone.
    ///
    /// # Panics
    ///
    /// If `target` does not have the renderer's format, holds several samples per pixel, or is empty.
    /// If an item drawn reads an image that is not below
    /// `images.len()`. If `context.frame` is not above `context.finished`.
    ///
    /// # Safety
    ///
    /// `context`, `images` and `target` are as their types say, all of the device lent. The images
    /// are not the target. What wrote them, and what drew into the target, is made to happen before
    /// the draw by the host's barriers, up to the reads of the fragment shader for the images, and to
    /// the stage of the color attachments' output, their reads and writes, for the target; but for
    /// this renderer's own earlier draws into the same target, which this one waits for.
    ///
    /// Images and target live until `context.frame` is finished. The GPU has finished every frame up
    /// to `context.finished`. The command buffer is submitted in the frame `context.frame`, after
    /// those of the frames before it, or its frame is abandoned ([`CanvasRenderer::abandon`]).
    ///
    /// [`ImageId`]: crate::canvas::ImageId
    /// [`ImageKind::Coverage`]: crate::canvas::ImageKind::Coverage
    /// [`ImageKind::Color`]: crate::canvas::ImageKind::Color
    pub unsafe fn draw(
        &mut self,
        context: &DrawContext,
        canvas: &Canvas,
        images: &[ImageView],
        target: &Target,
    ) -> Result<CanvasStats, Error> {
        // SAFETY: the caller's word, which is the same; nothing is uploaded.
        unsafe { self.draw_after(&Uploads::default(), context, canvas, images, target) }
    }

    /// Records `uploads`, then `canvas`, as [`CanvasRenderer::draw`], once nothing can fail anymore: with
    /// an error, or for a canvas that draws nothing, whose [`CanvasStats::passes`] is 0, the uploads
    /// are not recorded either.
    ///
    /// # Safety
    ///
    /// As [`CanvasRenderer::draw`]. The pages that `uploads` writes are in the layout that they say, in
    /// this order of the draws, and live until `context.frame` is finished.
    unsafe fn draw_after(
        &mut self,
        uploads: &Uploads<'_>,
        context: &DrawContext,
        canvas: &Canvas,
        images: &[ImageView],
        target: &Target,
    ) -> Result<CanvasStats, Error> {
        check_target(self.format, target.format, target.samples);
        let sides = 1..=self.device.largest_target;
        assert!(
            target.width > 0 && target.height > 0,
            "a canvas is drawn into a target that holds no pixel, of {} × {}",
            target.width,
            target.height
        );
        if !(sides.contains(&target.width) && sides.contains(&target.height)) {
            return Err(Error::Refused {
                label: "canvas target".to_owned(),
                message: format!(
                    "the device draws into targets of {sides:?} pixels a side, not of {} × {}",
                    target.width, target.height
                ),
            });
        }
        assert!(
            context.frame > context.finished,
            "a canvas is drawn in the frame {}, which the GPU has finished: the last one is {}",
            context.frame,
            context.finished
        );
        let drawn = canvas.drawn(MAX_CANVAS_ITEMS, images.len());
        drawn.warn_of_items(MAX_CANVAS_ITEMS, &mut self.warned_of_items);
        self.slots.finish(context.finished)?;
        let stats = CanvasStats {
            left_out: drawn.left_out,
            gpu_time: self.slots.latest(),
            ..CanvasStats::default()
        };
        let encode = self.format.encodes();
        let clear = drawn
            .clear(encode)
            .or(target.fresh.then_some([0.0, 0.0, 0.0, 1.0]));
        if drawn.count() == 0 && clear.is_none() {
            return Ok(stats);
        }
        if drawn.replaces() && self.replacing.is_none() {
            let made = pipeline(&self.device, &self.layouts, &self.passes, true)?;
            self.replacing = Some(made);
        }
        let store = drawn.store(encode);
        if store.len() as u64 > self.device.largest_store {
            return Err(Error::OutOfMemory {
                label: LABEL.to_owned(),
            });
        }
        let needs = Needs::new(store.len(), uploads, images.len());
        let slot = self.slots.free(
            needs.written,
            |held| held.fit(&self.layouts, &needs),
            || Held::new(&self.device, &self.layouts, &needs),
        )?;
        // SAFETY: the caller's word: the target is live, and as it says.
        let view = unsafe { TargetView::new(&self.device, &self.passes, target)? };
        // Nothing fails from here on: what is recorded is recorded whole.
        let values = drawn.frame([target.width, target.height], encode);
        // SAFETY: the slot was found for this store, these uploads and these images, which are live by
        // the caller's word, as the blank one is by the renderer's.
        unsafe {
            slot.held
                .fill(&values, &store, uploads, images, self.blank.image.view())
        };
        let pass = Pass {
            framebuffer: view.framebuffer(),
            size: [target.width, target.height],
            clear,
            area: vk::Rect2D {
                offset: vk::Offset2D::default(),
                extent: vk::Extent2D {
                    width: target.width,
                    height: target.height,
                },
            },
            times: slot.held.times.as_ref().map(Owned::get),
        };
        slot.take(context.frame, view);
        let held = &slot.held;
        let commands = vk::CommandBuffer::from_raw(context.commands);
        let functions = self.device.functions();
        // SAFETY: the caller's word: the command buffer is live and being recorded, outside a pass,
        // of a queue that draws graphics, and submitted after those of the draws before. The slot was
        // filled for these needs with these uploads, and stays as it is until the frame is finished,
        // until when the pages live, by the caller's word.
        unsafe {
            self.blank.prepare(functions, commands, context);
            held.record(commands, &needs, uploads);
        }
        let pipelines = Pipelines {
            over: self.over.get(),
            replacing: self.replacing.as_ref().map(Owned::get),
            layout: self.layouts.pipeline.get(),
        };
        // SAFETY: as above; the slot holds what the draw reads, and stays as it is until the frame is
        // finished, as do the target's view, which the slot keeps, and the images, by the caller's
        // word; the pipelines live as long as the renderer, which outlives the frame.
        unsafe {
            record(
                &self.device,
                commands,
                &drawn,
                &pass,
                &pipelines,
                held,
                &self.passes,
            )
        };
        Ok(CanvasStats {
            items: drawn.count(),
            draws: drawn.batches.len(),
            passes: 1,
            ..stats
        })
    }

    /// Takes back what the draws of the frame `frame` hold, whose command buffers the host will not
    /// submit: a submission refused, or a frame dropped. Their times never come back.
    ///
    /// # Safety
    ///
    /// None of the command buffers that this renderer recorded into in that frame was submitted, nor
    /// will be, and no draw was told yet, by [`DrawContext::finished`], that the GPU has finished that
    /// frame or a later one.
    pub unsafe fn abandon(&mut self, frame: u64) {
        self.slots.abandon(frame);
        self.blank.abandon(frame);
    }
}

/// A pass over a target, as one value.
struct Pass {
    framebuffer: vk::Framebuffer,
    /// The target's size, in pixels.
    size: [u32; 2],
    /// The color that the area is cleared with first; none where it keeps what it holds.
    clear: Option<[f32; 4]>,
    /// The part of the target drawn: all of it.
    area: vk::Rect2D,
    /// Where the times of its start and its end are written, if they are.
    times: Option<vk::QueryPool>,
}

/// The pipelines that a pass draws with, and their layout.
struct Pipelines {
    over: vk::Pipeline,
    replacing: Option<vk::Pipeline>,
    layout: vk::PipelineLayout,
}

/// Records `drawn`, which reads `held`, in the pass `pass`, into `commands`.
///
/// # Safety
///
/// `commands` is live and being recorded, outside a pass, of a queue that draws graphics; `held` was
/// filled for `drawn`; and all that is given lives until the GPU has finished `commands`.
unsafe fn record(
    device: &Device,
    commands: vk::CommandBuffer,
    drawn: &Drawn<'_>,
    pass: &Pass,
    pipelines: &Pipelines,
    held: &Held,
    passes: &Passes,
) {
    let functions = device.functions();
    let clears = pass.clear.map(|color| vk::ClearValue {
        color: vk::ClearColorValue { float32: color },
    });
    let begin = vk::RenderPassBeginInfo::default()
        .render_pass(match clears {
            Some(_) => passes.clear.get(),
            None => passes.keep.get(),
        })
        .framebuffer(pass.framebuffer)
        .render_area(pass.area)
        .clear_values(clears.as_slice());
    let [width, height] = pass.size.map(|side| side as f32);
    let viewport = [vk::Viewport {
        x: 0.0,
        y: 0.0,
        width,
        height,
        min_depth: 0.0,
        max_depth: 1.0,
    }];
    let bind_sets = |first, sets: &[vk::DescriptorSet]| {
        // SAFETY: the caller's word for the command buffer; the sets are the slot's, written for the
        // layout's groups at these places.
        unsafe {
            functions.cmd_bind_descriptor_sets(
                commands,
                vk::PipelineBindPoint::GRAPHICS,
                pipelines.layout,
                first,
                sets,
                &[],
            );
        }
    };
    // SAFETY: the caller's word for the command buffer and what lives; the commands before the pass
    // are allowed outside one, those within it inside. The framebuffer was made for these passes, and
    // the area lies within it. Each draw's items lie within the store, whose reads the shader holds to
    // its length, and its pipeline and sets are bound before it.
    unsafe {
        if let Some(times) = pass.times {
            functions.cmd_reset_query_pool(commands, times, 0, 2);
            functions.cmd_write_timestamp(commands, vk::PipelineStageFlags::TOP_OF_PIPE, times, 0);
        }
        functions.cmd_begin_render_pass(commands, &begin, vk::SubpassContents::INLINE);
        functions.cmd_set_viewport(commands, 0, &viewport);
        functions.cmd_set_scissor(commands, 0, &[pass.area]);
        bind_sets(0, &[held.frame_set()]);
        let mut bound = None;
        for batch in &drawn.batches {
            let wanted = match pipelines.replacing {
                Some(replacing) if batch.replaces => replacing,
                _ => pipelines.over,
            };
            if bound != Some(wanted) {
                functions.cmd_bind_pipeline(commands, vk::PipelineBindPoint::GRAPHICS, wanted);
                bound = Some(wanted);
            }
            bind_sets(1, &[held.image_set(batch.image)]);
            let (first, count) = (batch.items.start, batch.items.end - batch.items.start);
            functions.cmd_draw(commands, count * ITEM_VERTICES, 1, first * ITEM_VERTICES, 0);
        }
        functions.cmd_end_render_pass(commands);
        if let Some(times) = pass.times {
            functions.cmd_write_timestamp(
                commands,
                vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                times,
                1,
            );
        }
    }
}

/// The image named to the shader for the items that read none: Vulkan asks for one in its layout
/// wherever a pipeline may read it. No item reads its texel, which is never written.
struct Blank {
    image: Image,
    /// The first frame, not abandoned, whose command buffer puts it in its layout; none before.
    prepared: Option<u64>,
}

impl Blank {
    fn new(device: &Arc<Device>) -> Result<Self, Error> {
        let (format, usage) = (vk::Format::R8G8B8A8_UNORM, vk::ImageUsageFlags::empty());
        Ok(Self {
            image: Image::new(device, "canvas blank", 1, format, usage)?,
            prepared: None,
        })
    }

    /// Puts the image in its layout, in the first draw of each frame until the GPU has finished one
    /// that did, since a frame may be abandoned while the next one is recorded already.
    ///
    /// # Safety
    ///
    /// `commands` is live and being recorded, outside a pass, of a queue that draws graphics.
    unsafe fn prepare(
        &mut self,
        functions: &ash::Device,
        commands: vk::CommandBuffer,
        context: &DrawContext,
    ) {
        let done = |prepared| prepared == context.frame || prepared <= context.finished;
        if self.prepared.is_some_and(done) {
            return;
        }
        let barrier = [image::barrier(
            self.image.get(),
            image::NOTHING,
            image::READ,
        )];
        // SAFETY: the caller's word for the command buffer; the image is live, it holds nothing to
        // keep, and the barrier waits for what may read it in the frames before.
        unsafe {
            functions.cmd_pipeline_barrier(
                commands,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &barrier,
            );
        }
        // The first frame that does it, not the last: with several in flight, the last one is never
        // finished yet.
        self.prepared.get_or_insert(context.frame);
    }

    /// Forgets the layout that a command buffer of the frame `frame`, never submitted, was to give.
    fn abandon(&mut self, frame: u64) {
        self.prepared.take_if(|prepared| *prepared == frame);
    }
}
