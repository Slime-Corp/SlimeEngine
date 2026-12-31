//! Render passes: drawing into a render target.

use std::marker::PhantomData;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::bind_group::BindGroup;
use crate::depth_target::DepthTarget;
use crate::gpu::{Gpu, GpuId, submit};
use crate::index_buffer::IndexBuffer;
use crate::pass_use::PassUse;
use crate::pipeline::RenderPipeline;
use crate::render_target::RenderTarget;
use crate::timer::{GpuTimer, TimedSubmission};
use crate::vertex_buffer::VertexBuffer;
use slime_color::LinearColor;

/// A render target that a pass draws into: whether the pass clears it, and what it resolves it into.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct ColorTarget<'a> {
    /// The image to draw into, of one sample per pixel or multisampled. A pass takes only pipelines
    /// of its number of samples
    /// ([`RenderPipelineDescriptor::multisampled`](crate::RenderPipelineDescriptor::multisampled)).
    pub target: &'a RenderTarget,
    /// `Some(color)` clears the target to that color before drawing; `None` keeps what it holds, so
    /// that the pass draws over an earlier one.
    pub clear: Option<LinearColor>,
    /// For a multisampled `target` ([`Gpu::create_multisampled_render_target`]), the render target
    /// of one sample per pixel, of its size and format, into which the pass resolves it as it
    /// ends: each pixel the average of the samples of `target`'s. `None` leaves the samples in
    /// `target` only, for a later pass to draw over and resolve; a pass that draws nothing
    /// resolves too. It must be `None` for a target of one sample.
    pub resolve: Option<&'a RenderTarget>,
}

impl<'a> ColorTarget<'a> {
    /// `target`, cleared to `color` before the pass draws.
    pub fn cleared(target: &'a RenderTarget, color: LinearColor) -> Self {
        Self {
            target,
            clear: Some(color),
            resolve: None,
        }
    }

    /// `target`, over whose content the pass draws.
    pub fn kept(target: &'a RenderTarget) -> Self {
        Self {
            target,
            clear: None,
            resolve: None,
        }
    }

    /// The same target, resolved into `resolve` as the pass ends ([`ColorTarget::resolve`]).
    #[must_use]
    pub fn resolved_into(self, resolve: &'a RenderTarget) -> Self {
        Self {
            resolve: Some(resolve),
            ..self
        }
    }
}

/// All that a render pass uses ([`Gpu::render`], [`Commands::render`]): what it draws into, and the
/// images that its bind groups hold. A pass without a render target is described by a
/// [`DepthPassDescriptor`].
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct RenderPassDescriptor<'a> {
    /// The render targets to draw into: one, as each pipeline writes one.
    pub targets: &'a [ColorTarget<'a>],
    /// The depth target that pipelines with a depth test read and write, or `None` for a pass
    /// without one. It must have the size of the render target, and as many samples per pixel. It is
    /// cleared to the farthest depth when the render target is cleared, and kept when that one is
    /// kept. A pass with a depth target takes only pipelines with a depth test, and a pass without
    /// takes only pipelines without
    /// ([`RenderPipelineDescriptor::depth`](crate::RenderPipelineDescriptor::depth)).
    pub depth: Option<&'a DepthTarget>,
    /// The images that the pass uses besides those it draws into: every render target and depth
    /// target that the groups it binds hold ([`PassUse`]), in any order and number.
    pub uses: &'a [PassUse<'a>],
    /// A timer that measures how long the pass takes on the GPU, read later through
    /// [`GpuTimer::latest`]; `None` leaves the pass untimed.
    pub timer: Option<&'a GpuTimer>,
}

