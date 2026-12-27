//! The canvas drawn with Direct3D 12 itself, on a device that a host lends
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): with the feature
//! `d3d12`, on Windows alone, beside wgpu's path or without wgpu in the build at all. It draws the
//! same [`Canvas`] with the same shader, whose WGSL is kept compiled in the repository: no program
//! holds or calls a compiler.
//!
//! The host opens Direct3D, the device and its windows; the renderer opens nothing. What passes
//! between them are Direct3D's raw interface pointers, and its descriptors' places as numbers, so
//! that a host may use any bindings of Direct3D's. The renderer takes no reference of what a draw is
//! given, and releases none of the host's.
//!
//! # The contract
//!
//! Direct3D checks little: what the host gives must be as this says, or the behaviour is undefined.
//! That is why making a renderer, drawing and abandoning a frame are `unsafe`.
//!
//! **Who submits.** The host. It numbers its frames, each number above the last, as the values that a
//! queue gives a fence go. It gives [`CanvasRenderer::draw`] a command list and the number of its
//! frame, then executes the command list, once. It executes on one direct queue, in the order in
//! which the draws were recorded, those of one frame among them: a frame may hold several draws of
//! one renderer, in one command list or several. The renderer never executes, and takes no queue.
//!
//! **Who waits.** The host, if anyone must. It says at each draw, in [`DrawContext::finished`], the
//! last frame that the GPU has finished, by a fence (`ID3D12Fence::GetCompletedValue`) or any other
//! means. The renderer never waits: while frames are in flight, a draw takes other memory.
//!
//! **When memory is used again.** Each draw writes what it reads, its items, its descriptors and its
//! timestamps, in a slot of its own, which is used again once its frame is finished. There are thus as
//! many slots as draws in flight, whatever the length of the run: a steady frame makes no object of
//! Direct3D's and allocates no memory of the GPU's. A slot grows as canvases do, and never shrinks.
//! Past [`MAX_DRAWS_IN_FLIGHT`], a draw is refused.
//!
//! **What the host keeps.** The images and the target of a draw live until its frame is finished, and
//! nothing writes the images meanwhile: the renderer keeps none of them, nor does a command list. The
//! descriptors that name the images ([`ImageView`]) are copied during the call, and are the host's to
//! write again after it.
//!
//! **The states of resources.** The images are in a state that holds
//! `D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE`, and the target in
//! `D3D12_RESOURCE_STATE_RENDER_TARGET`, when the draw's commands run. The renderer records no
//! barrier, and leaves them in these states: several draws into one target follow one another as they
//! are. What the host then does with the target, reads it, copies it or presents it, waits for the
//! draw by the transition out of that state.
//!
//! **What a draw leaves in the command list.** Its descriptor heap, in the place of any that the host
//! had set, of samplers too: what the host draws afterwards sets its heaps again. Its root signature
//! and arguments, pipeline, topology, viewport, scissor and render target. It resets nothing else, and
//! expects the rest as a new command list has it: no predication, no shading rate but one a pixel.
//!
//! **A panic.** A draw panics where its caller is at fault, and says when. A host that lets the panic
//! unwind drops its renderer as below: it waits for the GPU first.
//!
//! **A frame that is not submitted.** The host says so with [`CanvasRenderer::abandon`], before it
//! says that a later frame is finished.
//!
//! **A renderer dropped.** The GPU has finished every frame that it drew in, or the device is lost.
//! The renderer holds a reference of its device until then.
//!
//! **A device lost.** Each draw asks the device first (`GetDeviceRemovedReason`), and gives
//! [`Error::DeviceLost`] if it is removed, whatever [`DrawContext::finished`] says: the fences of a
//! removed device all read `u64::MAX`. Direct3D gives one device for each adapter: the host opens
//! another once every reference of the lost one is released, this renderer's among them.
//!
//! # What it asks of the device
//!
//! The feature level 11_0, the lowest of Direct3D 12's, and so shader model 5.1; no feature beyond.
//! One GPU: a renderer draws on the first node of linked ones. A program that holds the renderer is
//! linked to Windows' `d3d12.dll`, which every Windows 10 has.
//!
//! # Where it differs from Vulkan's path
//!
//! `vulkan` keeps the same contract, but for what each interface asks of its host:
//!
//! - a target says its size and its samples itself, which Vulkan cannot be asked: none is ever larger
//!   than the device draws into;
//! - the host says how fast its queue's timestamps count, since the queue alone knows
//!   ([`LentDevice::timestamp_frequency`]);
//! - an sRGB target is seen without its encoding by the format that it is made in ([`Target`]);
//! - a draw is told by itself that the device is lost;
//! - the renderer's buffers are in the machine's memory, where Vulkan may give it some of the GPU's
//!   own that the processor reaches: Direct3D 12 gives such memory to newer systems alone.
//!
//! # What it does not do yet
//!
//! A shader replaced while the program runs, which `canvas::CanvasRenderer::set_shader` does with
//! wgpu alone: the crate holds no compiler here. Display lists, and the glyphs' atlas. Names on its
//! objects for the tools that capture a frame.

