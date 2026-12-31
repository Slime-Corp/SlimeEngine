//! Render passes: drawing into a render target.

use std::marker::PhantomData;
use std::ops::Range;
use std::sync::Arc;

use crate::backed::Backed;
use crate::bind_group::BindGroup;
use crate::bound::Bound;
use crate::depth_target::DepthTarget;
use crate::gpu::{Gpu, GpuId};
use crate::index_buffer::IndexBuffer;
use crate::native::own;
use crate::pass_use::{ImageId, PassUse};
use crate::pipeline::RenderPipeline;
use crate::pipeline_facts::Attachments;
use crate::queue::TargetState;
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

    /// Checks that its images and its timer belong to the device `gpu`, as [`GpuId::owns`] says, and
    /// that a pass can draw into its targets together.
    ///
    /// # Panics
    ///
    /// If not, as [`Commands::render`] says.
    #[track_caller]
    fn check(&self, gpu: GpuId) {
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
            used.check(gpu);
        }
        if let Some(timer) = self.timer {
            gpu.owns(timer.gpu, "a timer");
        }
        let color = self.color();
        let (target, pass) = (color.target, color.target.label());
        target.state.expect_held();
        only_drawn_into(self.uses, target.id, target.label(), pass);
        if let Some(depth) = self.depth {
            only_drawn_into(self.uses, depth.id, &depth.label, pass);
            assert!(
                (depth.width(), depth.height()) == (target.width(), target.height()),
                "depth target `{}` is {}x{} but render target `{pass}` is {}x{}",
                depth.label,
                depth.width(),
                depth.height(),
                target.width(),
                target.height()
            );
            assert!(
                depth.multisampled == target.is_multisampled(),
                "depth target `{}` and render target `{pass}` differ in their samples per pixel: \
                 one of them is multisampled",
                depth.label
            );
        }
        if let Some(resolve) = color.resolve {
            resolve.state.expect_held();
            only_drawn_into(self.uses, resolve.id, resolve.label(), pass);
            assert!(
                target.is_multisampled(),
                "render target `{pass}` has one sample per pixel: there is nothing to resolve into \
                 `{}`",
                resolve.label()
            );
            assert!(
                !resolve.is_multisampled(),
                "render target `{pass}` is resolved into `{}`, which is multisampled too",
                resolve.label()
            );
            let shape = |target: &RenderTarget| (target.width(), target.height(), target.format());
            assert!(
                shape(resolve) == shape(target),
                "render target `{pass}` is {}x{} of {:?}, but it is resolved into `{}`, {}x{} of \
                 {:?}",
                target.width(),
                target.height(),
                target.format(),
                resolve.label(),
                resolve.width(),
                resolve.height(),
                resolve.format()
            );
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

    /// Checks that its images and its timer belong to the device `gpu`, and that it does not declare
    /// that it samples its depth target.
    ///
    /// # Panics
    ///
    /// If not, as [`Commands::render_depth`] says.
    #[track_caller]
    fn check(&self, gpu: GpuId) {
        gpu.owns(self.depth.gpu, "a depth target");
        for used in self.uses {
            used.check(gpu);
        }
        if let Some(timer) = self.timer {
            gpu.owns(timer.gpu, "a timer");
        }
        let depth = self.depth;
        only_drawn_into(self.uses, depth.id, &depth.label, &depth.label);
    }
}

/// Checks that `uses`, what the pass named `pass` samples, leaves out `image`, labelled `label`,
/// which it draws into.
///
/// # Panics
///
/// If it is there: a pass cannot sample what it draws into.
#[track_caller]
fn only_drawn_into(uses: &[PassUse<'_>], image: ImageId, label: &str, pass: &str) {
    assert!(
        uses.iter().all(|used| used.image() != image),
        "the pass `{pass}` declares that it samples `{label}`, which it draws into"
    );
}

/// The drawing commands of one render pass, recorded inside [`Gpu::render`], [`Gpu::render_depth`],
/// [`Commands::render`] or [`Commands::render_depth`]. The lifetime is the closure's: a pass cannot
/// be kept beyond it.
#[derive(Debug)]
pub struct RenderPass<'a> {
    /// The device whose commands record it.
    gpu: GpuId,
    pass: Backed<wgpu::RenderPass<'static>, own::Pass<'a>>,
    /// Its name, that of its target.
    label: &'a str,
    /// The images that it declares, which the groups it binds may hold.
    uses: &'a [PassUse<'a>],
    limits: &'a wgpu::Limits,
    /// What it draws into, and its size in pixels.
    attachments: Attachments,
    size: (u32, u32),
    /// What its next draws use.
    bound: Bound,
    closure: PhantomData<&'a mut ()>,
}

