//! Canvases and display lists drawn with Metal itself, on a device that a host lends
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): with the feature
//! `metal`, on macOS alone, beside wgpu's path or without wgpu in the build at all.
//! [`CanvasRenderer`] draws the same [`Canvas`] with the same shader. [`UiRenderer`] draws the
//! display lists of `uwui` through one, the glyphs of their texts from an atlas of its own. A host
//! makes the one that it needs: what follows holds for both.
//!
//! The host opens the device, its queue and its windows; the renderer opens nothing. What passes
//! between them are Metal's objects, as pointers to them (`id<MTLDevice>` and so on), so that a
//! host may use any bindings of Metal's, or none. The renderer retains the device, and the target
//! of a draw until a later draw hears that its frame is finished: one that draws no more keeps its
//! last targets, 66 MB each in 4K floats, until it is dropped. It takes over no pointer, which the
//! host releases as before.
//!
//! # The contract
//!
//! Metal says nothing of a wrong call, but where its validation layers are turned on: what the host
//! gives must be as this says, or the behaviour is undefined. That is why making a renderer,
//! drawing and abandoning a frame are `unsafe`.
//!
//! **Who submits.** The host. It numbers its frames, each number above the last. It gives
//! [`CanvasRenderer::draw`] a command buffer and the number of its frame, then commits the command
//! buffer. It commits to one queue, in the order in which the draws were recorded, those of one frame
//! among them: a frame may hold several draws of one renderer, in one command buffer or several. The
//! renderer never commits, and takes no queue.
//!
//! **Who encodes.** The renderer makes encoders of its own in the host's command buffer, one after
//! the other: for the copies of new glyphs, where there are any, then for its one pass. It ends them
//! before it returns. The host has none open meanwhile.
//!
//! **Who waits.** The host, if anyone must. It says at each draw, in [`DrawContext::finished`], the
//! last frame that the GPU has finished: each of its command buffers has ended, and none failed. A
//! command buffer says so itself, in its completed handler (`addCompletedHandler:`), after
//! `waitUntilCompleted`, or when [`ended`] asks it. An `MTLSharedEvent` does not: the GPU signals it
//! once the commands before are done, maybe before Metal says that the frame failed. The renderer never
//! waits: while frames are in flight, a draw takes other memory.
//!
//! **When memory is used again.** Each draw writes what it reads, its items and the glyphs that it
//! copies, in a slot of its own, a buffer, which is used again once its frame is finished. There are
//! thus as many slots as draws in flight, whatever the length of the run: a steady frame allocates no
//! memory of the GPU's. A slot grows as canvases do, and shrinks once it is many times what a draw
//! asks. Past [`MAX_DRAWS_IN_FLIGHT`], a draw is refused.
//!
//! **The glyphs' atlas.** Its pages are textures of the renderer's own, made as glyphs need them. A
//! glyph's texels are copied into its page by the commands of the draw that asks for it first, before
//! its pass, though a frame in flight may still read what lay there: Metal tracks the pages, so that
//! the copies wait for the draws before, and the draws after for the copies, in the order of the
//! commits above. Until a frame that copied them is finished, each frame copies them again, since the
//! first may never be committed. A page let go for another is released at a later draw, once the
//! frame that let go of it is finished or abandoned: until then the renderer keeps it, whatever the
//! host's command buffers retain, and its memory adds to the budget's.
//!
//! **What the host keeps.** The images of a draw live until its frame is finished, and nothing
//! writes them meanwhile: the renderer keeps none of them. A command buffer retains what it reads
//! by itself, but for one made without retained references, which the renderer draws in too.
//!
//! **What follows a draw.** What the host then does with the target on the GPU, in a pass or a copy
//! encoded after the draw, or in presenting it, waits for the draw by itself, since Metal tracks
//! the target. The processor reads a shared one once the frame is finished; a managed one, as Macs
//! with Intel's processors make them by default, only if a copy encoder synchronized it after the
//! draw (`synchronizeResource:`): it would read what was there before, without a word, otherwise.
//!
//! **A panic.** A draw panics where its caller is at fault, and says when; it has recorded nothing
//! then. A host that lets the panic unwind drops its renderer as below.
//!
//! **A frame that is not committed.** The host says so with [`CanvasRenderer::abandon`], or
//! [`UiRenderer::abandon`], before it says that a later frame is finished. The frames recorded after
//! it draw whole without it, and the glyphs that it was to copy are copied again, not rasterized
//! again.
//!
//! **A renderer dropped.** Each command buffer that it recorded into retains what it uses, as those of
//! `commandBuffer` do, or the GPU has finished it: `waitUntilCompleted`, on the last one committed, makes
//! sure of it. Where they retain it, a host waits for nothing as it closes, or as it replaces a device
//! that never answers.
//!
//! # A frame that fails, and a device lost
//!
//! Metal has no answer that says that a device is lost, and a draw cannot tell one: it records as
//! before. What fails is a frame, once the GPU has ended it, and its command buffer says why. The
//! host asks [`ended`], before it says that the frame is finished. The errors are:
//!
//! - [`Error::DeviceLost`] for the two causes that no later frame of this device's gets over: the
//!   GPU was unplugged (`MTLCommandBufferErrorDeviceRemoved`), or macOS closed it to the program,
//!   whose work hung it too often (`MTLCommandBufferErrorAccessRevoked`). The host drops the
//!   renderer, and opens a device again if there is one;
//! - [`Error::OutOfMemory`] where the GPU could not hold what the frame reads;
//! - [`Error::Refused`] for any other, a frame that took too long among them. macOS starts the GPU
//!   again by itself: that frame is lost, and the next ones are drawn by the same renderer.
//!
//! **The host abandons a frame that failed**, if the renderer goes on, before it says that this frame
//! or a later one is finished: [`CanvasRenderer::abandon`], or [`UiRenderer::abandon`]. The GPU reads
//! nothing of it anymore, but the glyphs that it was to copy may not be in their pages. Were it told
//! as finished, they would be missing from every later frame, or drawn as what lay there before.
//!
//! # What differs from Vulkan
//!
//! - **The shader is compiled before the crate is built.** Apple's compiler runs on macOS, and with
//!   Xcode alone: the library that it writes, `src/metal/canvas.metallib`, is kept in the
//!   repository, beside the source that it was written from, `canvas.metal`, in Metal's language,
//!   which naga writes from the WGSL. `tests/shader_metal.rs` says whether they still match it, and
//!   writes them again.
//! - **A target says itself what it is.** The renderer asks a texture its format, its size and its
//!   samples. None is empty, nor larger than the device draws into: Metal makes no such texture.
//! - **Metal orders the passes and the copies** of one queue that use one texture, in the order in
//!   which they are committed, for it tracks the textures that a device makes: there is no layout to
//!   put them in, nor barrier to write. It orders nothing between two queues, nor for a texture that it
//!   does not track (`MTLHazardTrackingModeUntracked`), as a heap's are by default. The host orders
//!   those itself, by events (`MTLEvent`): before the draw, what wrote the images and drew into the
//!   target; after it, what uses the target.
//! - **Where the items lie.** On Apple's GPUs, and on Intel's, the processor and the GPU share one
//!   memory, and the GPU reads the items where they were written. A GPU with a memory of its own,
//!   as AMD's in some Macs with Intel's processors, would read them across the bus at every pixel:
//!   they are managed there, which gives the GPU a copy in its own memory, brought up to date at
//!   each draw. The renderer's own textures, the atlas's pages and one of a single texel, are
//!   private, which every GPU allows; the storage of the host's images and targets is the host's to
//!   choose, and shared textures are for Apple's GPUs alone.
//! - **No time comes back.** [`CanvasStats::gpu_time`] is none: Apple's GPUs count the time of a
//!   pass's stages, others between its draws, through buffers of samples of which a device allows
//!   few (`docs/debt.md`).
//!
//! # What it does not do yet
//!
//! As Vulkan's: a shader replaced while the program runs, which
//! `canvas::CanvasRenderer::set_shader` does with wgpu alone.