impl<'a> RenderPassDescriptor<'a> {
    /// A pass that draws into `targets`, without a depth target, uses no other image, and is not
    /// timed.
    pub fn new(targets: &'a [ColorTarget<'a>]) -> Self {
        Self {
            targets,
            depth: None,
            uses: &[],
            timer: None,
        }
    }

    /// The same pass, with `depth` as its depth target ([`RenderPassDescriptor::depth`]).
    #[must_use]
    pub fn with_depth(self, depth: &'a DepthTarget) -> Self {
        Self {
            depth: Some(depth),
            ..self
        }
    }

    /// The same pass, which uses the images of `uses` ([`RenderPassDescriptor::uses`]).
    #[must_use]
    pub fn with_uses(self, uses: &'a [PassUse<'a>]) -> Self {
        Self { uses, ..self }
    }

    /// The same pass, timed by `timer` ([`RenderPassDescriptor::timer`]).
    #[must_use]
    pub fn with_timer(self, timer: &'a GpuTimer) -> Self {
        Self {
            timer: Some(timer),
            ..self
        }
    }

    /// Its render target.
    ///
    /// # Panics
    ///
    /// If it has none, or several.
    #[track_caller]
    fn color(&self) -> &'a ColorTarget<'a> {
        let [color] = self.targets else {
            panic!(
                "a render pass draws into one render target, not {}",
                self.targets.len()
            );
        };
        color
    }

    /// Checks that its images and its timer belong to the device `gpu`, as [`GpuId::owns`] says.
    #[track_caller]
    fn owned_by(&self, gpu: GpuId) {
        for color in self.targets {
            gpu.owns(color.target.gpu, "a render target");
            if let Some(resolve) = color.resolve {
                gpu.owns(resolve.gpu, "a render target");
            }
        }
        if let Some(depth) = self.depth {
            gpu.owns(depth.gpu, "a depth target");
        }
        for used in self.uses {
            used.owned_by(gpu);
        }
        if let Some(timer) = self.timer {
            gpu.owns(timer.gpu, "a timer");
        }
    }
}

/// All that a render pass without a render target uses ([`Gpu::render_depth`],
/// [`Commands::render_depth`]): a depth target only to draw into, for pipelines that write depth
/// only, and the images that its bind groups hold.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct DepthPassDescriptor<'a> {
    /// The depth target to draw into, cleared to the farthest depth, 0 (depth is reversed:
    /// [`DepthCompare`](crate::DepthCompare)), when the pass starts. It can have any size.
    pub depth: &'a DepthTarget,
    /// The images that the pass uses besides `depth`, as [`RenderPassDescriptor::uses`].
    pub uses: &'a [PassUse<'a>],
    /// A timer that measures how long the pass takes on the GPU, read later through
    /// [`GpuTimer::latest`]; `None` leaves the pass untimed.
    pub timer: Option<&'a GpuTimer>,
}

impl<'a> DepthPassDescriptor<'a> {
    /// A pass that draws into `depth`, uses no other image, and is not timed.
    pub fn new(depth: &'a DepthTarget) -> Self {
        Self {
            depth,
            uses: &[],
            timer: None,
        }
    }

    /// The same pass, which uses the images of `uses` ([`DepthPassDescriptor::uses`]).
    #[must_use]
    pub fn with_uses(self, uses: &'a [PassUse<'a>]) -> Self {
        Self { uses, ..self }
    }

    /// The same pass, timed by `timer` ([`DepthPassDescriptor::timer`]).
    #[must_use]
    pub fn with_timer(self, timer: &'a GpuTimer) -> Self {
        Self {
            timer: Some(timer),
            ..self
        }
    }

    /// Checks that its images and its timer belong to the device `gpu`.
    #[track_caller]
    fn owned_by(&self, gpu: GpuId) {
        gpu.owns(self.depth.gpu, "a depth target");
        for used in self.uses {
            used.owned_by(gpu);
        }
        if let Some(timer) = self.timer {
            gpu.owns(timer.gpu, "a timer");
        }
    }
}

/// The drawing commands of one render pass, recorded inside [`Gpu::render`], [`Gpu::render_depth`],
/// [`Commands::render`] or [`Commands::render_depth`]. The lifetime is the closure's: a pass cannot
/// be kept beyond it.
#[derive(Debug)]
pub struct RenderPass<'a> {
    /// The device whose commands record it.
    gpu: GpuId,
    pass: wgpu::RenderPass<'static>,
    /// Its name, that of its target.
    label: &'a str,
    /// The images that it declares, which the groups it binds may hold.
    uses: &'a [PassUse<'a>],
    closure: PhantomData<&'a mut ()>,
}

