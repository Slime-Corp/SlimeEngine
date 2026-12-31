//! Recording the passes of a submission.

use std::collections::VecDeque;
use std::sync::Arc;

use ash::vk;

use super::descriptors::{Bound, Group};
use super::device::{Device, c_string, lock};
use super::pipeline::Pipeline;
use super::timer::Pair;
use super::window::Loan;
use super::{Buffer, Image, Vulkan};
use crate::bound::MOST_GROUPS;
use crate::native::states::{Access, Use};
use crate::native::submissions::{Alone, Lost, Number, Recording};
use crate::native::writes::Command;
use crate::render_target::TextureFormat;

/// The memory of the commands of one submission, recorded by one thread at a time.
#[derive(Clone, Copy, Debug)]
pub(super) struct Recorder {
    pool: vk::CommandPool,
    /// What comes before the passes: the writes, and the barriers of the images' first uses.
    pub(super) first: vk::CommandBuffer,
    /// The passes and the copies, as they are recorded.
    pub(super) then: vk::CommandBuffer,
}

/// The recorders, each used again once its submission has ended.
#[derive(Debug, Default)]
pub(super) struct Recorders {
    /// Those of the submissions sent, about in their order.
    sent: VecDeque<(Number, Recorder)>,
    free: Vec<Recorder>,
}

/// The free recorders kept: more than a program uses at once, less than a burst leaves.
const KEPT: usize = 8;

impl Recorders {
    /// Takes back a recorder whose submission is `sent`, or was not: nothing then waits for it.
    pub(super) fn sent(&mut self, recorder: Recorder, sent: Option<Number>) {
        match sent {
            Some(number) => self.sent.push_back((number, recorder)),
            None => self.free.push(recorder),
        }
    }

    /// Destroys them all, with the device, whose work is over.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn destroy(&mut self, device: &Device) {
        let sent = self.sent.drain(..).map(|(_, recorder)| recorder);
        for recorder in sent.chain(self.free.drain(..)) {
            // SAFETY: the GPU runs none of its commands any more, and nobody records there.
            unsafe { device.raw.destroy_command_pool(recorder.pool, None) };
        }
    }
}

impl Recorder {
    /// Records `commands`, which come before all others of the submission.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn open_with(
        &self,
        device: &Device,
        commands: &[Command<Vulkan>],
    ) -> Result<(), vk::Result> {
        // SAFETY: the recorder is this thread's until it is sent, and its commands were reset.
        unsafe { device.raw.begin_command_buffer(self.first, &ONCE) }?;
        device.begin_group(self.first, "writes and barriers");
        for command in commands {
            device.command(self.first, command);
        }
        device.end_group(self.first);
        // SAFETY: begun just above.
        unsafe { device.raw.end_command_buffer(self.first) }
    }
}

/// Commands recorded again before each submission.
const ONCE: vk::CommandBufferBeginInfo<'static> = vk::CommandBufferBeginInfo {
    flags: vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT,
    ..DEFAULT_BEGIN
};
const DEFAULT_BEGIN: vk::CommandBufferBeginInfo<'static> = vk::CommandBufferBeginInfo {
    s_type: vk::StructureType::COMMAND_BUFFER_BEGIN_INFO,
    p_next: std::ptr::null(),
    flags: vk::CommandBufferUsageFlags::empty(),
    p_inheritance_info: std::ptr::null(),
    _marker: std::marker::PhantomData,
};

