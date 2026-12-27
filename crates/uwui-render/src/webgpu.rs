//! Canvases and display lists drawn with the browser's WebGPU itself, on a device that a host lends
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): with the feature
//! `webgpu`, in a build for the web, `wasm32-unknown-unknown`, alone; elsewhere the feature adds
//! nothing. [`CanvasRenderer`] draws the same [`Canvas`] with the same shader, whose WGSL the browser
//! takes as it is. [`UiRenderer`] draws the display lists of `uwui` through one, the glyphs of their
//! texts from an atlas of its own. A host makes the one that it needs: what follows holds for both.
//!
//! The host asks the browser for the adapter, the device and its canvas elements; the renderer
//! opens nothing. What passes between them are the browser's own objects ([`Device`],
//! [`CommandEncoder`], [`Texture`], [`TextureView`]), which a host casts from whatever bindings it
//! uses, with `wasm_bindgen::JsCast`.
//!
//! # The contract
//!
//! The browser checks every call: what a host gives wrong is an error or a panic, as each function
//! says, or an error that the browser tells the device (`uncapturederror`), never more.
//!
//! **Who submits.** The host. It numbers its frames, each number above the last. It gives
//! [`CanvasRenderer::draw`] a command encoder and the number of its frame, then finishes the
//! encoder and submits it to the device's one queue. It submits in the order in which the draws
//! were recorded, those of one frame among them: a frame may hold several draws of one renderer, in
//! one encoder or several. The renderer never submits what the host records, and submits one thing
//! of its own, the copy of a page of the glyphs' atlas, below.
//!
//! **Who waits.** No one can: a page that waited would stop the browser. The host says at each
//! draw, in [`DrawContext::finished`], the last frame that is finished.
//!
//! **When a frame is finished.** As soon as the host has submitted it. The queue orders what it is
//! given: bytes written after a frame was submitted are written once the GPU has read those before.
//! A host that waits for `onSubmittedWorkDone` instead is right too, and takes more memory.
//!
//! **When memory is used again.** Each draw writes what it reads, its items and its times, in a
//! slot of its own, which is used again once its frame is finished. There are thus as many slots as
//! draws in the frames not finished, whatever the length of the run: a steady frame makes no
//! buffer, no texture and no bind group. A slot grows as canvases do, and shrinks once it is many
//! times what a draw asks. Past [`MAX_DRAWS_IN_FLIGHT`], a draw is refused.
//!
//! **The glyphs' atlas.** Its pages are textures of the renderer's own, made as glyphs need them. The
//! draw that asks for a glyph first writes it into its page through the device's queue, at once:
//! before anything submitted from then on, a frame recorded earlier among it. A glyph that takes the
//! room of another would thus show in the draws recorded and not submitted yet. Where one of them
//! reads its page, the page goes on in another texture, which the renderer fills with a copy that it
//! submits itself, and the draws before keep the one that they read. A host that makes each draw in a
//! frame of its own, submitted before the next, never pays for that. A texture let go so, or with its
//! page for another one, is destroyed once no draw in flight reads it: beside the atlas, each draw in
//! flight thus keeps at most what the budget allows.
//!
//! **What the host keeps.** The images and the target of a draw are not destroyed (`destroy()`)
//! before its frame is submitted, and nothing is written into the images meanwhile: the draw would
//! show it. The renderer remembers an image by its view: a host that gives the same
//! `GPUTextureView` at each frame, not a new one, lets a steady frame make nothing.
//!
//! **What follows a draw.** Nothing is owed: the browser has what reads the target wait for the
//! draw.
//!
//! **A panic.** A draw panics where its caller is at fault, and says when; nothing is recorded
//! then.
//!
//! **A frame that is not submitted.** The host says so with [`CanvasRenderer::abandon`], or
//! [`UiRenderer::abandon`], before it says that a later frame is finished. The glyphs that came with it
//! are in the atlas all the same.
//!
//! **A renderer dropped.** The host has submitted or abandoned every frame that it drew in. Its
//! memory is given back once the GPU has read it.
//!
//! # Errors come later
//!
//! The browser gives an object at once, and says later, between two turns of the page, whether it
//! is valid. So [`CanvasRenderer::new`] and [`CanvasRenderer::draw`] do not know yet of what they
//! just made: **the first draw after the answer came gives the error**. A draw made before it is
//! recorded as if all was well, and its command buffer is refused as it is submitted, which the
//! browser tells the device (`uncapturederror`): the frame shows nothing new. A host that draws
//! only when something changes listens to its device, and draws again.
//!
//! - **Memory that ran out for what a draw reads** ([`Error::OutOfMemory`]), its items or a page of
//!   the glyphs' atlas, is told once. The next draw asks for memory again. A page refused takes the
//!   atlas with it, even one that the atlas let go of since: the glyphs are rasterized again as draws
//!   ask for them.
//! - **A pipeline refused** ([`Error::Pipeline`]), or memory that ran out for one or as the
//!   renderer was made, is told by every draw that needs it. The pipeline that draws windows is
//!   made at the first canvas that draws one, and its refusal is told by such canvases alone.
//!   Another renderer may be made.
//! - **A device lost** ([`Error::DeviceLost`]) is told by every draw. The host drops the renderer,
//!   asks for another adapter, since one gives a single device, and makes another renderer on its
//!   device. A draw made in the same turn as the loss, or as a renderer made on a device lost
//!   before, records as before, and nothing is drawn.
//!
//! # What it asks of the device
//!
//! Core WebGPU, whose vertex stage reads storage buffers. A device of the compatibility level
//! (`featureLevel: "compatibility"`) cannot draw: [`CanvasRenderer::new`] refuses it
//! ([`Error::Refused`]) where it gives that stage none, and one opened with all that its adapter
//! allows, which may give some, has its pipeline refused at the first draw after the answer
//! ([`Error::Pipeline`]). The limits that every device of core WebGPU has are enough. With the feature
//! `timestamp-query`, turned on by the host, passes are timed; browsers round those times. A browser
//! that names the feature and refuses its queries has canvases drawn untimed.
//!
//! # What differs from Vulkan
//!
//! - Nothing here is `unsafe`, since the browser checks what it is given.
//! - Errors come later, as said above; with Vulkan the call that failed says so.
//! - A frame is finished once submitted; with Vulkan, once the GPU has read it.
//! - The renderer writes the bytes through the device's queue, which it takes from the device, and
//!   the browser carries them in memory of its own. Glyphs are so written once, and not copied again
//!   by each frame in flight.
//! - The size, the format and the samples of a target are read from it: the host does not say them.
//! - A canvas's time comes back one draw later, for the browser gives it by a promise.
//! - It stays on the thread of its device, as the browser's objects do: it is neither `Send` nor
//!   `Sync`.
//!
//! # What it does not do yet
//!
//! A shader replaced while the program runs, which `canvas::CanvasRenderer::set_shader` does with
//! wgpu alone.