impl RenderPass<'_> {
    /// Uses `pipeline` for the next draws.
    ///
    /// # Panics
    ///
    /// If `pipeline` belongs to another `Gpu` than the pass's, or draws into something else than
    /// the pass: a render target of another format, or none; another number of samples per pixel; a
    /// depth target where the pass has none, or the reverse.
    #[track_caller]
    pub fn set_pipeline(&mut self, pipeline: &RenderPipeline) {
        self.gpu.owns(pipeline.gpu, "a pipeline");
        let wanted = pipeline.facts.attachments;
        assert!(
            wanted == self.attachments,
            "the pass `{}` sets the pipeline `{}`, which draws into {wanted}, where the pass has {}",
            self.label,
            pipeline.facts.label,
            self.attachments
        );
        self.bound.set_pipeline(&pipeline.facts);
        match &mut self.pass {
            Backed::Wgpu(pass) => pass.set_pipeline(pipeline.pipeline.wgpu()),
            Backed::Own(pass) => pass.set_pipeline(pipeline.pipeline.own()),
        }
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
    /// [`DepthPassDescriptor::uses`]); if the device has no group `index`; or if `offsets` are not
    /// as many as the group's bindings with a dynamic offset, or one of them is not a multiple of
    /// the alignment or takes its range beyond the buffer.
    #[track_caller]
    pub fn set_bind_group(&mut self, index: u32, group: &BindGroup, offsets: &[u32]) {
        self.gpu.owns(group.gpu, "a bind group");
        group.facts.declared_in(self.uses, self.label);
        let alignment = self.limits.min_uniform_buffer_offset_alignment;
        group.facts.takes_offsets(offsets, alignment, self.label);
        self.bound
            .set_group(index, &group.facts, self.limits, self.label);
        match &mut self.pass {
            Backed::Wgpu(pass) => pass.set_bind_group(index, group.group.wgpu(), offsets),
            Backed::Own(pass) => pass.set_group(index, group.group.own(), offsets),
        }
    }

    /// Draws the next draws into part of the pass's targets only: the rectangle of `width` ×
    /// `height` pixels whose top left corner is the pixel (`x`, `y`). Clip space's −1 to 1 spans
    /// the rectangle, as it spans the whole target until this is called, and nothing is drawn
    /// outside it: one pass can draw several views side by side into one target, such as the
    /// tiles of a shadow atlas. Depth keeps its range, 0 to 1.
    ///
    /// # Panics
    ///
    /// If the rectangle is empty or reaches beyond the pass's targets.
    #[track_caller]
    pub fn set_viewport(&mut self, x: u32, y: u32, width: u32, height: u32) {
        let within = |start: u32, length: u32, whole: u32| {
            length > 0 && start.checked_add(length).is_some_and(|end| end <= whole)
        };
        assert!(
            within(x, width, self.size.0) && within(y, height, self.size.1),
            "the pass `{}` draws into {width}x{height} pixels from ({x}, {y}), which is empty or \
             beyond its targets, of {}x{}",
            self.label,
            self.size.0,
            self.size.1
        );
        match &mut self.pass {
            Backed::Wgpu(pass) => {
                pass.set_viewport(x as f32, y as f32, width as f32, height as f32, 0.0, 1.0);
                pass.set_scissor_rect(x, y, width, height);
            }
            Backed::Own(pass) => pass.set_viewport(x, y, width, height),
        }
    }

    /// Reads the vertices of the next draws from `buffer`, at the pipeline's vertex buffer `slot`:
    /// 0, since a pipeline reads one at most.
    ///
    /// # Panics
    ///
    /// If `buffer` belongs to another `Gpu` than the pass's, or `slot` is not 0.
    #[track_caller]
    pub fn set_vertex_buffer(&mut self, slot: u32, buffer: &VertexBuffer) {
        self.gpu.owns(buffer.gpu, "a vertex buffer");
        assert!(
            slot == 0,
            "the pass `{}` sets the vertex buffer `{}` at the slot {slot}, where a pipeline reads \
             one vertex buffer, at the slot 0",
            self.label,
            buffer.label
        );
        self.bound.set_vertices(&buffer.label, buffer.size);
        match &mut self.pass {
            Backed::Wgpu(pass) => pass.set_vertex_buffer(slot, buffer.buffer.wgpu().slice(..)),
            Backed::Own(pass) => pass.set_vertices(buffer.buffer.own()),
        }
    }

    /// Reads the indices of the next indexed draws from `buffer`.
    ///
    /// # Panics
    ///
    /// If `buffer` belongs to another `Gpu` than the pass's.
    #[track_caller]
    pub fn set_index_buffer(&mut self, buffer: &IndexBuffer) {
        self.gpu.owns(buffer.gpu, "an index buffer");
        self.bound.set_indices(&buffer.label, buffer.count());
        match &mut self.pass {
            Backed::Wgpu(pass) => {
                pass.set_index_buffer(buffer.buffer.wgpu().slice(..), wgpu::IndexFormat::Uint32)
            }
            Backed::Own(pass) => pass.set_indices(buffer.buffer.own()),
        }
    }

    /// Draws the vertices of the range `vertices`, three by three as triangles. A pipeline
    /// without a vertex layout reads no vertex buffer: its vertex shader gets each index of the
    /// range as `@builtin(vertex_index)`.
    ///
    /// # Panics
    ///
    /// If something that the draw needs is not set: a pipeline; at each `@group` number where it
    /// has a layout with bindings, a group of its layout there, or of one of the same bindings; a vertex buffer, for a
    /// pipeline with a vertex layout. If `vertices` ends before it starts, or beyond the vertices
    /// that the buffer holds whole.
    #[track_caller]
    pub fn draw(&mut self, vertices: Range<u32>) {
        self.bound.check_draw(&vertices, self.label);
        match &mut self.pass {
            Backed::Wgpu(pass) => pass.draw(vertices, 0..1),
            Backed::Own(pass) => pass.draw(vertices),
        }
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
    /// If something that the draw needs is not set, as [`RenderPass::draw`] says, or no index
    /// buffer is. If a range ends before it starts, or `indices` ends beyond the index buffer. An
    /// index that names a vertex beyond the vertex buffer is not checked; the GPU reads zeros or
    /// nothing there.
    #[track_caller]
    pub fn draw_indexed(&mut self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>) {
        self.bound
            .check_indexed_draw(&indices, &instances, self.label);
        match &mut self.pass {
            Backed::Wgpu(pass) => pass.draw_indexed(indices, base_vertex, instances),
            Backed::Own(pass) => pass.draw_indexed(indices, base_vertex, instances),
        }
    }

    /// Groups the commands that `record` gives under `label`, for GPU capture tools such as
    /// RenderDoc, which show the group as a named section of the pass. Groups can be nested. On
    /// Vulkan, they reach the driver only when wgpu's debug labels are on: in debug builds, or with
    /// `WGPU_DEBUG=1`. On Direct3D 12, they do in every build, unless `WGPU_DISCARD_HAL_LABELS=1`
    /// is set. A group whose `record` panics is closed as the others are.
    pub fn debug_group(&mut self, label: &str, record: impl FnOnce(&mut Self)) {
        /// Closes the group once `record` returns, or panics.
        struct Open<'p, 'a>(&'p mut RenderPass<'a>);
        impl Drop for Open<'_, '_> {
            fn drop(&mut self) {
                match &mut self.0.pass {
                    Backed::Wgpu(pass) => pass.pop_debug_group(),
                    Backed::Own(pass) => pass.end_group(),
                }
            }
        }
        match &mut self.pass {
            Backed::Wgpu(pass) => pass.push_debug_group(label),
            Backed::Own(pass) => pass.begin_group(label),
        }
        let open = Open(self);
        record(open.0);
    }
}

/// Render passes recorded one after another into one command encoder, which [`Gpu::submit`]
/// submits to the GPU at once: the passes of a frame, for example. The GPU runs them in the order
/// they were recorded, each seeing what the passes before it drew. `submit` lends them to its
/// closure only, so that every pass recorded is submitted.
pub struct Commands<'a> {
    /// The device that records and submits them, and what it allows.
    gpu: GpuId,
    limits: Arc<wgpu::Limits>,
    recorder: Backed<wgpu::CommandEncoder, own::Commands<'a>>,
    /// One entry per timer that the passes name: the passes it times, read back once submitted.
    timed: Vec<TimedSubmission>,
    /// The render targets drawn into, which their submission takes.
    drawn: Vec<Arc<TargetState>>,
}