#![expect(unsafe_code, reason = "Metal's calls, through objc2-metal")]

mod atlas;
mod device;
mod display_list;
mod pipeline;
mod slots;

use std::ffi::c_void;
use std::iter;
use std::ptr::{self, NonNull};
use std::task::Poll;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_foundation::ns_string;
use objc2_metal::{
    MTLClearColor, MTLCommandBuffer, MTLCommandBufferStatus, MTLCommandEncoder, MTLLoadAction,
    MTLPixelFormat, MTLPrimitiveType, MTLRenderCommandEncoder, MTLRenderPassDescriptor,
    MTLRenderPipelineState, MTLSamplerState, MTLStoreAction, MTLTexture, MTLTextureUsage,
};

use crate::canvas::slots::Slots;
use crate::canvas::{Canvas, CanvasStats, Drawn, ITEM_VERTICES, ImageId, check_target};
use crate::error::Error;
use atlas::Uploads;
use device::{Device, failure, no_encoder, refused};
use pipeline::{Shader, sampler, slot};
use slots::{Held, Texture};

pub use crate::canvas::TargetFormat;
pub use crate::canvas::slots::MAX_DRAWS_IN_FLIGHT;
pub use display_list::UiRenderer;

/// A device that a host lends. Its queue stays the host's, which alone commits.
#[derive(Clone, Copy, Debug)]
pub struct LentDevice {
    /// The `id<MTLDevice>`.
    pub device: NonNull<c_void>,
}