#![expect(unsafe_code, reason = "Direct3D's calls, through windows")]

mod device;
mod pipeline;
mod slots;

use std::ffi::c_void;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_QUERY_TYPE_TIMESTAMP,
    D3D12_RENDER_TARGET_VIEW_DESC, D3D12_RENDER_TARGET_VIEW_DESC_0, D3D12_RESOURCE_DESC,
    D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
    D3D12_RTV_DIMENSION_TEXTURE2D, D3D12_TEX2D_RTV, D3D12_VIEWPORT, ID3D12GraphicsCommandList,
    ID3D12PipelineState, ID3D12Resource, ID3D12RootSignature,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_TYPELESS, DXGI_FORMAT_B8G8R8A8_UNORM,
    DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, DXGI_FORMAT_R8G8B8A8_TYPELESS, DXGI_FORMAT_R8G8B8A8_UNORM,
    DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, DXGI_FORMAT_R16G16B16A16_FLOAT,
    DXGI_FORMAT_R16G16B16A16_TYPELESS,
};
use windows::core::Interface;

use crate::canvas::slots::Slots;
use crate::canvas::{Canvas, CanvasStats, Drawn, ITEM_VERTICES, MAX_CANVAS_ITEMS, check_target};
use crate::error::Error;
use device::{Descriptors, Device};
use pipeline::{CONSTANTS, parameter, pipeline, root_signature};
use slots::{Held, Times};

pub use crate::canvas::TargetFormat;
pub use crate::canvas::slots::MAX_DRAWS_IN_FLIGHT;

/// A device that a host lends. The queue stays the host's, which alone submits.
#[derive(Clone, Copy, Debug)]
pub struct LentDevice {
    /// The `ID3D12Device`, or a later version of that interface, which holds it.
    pub device: *mut c_void,
    /// The ticks a second of the timestamps of the queue that the host submits to
    /// (`ID3D12CommandQueue::GetTimestampFrequency`); 0 for draws that are not timed.
    pub timestamp_frequency: u64,
}

/// What a canvas is drawn into: the first level of a texture of the device's, of two dimensions and
/// one layer, which allows `D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET`.
///
/// It is in the state `D3D12_RESOURCE_STATE_RENDER_TARGET` when the draw's commands run, and is left
/// in it. The canvas draws into it without its sRGB encoding, as [`TargetFormat`] says: a texture of
/// an sRGB format is made typeless (`DXGI_FORMAT_R8G8B8A8_TYPELESS`), and the host's own views of it
/// say `DXGI_FORMAT_R8G8B8A8_UNORM_SRGB`. Made in the sRGB format itself, it is drawn into only where
/// the device casts whole formats (`CastingFullyTypedFormatSupported` of
/// `D3D12_FEATURE_DATA_D3D12_OPTIONS3`). The buffers of a window, which Direct3D makes in formats
/// without sRGB alone, need nothing.
///
/// A canvas that draws a window clears the target with the window's color. The GPU clears a texture
/// fastest with the color that it was made for (`D3D12_CLEAR_VALUE`); with another, or made for none,
/// the debug layer says so in a warning, and what is drawn is the same.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    /// The `ID3D12Resource`, which says its size and its samples by itself.
    pub resource: *mut c_void,
    /// The format of its views: [`TargetFormat::Rgba8UnormSrgb`] for a typeless texture that the host
    /// views as sRGB.
    pub format: TargetFormat,
}

/// The place of a descriptor that a canvas reads as an image: the `ptr` of its
/// `D3D12_CPU_DESCRIPTOR_HANDLE`, in a heap of the type `D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV` that
/// shaders do not read, from which the draw copies it.
///
/// It is the view of a texture of two dimensions, of a format of floats that the device filters, in a
/// state that holds `D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE` when the draw's commands run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageView(pub usize);

