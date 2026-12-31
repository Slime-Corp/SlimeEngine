//! The device, what lives as long as it, and the order in which it receives its work.

use std::collections::HashMap;
use std::ffi::CString;
use std::mem::ManuallyDrop;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use ash::{ext, vk};

use super::adapter::{Adapter, Clock};
use super::commands::Recorders;
use super::descriptors::Descriptors;
use super::instance::{Instance, VALIDATION_ENV_VAR};
use super::memory::{Block, MemoryTypes};
use super::samplers::Samplers;
use super::{Image, Object, Vulkan};
use crate::error::GfxError;
use crate::gpu::{Loss, LossKind, check_floor};
use crate::native::Failure;
use crate::native::memory::{Allocation, Limits, Memory};
use crate::native::submissions::{
    Lost, Next, Number, Recording, Released, Sizes, Submissions, ended,
};

/// The format of the depth targets.
pub(super) const DEPTH_FORMAT: vk::Format = vk::Format::D32_SFLOAT;

/// The device of the engine's own Vulkan, which every object that it makes holds.
///
/// Its locks are held together in two ways alone, each for an instant: the chunks' under those of
/// [`Submissions`], as a write is filled; and those of [`Submissions`] under the recorders', to see which
/// have ended.
pub(crate) struct Device {
    pub(super) raw: ash::Device,
    /// Names objects and groups of commands, where the loader can.
    pub(super) names: Option<ext::debug_utils::Device>,
    queue: vk::Queue,
    /// Reaches the number of each submission as it ends.
    fence: vk::Semaphore,
    pub(super) submissions: Submissions<Vulkan>,
    pub(super) memory: Mutex<Memory<Block>>,
    pub(super) memory_types: MemoryTypes,
    /// The bytes of the largest buffer that the driver makes.
    pub(super) largest_buffer: u64,
    /// The memory of each chunk that the writes share.
    pub(super) chunks: Mutex<HashMap<vk::Buffer, Allocation<Block>>>,
    pub(super) recorders: Mutex<Recorders>,
    pub(super) descriptors: Mutex<Descriptors>,
    pub(super) samplers: Mutex<Samplers>,
    pub(crate) clock: Option<Clock>,
    /// Whether shaders sample textures of compressed blocks, the BC formats.
    pub(crate) samples_blocks: bool,
    /// What fills those with zeros, once there is one: destroyed with the device.
    pub(super) zeros: OnceLock<(vk::Buffer, Allocation<Block>)>,
    /// Shared with the [`Gpu`](crate::Gpu), which tells it.
    loss: Arc<OnceLock<Loss>>,
    /// Dropped last, by the device's own drop, unless its work cannot be waited for: both then stay.
    pub(super) instance: ManuallyDrop<Instance>,
}

/// What a [`Gpu`](crate::Gpu) says of the device that it opens.
pub(crate) struct Opened {
    pub(crate) device: Arc<Device>,
    pub(crate) name: String,
    pub(crate) software: bool,
    pub(crate) limits: wgpu::Limits,
}

impl std::fmt::Debug for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Device").finish_non_exhaustive()
    }
}