mod display_list;
mod gpu;

use std::rc::Rc;
use std::time::Duration;

use wasm_bindgen::JsValue;

use crate::canvas::slots::{Hold, Slots, fits};
use crate::canvas::{Canvas, CanvasStats, ITEM_VERTICES, ImageId, check_target, grown_size};
use crate::error::Error;
use display_list::Page;
use gpu::{Gpu, Memory, thrown};

pub use crate::canvas::TargetFormat;
pub use crate::canvas::slots::MAX_DRAWS_IN_FLIGHT;
pub use display_list::UiRenderer;
pub use gpu::{CommandEncoder, Device, Texture, TextureView};

/// The canvas's shader, and the function `word` that reads the store from a storage buffer.
const SHADER: &str = concat!(
    include_str!("canvas.wgsl"),
    "\n",
    include_str!("read_buffer.wgsl")
);

/// WebGPU's name for `format`.
fn name(format: TargetFormat) -> &'static str {
    match format {
        TargetFormat::Rgba8Unorm => "rgba8unorm",
        TargetFormat::Rgba8UnormSrgb => "rgba8unorm-srgb",
        TargetFormat::Bgra8Unorm => "bgra8unorm",
        TargetFormat::Bgra8UnormSrgb => "bgra8unorm-srgb",
        TargetFormat::Rgba16Float => "rgba16float",
    }
}

/// What a canvas is drawn into: the first level and layer of a texture of two dimensions, of the
/// device lent, whose size, format and samples are read from it.
///
/// It allows `RENDER_ATTACHMENT`, and, of an sRGB format, views in that format without sRGB
/// (`viewFormats`). A canvas element's texture, `bgra8unorm` or `rgba8unorm`, needs nothing.
#[derive(Clone, Debug)]
pub struct Target {
    /// The texture.
    pub texture: Texture,
    /// Whether it holds nothing to keep, as the texture that a host has just taken from its canvas
    /// element (`getCurrentTexture`), which the browser gives empty: the draw's pass clears it first,
    /// to opaque black, or to its window's color for a canvas that draws a window. Otherwise the canvas
    /// is drawn over what it holds. A pass that clears spares a GPU that draws by tiles from reading
    /// the whole target first.
    pub fresh: bool,
}