/// What a canvas is drawn into: the first level of a texture of the device's, of two dimensions.
///
/// It is made to be drawn into (`MTLTextureUsageRenderTarget`). One of an sRGB format is drawn into
/// through a view of it without that encoding, and is made for that too
/// (`MTLTextureUsagePixelFormatView`). Apple's GPUs give the view without that usage, and Apple's
/// documentation says to leave it out; Metal's validation refuses the view on the others, in Macs with
/// Intel's processors. A draw thus refuses a target without it on every Mac, so that a host written on
/// one runs on all.
///
/// The formats without sRGB spare that usage, which costs a texture its lossless compression on
/// Apple's GPUs: [`TargetFormat::Rgba8Unorm`] and [`TargetFormat::Bgra8Unorm`] write the same bytes.
/// So for a window: the host makes its `CAMetalLayer` of `MTLPixelFormatBGRA8Unorm`, the layer's
/// default. A layer of the sRGB format gives textures for drawing alone, which a draw refuses, unless
/// the host sets its `framebufferOnly` to false: they then have every usage, that one too.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    /// The `id<MTLTexture>`, which says its format, its size and its samples by itself.
    pub texture: NonNull<c_void>,
    /// Whether it holds nothing to keep, as a texture that a host has just taken from its window: the
    /// draw's pass clears it first, to opaque black, or to its window's color for a canvas that draws a
    /// window. Otherwise the canvas is drawn over what it holds. One pass that clears and draws spares
    /// Apple's GPUs, which draw by tiles, from reading the whole target back.
    pub fresh: bool,
}

/// An `id<MTLTexture>` that a canvas reads as an image: of two dimensions, of a format of floats
/// that the device filters, made to be read by shaders (`MTLTextureUsageShaderRead`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageView(pub NonNull<c_void>);

/// What a draw records with.
#[derive(Clone, Copy, Debug)]
pub struct DrawContext {
    /// The `id<MTLCommandBuffer>`, of a queue of the device lent, not committed, with no encoder
    /// open.
    pub commands: NonNull<c_void>,
    /// The number of the frame that the command buffer is committed in, above that of the last
    /// frame finished.
    pub frame: u64,
    /// The last frame that the GPU has finished, with all those before it but the ones abandoned; 0
    /// before the first. The [module](self) says how a host knows it.
    pub finished: u64,
}

/// The object that `handle` points to.
///
/// # Safety
///
/// It is live, of a class that answers the protocol `P`, and stays so as long as the reference.
unsafe fn object<'a, P: ?Sized>(handle: NonNull<c_void>) -> &'a ProtocolObject<P> {
    // SAFETY: the caller's word. `ProtocolObject` is what the bindings see of an object of any
    // class.
    unsafe { handle.cast().as_ref() }
}