impl RenderPass<'_> {
    /// Uses `pipeline` for the next draws.
    ///
    /// # Panics
    ///
    /// If `pipeline` belongs to another `Gpu` than the pass's.
    #[track_caller]
    pub fn set_pipeline(&mut self, pipeline: &RenderPipeline) {
        self.gpu.owns(pipeline.gpu, "a pipeline");
        self.pass.set_pipeline(&pipeline.pipeline);
    }

    /// Binds `group` at `index` for the next draws: the `@group` number of its layout in the
    /// pipeline's [`bind_group_layouts`](crate::RenderPipelineDescriptor::bind_group_layouts).
    /// `offsets` gives the start of the bound range of each binding that has a dynamic offset
    /// ([`BindingType::UniformBuffer`](crate::BindingType::UniformBuffer)), in the order of the
    /// bindings, each a multiple of [`Gpu::uniform_offset_alignment`]; it is empty for a group
    /// without any.
    ///
    /// # Panics
    ///
    /// If `group` belongs to another `Gpu` than the pass's, or holds a render target or a depth
    /// target that the pass does not declare ([`RenderPassDescriptor::uses`],
    /// [`DepthPassDescriptor::uses`]).
    #[track_caller]
    pub fn set_bind_group(&mut self, index: u32, group: &BindGroup, offsets: &[u32]) {
        self.gpu.owns(group.gpu, "a bind group");
        if let Some(images) = &group.images {
            images.declared_in(self.uses, self.label);
        }
        self.pass.set_bind_group(index, &group.group, offsets);
    }

    /// Draws the next draws into part of the pass's targets only: the rectangle of `width` ×
    /// `height` pixels whose top left corner is the pixel (`x`, `y`). Clip space's −1 to 1 spans
    /// the rectangle, as it spans the whole target until this is called, and nothing is drawn
    /// outside it: one pass can draw several views side by side into one target, such as the
    /// tiles of a shadow atlas. Depth keeps its range, 0 to 1.
    ///
    /// # Panics
    ///
    /// When the commands are submitted, if the rectangle reaches beyond the pass's targets, or is
    /// empty: wgpu rejects it.
    pub fn set_viewport(&mut self, x: u32, y: u32, width: u32, height: u32) {
        self.pass
            .set_viewport(x as f32, y as f32, width as f32, height as f32, 0.0, 1.0);
        self.pass.set_scissor_rect(x, y, width, height);
    }

    /// Reads the vertices of the next draws from `buffer`, at the pipeline's vertex buffer `slot`.
    ///
    /// # Panics
    ///
    /// If `buffer` belongs to another `Gpu` than the pass's.
    #[track_caller]
    pub fn set_vertex_buffer(&mut self, slot: u32, buffer: &VertexBuffer) {
        self.gpu.owns(buffer.gpu, "a vertex buffer");
        self.pass.set_vertex_buffer(slot, buffer.buffer.slice(..));
    }

    /// Reads the indices of the next indexed draws from `buffer`.
    ///
    /// # Panics
    ///
    /// If `buffer` belongs to another `Gpu` than the pass's.
    #[track_caller]
    pub fn set_index_buffer(&mut self, buffer: &IndexBuffer) {
        self.gpu.owns(buffer.gpu, "an index buffer");
        self.pass
            .set_index_buffer(buffer.buffer.slice(..), wgpu::IndexFormat::Uint32);
    }

    /// Draws the vertices of the range `vertices`, three by three as triangles. A pipeline
    /// without a vertex layout reads no vertex buffer: its vertex shader gets each index of the
    /// range as `@builtin(vertex_index)`.
    pub fn draw(&mut self, vertices: Range<u32>) {
        self.pass.draw(vertices, 0..1);
    }

    /// Draws the vertices that the indices of the range `indices` of the index buffer name, three
    /// by three as triangles, once for each instance of the range `instances`: an index i names the
    /// vertex `base_vertex` + i of the vertex buffer, so that one buffer holds the vertices of many
    /// meshes, each indexed from 0. The vertex shader gets the instance's number, from
    /// `instances.start`, as `@builtin(instance_index)`, by which it finds its values in a storage
    /// buffer, on every graphics API; the instances are drawn in the order of their numbers, the
    /// triangles of one before those of the next.
    ///
    /// # Panics
    ///
    /// When the commands are submitted, if the range `indices` reaches beyond the index buffer:
    /// wgpu rejects it. An index that names a vertex beyond the vertex buffer is not checked; the
    /// GPU reads zeros or nothing there.
    pub fn draw_indexed(&mut self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>) {
        self.pass.draw_indexed(indices, base_vertex, instances);
    }

    /// Groups the commands that `record` gives under `label`, for GPU capture tools such as
    /// RenderDoc, which show the group as a named section of the pass. Groups can be nested. On
    /// Vulkan, they reach the driver only when wgpu's debug labels are on: in debug builds, or with
    /// `WGPU_DEBUG=1`. On Direct3D 12, they do in every build, unless `WGPU_DISCARD_HAL_LABELS=1`
    /// is set.
    pub fn debug_group(&mut self, label: &str, record: impl FnOnce(&mut Self)) {
        self.pass.push_debug_group(label);
        record(self);
        self.pass.pop_debug_group();
    }
}