impl Device {
    /// A recorder that this thread alone uses, empty.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is, or if none can be made, which gives it up: nothing can be submitted.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn recorder(&self) -> Result<Recorder, Lost> {
        let (used, over) = {
            let mut recorders = lock(&self.recorders);
            // Under the lock: a submission that fails loses the device, then gives its recorder back, though
            // the GPU may still run it.
            if self.is_lost() {
                return Err(Lost);
            }
            let has_ended = |&mut (number, _): &mut (Number, Recorder)| {
                self.submissions.has_ended(number) == Ok(true)
            };
            while let Some((_, recorder)) = recorders.sent.pop_front_if(has_ended) {
                recorders.free.push(recorder);
            }
            let used = recorders.free.pop();
            let kept = recorders.free.len().min(KEPT);
            (used, recorders.free.split_off(kept))
        };
        for recorder in over {
            // SAFETY: its submission ended, and it was taken out: nobody else has it.
            unsafe { self.raw.destroy_command_pool(recorder.pool, None) };
        }
        let Some(recorder) = used else {
            return self.create_recorder();
        };
        // SAFETY: as above.
        let reset = unsafe {
            self.raw
                .reset_command_pool(recorder.pool, vk::CommandPoolResetFlags::empty())
        };
        if let Err(error) = reset {
            let lost = self.lost_by("recording commands", error);
            lock(&self.recorders).free.push(recorder);
            return Err(lost);
        }
        Ok(recorder)
    }

    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn create_recorder(&self) -> Result<Recorder, Lost> {
        let failed = |error| self.lost_by("making room for commands", error);
        let info = vk::CommandPoolCreateInfo::default()
            .queue_family_index(self.queue_family)
            .flags(vk::CommandPoolCreateFlags::TRANSIENT);
        // SAFETY: the family is that of the device's queue.
        let pool = unsafe { self.raw.create_command_pool(&info, None) }.map_err(failed)?;
        let info = vk::CommandBufferAllocateInfo::default()
            .command_pool(pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(2);
        // SAFETY: the pool was just made.
        match unsafe { self.raw.allocate_command_buffers(&info) } {
            Ok(buffers) => Ok(Recorder {
                pool,
                first: buffers[0],
                then: buffers[1],
            }),
            Err(error) => {
                // SAFETY: nothing was recorded there.
                unsafe { self.raw.destroy_command_pool(pool, None) };
                Err(failed(error))
            }
        }
    }

    /// Opens a group of commands named `label`, which captures show.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn begin_group(&self, into: vk::CommandBuffer, label: &str) {
        if let Some(names) = &self.names {
            let label = c_string(label);
            let info = vk::DebugUtilsLabelEXT::default().label_name(&label);
            // SAFETY: `into` is being recorded, by this thread alone.
            unsafe { names.cmd_begin_debug_utils_label(into, &info) };
        }
    }

    /// Closes the last group opened.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn end_group(&self, into: vk::CommandBuffer) {
        if let Some(names) = &self.names {
            // SAFETY: as above; each caller opened one there, in the same pass or out of any.
            unsafe { names.cmd_end_debug_utils_label(into) };
        }
    }

    /// Begins a pass that draws into `drawn`, whole.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn begin_drawing(&self, into: vk::CommandBuffer, drawn: &Drawn) {
        let attachment = |image: Image, clear: Option<vk::ClearValue>| {
            vk::RenderingAttachmentInfo::default()
                .image_view(image.view)
                .image_layout(image.layout(Access::Drawn))
                .load_op(if clear.is_some() {
                    vk::AttachmentLoadOp::CLEAR
                } else {
                    vk::AttachmentLoadOp::LOAD
                })
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(clear.unwrap_or_default())
        };
        let colors: Vec<_> = (drawn.color.iter())
            .map(
                |&Color {
                     image,
                     clear,
                     resolve,
                 }| {
                    let color = |float32: [f32; 4]| {
                        if image.color.is_some_and(TextureFormat::is_integer) {
                            let uint32 = float32.map(|value| value as u32);
                            vk::ClearColorValue { uint32 }
                        } else {
                            vk::ClearColorValue { float32 }
                        }
                    };
                    let value = clear.map(|clear| vk::ClearValue {
                        color: color(clear),
                    });
                    let color = attachment(image, value);
                    match resolve {
                        None => color,
                        // As the pass ends, among the writes of its colors, for which `States` makes it ready.
                        Some(resolve) => color
                            .resolve_mode(vk::ResolveModeFlags::AVERAGE)
                            .resolve_image_view(resolve.view)
                            .resolve_image_layout(resolve.layout(Access::Drawn)),
                    }
                },
            )
            .collect();
        let depth = drawn.depth.map(|(image, clear)| {
            // The farthest, since depths are reversed.
            attachment(image, clear.then(vk::ClearValue::default))
        });
        let mut info = vk::RenderingInfo::default()
            .render_area(vk::Rect2D {
                offset: vk::Offset2D::default(),
                extent: drawn.size(),
            })
            .layer_count(1)
            .color_attachments(&colors);
        if let Some(depth) = &depth {
            info = info.depth_attachment(depth);
        }
        // SAFETY: `into` is being recorded, outside of any other pass; the images, of one size, live until
        // its submission ends, and are ready to be drawn into, as `States` makes them.
        unsafe { self.raw.cmd_begin_rendering(into, &info) };
    }
}