/// Metal's name for a target of `format`.
fn own_format(format: TargetFormat) -> MTLPixelFormat {
    match format {
        TargetFormat::Rgba8Unorm => MTLPixelFormat::RGBA8Unorm,
        TargetFormat::Rgba8UnormSrgb => MTLPixelFormat::RGBA8Unorm_sRGB,
        TargetFormat::Bgra8Unorm => MTLPixelFormat::BGRA8Unorm,
        TargetFormat::Bgra8UnormSrgb => MTLPixelFormat::BGRA8Unorm_sRGB,
        TargetFormat::Rgba16Float => MTLPixelFormat::RGBA16Float,
    }
}

/// The format in which the canvas sees a target: its own, without its sRGB encoding.
fn drawn_format(format: TargetFormat) -> MTLPixelFormat {
    match format {
        TargetFormat::Rgba8Unorm | TargetFormat::Rgba8UnormSrgb => MTLPixelFormat::RGBA8Unorm,
        TargetFormat::Bgra8Unorm | TargetFormat::Bgra8UnormSrgb => MTLPixelFormat::BGRA8Unorm,
        TargetFormat::Rgba16Float => MTLPixelFormat::RGBA16Float,
    }
}

/// What draws canvases into targets of one format, with Metal: its pipelines, a slot for each draw
/// in flight, a sampler, and an image for the items that read none. This module says what its host
/// owes it.
pub struct CanvasRenderer {
    slots: Slots<Held>,
    over: Retained<ProtocolObject<dyn MTLRenderPipelineState>>,
    /// The same shader, its items replacing what lies under them: a window's margins; made at the
    /// first canvas that draws a window, so that a program that draws none pays nothing for it.
    replacing: Option<Retained<ProtocolObject<dyn MTLRenderPipelineState>>>,
    shader: Shader,
    sampler: Retained<ProtocolObject<dyn MTLSamplerState>>,
    /// The image given to the shader for the items that read none: Metal asks for one wherever a
    /// shader may read it. No item reads its texel, which is never written.
    blank: Texture,
    format: TargetFormat,
    device: Device,
}

impl CanvasRenderer {
    /// What draws canvases into targets of `format`, on the device `lent`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the device cannot hold its objects, and [`Error::Pipeline`] if it
    /// refuses its shader or its pipeline.
    ///
    /// # Safety
    ///
    /// `lent` is a live device of Metal's.
    ///
    /// The host keeps the contract of this [module](self) as long as the renderer lives. When it
    /// drops the renderer, each command buffer that the renderer recorded into retains what it uses, or
    /// the GPU has finished it.
    pub unsafe fn new(lent: &LentDevice, format: TargetFormat) -> Result<Self, Error> {
        autoreleasepool(|_| {
            // SAFETY: the caller's word.
            let device = Device::new(unsafe { object(lent.device) });
            let shader = Shader::new(device.own())?;
            let blank = MTLPixelFormat::RGBA8Unorm;
            Ok(Self {
                slots: Slots::new(),
                over: shader.pipeline(device.own(), drawn_format(format), false)?,
                replacing: None,
                shader,
                sampler: sampler(device.own())?,
                blank: Texture::new(device.own(), "canvas blank", 1, blank)?,
                format,
                device,
            })
        })
    }