impl std::fmt::Debug for Commands<'_> {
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
    /// On a lost device ([`Gpu::check`]) nothing is drawn, and the engine's own backend does not call
    /// `record`.
    ///
    /// # Panics
    ///
    /// As [`Commands::render`], [`Commands::render_depth`] and the methods of [`RenderPass`] say, at
    /// the call that is wrong. And if a pass draws into the image of a window that takes it back,
    /// on another thread, before the commands are submitted.
    pub fn submit(&self, label: &str, record: impl FnOnce(&mut Commands<'_>)) {
        let recorder = match &self.way {
            Backed::Wgpu(wgpu) => Backed::Wgpu(
                wgpu.device
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) }),
            ),
            Backed::Own(device) => match own::Commands::begin(device, label) {
                Ok(commands) => Backed::Own(commands),
                Err(own::Lost) => return device.collect(),
            },
        };
        let mut commands = Commands {
            gpu: self.id,
            limits: Arc::clone(&self.limits),
            recorder,
            timed: Vec::new(),
            drawn: Vec::new(),
        };
        record(&mut commands);
        let Commands {
            recorder,
            timed,
            drawn,
            ..
        } = commands;
        match recorder {
            Backed::Wgpu(mut encoder) => {
                for timer in &timed {
                    timer.resolve(&mut encoder);
                }
                // Finishing the encoder is where wgpu validates and encodes every command recorded, work
                // that grows with the draws: it stays out of the span, which times the submission.
                let commands = encoder.finish();
                {
                    let _span = tracing::trace_span!("submit").entered();
                    self.queue().submit([commands], &drawn);
                }
                // A readback can be mapped only once the commands that write it are submitted.
                for pass in timed {
                    pass.map();
                }
            }
            Backed::Own(commands) => {
                let sent = {
                    let _span = tracing::trace_span!("submit").entered();
                    commands.finish()
                };
                if let Ok(number) = sent {
                    for pass in timed {
                        pass.sent(number);
                    }
                }
                self.way.own().collect();
            }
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
        descriptor.check(self.id);
        self.submit(descriptor.color().target.label(), |commands| {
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
        descriptor.check(self.id);
        self.submit(&descriptor.depth.label, |commands| {
            commands.render_depth(descriptor, record);
        });
    }
}

impl Commands<'_> {
    /// Records one render pass as `descriptor` says: clears or keeps the target, lets `record` draw
    /// into it, then resolves it if it is to be ([`ColorTarget::resolve`]). The pass and its
    /// commands are named after the target in capture tools.
    ///
    /// # Panics
    ///
    /// If `descriptor` does not have one render target exactly; if its depth target has another size
    /// or another number of samples per pixel than that one; if its `resolve` target has another
    /// size or format than the target, is multisampled, or is given for a target of one sample. If
    /// `descriptor` declares as used the render target, the depth target or the `resolve` target,
    /// since a pass cannot sample what it draws into, or the image of a window, which no shader
    /// reads. If one of those it draws into is the image of a window that has taken it back ([`SurfaceFrame::present`](crate::SurfaceFrame::present)). If `record`
    /// makes a call that a pass refuses, as the methods of [`RenderPass`] say. These are bugs in the
    /// caller.
    ///
    /// If an image or the timer of `descriptor` belongs to another `Gpu` than the commands'.
    #[track_caller]
    pub fn render(
        &mut self,
        descriptor: &RenderPassDescriptor<'_>,
        record: impl FnOnce(&mut RenderPass<'_>),
    ) {
        descriptor.check(self.gpu);
        let &ColorTarget {
            target,
            clear,
            resolve,
        } = descriptor.color();
        // Before `record` runs, so that the submission takes them even if it panics and the caller
        // goes on.
        self.drawn.push(Arc::clone(&target.state));
        if let Some(resolve) = resolve {
            self.drawn.push(Arc::clone(&resolve.state));
        }
        let attachments = Attachments {
            color: Some(target.format()),
            depth: descriptor.depth.is_some(),
            multisampled: target.is_multisampled(),
        };
        self.run_pass(
            target.label(),
            (attachments, (target.width(), target.height())),
            (
                Some(descriptor.color()),
                descriptor.depth.map(|depth| (depth, clear.is_some())),
            ),
            descriptor.uses,
            descriptor.timer,
            record,
        );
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
    /// If `descriptor` declares `descriptor.depth` as used, since a pass cannot sample what it draws
    /// into, or `record` makes a call that a pass refuses, as the methods of [`RenderPass`] say: it
    /// takes only pipelines that have a depth test and no target format. These are bugs in the
    /// caller.
    ///
    /// If an image or the timer of `descriptor` belongs to another `Gpu` than the commands'.
    #[track_caller]
    pub fn render_depth(
        &mut self,
        descriptor: &DepthPassDescriptor<'_>,
        record: impl FnOnce(&mut RenderPass<'_>),
    ) {
        descriptor.check(self.gpu);
        let target = descriptor.depth;
        let attachments = Attachments {
            color: None,
            depth: true,
            multisampled: target.multisampled,
        };
        self.run_pass(
            &target.label,
            (attachments, (target.width(), target.height())),
            (None, Some((target, true))),
            descriptor.uses,
            descriptor.timer,
            record,
        );
    }

    /// Records one render pass that draws into `color` and into `depth`, cleared if it says so, which
    /// `attachments` and `size` tell of, which declares `uses`, timed by `timer` when it has a free slot.
    fn run_pass(
        &mut self,
        label: &str,
        (attachments, size): (Attachments, (u32, u32)),
        (color, depth): (Option<&ColorTarget<'_>>, Option<(&DepthTarget, bool)>),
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
        let timed = timing.map(|index| &mut self.timed[index]);
        let pass = match &mut self.recorder {
            Backed::Wgpu(encoder) => {
                Backed::Wgpu(begin_by_wgpu(encoder, label, (color, depth), timed))
            }
            Backed::Own(commands) => {
                let drawn = own::Drawn {
                    color: color.map(|color| own::Color {
                        image: color.target.image.own().image,
                        clear: color
                            .clear
                            .map(|clear| [clear.r, clear.g, clear.b, clear.a]),
                        resolve: color.resolve.map(|resolve| resolve.image.own().image),
                    }),
                    depth: depth.map(|(depth, clear)| (depth.view.own().image, clear)),
                };
                let read = uses.iter().map(|used| match used {
                    PassUse::SampledTarget(target) => target.image.own().image,
                    PassUse::SampledDepth(depth) => depth.view.own().image,
                });
                let pair = timed.and_then(TimedSubmission::next_pair);
                Backed::Own(commands.pass(label, &drawn, read, pair))
            }
        };
        // The pass ends as this drops it, before anything else is recorded, which is what wgpu asks of a
        // pass freed from the encoder's lifetime.
        record(&mut RenderPass {
            gpu: self.gpu,
            pass,
            label,
            uses,
            limits: &self.limits,
            attachments,
            size,
            bound: Bound::default(),
            closure: PhantomData,
        });
    }
}

/// Begins a pass of wgpu's in `encoder`, as [`Commands::run_pass`] says.
fn begin_by_wgpu(
    encoder: &mut wgpu::CommandEncoder,
    label: &str,
    (color, depth): (Option<&ColorTarget<'_>>, Option<(&DepthTarget, bool)>),
    timed: Option<&mut TimedSubmission>,
) -> wgpu::RenderPass<'static> {
    // A pass without a render target has no color attachment at all, not one empty slot: wgpu compares
    // this list with the pipelines' targets exactly, and a depth-only pipeline has none.
    let color = color.map(|color| {
        Some(wgpu::RenderPassColorAttachment {
            view: &color.target.image.wgpu().view,
            depth_slice: None,
            resolve_target: color.resolve.map(|resolve| &resolve.image.wgpu().view),
            ops: wgpu::Operations {
                load: match color.clear {
                    Some(color) => wgpu::LoadOp::Clear(to_wgpu(color)),
                    None => wgpu::LoadOp::Load,
                },
                store: wgpu::StoreOp::Store,
            },
        })
    });
    let depth = depth.map(|(depth, clear)| wgpu::RenderPassDepthStencilAttachment {
        view: depth.view.wgpu(),
        depth_ops: Some(wgpu::Operations {
            load: if clear {
                wgpu::LoadOp::Clear(0.0)
            } else {
                wgpu::LoadOp::Load
            },
            store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
    });
    let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: color.as_slice(),
        depth_stencil_attachment: depth,
        timestamp_writes: timed.and_then(TimedSubmission::next_pass),
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.forget_lifetime()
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
    use crate::{GpuBackend, TextureFormat};

    #[test]
    fn a_target_counts_as_drawn_once_the_pass_that_draws_it_is_submitted() {
        // What `SurfaceFrame::present` relies on to give wgpu a submission when nothing drew.
        let gpu = Gpu::new_by(GpuBackend::Wgpu)
            .expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers");
        let drawn = gpu
            .create_render_target("drawn", 4, 4, TextureFormat::Rgba8UnormSrgb)
            .expect("the GPU has memory for it");
        let untouched = gpu
            .create_render_target("untouched", 4, 4, TextureFormat::Rgba8UnormSrgb)
            .expect("the GPU has memory for it");
        let is_drawn = |target: &RenderTarget| target.state.was_submitted();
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