/// What a pass draws into, and what it clears each to: what it held is kept otherwise.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Drawn {
    pub(crate) color: Option<Color>,
    /// Cleared to the farthest.
    pub(crate) depth: Option<(Image, bool)>,
}

/// The color that a pass draws into.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Color {
    pub(crate) image: Image,
    /// The red, the green, the blue and the alpha, made integers for an image of integers.
    pub(crate) clear: Option<[f32; 4]>,
    /// What takes, as the pass ends, the average of the samples of each pixel of `image`, which has several:
    /// of its size and its format, and of one sample.
    pub(crate) resolve: Option<Image>,
}

impl Drawn {
    /// A pass that fills `image` with zeros.
    pub(super) fn zeroed(image: Image) -> Self {
        if image.is_depth() {
            Self {
                color: None,
                depth: Some((image, true)),
            }
        } else {
            Self {
                color: Some(Color {
                    image,
                    clear: Some([0.0; 4]),
                    resolve: None,
                }),
                depth: None,
            }
        }
    }

    fn size(&self) -> vk::Extent2D {
        let color = self.color.map(|color| color.image);
        let image = color.or(self.depth.map(|(image, _)| image));
        let image = image.expect("a pass draws into something");
        vk::Extent2D {
            width: image.width,
            height: image.height,
        }
    }

    /// How the pass uses them.
    fn uses(&self) -> impl Iterator<Item = Use<Image>> {
        let color = self.color.map(|color| (color.image, color.clear.is_some()));
        let resolved = self.color.and_then(|color| color.resolve);
        (color.into_iter())
            .chain(self.depth)
            .chain(resolved.map(|image| (image, true)))
            .map(|(image, replaces)| Use {
                image,
                access: Access::Drawn,
                replaces,
            })
    }
}

/// The commands of one submission, while they are recorded. Dropped before [`finish`](Self::finish), as by
/// a panic, they leave no trace.
#[derive(Debug)]
pub(crate) struct Commands<'a> {
    pub(super) device: &'a Arc<Device>,
    recorder: Recorder,
    /// There until they are submitted.
    recording: Option<Recording<'a, Vulkan>>,
    /// The windows' images that they use, which live until this goes.
    loans: Vec<Arc<Loan>>,
}