/// Takes a lock whose holder never leaves what it guards half changed: one poisoned is as good as whole.
pub(super) fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Device {
    /// Opens the best card of the machine, whose loss is told to `loss`, and of whose memory it takes
    /// `memory_budget` percent at most, if that is given.
    ///
    /// # Errors
    ///
    /// Why none opens, as [`Gpu::new`](crate::Gpu::new) says.
    pub(crate) fn open(
        loss: Arc<OnceLock<Loss>>,
        memory_budget: Option<u8>,
    ) -> Result<Opened, GfxError> {
        let validation = std::env::var(VALIDATION_ENV_VAR).is_ok_and(|value| value == "1");
        Self::open_by(Instance::open(validation)?, loss, memory_budget)
    }

    /// As [`open`](Self::open), by an instance opened before.
    pub(super) fn open_by(
        instance: Instance,
        loss: Arc<OnceLock<Loss>>,
        memory_budget: Option<u8>,
    ) -> Result<Opened, GfxError> {
        let adapter = Adapter::choose(&instance)?;
        let (name, software) = (adapter.name.clone(), adapter.is_software());
        tracing::info!(%name, kind = ?adapter.kind, "GPU adapter, by the engine's own Vulkan");
        check_floor(&name, &adapter.limits)?;
        let limits = adapter.limits.clone();
        let device = Arc::new(Self::create(instance, &adapter, loss, memory_budget)?);
        Ok(Opened {
            device,
            name,
            software,
            limits,
        })
    }

    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn create(
        instance: Instance,
        adapter: &Adapter,
        loss: Arc<OnceLock<Loss>>,
        memory_budget: Option<u8>,
    ) -> Result<Self, GfxError> {
        let failed = |error: vk::Result| GfxError::RequestDevice(Box::new(error));
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(adapter.queue_family)
            .queue_priorities(&[1.0])];
        let extensions = [ext::robustness2::NAME.as_ptr()];
        let core = vk::PhysicalDeviceFeatures::default()
            .robust_buffer_access(true)
            .texture_compression_bc(adapter.samples_blocks);
        let mut robustness = vk::PhysicalDeviceRobustness2FeaturesEXT::default()
            .robust_buffer_access2(true)
            .robust_image_access2(true);
        let mut core_1_2 = vk::PhysicalDeviceVulkan12Features::default().timeline_semaphore(true);
        let mut core_1_3 = vk::PhysicalDeviceVulkan13Features::default()
            .synchronization2(true)
            .dynamic_rendering(true);
        let info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queues)
            .enabled_extension_names(&extensions)
            .enabled_features(&core)
            .push_next(&mut robustness)
            .push_next(&mut core_1_2)
            .push_next(&mut core_1_3);
        // SAFETY: the adapter, chosen among the instance's, has the queues, the extension and the features
        // asked, all of which live until the call returns.
        let raw =
            unsafe { instance.raw.create_device(adapter.raw, &info, None) }.map_err(failed)?;
        let mut kind = vk::SemaphoreTypeCreateInfo::default()
            .semaphore_type(vk::SemaphoreType::TIMELINE)
            .initial_value(0);
        let fence = vk::SemaphoreCreateInfo::default().push_next(&mut kind);
        // SAFETY: the device was just made, with timelines.
        let fence = match unsafe { raw.create_semaphore(&fence, None) } {
            Ok(fence) => fence,
            Err(error) => {
                // SAFETY: nothing else was made of it.
                unsafe { raw.destroy_device(None) };
                return Err(failed(error));
            }
        };
        // SAFETY: the one queue asked above.
        let queue = unsafe { raw.get_device_queue(adapter.queue_family, 0) };
        // SAFETY: the adapter is the living instance's.
        let types = unsafe {
            instance
                .raw
                .get_physical_device_memory_properties(adapter.raw)
        };
        let allocations = adapter.allocations.try_into().unwrap_or(usize::MAX);
        let limits = Limits::of_device(adapter.largest_allocation, allocations);
        Ok(Self {
            names: (instance.names).then(|| ext::debug_utils::Device::new(&instance.raw, &raw)),
            raw,
            queue,
            fence,
            submissions: Submissions::new(Sizes::default()),
            memory: Mutex::new(Memory::new(limits)),
            memory_types: MemoryTypes::new(&types, memory_budget),
            largest_buffer: adapter.limits.max_buffer_size,
            chunks: Mutex::default(),
            recorders: Mutex::new(Recorders::new(adapter.queue_family)),
            descriptors: Mutex::default(),
            samplers: Mutex::default(),
            clock: adapter.clock,
            samples_blocks: adapter.samples_blocks,
            zeros: OnceLock::new(),
            loss,
            instance: ManuallyDrop::new(instance),
        })
    }

    /// Names `object` in captures and in what the validation layers say.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn name(&self, object: impl vk::Handle, label: &str) {
        let Some(names) = &self.names else { return };
        let label = c_string(label);
        let info = vk::DebugUtilsObjectNameInfoEXT::default()
            .object_handle(object)
            .object_name(&label);
        // SAFETY: the object is the device's, just made, so that no other thread knows it. A name that
        // is refused, for lack of memory, is no loss.
        let _ = unsafe { names.set_debug_utils_object_name(&info) };
    }

    /// What `error` of the driver's, met by `what`, means: for all but memory that lacks, the device is
    /// lost, since nothing else can be expected of a call that is right.
    pub(super) fn refused(&self, what: &str, error: vk::Result) -> Failure {
        if lacks_memory(error) {
            return Failure::OutOfMemory;
        }
        self.lose(LossKind::Driver, format!("{what} failed: {error}"));
        Failure::Lost
    }

    /// Gives the device up on `error`, met by `what`, which nobody hears of or can do without, memory that
    /// lacks included.
    pub(super) fn lost_by(&self, what: &str, error: vk::Result) -> Lost {
        let kind = if lacks_memory(error) {
            LossKind::OutOfMemory
        } else {
            LossKind::Driver
        };
        self.lose(kind, format!("{what} failed: {error}"));
        Lost
    }

    /// Gives the device up, for a reason that only the first loss records. What it held is given back by
    /// the next [`collect`](Self::collect).
    pub(crate) fn lose(&self, kind: LossKind, message: String) {
        let log = message.clone();
        if self.loss.set(Loss { kind, message }).is_ok() && kind != LossKind::Destroyed {
            tracing::error!(message = %log, "GPU device lost");
        }
    }

    pub(super) fn is_lost(&self) -> bool {
        self.loss.get().is_some()
    }

    /// Submits `recording`, whose commands `recorder` holds if it `draws`, after what must come before.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is, or if the driver refuses it, which loses it.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn send(
        &self,
        recording: Recording<'_, Vulkan>,
        recorder: super::commands::Recorder,
        draws: bool,
    ) -> Result<Number, Lost> {
        // The number is taken and will never come: memory that lacks loses the device too.
        let refused = |what: &str, error: vk::Result| self.lost_by(what, error);
        let sent = recording.submit(|number, commands| {
            if self.is_lost() {
                return Err(Lost);
            }
            let mut buffers = Vec::with_capacity(2);
            if !commands.is_empty() {
                recorder
                    .open_with(self, &commands)
                    .map_err(|error| refused("recording the writes", error))?;
                buffers.push(vk::CommandBufferSubmitInfo::default().command_buffer(recorder.first));
            }
            if draws {
                buffers.push(vk::CommandBufferSubmitInfo::default().command_buffer(recorder.then));
            }
            let reached = [vk::SemaphoreSubmitInfo::default()
                .semaphore(self.fence)
                .value(number.0)
                .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)];
            let submission = vk::SubmitInfo2::default()
                .command_buffer_infos(&buffers)
                .signal_semaphore_infos(&reached);
            // SAFETY: this runs under the lock of the queue; the commands are ended, name objects that
            // `Submissions` keeps until the number is reached, and are recorded again only then; the
            // numbers rise from one submission to the next.
            unsafe {
                self.raw
                    .queue_submit2(self.queue, &[submission], vk::Fence::null())
            }
            .map_err(|error| refused("submitting work", error))
        });
        lock(&self.recorders).sent(recorder, sent.as_ref().ok().copied());
        sent
    }

    /// Submits the writes that wait, and nothing else.
    ///
    /// # Errors
    ///
    /// As [`send`](Self::send).
    pub(crate) fn send_writes(&self) -> Result<Number, Lost> {
        let recording = self.submissions.record();
        let recorder = self.recorder()?;
        self.send(recording, recorder, false)
    }

    /// Submits the writes that wait if they are many.
    pub(super) fn follow_up(&self, next: Next) {
        if next == Next::Submit {
            // On a lost device, which its next use tells, nothing waits.
            let _ = self.send_writes();
        }
    }

    /// Destroys what the GPU no longer uses. Called after each submission, before memory is asked for, and
    /// after a wait.
    pub(crate) fn collect(&self) {
        let released = ended(|| self.reached(), || self.is_lost())
            .and_then(|number| self.submissions.collect(number))
            .unwrap_or_else(|Lost| {
                self.lose(
                    LossKind::Driver,
                    "the driver ended work that was never submitted".to_owned(),
                );
                self.submissions.lose(|| self.wait_for_all())
            });
        let next = released.next;
        self.destroy(released);
        self.follow_up(next);
        self.instance.expect_no_fault();
    }

    /// The number of the last submission that ended.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn reached(&self) -> u64 {
        // SAFETY: the semaphore is the device's, made with a timeline.
        unsafe { self.raw.get_semaphore_counter_value(self.fence) }.unwrap_or_else(|error| {
            self.lost_by("reading the fence", error);
            0
        })
    }

    /// Waits for all the device's work, under the lock of its queue or once nobody else holds it, and says
    /// whether it is over. It may not be: a device that the engine gave up may still work, and lack the
    /// memory to wait.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn wait_for_all(&self) -> bool {
        // SAFETY: no other thread is in the queue.
        match unsafe { self.raw.device_wait_idle() } {
            // The work of a device that the driver lost is over too.
            Ok(()) | Err(vk::Result::ERROR_DEVICE_LOST) => true,
            Err(error) => {
                tracing::debug!(%error, "waiting for a GPU device given up failed");
                false
            }
        }
    }

    /// Waits until the submission `number`, which was sent, has ended.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is lost, before or meanwhile.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(crate) fn wait(&self, number: Number) -> Result<(), Lost> {
        let (fences, numbers) = ([self.fence], [number.0]);
        let info = vk::SemaphoreWaitInfo::default()
            .semaphores(&fences)
            .values(&numbers);
        // SAFETY: the semaphore is the device's, and its number was submitted: it comes, or the device
        // is lost, which ends the wait.
        if let Err(error) = unsafe { self.raw.wait_semaphores(&info, u64::MAX) } {
            self.lost_by("waiting for the GPU", error);
        }
        self.collect();
        self.submissions.has_ended(number).map(|_| ())
    }

    /// Submits the writes that wait, then waits until the GPU has finished all.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is lost, before or meanwhile.
    pub(crate) fn wait_idle(&self) -> Result<(), Lost> {
        let number = self.send_writes()?;
        self.wait(number)
    }

    /// Whether the submission `number` has ended.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is lost.
    pub(crate) fn has_ended(&self, number: Number) -> Result<bool, Lost> {
        if !self.submissions.has_ended(number)? {
            self.collect();
        }
        self.submissions.has_ended(number)
    }

    /// Destroys what [`Submissions`] gives back.
    fn destroy(&self, released: Released<Vulkan>) {
        for object in released.objects {
            self.destroy_object(object);
        }
        self.destroy_chunks(released.chunks);
    }

    pub(super) fn destroy_chunks(&self, chunks: Vec<vk::Buffer>) {
        for chunk in chunks {
            let memory = lock(&self.chunks).remove(&chunk);
            let memory = memory.expect("a chunk is kept from its creation to its end");
            self.destroy_object(Object::Buffer(chunk, memory));
        }
    }

    /// Destroys `object`, which no work uses any more.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn destroy_object(&self, object: Object) {
        match object {
            Object::Buffer(buffer, memory) => {
                // SAFETY: the object is the device's, no work under way names it, as `Submissions` says, and
                // nothing else does, since `object` was the only one to hold it.
                unsafe { self.raw.destroy_buffer(buffer, None) };
                self.free(memory);
            }
            Object::Image(Image { raw, view, .. }, memory) => {
                // SAFETY: as above.
                unsafe {
                    self.raw.destroy_image_view(view, None);
                    self.raw.destroy_image(raw, None);
                }
                self.free(memory);
            }
            Object::GroupLayout(layout) => {
                // SAFETY: as above.
                unsafe { self.raw.destroy_descriptor_set_layout(layout, None) };
            }
            Object::Group(group) => lock(&self.descriptors).free(self, group),
            Object::Pipeline(pipeline, layout) => {
                // SAFETY: as above.
                unsafe {
                    self.raw.destroy_pipeline(pipeline, None);
                    self.raw.destroy_pipeline_layout(layout, None);
                }
            }
            Object::Queries(queries) => {
                // SAFETY: as above.
                unsafe { self.raw.destroy_query_pool(queries, None) };
            }
        }
    }
}