/// What a draw records with.
#[derive(Clone, Debug)]
pub struct DrawContext {
    /// The encoder, being recorded, outside any pass, of the device lent.
    pub encoder: CommandEncoder,
    /// The number of the frame that the encoder is submitted in, above that of the last frame
    /// finished.
    pub frame: u64,
    /// The last frame that is finished, with all those before it but the ones abandoned; 0 before
    /// the first.
    pub finished: u64,
}

/// What draws canvases into targets of one format, with WebGPU: its pipelines, a slot for each draw
/// in flight, a sampler, and an image for the items that read none. This module says what its host
/// owes it.
pub struct CanvasRenderer {
    slots: Slots<Held>,
    gpu: Gpu,
    /// The largest target that the device draws into, in pixels a side.
    largest_target: u32,
    format: TargetFormat,
}

impl CanvasRenderer {
    /// What draws canvases into targets of `format`, on `device`. Its passes are timed where the
    /// device has the feature `timestamp-query`.
    ///
    /// # Errors
    ///
    /// [`Error::Refused`] if the device gives the vertex stage no storage buffer, as one of the
    /// compatibility level, or is no `GPUDevice`. Memory that runs out and a pipeline refused are told
    /// by a draw, as this [module](self) says.
    pub fn new(device: &Device, format: TargetFormat) -> Result<Self, Error> {
        let gpu = Gpu::new(device, name(format), SHADER).map_err(thrown)?;
        Ok(Self {
            slots: Slots::new(),
            largest_target: gpu.largest(),
            gpu,
            format,
        })
    }

    /// Records `canvas`, drawn over what `target` holds, into `context`'s encoder, in a pass of its
    /// own; a canvas that draws a window clears the target first, as every canvas does a target that
    /// holds nothing to keep ([`Target::fresh`]). `images` are the images that its quads name by their
    /// index ([`ImageId`]): of one channel, how much of each texel a shape covers, drawn in a color
    /// ([`ImageKind::Coverage`]); of colors, drawn as they are ([`ImageKind::Color`]), not multiplied
    /// by their alpha, decoded first if the view is sRGB. Texels are filtered before they are
    /// multiplied by their alpha: a transparent texel beside an opaque one should hold its color, or
    /// the edge between them darkens. [`TargetFormat`] says how colors mix in each format.
    ///
    /// An image is a view of two dimensions, of a format that the device filters, of a texture that
    /// allows `TEXTURE_BINDING` and is not the target.
    ///
    /// Returns what it drew, and the GPU time of an earlier canvas, the latest that came back.
    ///
    /// # Errors
    ///
    /// What the browser said, since the last draw, of what was made before: [`Error::OutOfMemory`],
    /// [`Error::Pipeline`] or [`Error::DeviceLost`], as this [module](self) says.
    /// [`Error::OutOfMemory`] once [`MAX_DRAWS_IN_FLIGHT`] draws are in flight. [`Error::Refused`]
    /// if the target is larger than the device draws into, if the encoder, an image or the target
    /// is not the object that its type names, or if the browser refused a draw's memory for another
    /// reason. Nothing is recorded then.
    ///
    /// # Panics
    ///
    /// If `target` does not have the renderer's format, holds several samples per pixel, or is
    /// empty. If an item drawn reads an image that is not below `images.len()`. If `context.frame`
    /// is not above `context.finished`.
    ///
    /// [`ImageKind::Coverage`]: crate::canvas::ImageKind::Coverage
    /// [`ImageKind::Color`]: crate::canvas::ImageKind::Color
    pub fn draw(
        &mut self,
        context: &DrawContext,
        canvas: &Canvas,
        images: &[TextureView],
        target: &Target,
    ) -> Result<CanvasStats, Error> {
        let images = images.iter().map(|view| JsValue::clone(view)).collect();
        self.record(context, canvas, images, Vec::new(), target)
    }