impl<'a> Commands<'a> {
    /// Begins to record commands, named `label` in captures.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is, or if there is no room to record them, which gives it up.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(crate) fn begin(device: &'a Arc<Device>, label: &str) -> Result<Self, Lost> {
        // First: what the caller holds is not destroyed from now on.
        let recording = Some(device.submissions.record());
        let recorder = device.recorder()?;
        let commands = Self {
            device,
            recorder,
            recording,
            loans: Vec::new(),
        };
        // SAFETY: the recorder is this thread's until it is sent, and its commands were reset.
        unsafe { device.raw.begin_command_buffer(recorder.then, &ONCE) }
            .map_err(|error| device.lost_by("recording commands", error))?;
        device.begin_group(recorder.then, label);
        Ok(commands)
    }

    /// Records what `uses` need before what follows them, and gives where to record this.
    ///
    /// # Panics
    ///
    /// If an image is that of a window, which took it back.
    pub(super) fn uses(&mut self, uses: &[Use<Image>]) -> vk::CommandBuffer {
        for image in uses.iter().map(|used| used.image) {
            if image.is_lent() && self.loans.iter().all(|loan| loan.image != image) {
                self.loans.push(self.device.loan(image));
            }
        }
        let recording = self.recording.as_mut().expect("not submitted yet");
        let barriers = recording.uses(uses);
        self.device.barrier(self.recorder.then, &barriers, None);
        self.recorder.then
    }

    /// Begins a pass named `label` that draws into `drawn`, and whose shaders read `read`, timed by
    /// `timed` if it is given.
    pub(crate) fn pass(
        &mut self,
        label: &str,
        drawn: &Drawn,
        read: impl Iterator<Item = Image>,
        timed: Option<Pair>,
    ) -> Pass<'_> {
        let read = read.map(|image| Use {
            image,
            access: Access::Read,
            replaces: false,
        });
        let uses: Vec<_> = drawn.uses().chain(read).collect();
        let device = self.device;
        device.begin_group(self.recorder.then, label);
        let into = self.uses(&uses);
        if let Some(pair) = timed {
            device.start_time(into, pair);
        }
        device.begin_drawing(into, drawn);
        let pass = Pass {
            device,
            into,
            timed,
            layouts: Default::default(),
            reads: Default::default(),
            layout: vk::PipelineLayout::null(),
            bound: Default::default(),
        };
        let vk::Extent2D { width, height } = drawn.size();
        pass.set_viewport(0, 0, width, height);
        pass
    }

    /// Submits them, and leaves the windows' images that they use ready to be shown.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is, or is by this.
    ///
    /// # Panics
    ///
    /// If a window took one of these images back meanwhile: nothing is submitted.
    pub(crate) fn finish(self) -> Result<Number, Lost> {
        self.ready()?.send()
    }

    /// Ends them, and waits to be alone in the queue: what follows can only send them. Until then nothing of
    /// them was submitted, nor will be if this fails.
    ///
    /// # Errors
    ///
    /// As [`finish`](Self::finish).
    ///
    /// # Panics
    ///
    /// As [`finish`](Self::finish).
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn ready(mut self) -> Result<Ready<'a>, Lost> {
        let (device, recorder) = (self.device, self.recorder);
        // At each submission: nothing says which is the last of a frame.
        let shown: Vec<_> = self.loans.iter().map(|loan| loan.image.shown()).collect();
        self.uses(&shown);
        device.end_group(recorder.then);
        // SAFETY: begun by `begin`, and every pass was ended by its drop.
        unsafe { device.raw.end_command_buffer(recorder.then) }
            .map_err(|error| device.lost_by("recording commands", error))?;
        let alone = device.submissions.alone();
        for loan in &self.loans {
            loan.expect_held(&alone);
        }
        Ok(Ready {
            alone,
            commands: self,
        })
    }
}

/// The commands of a submission, all recorded, by the thread that is alone in the queue.
#[derive(Debug)]
pub(super) struct Ready<'a> {
    // First: the queue is free again before the recorder is given back.
    alone: Alone<'a>,
    commands: Commands<'a>,
}

impl Ready<'_> {
    /// Submits them.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is, or is by this.
    pub(super) fn send(self) -> Result<Number, Lost> {
        let Self {
            alone,
            mut commands,
        } = self;
        let recording = commands.recording.take().expect("submitted once, here");
        let Commands {
            device, recorder, ..
        } = commands;
        device.send(alone, recording, recorder, Some(&commands.loans))
    }
}

impl Drop for Commands<'_> {
    fn drop(&mut self) {
        if self.recording.is_some() {
            // Nothing of it was sent: it can serve at once.
            lock(&self.device.recorders).sent(self.recorder, None);
        }
    }
}

/// A pass while it is recorded, which ends as it is dropped.
#[derive(Debug)]
pub(crate) struct Pass<'a> {
    device: &'a Device,
    into: vk::CommandBuffer,
    timed: Option<Pair>,
    /// The layouts of the groups that the last pipeline set reads, and what holds them together.
    layouts: [vk::DescriptorSetLayout; MOST_GROUPS],
    /// Whether each of those has bindings.
    reads: [bool; MOST_GROUPS],
    layout: vk::PipelineLayout,
    /// The groups set, which are bound at the next draw: how Vulkan binds one depends on the pipeline.
    bound: [Bound; MOST_GROUPS],
}