    /// Records `canvas`, drawn over what `target` holds, into `context`'s command buffer, in a pass
    /// of its own; a canvas that draws a window clears the target first, as every canvas does a target
    /// that holds nothing to keep ([`Target::fresh`]). `images` are the images that its quads name by
    /// their index ([`ImageId`]): of one channel, how much of each texel a shape covers, drawn in a
    /// color ([`ImageKind::Coverage`]); of colors, drawn as they are ([`ImageKind::Color`]), not
    /// multiplied by their alpha, decoded first if the texture is sRGB. Texels are filtered before
    /// they are multiplied by their alpha: a transparent texel beside an opaque one should hold its
    /// color, or the edge between them darkens. [`TargetFormat`] says how colors mix in each format.
    ///
    /// Returns what it drew.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold what the draw reads, or once
    /// [`MAX_DRAWS_IN_FLIGHT`] draws are in flight; [`Error::Pipeline`] if the device refuses the
    /// pipeline whose items replace what the target holds, made at the first canvas that draws a
    /// window; [`Error::Refused`] if the command buffer gives no encoder. Nothing is recorded then,
    /// and the renderer draws again once the cause is gone.
    ///
    /// # Panics
    ///
    /// If `target` does not have the renderer's format, or holds several samples per pixel, or is of
    /// an sRGB format and not made to be viewed, as a layer's by default ([`Target`]). If an item drawn
    /// reads an image that is not below `images.len()`. If `context.frame` is not above
    /// `context.finished`.
    ///
    /// # Safety
    ///
    /// `context`, `images` and `target` are as their types say, live objects of the device lent.
    /// The images share no memory with the target: they are neither it, nor views of it, nor laid over
    /// it in a heap. The host orders the uses of theirs that Metal does not, on another queue or of a
    /// texture that it does not track, as the [module](self) says.
    ///
    /// The images live until `context.frame` is finished. The GPU has finished every frame up to
    /// `context.finished`. The command buffer is committed in the frame `context.frame`, after
    /// those of the frames before it, or its frame is abandoned ([`CanvasRenderer::abandon`]).
    ///
    /// [`ImageKind::Coverage`]: crate::canvas::ImageKind::Coverage
    /// [`ImageKind::Color`]: crate::canvas::ImageKind::Color
    pub unsafe fn draw(
        &mut self,
        context: &DrawContext,
        canvas: &Canvas,
        images: &[ImageView],
        target: &Target,
    ) -> Result<CanvasStats, Error> {
        // What Metal makes for the pass and leaves to the thread's pool goes at the end of the
        // draw, whether the host has a pool of its own or none.
        autoreleasepool(|_| {
            // SAFETY: the caller's word, which is the same; nothing is uploaded.
            unsafe { self.draw_after(&Uploads::default(), context, canvas, images, target) }
        })
    }

    /// Records `uploads`, then `canvas`, as [`CanvasRenderer::draw`], within a pool of its caller's.
    /// For a canvas that draws nothing, whose [`CanvasStats::passes`] is 0, the uploads are not
    /// recorded either; nor are they with an error, but where the command buffer gives an encoder
    /// for them, then none for the pass.
    ///
    /// # Safety
    ///
    /// As [`CanvasRenderer::draw`]. The pages that `uploads` writes are live textures of the device's,
    /// which Metal tracks, and stay so as long as a slot of a frame up to `context.frame` is taken.
    unsafe fn draw_after(
        &mut self,
        uploads: &Uploads<'_>,
        context: &DrawContext,
        canvas: &Canvas,
        images: &[ImageView],
        target: &Target,
    ) -> Result<CanvasStats, Error> {
        // SAFETY: the caller's word: the command buffer and the target are live, as their types say,
        // and outlive this call.
        let (commands, texture) = unsafe {
            (
                object::<dyn MTLCommandBuffer>(context.commands),
                object::<dyn MTLTexture>(target.texture),
            )
        };
        check_target(
            own_format(self.format),
            texture.pixelFormat(),
            texture.sampleCount() as u32,
        );
        let format = drawn_format(self.format);
        // What Metal does otherwise is undefined, and depends on the GPU.
        assert!(
            format == own_format(self.format)
                || texture.usage().contains(MTLTextureUsage::PixelFormatView),
            "a target of an sRGB format is drawn into through a view without that encoding: it is to \
             be made with MTLTextureUsagePixelFormatView, as a layer makes its textures once its \
             framebufferOnly is false, or of the format without sRGB, which holds the same bytes"
        );
        let (frame, finished) = (context.frame, context.finished);
        let (drawn, stats) =
            self.slots
                .begin(canvas, images.len(), target.fresh, frame, finished)?;
        if stats.passes == 0 {
            return Ok(stats);
        }
        let encode = self.format.encodes();
        if drawn.replaces() && self.replacing.is_none() {
            let made = self.shader.pipeline(self.device.own(), format, true)?;
            self.replacing = Some(made);
        }
        let store = drawn.store(encode);
        let (texels, length) = (store.len() as u64, store.len() as u64 + uploads.size());
        let slot = self.slots.free(
            length,
            |held| held.fit(&self.device, length),
            || Held::new(&self.device, length),
        )?;
        // The texels of the uploads right after the store, which is of whole vectors of 16 bytes.
        let parts = iter::once((0, store.as_slice())).chain(uploads.texels(texels));
        // SAFETY: the slot was found free, for this store and these uploads.
        unsafe { slot.held.fill(parts) };
        let size = [texture.width() as u32, texture.height() as u32];
        let view = Texture::seen(texture, format)?;
        let pass = pass(&view, drawn.clear(encode));
        // Taken before anything is encoded: copies whose pass is then refused read the slot, and
        // write their pages, as long as the frame is in flight.
        slot.take(frame, view);
        // SAFETY: the caller's word for the command buffer and the pages; the slot holds the texels
        // at that place, and stays as it is until the frame is finished.
        unsafe { uploads.record(commands, slot.held.buffer(), texels)? };
        let encoder = commands
            .renderCommandEncoderWithDescriptor(&pass)
            .ok_or_else(|| no_encoder("canvas"))?;
        let read = Read {
            values: &drawn.frame(size, encode),
            store: &slot.held,
            images,
            blank: &self.blank,
            sampler: &self.sampler,
        };
        let pipelines = Pipelines {
            over: &self.over,
            replacing: self.replacing.as_deref(),
        };
        // SAFETY: the encoder is new; the slot holds what the draw reads, and stays as it is until
        // the frame is finished, as does the target's view, which the slot keeps, and as do the
        // images, by the caller's word; the pipelines, the sampler and the blank image live as long
        // as the renderer, which outlives the frame, or whose commands retain them.
        unsafe { record(&encoder, &drawn, &pipelines, &read) };
        Ok(stats)
    }