/// What a draw records with.
#[derive(Clone, Copy, Debug)]
pub struct DrawContext {
    /// The `ID3D12GraphicsCommandList`, a direct one, being recorded, outside a render pass
    /// (`BeginRenderPass`). This module says what the draw leaves set in it.
    pub commands: *mut c_void,
    /// The number of the frame that the command list is executed in, above that of the last frame
    /// finished.
    pub frame: u64,
    /// The last frame that the GPU has finished, with all those before it but the ones abandoned; 0
    /// before the first.
    pub finished: u64,
}

/// The format in which the canvas sees a target, without sRGB, then the others that the target may be
/// made in.
fn formats(format: TargetFormat) -> (DXGI_FORMAT, [DXGI_FORMAT; 2]) {
    match format {
        TargetFormat::Rgba8Unorm | TargetFormat::Rgba8UnormSrgb => (
            DXGI_FORMAT_R8G8B8A8_UNORM,
            [
                DXGI_FORMAT_R8G8B8A8_TYPELESS,
                DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
            ],
        ),
        TargetFormat::Bgra8Unorm | TargetFormat::Bgra8UnormSrgb => (
            DXGI_FORMAT_B8G8R8A8_UNORM,
            [
                DXGI_FORMAT_B8G8R8A8_TYPELESS,
                DXGI_FORMAT_B8G8R8A8_UNORM_SRGB,
            ],
        ),
        TargetFormat::Rgba16Float => (
            DXGI_FORMAT_R16G16B16A16_FLOAT,
            [DXGI_FORMAT_R16G16B16A16_TYPELESS; 2],
        ),
    }
}

/// The width and the height of the target of `format` that `made` describes, in pixels.
///
/// # Panics
///
/// If a renderer of targets of the format `renderer` cannot draw into it, as
/// [`CanvasRenderer::draw`] says: a program that gives one has a bug.
fn target_size(
    renderer: TargetFormat,
    format: TargetFormat,
    made: &D3D12_RESOURCE_DESC,
) -> [u32; 2] {
    check_target(renderer, format, made.SampleDesc.Count);
    assert!(
        made.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
            && made.DepthOrArraySize == 1
            && made.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET),
        "a canvas draws into a texture of two dimensions and one layer that allows render targets, \
         not into {made:?}"
    );
    let (drawn, others) = formats(format);
    assert!(
        made.Format == drawn || others.contains(&made.Format),
        "a target of {format:?} is made in one of the formats {drawn:?} and {others:?}, not in {:?}",
        made.Format
    );
    // A side fits: Direct3D makes no texture of more than 16384 texels a side, nor an empty one.
    [made.Width as u32, made.Height]
}

/// What draws canvases into targets of one format, with Direct3D 12: its pipelines, a slot for each
/// draw in flight, and the place of its target's descriptor. This module says what its host owes it.
pub struct CanvasRenderer {
    slots: Slots<Held>,
    over: ID3D12PipelineState,
    /// The same shader, its items replacing what lies under them: a window's margins; made at the
    /// first canvas that draws a window, so that a program that draws none pays nothing for it.
    replacing: Option<ID3D12PipelineState>,
    signature: ID3D12RootSignature,
    /// The place of one descriptor, which a command list copies as the target is set.
    target: Descriptors,
    format: TargetFormat,
    warned_of_items: bool,
    device: Device,
}

impl CanvasRenderer {
    /// What draws canvases into targets of `format`, on the device `lent`. Its draws are timed where
    /// the host says how fast its queue counts.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the device cannot hold its objects, [`Error::Pipeline`] if the
    /// driver refuses its pipeline, [`Error::DeviceLost`], and [`Error::Refused`] if the device
    /// refuses an object for another reason.
    ///
    /// # Panics
    ///
    /// If the pointer lent is null.
    ///
    /// # Safety
    ///
    /// The pointer of `lent` is that of a live device, unless it is null.
    ///
    /// The host keeps the contract of this [module](self) as long as the renderer lives. When it
    /// drops the renderer, the GPU has finished every frame that the renderer drew in, or the device
    /// is lost.
    pub unsafe fn new(lent: &LentDevice, format: TargetFormat) -> Result<Self, Error> {
        // SAFETY: the caller's word, which is the same.
        let device = unsafe { Device::hold(lent) };
        device.present()?;
        let signature = root_signature(&device)?;
        Ok(Self {
            slots: Slots::new(),
            over: pipeline(&device, &signature, formats(format).0, false)?,
            replacing: None,
            signature,
            target: Descriptors::new(
                &device,
                "canvas target",
                D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                1,
                false,
            )?,
            format,
            warned_of_items: false,
            device,
        })
    }