#[expect(unsafe_code, reason = "calls of Vulkan's")]
impl Pass<'_> {
    pub(crate) fn set_pipeline(&mut self, pipeline: &Pipeline) {
        // SAFETY: here and in what follows, `into` is being recorded, by this thread alone, within the
        // pass that this began; what is set belongs to the device, fits the pass, as the caller checked,
        // and lives until the submission ends.
        unsafe {
            self.device.raw.cmd_bind_pipeline(
                self.into,
                vk::PipelineBindPoint::GRAPHICS,
                pipeline.raw,
            );
        }
        // Groups stay bound up to the first whose layout differs.
        let both = self.layouts.iter().zip(&pipeline.set_layouts);
        let kept = both.take_while(|(last, next)| last == next).count();
        for bound in &mut self.bound[kept..] {
            bound.waits = true;
        }
        self.layouts = pipeline.set_layouts;
        self.reads = pipeline.reads;
        self.layout = pipeline.layout;
    }

    /// Sets `group` at `index`, below [`MOST_GROUPS`], with its `offsets`.
    pub(crate) fn set_group(&mut self, index: u32, group: &Group, offsets: &[u32]) {
        self.bound[index as usize].set(group, offsets);
    }

    /// Draws into the rectangle of `width` × `height` pixels from (`x`, `y`) alone.
    pub(crate) fn set_viewport(&self, x: u32, y: u32, width: u32, height: u32) {
        // From its bottom up: `y` goes up in the shaders' clip space, and down in Vulkan's.
        let viewport = vk::Viewport {
            x: x as f32,
            y: (y + height) as f32,
            width: width as f32,
            height: -(height as f32),
            min_depth: 0.0,
            max_depth: 1.0,
        };
        let offset = |start: u32| i32::try_from(start).expect("within an image");
        let scissor = vk::Rect2D {
            offset: vk::Offset2D {
                x: offset(x),
                y: offset(y),
            },
            extent: vk::Extent2D { width, height },
        };
        // SAFETY: as above; the rectangle is not empty, and within what the pass draws into.
        unsafe {
            self.device.raw.cmd_set_viewport(self.into, 0, &[viewport]);
            self.device.raw.cmd_set_scissor(self.into, 0, &[scissor]);
        }
    }

    pub(crate) fn set_vertices(&self, buffer: &Buffer) {
        // SAFETY: as above.
        unsafe {
            self.device
                .raw
                .cmd_bind_vertex_buffers(self.into, 0, &[buffer.raw], &[0]);
        }
    }

    pub(crate) fn set_indices(&self, buffer: &Buffer) {
        // SAFETY: as above.
        unsafe {
            self.device
                .raw
                .cmd_bind_index_buffer(self.into, buffer.raw, 0, vk::IndexType::UINT32);
        }
    }

    pub(crate) fn draw(&mut self, vertices: std::ops::Range<u32>) {
        self.bind_groups();
        let count = vertices.end - vertices.start;
        // SAFETY: as above; all that the pipeline reads is set, as the caller checked.
        unsafe {
            self.device
                .raw
                .cmd_draw(self.into, count, 1, vertices.start, 0);
        }
    }

    pub(crate) fn draw_indexed(
        &mut self,
        indices: std::ops::Range<u32>,
        base_vertex: i32,
        instances: std::ops::Range<u32>,
    ) {
        self.bind_groups();
        // SAFETY: as above; the indices are within the buffer, and a vertex out of its own reads as
        // zeros, by `robustBufferAccess2`.
        unsafe {
            self.device.raw.cmd_draw_indexed(
                self.into,
                indices.end - indices.start,
                instances.end - instances.start,
                indices.start,
                base_vertex,
                instances.start,
            );
        }
    }

    pub(crate) fn begin_group(&self, label: &str) {
        self.device.begin_group(self.into, label);
    }

    /// Closes the last group begun.
    pub(crate) fn end_group(&self) {
        self.device.end_group(self.into);
    }

    /// Binds the groups set since the last draw, or let go by the last pipeline, that this one reads.
    fn bind_groups(&mut self) {
        for (index, (bound, read)) in self.bound.iter_mut().zip(self.reads).enumerate() {
            if !read {
                // What is set there waits for another pipeline: it is of no layout of this one's, which may
                // have one without bindings to keep the numbers of those after.
                continue;
            }
            let Some(group) = bound.group.filter(|_| bound.waits) else {
                continue;
            };
            bound.waits = false;
            // SAFETY: as above; the group is of the layout that the pipeline has at that place, or of one
            // of the same bindings, and its offsets are within its buffers, as the caller checked.
            unsafe {
                self.device.raw.cmd_bind_descriptor_sets(
                    self.into,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.layout,
                    index as u32,
                    &[group],
                    &bound.offsets,
                );
            }
        }
    }
}

impl Drop for Pass<'_> {
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn drop(&mut self) {
        // SAFETY: begun by `Commands::pass`, and ended once, here.
        unsafe { self.device.raw.cmd_end_rendering(self.into) };
        if let Some(pair) = self.timed {
            self.device.end_time(self.into, pair);
        }
        self.device.end_group(self.into);
    }
}