/// Render passes recorded one after another into one command encoder, which [`Gpu::submit`]
/// submits to the GPU at once: the passes of a frame, for example. The GPU runs them in the order
/// they were recorded, each seeing what the passes before it drew. `submit` lends them to its
/// closure only, so that every pass recorded is submitted.
pub struct Commands {
    /// The device that records and submits them.
    gpu: GpuId,
    encoder: wgpu::CommandEncoder,
    /// One entry per timer that the passes name: the passes it times, read back once submitted.
    timed: Vec<TimedSubmission>,
    /// The flags of the render targets drawn into, set once submitted.
    drawn: Vec<Arc<AtomicBool>>,
}

impl std::fmt::Debug for Commands {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Commands")
            .field("timed", &self.timed.len())
            .field("drawn", &self.drawn.len())
            .finish_non_exhaustive()
    }
}

impl Gpu {
    /// Records the render passes that `record` gives, one after another, into one command encoder,
    /// then submits them to the GPU at once: one submission, however many passes. `label` names
    /// the commands in GPU capture tools; each pass is named after its target, as with
    /// [`Gpu::render`].
    ///
    /// The work runs on the GPU after this function returns, in the order the passes were
    /// recorded; reading a target back waits for it. Submitting it is recorded as a `trace`-level
    /// profiling span named `submit`; wgpu's validation and encoding of the recorded commands, just
    /// before, are not part of it. The passes that name a timer are its passes 0, 1 and so on, in
    /// the order they are recorded ([`GpuTimer::latest`]).
    ///
    /// # Panics
    ///
    /// As [`Commands::render`] and [`Commands::render_depth`] say: a pass whose depth target does
    /// not fit when it is recorded, a command wgpu rejects when the commands are finished, inside
    /// this method, with a message that names the pass.
    pub fn submit(&self, label: &str, record: impl FnOnce(&mut Commands)) {
        let mut commands = Commands {
            gpu: self.id,
            encoder: self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) }),
            timed: Vec::new(),
            drawn: Vec::new(),
        };
        record(&mut commands);
        let Commands {
            gpu: _,
            mut encoder,
            timed,
            drawn,
        } = commands;
        for timer in &timed {
            timer.resolve(&mut encoder);
        }
        // Finishing the encoder is where wgpu validates and encodes every command recorded, work
        // that grows with the draws: it stays out of the span, which times the submission.
        let commands = encoder.finish();
        {
            let _span = tracing::trace_span!("submit").entered();
            submit(self, [commands]);
        }
        for flag in drawn {
            flag.store(true, Ordering::Relaxed);
        }
        // A readback can be mapped only once the commands that write it are submitted.
        for pass in timed {
            pass.map();
        }
    }

    /// Runs one render pass as `descriptor` says: clears or keeps the target, lets `record` draw
    /// into it, then submits the work to the GPU. It is [`Gpu::submit`] with one pass, named
    /// after the target.
    ///
    /// The work runs on the GPU after this function returns; reading the target back waits for
    /// it. Submitting it is recorded as a `trace`-level profiling span named `submit`; wgpu's
    /// validation and encoding of the recorded commands, just before, are not part of it.
    ///
    /// # Panics
    ///
    /// As [`Commands::render`] says.
    #[track_caller]
    pub fn render(
        &self,
        descriptor: &RenderPassDescriptor<'_>,
        record: impl FnOnce(&mut RenderPass<'_>),
    ) {
        // Here, where the caller's line is known, rather than in the closure.
        descriptor.owned_by(self.id);
        self.submit(&descriptor.color().target.label, |commands| {
            commands.render(descriptor, record);
        });
    }

    /// Runs one render pass without a render target, as [`Commands::render_depth`] says, then
    /// submits it: [`Gpu::submit`] with one pass, named after the depth target.
    ///
    /// # Panics
    ///
    /// As [`Commands::render_depth`] says.
    #[track_caller]
    pub fn render_depth(
        &self,
        descriptor: &DepthPassDescriptor<'_>,
        record: impl FnOnce(&mut RenderPass<'_>),
    ) {
        descriptor.owned_by(self.id);
        self.submit(&descriptor.depth.label, |commands| {
            commands.render_depth(descriptor, record);
        });
    }
}

impl Commands {
    /// Records one render pass as `descriptor` says: clears or keeps the target, lets `record` draw
    /// into it, then resolves it if it is to be ([`ColorTarget::resolve`]). The pass and its
    /// commands are named after the target in capture tools.
    ///
    /// # Panics
    ///
    /// If `descriptor` does not have one render target exactly, or its depth target does not have
    /// the size of that one. If `record` binds a group that holds an image that `descriptor` does not
    /// declare ([`RenderPass::set_bind_group`]). When the commands are
    /// submitted, if wgpu rejects a command that `record` gave, which it reports when the pass is
    /// finished: a pipeline built for another target format or another number of samples, or whose
    /// depth test does not match the pass (a depth test in a pass without a depth target, or none
    /// in a pass with one); a depth target of another number of samples than the target; a
    /// `resolve` target of another size or format than the target, or multisampled, or given for a
    /// target of one sample; a
    /// pipeline without a fragment stage (it draws only in [`Commands::render_depth`]); a draw
    /// with a pipeline that has a vertex layout and no vertex buffer set; a bind group that holds
    /// the pass's own target or depth target, declared as used, since a pass cannot sample what it
    /// draws into.
    /// These are bugs in the caller.
    ///
    /// If an image or the timer of `descriptor` belongs to another `Gpu` than the commands'.
    #[track_caller]
    pub fn render(
        &mut self,
        descriptor: &RenderPassDescriptor<'_>,
        record: impl FnOnce(&mut RenderPass<'_>),
    ) {
        descriptor.owned_by(self.gpu);
        let &ColorTarget {
            target,
            clear,
            resolve,
        } = descriptor.color();
        if let Some(depth) = descriptor.depth {
            assert!(
                (depth.width(), depth.height()) == (target.width(), target.height()),
                "depth target `{}` is {}x{} but render target `{}` is {}x{}",
                depth.label,
                depth.width(),
                depth.height(),
                target.label,
                target.width(),
                target.height()
            );
        }
        let color = wgpu::RenderPassColorAttachment {
            view: &target.view,
            depth_slice: None,
            resolve_target: resolve.map(|resolve| &resolve.view),
            ops: wgpu::Operations {
                load: match clear {
                    Some(color) => wgpu::LoadOp::Clear(to_wgpu(color)),
                    None => wgpu::LoadOp::Load,
                },
                store: wgpu::StoreOp::Store,
            },
        };
        let depth = descriptor
            .depth
            .map(|depth| wgpu::RenderPassDepthStencilAttachment {
                view: &depth.view,
                depth_ops: Some(wgpu::Operations {
                    load: if clear.is_some() {
                        wgpu::LoadOp::Clear(0.0)
                    } else {
                        wgpu::LoadOp::Load
                    },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            });
        self.run_pass(
            &target.label,
            (Some(color), depth),
            descriptor.uses,
            descriptor.timer,
            record,
        );
        self.drawn.push(Arc::clone(&target.drawn));
        if let Some(resolve) = resolve {
            self.drawn.push(Arc::clone(&resolve.drawn));
        }
    }

    /// Records one render pass without a render target: clears `descriptor.depth` to the farthest
    /// depth, lets `record` draw with pipelines that have a depth test and either no fragment stage
    /// ([`RenderPipelineDescriptor::fragment`](crate::RenderPipelineDescriptor::fragment) is
    /// `None`) or one without a target format, which may only discard fragments, such as a shadow
    /// map's, timed by `descriptor.timer` when there is one. Later passes can then sample the depth
    /// target ([`BindingResource::DepthTarget`](crate::BindingResource::DepthTarget)). The pass is
    /// named after the depth target in capture tools.
    ///
    /// # Panics
    ///
    /// When the commands are submitted, if wgpu rejects a command that `record` gave, which it
    /// reports when the pass is finished: a pipeline with a fragment stage that has a target format
    /// (it draws only in [`Commands::render`]), a pipeline without a depth test, a draw with a
    /// pipeline that has a vertex layout and no vertex buffer set, or a bind group that holds
    /// `descriptor.depth`, declared as used. These are bugs in the caller.
    ///
    /// If `record` binds a group that holds an image that `descriptor` does not declare
    /// ([`RenderPass::set_bind_group`]), or an image or the timer of `descriptor` belongs to another
    /// `Gpu` than the commands'.
    #[track_caller]
    pub fn render_depth(
        &mut self,
        descriptor: &DepthPassDescriptor<'_>,
        record: impl FnOnce(&mut RenderPass<'_>),
    ) {
        descriptor.owned_by(self.gpu);
        let depth = wgpu::RenderPassDepthStencilAttachment {
            view: &descriptor.depth.view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(0.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        };
        self.run_pass(
            &descriptor.depth.label,
            (None, Some(depth)),
            descriptor.uses,
            descriptor.timer,
            record,
        );
    }

    /// Records one render pass into the encoder, with `color` and `depth` as its attachments, which
    /// declares `uses`, timed by `timer` when it has a free slot.
    fn run_pass(
        &mut self,
        label: &str,
        (color, depth): (
            Option<wgpu::RenderPassColorAttachment<'_>>,
            Option<wgpu::RenderPassDepthStencilAttachment<'_>>,
        ),
        uses: &[PassUse<'_>],
        timer: Option<&GpuTimer>,
        record: impl FnOnce(&mut RenderPass<'_>),
    ) {
        // The first pass that names a timer takes one of its slots for the whole submission.
        let timing = timer.and_then(|timer| {
            match self
                .timed
                .iter()
                .position(|timed| timed.timer == timer.id())
            {
                Some(index) => Some(index),
                None => {
                    // A timer whose slots are all in flight leaves the pass untimed rather than
                    // waiting.
                    self.timed.push(timer.time_submission()?);
                    Some(self.timed.len() - 1)
                }
            }
        });
        // A pass without a render target has no color attachment at all, not one empty slot:
        // wgpu compares this list with the pipelines' targets exactly, and a depth-only pipeline
        // has none.
        let color_attachments = [color];
        let color_attachments: &[Option<wgpu::RenderPassColorAttachment<'_>>] =
            if color_attachments[0].is_some() {
                &color_attachments
            } else {
                &[]
            };
        {
            let pass = self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments,
                depth_stencil_attachment: depth,
                timestamp_writes: timing.and_then(|index| self.timed[index].next_pass()),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            // The pass ends when this block does, before the encoder records anything else, which
            // is what wgpu asks of a pass freed from the encoder's lifetime.
            record(&mut RenderPass {
                gpu: self.gpu,
                pass: pass.forget_lifetime(),
                label,
                uses,
                closure: PhantomData,
            });
        }
    }
}

/// The color that wgpu clears a target to.
fn to_wgpu(color: LinearColor) -> wgpu::Color {
    wgpu::Color {
        r: f64::from(color.r),
        g: f64::from(color.g),
        b: f64::from(color.b),
        a: f64::from(color.a),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TextureFormat;

    #[test]
    fn a_target_counts_as_drawn_once_the_pass_that_draws_it_is_submitted() {
        // What `SurfaceFrame::present` relies on to give wgpu a submission when nothing drew.
        let gpu =
            Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers");
        let drawn = gpu
            .create_render_target("drawn", 4, 4, TextureFormat::Rgba8UnormSrgb)
            .expect("the GPU has memory for it");
        let untouched = gpu
            .create_render_target("untouched", 4, 4, TextureFormat::Rgba8UnormSrgb)
            .expect("the GPU has memory for it");
        let is_drawn = |target: &RenderTarget| target.drawn.load(Ordering::Relaxed);
        gpu.submit("drawn", |commands| {
            let targets = [ColorTarget::kept(&drawn)];
            let pass = RenderPassDescriptor::new(&targets);
            commands.render(&pass, |_pass| {});
            assert!(!is_drawn(&drawn), "recorded, not submitted yet");
        });
        assert!(is_drawn(&drawn), "submitted");
        assert!(!is_drawn(&untouched), "no pass drew it");
    }
}