    /// Records `canvas`, drawn over what `target` holds, into `context`'s command list; a canvas that
    /// draws a window clears the target first. `images` are the images that its quads name by their
    /// index ([`ImageId`]): of one channel, how much of each texel a shape covers, drawn in a color
    /// ([`ImageKind::Coverage`]); of colors, drawn as they are ([`ImageKind::Color`]), not multiplied
    /// by their alpha, decoded first if the view is sRGB. Texels are filtered before they are
    /// multiplied by their alpha: a transparent texel beside an opaque one should hold its color, or
    /// the edge between them darkens. [`TargetFormat`] says how colors mix in each format.
    ///
    /// Returns what it drew, and the GPU time of an earlier canvas, the latest of the frames finished.
    ///
    /// # Errors
    ///
    /// [`Error::DeviceLost`] if the device is removed; [`Error::OutOfMemory`] if the GPU cannot hold
    /// what the draw reads, or once [`MAX_DRAWS_IN_FLIGHT`] draws are in flight; [`Error::Pipeline`]
    /// if the driver refuses the pipeline whose items replace what the target holds, made at the first
    /// canvas that draws a window; [`Error::Refused`] if it refuses an object for another reason.
    /// Nothing is recorded then, and the renderer draws again once the cause is gone, but for a device
    /// lost.
    ///
    /// # Panics
    ///
    /// If `target` does not have the renderer's format, holds several samples per pixel, or is not a
    /// texture as [`Target`] says. If an item drawn reads an image that is not below `images.len()`.
    /// If `context.frame` is not above `context.finished`. If a pointer is null.
    ///
    /// # Safety
    ///
    /// `context`, `images` and `target` are as their types say, all of the device lent, in the states
    /// that their types say when the draw's commands run. The images are not the target.
    ///
    /// Images and target live until `context.frame` is finished. The GPU has finished every frame up
    /// to `context.finished`, or the device is removed. The command list is executed once, in the
    /// frame `context.frame`, after those of the draws recorded before it, or its frame is abandoned
    /// ([`CanvasRenderer::abandon`]).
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
        // Before what the host says is finished is looked at: a lost device finishes everything.
        self.device.present()?;
        // SAFETY: the caller's word: the pointers are those of live interfaces of these types, or
        // null, which gives none. They are borrowed for the call alone.
        let (commands, resource) = unsafe {
            (
                ID3D12GraphicsCommandList::from_raw_borrowed(&context.commands),
                ID3D12Resource::from_raw_borrowed(&target.resource),
            )
        };
        let commands = commands.expect("a command list is given, not a null pointer");
        let resource = resource.expect("a target is given, not a null pointer");
        // SAFETY: the resource is live, and this call only reads what it is.
        let made = unsafe { resource.GetDesc() };
        let size = target_size(self.format, target.format, &made);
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
        let clear = drawn.clear(encode);
        if drawn.count() == 0 && clear.is_none() {
            return Ok(stats);
        }
        let format = formats(self.format).0;
        if drawn.replaces() && self.replacing.is_none() {
            self.replacing = Some(pipeline(&self.device, &self.signature, format, true)?);
        }
        let store = drawn.store(encode);
        let length = store.len() as u64;
        let slot = self.slots.free(
            length,
            |held| held.fit(&self.device, length, images.len()),
            || Held::new(&self.device, length, images.len()),
        )?;
        // Nothing fails from here on: what is recorded is recorded whole.
        // SAFETY: the slot was found for this store and these images, which are live by the caller's
        // word.
        unsafe {
            slot.held
                .fill(&self.device, &drawn.frame(size, encode), &store, images);
        }
        slot.take(context.frame, ());
        let view = D3D12_RENDER_TARGET_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_RTV_DIMENSION_TEXTURE2D,
            Anonymous: D3D12_RENDER_TARGET_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_RTV::default(),
            },
        };
        let place = self.target.place(0);
        // SAFETY: the device and the resource are live, a target of the format's family as checked
        // above, and the caller's word where that family is not enough. The descriptor's place is
        // read by no command list: each copied it as its target was set.
        unsafe {
            self.device
                .own
                .CreateRenderTargetView(resource, Some(&view), place);
        }
        let pass = Pass {
            target: place,
            size,
            clear,
        };
        let pipelines = Pipelines {
            over: &self.over,
            replacing: self.replacing.as_ref(),
            signature: &self.signature,
        };
        // SAFETY: the caller's word for the command list and the target; the slot holds what the draw
        // reads, and stays as it is until the frame is finished, as do the images, by the caller's
        // word; the pipelines live as long as the renderer, which outlives the frame.
        unsafe { record(commands, &drawn, &pass, &pipelines, &slot.held) };
        Ok(CanvasStats {
            items: drawn.count(),
            draws: drawn.batches.len(),
            passes: 1,
            ..stats
        })
    }

    /// Takes back what the draws of the frame `frame` hold, whose command lists the host will not
    /// execute: a frame dropped. Their times never come back.
    ///
    /// # Safety
    ///
    /// None of the command lists that this renderer recorded into in that frame was executed, nor
    /// will be, and no draw was told yet, by [`DrawContext::finished`], that the GPU has finished that
    /// frame or a later one.
    pub unsafe fn abandon(&mut self, frame: u64) {
        self.slots.abandon(frame);
    }
}