    /// As [`CanvasRenderer::draw`], but that `images` may be pages of the glyphs' atlas too: `pages`,
    /// which the draw keeps as long as it is in flight.
    fn record(
        &mut self,
        context: &DrawContext,
        canvas: &Canvas,
        images: Vec<JsValue>,
        pages: Vec<Rc<Page>>,
        target: &Target,
    ) -> Result<CanvasStats, Error> {
        let mut said = [0; 3];
        let other = self
            .gpu
            .target(&target.texture, &mut said)
            .map_err(thrown)?;
        let [width, height, samples] = said;
        let format = name(self.format);
        check_target(format, other.as_deref().unwrap_or(format), samples);
        let sides = 1..=self.largest_target;
        assert!(
            width > 0 && height > 0,
            "a canvas is drawn into a target that holds no pixel, of {width} × {height}"
        );
        if !(sides.contains(&width) && sides.contains(&height)) {
            return Err(Error::Refused {
                label: "canvas target".to_owned(),
                message: format!(
                    "the device draws into targets of {sides:?} pixels a side, not of \
                     {width} × {height}"
                ),
            });
        }
        let (frame, finished) = (context.frame, context.finished);
        let (drawn, stats) =
            self.slots
                .begin(canvas, images.len(), target.fresh, frame, finished)?;
        if let Some(refusal) = self.gpu.refusal(drawn.replaces()) {
            return Err(refusal.into());
        }
        if stats.passes == 0 {
            return Ok(stats);
        }
        let encode = self.format.encodes();
        let store = drawn.store(encode);
        // Every device of core WebGPU binds a storage buffer of 128 MiB, which holds the largest.
        let length = store.len() as u64;
        let gpu = &self.gpu;
        let slot = self.slots.free(
            length,
            |held| held.fit(gpu, length),
            || Held::new(gpu, length),
        )?;
        let runs: Vec<u32> = drawn
            .batches
            .iter()
            .flat_map(|batch| {
                [
                    batch.items.start * ITEM_VERTICES,
                    (batch.items.end - batch.items.start) * ITEM_VERTICES,
                    batch.image.map_or(0, |ImageId(index)| index + 1),
                    u32::from(batch.replaces),
                ]
            })
            .collect();
        gpu.draw(
            &context.encoder,
            &target.texture,
            &slot.held.memory,
            &drawn.frame([width, height], encode),
            &store,
            drawn
                .clear(encode)
                .as_ref()
                .map_or(&[], <[f32; 4]>::as_slice),
            &runs,
            images,
        )
        .map_err(thrown)?;
        slot.take(frame, pages);
        Ok(stats)
    }

    /// Takes back what the draws of the frame `frame` hold, whose encoders the host will not
    /// submit: a frame dropped. Their times never come back. The host has not told a draw yet, by
    /// [`DrawContext::finished`], that this frame or a later one is finished.
    pub fn abandon(&mut self, frame: u64) {
        self.slots.abandon(frame);
    }
}

impl Drop for CanvasRenderer {
    fn drop(&mut self) {
        self.gpu.destroy();
    }
}

/// What one draw reads, in the slot that the shared rule gives it ([`Slots`]).
struct Held {
    memory: Memory,
    /// The bytes that its store holds.
    size: u64,
}

impl Held {
    /// What a draw whose store holds `length` bytes reads.
    fn new(gpu: &Gpu, length: u64) -> Result<Self, Error> {
        let size = grown_size(length);
        // Far below 2⁵³, up to which JavaScript's numbers are whole.
        let memory = Memory::new(gpu, size as f64).map_err(thrown)?;
        Ok(Self { memory, size })
    }

    /// Makes it again if it is not of a [size](fits) for `length` bytes, or if the browser refused
    /// it. No draw in flight reads it.
    fn fit(&mut self, gpu: &Gpu, length: u64) -> Result<(), Error> {
        if !fits(self.size, length) || self.memory.refused() {
            *self = Self::new(gpu, length)?;
        }
        Ok(())
    }
}

impl Hold for Held {
    /// The pages of the glyphs' atlas that it reads, not destroyed before its frame is submitted. The
    /// browser keeps the rest, the view of its target included.
    type Kept = Vec<Rc<Page>>;

    fn size(&self) -> u64 {
        self.size
    }

    /// The browser gives a time by a promise: that of the draw now finished is asked for here, and
    /// what is given is that of the slot's draw before it, come back since.
    fn time(&self) -> Result<Option<Duration>, Error> {
        let nanoseconds = self.memory.time();
        Ok(nanoseconds.map(|nanoseconds| Duration::from_nanos(nanoseconds as u64)))
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.memory.destroy();
    }
}