    /// Takes back what the draws of the frame `frame` hold, which the GPU will never draw: a frame
    /// dropped before its command buffers were committed, or one that [failed](ended).
    ///
    /// # Safety
    ///
    /// Of the command buffers that this renderer recorded into in that frame, the GPU has ended each
    /// that was committed, and none other will be. No draw was told yet, by [`DrawContext::finished`],
    /// that the GPU has finished that frame or a later one.
    pub unsafe fn abandon(&mut self, frame: u64) {
        self.slots.abandon(frame);
    }
}

/// What became of the command buffer `commands`, an `id<MTLCommandBuffer>`: [`Poll::Pending`] until
/// the GPU has ended it, while it may still fail, or where it is not committed; then whether the GPU
/// did all that it holds. It never waits, and wakes nobody: the host asks again.
///
/// # Errors
///
/// As the [module](self) says: [`Error::DeviceLost`], [`Error::OutOfMemory`], or [`Error::Refused`]
/// with Metal's own message. The host abandons the frame then, if its renderers go on.
///
/// # Safety
///
/// `commands` is a live command buffer.
pub unsafe fn ended(commands: NonNull<c_void>) -> Poll<Result<(), Error>> {
    autoreleasepool(|_| {
        // SAFETY: the caller's word; it outlives this call.
        let commands = unsafe { object::<dyn MTLCommandBuffer>(commands) };
        match commands.status() {
            MTLCommandBufferStatus::Completed => Poll::Ready(Ok(())),
            MTLCommandBufferStatus::Error => Poll::Ready(Err(match commands.error() {
                Some(error) => failure(&error),
                None => refused("frame", "the GPU gave no reason"),
            })),
            _ => Poll::Pending,
        }
    })
}

/// The pass over `view`: over what it holds, or over the color `clear`.
fn pass(view: &Texture, clear: Option<[f32; 4]>) -> Retained<MTLRenderPassDescriptor> {
    let pass = MTLRenderPassDescriptor::new();
    // SAFETY: every pass has a first color.
    let color = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
    color.setTexture(Some(view.get()));
    color.setStoreAction(MTLStoreAction::Store);
    match clear {
        Some(clear) => {
            let [red, green, blue, alpha] = clear.map(f64::from);
            color.setLoadAction(MTLLoadAction::Clear);
            color.setClearColor(MTLClearColor {
                red,
                green,
                blue,
                alpha,
            });
        }
        None => color.setLoadAction(MTLLoadAction::Load),
    }
    pass
}