/// A canvas's drawing over a target, as one value.
struct Pass {
    /// Where the target's descriptor is.
    target: D3D12_CPU_DESCRIPTOR_HANDLE,
    /// The target's size, in pixels, all of which is drawn.
    size: [u32; 2],
    /// The color that the target is cleared with first; none where it keeps what it holds.
    clear: Option<[f32; 4]>,
}

/// The pipelines that a canvas is drawn with, and their root signature.
struct Pipelines<'r> {
    over: &'r ID3D12PipelineState,
    replacing: Option<&'r ID3D12PipelineState>,
    signature: &'r ID3D12RootSignature,
}

/// Records `drawn`, which reads `held`, in the pass `pass`, into `commands`.
///
/// # Safety
///
/// `commands` is live and being recorded, a direct one, outside a render pass; `held` was filled for
/// `drawn`; the descriptor of `pass` is that of a live target of the pipelines' format; and all that
/// they read and write lives until the GPU has finished `commands`, in the states that the module's
/// contract says.
unsafe fn record(
    commands: &ID3D12GraphicsCommandList,
    drawn: &Drawn<'_>,
    pass: &Pass,
    pipelines: &Pipelines<'_>,
    held: &Held,
) {
    let [width, height] = pass.size;
    let viewport = D3D12_VIEWPORT {
        TopLeftX: 0.0,
        TopLeftY: 0.0,
        Width: width as f32,
        Height: height as f32,
        MinDepth: 0.0,
        MaxDepth: 1.0,
    };
    let area = RECT {
        left: 0,
        top: 0,
        right: width as i32,
        bottom: height as i32,
    };
    // SAFETY: the caller's word for the command list and what lives. The heap set holds the
    // descriptors that the tables name, and each root argument is of the kind that the signature
    // gives its parameter. Each draw's items lie within the store, whose reads its view holds to its
    // length, and the pipeline is set before it. The two timestamps are written, then resolved into a
    // buffer that holds both.
    unsafe {
        if let Some(times) = &held.times {
            commands.EndQuery(&times.queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
        }
        commands.OMSetRenderTargets(1, Some(&pass.target), false, None);
        if let Some(color) = &pass.clear {
            commands.ClearRenderTargetView(pass.target, color, None);
        }
        commands.RSSetViewports(&[viewport]);
        commands.RSSetScissorRects(&[area]);
        commands.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        commands.SetDescriptorHeaps(&[Some(held.heap().clone())]);
        commands.SetGraphicsRootSignature(pipelines.signature);
        commands.SetGraphicsRootConstantBufferView(parameter::FRAME, held.values());
        commands.SetGraphicsRootDescriptorTable(parameter::STORE, held.store());
        let mut set = None;
        for batch in &drawn.batches {
            let wanted = match pipelines.replacing {
                Some(replacing) if batch.replaces => replacing,
                _ => pipelines.over,
            };
            if set != Some(wanted) {
                commands.SetPipelineState(wanted);
                set = Some(wanted);
            }
            commands.SetGraphicsRootDescriptorTable(parameter::IMAGE, held.image(batch.image));
            let (first, count) = (batch.items.start, batch.items.end - batch.items.start);
            // Direct3D counts a draw's vertices from 0: the shader is told where they start.
            let constants: [u32; CONSTANTS as usize] = [first * ITEM_VERTICES, 0, 0];
            commands.SetGraphicsRoot32BitConstants(
                parameter::FIRST_VERTEX,
                CONSTANTS,
                constants.as_ptr().cast(),
                0,
            );
            commands.DrawInstanced(count * ITEM_VERTICES, 1, 0, 0);
        }
        if let Some(times) = &held.times {
            commands.EndQuery(&times.queries, D3D12_QUERY_TYPE_TIMESTAMP, 1);
            commands.ResolveQueryData(
                &times.queries,
                D3D12_QUERY_TYPE_TIMESTAMP,
                0,
                Times::COUNT,
                times.written(),
                0,
            );
        }
    }
}