impl From<Lost> for Failure {
    fn from(Lost: Lost) -> Self {
        Self::Lost
    }
}

/// Whether `error` says that memory lacks, that of the processor or of the card.
pub(super) fn lacks_memory(error: vk::Result) -> bool {
    matches!(
        error,
        vk::Result::ERROR_OUT_OF_HOST_MEMORY
            | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY
            | vk::Result::ERROR_OUT_OF_POOL_MEMORY
            | vk::Result::ERROR_FRAGMENTED_POOL
            | vk::Result::ERROR_TOO_MANY_OBJECTS
    )
}

/// `label` for Vulkan, up to its first zero, which ends it there.
pub(super) fn c_string(label: &str) -> CString {
    let end = label.find('\0').unwrap_or(label.len());
    CString::new(&label[..end]).expect("it has no zero")
}

/// How many times a device that closes tries to wait for its work, each after twice the time of the one
/// before, from a millisecond: half a second in all.
const LAST_WAITS: u32 = 10;

impl Drop for Device {
    /// Every object and every recording holds the device: none is left.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn drop(&mut self) {
        let is_over = |wait: u32| {
            if wait > 0 {
                std::thread::sleep(Duration::from_millis(1 << (wait - 1)));
            }
            self.wait_for_all()
        };
        if !(0..LAST_WAITS).any(is_over) {
            // The GPU may still use all that is here, and nothing says when it ends: it stays until the
            // program does.
            tracing::error!("a GPU device whose work cannot be waited for is left open");
            return;
        }
        let released = self.submissions.close();
        self.destroy(released);
        if let Some((zeros, memory)) = self.zeros.take() {
            self.destroy_object(Object::Buffer(zeros, memory));
        }
        lock(&self.recorders).destroy(self);
        lock(&self.descriptors).destroy(self);
        lock(&self.samplers).destroy(self);
        let blocks = lock(&self.memory).take_empty();
        for block in blocks {
            self.free_block(block);
        }
        // SAFETY: the GPU works no more, and nothing else that the device made is left.
        unsafe {
            self.raw.destroy_semaphore(self.fence, None);
            self.raw.destroy_device(None);
        }
        // SAFETY: dropped once, here, and used no more.
        unsafe { ManuallyDrop::drop(&mut self.instance) };
    }
}