/// The pipelines that a pass draws with.
struct Pipelines<'a> {
    over: &'a ProtocolObject<dyn MTLRenderPipelineState>,
    replacing: Option<&'a ProtocolObject<dyn MTLRenderPipelineState>>,
}

/// What the shader reads in a pass.
struct Read<'a> {
    /// The frame's values, as bytes.
    values: &'a [u8],
    store: &'a Held,
    images: &'a [ImageView],
    /// The image of the items that read none.
    blank: &'a Texture,
    sampler: &'a ProtocolObject<dyn MTLSamplerState>,
}

/// Records `drawn`, which reads `read`, in the pass of `encoder`, then ends it. The whole of the
/// target is drawn into: so a new encoder sets its viewport and its scissor. Nothing is set that
/// is set already, nor that no draw reads: Metal's validation warns of both.
///
/// # Safety
///
/// `encoder` is a new one, of a pass in the pipelines' format; `read` was made for `drawn`; and all
/// that is given lives, and its store holds still, until the GPU has finished the encoder's command
/// buffer.
unsafe fn record(
    encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>,
    drawn: &Drawn<'_>,
    pipelines: &Pipelines<'_>,
    read: &Read<'_>,
) {
    encoder.setLabel(Some(ns_string!("canvas")));
    if drawn.batches.is_empty() {
        // The pass clears its target by itself.
        encoder.endEncoding();
        return;
    }
    let values = NonNull::from(read.values).cast();
    let store = Some(read.store.buffer());
    // SAFETY: the frame's values are live, and copied by the calls, which take 4 KiB at most; the
    // caller's word: the store and the sampler live long enough, and the GPU alone uses the store
    // meanwhile; the slots are those that the shader reads them in.
    unsafe {
        encoder.setVertexBytes_length_atIndex(values, read.values.len(), slot::FRAME);
        encoder.setFragmentBytes_length_atIndex(values, read.values.len(), slot::FRAME);
        encoder.setVertexBuffer_offset_atIndex(store, 0, slot::STORE);
        encoder.setFragmentBuffer_offset_atIndex(store, 0, slot::STORE);
        encoder.setFragmentSamplerState_atIndex(Some(read.sampler), slot::SAMPLER);
    }
    let mut pipeline_set = None;
    let mut image_set = None;
    for batch in &drawn.batches {
        let pipeline = match pipelines.replacing {
            Some(replacing) if batch.replaces => replacing,
            _ => pipelines.over,
        };
        if !pipeline_set.is_some_and(|set| ptr::eq(set, pipeline)) {
            encoder.setRenderPipelineState(pipeline);
            pipeline_set = Some(pipeline);
        }
        let image = match batch.image {
            // SAFETY: the caller's word: the image is live, and outlives the encoder.
            Some(ImageId(index)) => unsafe { object(read.images[index as usize].0) },
            // Its items read none: the one set does as well as another.
            None => image_set.unwrap_or(read.blank.get()),
        };
        if !image_set.is_some_and(|set| ptr::eq(set, image)) {
            // SAFETY: the caller's word: the image lives long enough.
            unsafe { encoder.setFragmentTexture_atIndex(Some(image), slot::IMAGE) };
            image_set = Some(image);
        }
        let (first, count) = (batch.items.start, batch.items.end - batch.items.start);
        // SAFETY: the caller's word: the store was written for these items, past which the shader
        // reads nothing (`tests/shader_metal.rs` says why); its pipeline and all that it reads are
        // set.
        unsafe {
            encoder.drawPrimitives_vertexStart_vertexCount(
                MTLPrimitiveType::Triangle,
                (first * ITEM_VERTICES) as usize,
                (count * ITEM_VERTICES) as usize,
            );
        }
    }
    encoder.endEncoding();
}
