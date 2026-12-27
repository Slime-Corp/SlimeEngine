//! The open device: its queue, the frames in flight, the waits for the GPU, and its loss.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ash::{ext, khr, vk};

use super::super::{GpuError, error};
use super::instance::Instance;

/// The frames that the GPU may have unfinished at once, every window's together: one that it draws,
/// and one that the program records meanwhile.
const FRAMES: usize = 2;

/// How long a frame waits for the GPU, or for an image, before it is put off.
pub(super) const PATIENCE: Duration = Duration::from_secs(1);

/// How long what the GPU uses is kept for it to finish, once it is let go: longer than a driver takes
/// to reset a GPU that hangs, 10 s on Linux. The unit tests, one of which waits for a GPU that never
/// answers, have less.
pub(super) const LAST_PATIENCE: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 15 });

/// The pause before a wait that ended too soon is asked again.
const PAUSE: Duration = Duration::from_micros(100);

/// Asks until something is given or `limit` passes, `ask` given the time left: none if nothing is.
///
/// A driver may end a wait before the time that it was given, as one of PowerVR's was seen to: `ask`
/// is then asked again, after a pause.
pub(super) fn within<T>(
    limit: Duration,
    mut ask: impl FnMut(Duration) -> Result<Option<T>, vk::Result>,
) -> Result<Option<T>, vk::Result> {
    let start = Instant::now();
    let mut left = limit;
    loop {
        if let Some(given) = ask(left)? {
            return Ok(Some(given));
        }
        left = limit.saturating_sub(start.elapsed());
        if left.is_zero() {
            return Ok(None);
        }
        std::thread::sleep(PAUSE.min(left));
    }
}

/// `time` as Vulkan takes a limit, in nanoseconds.
pub(super) fn nanoseconds(time: Duration) -> u64 {
    u64::try_from(time.as_nanos()).unwrap_or(u64::MAX)
}

/// Which GPU to open, and how.
pub(super) struct Chosen {
    pub(super) physical: vk::PhysicalDevice,
    /// The family of the queue that draws, and shows images in the window.
    pub(super) family: u32,
    /// Whether the GPU has `VK_EXT_swapchain_maintenance1`, and the instance what it needs.
    pub(super) maintained: bool,
}

/// An open device, its queue and its frames, numbered from 1 in the order of their submission. All
/// that is made with it holds it, so that it closes last.
pub(super) struct Open {
    pub(super) functions: ash::Device,
    pub(super) swap_chains: khr::swapchain::Device,
    /// What gives images back unshown, and says when a present is over, where the GPU has it.
    pub(super) maintenance: Option<ext::swapchain_maintenance1::Device>,
    pub(super) physical: vk::PhysicalDevice,
    pub(super) family: u32,
    pub(super) queue: vk::Queue,
    /// The frame of the number `n` has the slot `n % FRAMES`.
    slots: [Slot; FRAMES],
    /// The last frame begun: an image was taken for it.
    begun: Cell<u64>,
    /// The last frame that the GPU was seen to finish, with all those before it.
    finished: Cell<u64>,
    lost: Cell<bool>,
    /// Whether Vulkan answered that the device is lost, rather than refused what the host cannot go
    /// on without.
    gone: Cell<bool>,
    /// Whether a [last wait](Self::done_with) expired: the GPU is given no more time.
    silent: Cell<bool>,
    /// Whether the driver left a present's fence unsignaled: no present is given one anymore.
    forgetful: Cell<bool>,
    /// The fences that it left so, which it may still name: destroyed with the device.
    forgotten: RefCell<Vec<vk::Fence>>,
    /// Closed after the device.
    pub(super) instance: Rc<Instance>,
}

/// What a frame needs, used again by a later one once the GPU has finished it.
#[derive(Default)]
pub(super) struct Slot {
    pool: vk::CommandPool,
    /// Where the frame is recorded, the pool's only command buffer.
    pub(super) commands: vk::CommandBuffer,
    /// Signaled once the presentation engine has given the frame's image: the frame waits for it.
    pub(super) taken: vk::Semaphore,
    /// Signaled once the GPU has finished the frame.
    done: vk::Fence,
    /// The last frame submitted with this slot; 0 before the first.
    submitted: Cell<u64>,
}

impl Open {
    /// Opens the GPU `chosen`.
    pub(super) fn new(instance: &Rc<Instance>, chosen: &Chosen) -> Result<Rc<Self>, GpuError> {
        let &Chosen {
            physical,
            family,
            maintained,
        } = chosen;
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family)
            .queue_priorities(&[1.0])];
        let mut extensions = vec![khr::swapchain::NAME.as_ptr()];
        let mut maintenance = vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default()
            .swapchain_maintenance1(true);
        let mut info = vk::DeviceCreateInfo::default().queue_create_infos(&queues);
        if maintained {
            extensions.push(ext::swapchain_maintenance1::NAME.as_ptr());
            info = info.push_next(&mut maintenance);
        }
        let info = info.enabled_extension_names(&extensions);
        // SAFETY: the GPU is the instance's, and has this family of queues, these extensions and this
        // feature, by `Chosen`'s word.
        let functions = unsafe { instance.functions.create_device(physical, &info, None) }
            .map_err(|cause| error("the GPU's device cannot be opened", cause))?;
        // SAFETY: the device was just opened with one queue of this family.
        let queue = unsafe { functions.get_device_queue(family, 0) };
        let mut open = Self {
            swap_chains: khr::swapchain::Device::new(&instance.functions, &functions),
            maintenance: maintained
                .then(|| ext::swapchain_maintenance1::Device::new(&instance.functions, &functions)),
            functions,
            physical,
            family,
            queue,
            slots: Default::default(),
            begun: Cell::new(0),
            finished: Cell::new(0),
            lost: Cell::new(false),
            gone: Cell::new(false),
            silent: Cell::new(false),
            forgetful: Cell::new(false),
            forgotten: RefCell::default(),
            instance: Rc::clone(instance),
        };
        // What is made before a failure is destroyed with the device.
        for slot in &mut open.slots {
            slot.make(&open.functions, family)
                .map_err(|cause| error("the GPU's device cannot make its frames", cause))?;
        }
        Ok(Rc::new(open))
    }

    /// Whether the device is lost: nothing more is asked of it.
    pub(super) fn lost(&self) -> bool {
        self.lost.get()
    }

    /// The device is lost: `what` answered `cause`, which the host cannot go on without.
    pub(super) fn lose(&self, what: &str, cause: vk::Result) {
        if cause == vk::Result::ERROR_DEVICE_LOST {
            self.gone.set(true);
        }
        if !self.lost.replace(true) {
            tracing::error!(%what, %cause, "the GPU's device is lost");
        }
    }

    /// The slot of the frame `frame`, which is the last one begun or the one after it.
    pub(super) fn slot(&self, frame: u64) -> &Slot {
        &self.slots[(frame % FRAMES as u64) as usize]
    }

    /// The last frame begun.
    pub(super) fn last(&self) -> u64 {
        self.begun.get()
    }

    /// The last frame that the GPU was seen to finish, with all those before it.
    pub(super) fn finished(&self) -> u64 {
        self.finished.get()
    }

    /// The slot of the next frame, once the GPU has finished the one that had it, so that no more than
    /// [`FRAMES`] are in flight: none if it has not within `limit`.
    pub(super) fn next(&self, limit: Duration) -> Result<Option<&Slot>, vk::Result> {
        let next = self.last() + 1;
        let before = next.saturating_sub(FRAMES as u64);
        Ok(self.finish(before, limit)?.then(|| self.slot(next)))
    }

    /// Begins the next frame, once [`next`](Self::next) gave its slot and an image was taken with its
    /// semaphore: its number.
    pub(super) fn begin(&self) -> u64 {
        self.begun.set(self.last() + 1);
        self.last()
    }

    /// Waits until the GPU has finished the frame `frame` and all those before it, for `limit` at
    /// most: whether it has. A frame that Vulkan refused to submit is finished, for the GPU has nothing
    /// of it.
    pub(super) fn finish(&self, frame: u64, limit: Duration) -> Result<bool, vk::Result> {
        let unfinished = self.finished() + 1..=frame;
        let Some(slot) = self
            .slots
            .iter()
            .filter(|slot| unfinished.contains(&slot.submitted.get()))
            .max_by_key(|slot| slot.submitted.get())
        else {
            return Ok(true);
        };
        let done = self.signaled(slot.done, limit)?;
        if done {
            // Vulkan signals a fence once the commands submitted before its own are finished too.
            self.finished.set(slot.submitted.get());
        }
        Ok(done)
    }

    /// Waits until `fence` is signaled, for `limit` at most: whether it is.
    pub(super) fn signaled(&self, fence: vk::Fence, limit: Duration) -> Result<bool, vk::Result> {
        let signaled = within(limit, |left| {
            // SAFETY: the fence is live and the device's, as every one that the host makes; nothing
            // destroys it meanwhile, since the host has one thread.
            let answered = unsafe {
                self.functions
                    .wait_for_fences(&[fence], true, nanoseconds(left))
            };
            match answered {
                Ok(()) => Ok(Some(())),
                // The fence itself says whether the wait ended too soon.
                Err(vk::Result::TIMEOUT) => {
                    // SAFETY: as above.
                    let signaled = unsafe { self.functions.get_fence_status(fence) }?;
                    Ok(signaled.then_some(()))
                }
                Err(cause) => Err(cause),
            }
        })?;
        Ok(signaled.is_some())
    }

    /// Submits the commands of the frame `frame`, which wait for its image and signal `drawn`, if one
    /// is given; Vulkan answers that the device is lost where `lose`, as if it had been.
    pub(super) fn submit(
        &self,
        frame: u64,
        drawn: Option<vk::Semaphore>,
        lose: bool,
    ) -> Result<(), vk::Result> {
        let slot = self.slot(frame);
        let taken = [slot.taken];
        let stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let commands = [slot.commands];
        let submission = [vk::SubmitInfo::default()
            .wait_semaphores(&taken)
            .wait_dst_stage_mask(&stages)
            .command_buffers(&commands)
            .signal_semaphores(drawn.as_slice())];
        // SAFETY: the fence is the slot's, whose last frame is finished. The commands were recorded
        // whole for this frame, and what they use lives until it is finished. The image's taking
        // signals `taken`, which nothing else waits for; nothing waits yet for a signal of `drawn`.
        let answered = unsafe {
            self.functions.reset_fences(&[slot.done])?;
            self.functions
                .queue_submit(self.queue, &submission, slot.done)
        };
        // A lost device may have begun it; any other failure leaves all as it was.
        if matches!(answered, Ok(()) | Err(vk::Result::ERROR_DEVICE_LOST)) {
            slot.submitted.set(frame);
        }
        if lose {
            return Err(vk::Result::ERROR_DEVICE_LOST);
        }
        answered
    }

    /// Whether each present is given a fence, which tells its end: where the GPU has
    /// `VK_EXT_swapchain_maintenance1`, as long as its driver signals them.
    pub(super) fn tells_presents(&self) -> bool {
        self.maintenance.is_some() && !self.forgetful.get()
    }

    /// The driver left the fence of a present unsignaled for longer than any takes: from now on, no
    /// present is given one, and the end of each is waited for as where Vulkan tells none.
    pub(super) fn forget_presents(&self) {
        if !self.forgetful.replace(true) {
            tracing::warn!("the driver does not say when a present is over: it is asked no more");
        }
    }

    /// Waits until the GPU has finished the frames up to `frame`, for `limit` at most, then until a swap
    /// chain's presents, which signal `presents` where Vulkan tells their end, are over: whether all
    /// are, so that the chain and what its presents waited for may be destroyed. The fences of the
    /// presents that are over are taken out of `presents`: all of them, then.
    pub(super) fn over(
        &self,
        frame: u64,
        presents: &mut VecDeque<vk::Fence>,
        limit: Duration,
    ) -> Result<bool, vk::Result> {
        let start = Instant::now();
        if !self.finish(frame, limit)? {
            return Ok(false);
        }
        // Time of their own, however long the frames took, but none where it was seen to be lost.
        let given = match self.forgetful.get() || self.silent.get() {
            true => Duration::ZERO,
            false => PATIENCE,
        };
        let finished = Instant::now();
        while let Some(&oldest) = presents.front() {
            if !self.signaled(oldest, given.saturating_sub(finished.elapsed()))? {
                self.forget_presents();
                break;
            }
            presents.pop_front();
            // SAFETY: the fence is the device's, no longer named by any list, and signaled: the present
            // that had it uses it no more.
            unsafe { self.functions.destroy_fence(oldest, None) };
        }
        if self.tells_presents() {
            return Ok(true);
        }
        // Without `VK_EXT_swapchain_maintenance1`, Vulkan tells no end of a present: "In theory, this
        // means vkDeviceWaitIdle can't guarantee that it's safe to delete swapchain resources. In
        // practice, applications do this because there is no better alternative" (Vulkan Guide,
        // "Swapchain Semaphore Reuse"). So too for a driver that forgets a present's fence, which would
        // keep the window from ever being configured again. The wait has no limit of its own: every
        // window's frames are waited for first, so that what is left in the queue waits only for the
        // semaphores that they have signaled.
        if !self.finish(self.last(), limit.saturating_sub(start.elapsed()))? {
            return Ok(false);
        }
        // SAFETY: the queue is the device's, used by this thread alone.
        unsafe { self.functions.queue_wait_idle(self.queue) }?;
        self.forgotten.borrow_mut().extend(presents.drain(..));
        Ok(true)
    }

    /// Waits as [`over`](Self::over), longer, before what is let go is destroyed: whether that is
    /// safe. Where it is not, for the GPU never answers, what it may still use is to be kept until the
    /// process ends, this value too; the device is lost, and what is let go after is given no time.
    pub(super) fn done_with(&self, frame: u64, presents: &mut VecDeque<vk::Fence>) -> bool {
        let mut limit = match self.silent.get() {
            true => Duration::ZERO,
            false => LAST_PATIENCE,
        };
        if self.gone.get() {
            // SAFETY: the device is live, and its queue used by this thread alone. On a lost device too
            // the wait ends "in finite time", and what the device did counts as over, whatever the
            // answer: `VK_ERROR_DEVICE_LOST` "is equivalent to VK_SUCCESS" there (Vulkan, "Lost
            // Device").
            let _ = unsafe { self.functions.device_wait_idle() };
            limit = PATIENCE;
        }
        match self.over(frame, presents, limit) {
            Ok(true) => return true,
            Ok(false) => {
                self.silent.set(true);
                self.lose("the last wait for its frames", vk::Result::TIMEOUT);
            }
            Err(cause) => self.lose("the last wait for its frames", cause),
        }
        self.gone.get()
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: what was made with the device held it, and is gone: each waited for the GPU to finish
        // the frames that used it, or kept this value from ever being dropped. The slots' frames are
        // those of the renderer, which waited for them all, and the presents whose fences were forgotten
        // are over, as far as Vulkan lets anyone know. Each object is destroyed once, and the ones never
        // made are null, which Vulkan ignores.
        unsafe {
            for &present in self.forgotten.get_mut().iter() {
                self.functions.destroy_fence(present, None);
            }
            for slot in &self.slots {
                self.functions.destroy_fence(slot.done, None);
                self.functions.destroy_semaphore(slot.taken, None);
                self.functions.destroy_command_pool(slot.pool, None);
            }
            self.functions.destroy_device(None);
        }
    }
}

impl Slot {
    /// Makes the slot's objects on the device of `functions`; those made before a failure stay in it.
    fn make(&mut self, functions: &ash::Device, family: u32) -> Result<(), vk::Result> {
        let pool = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::TRANSIENT)
            .queue_family_index(family);
        // SAFETY: the device is live, with a queue of this family, and the command buffer is allocated in
        // the pool just made.
        unsafe {
            self.pool = functions.create_command_pool(&pool, None)?;
            let commands = vk::CommandBufferAllocateInfo::default()
                .command_pool(self.pool)
                .command_buffer_count(1);
            self.commands = functions.allocate_command_buffers(&commands)?[0];
            self.taken = functions.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?;
            self.done = functions.create_fence(&vk::FenceCreateInfo::default(), None)?;
        }
        Ok(())
    }

    /// Begins the slot's command buffer anew, the GPU having finished the frame that it held.
    pub(super) fn record(&self, functions: &ash::Device) -> Result<(), vk::Result> {
        let once = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        // SAFETY: the pool and its command buffer are the device's, and no unfinished frame uses them:
        // `Open::next` gave the slot.
        unsafe {
            functions.reset_command_pool(self.pool, vk::CommandPoolResetFlags::empty())?;
            functions.begin_command_buffer(self.commands, &once)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_that_ends_too_soon_is_asked_again_until_its_limit() {
        // A driver that gives up at once, twice, before the fence is signaled.
        let mut asked = Vec::new();
        let given = within(Duration::from_secs(60), |left| {
            asked.push(left);
            Ok((asked.len() == 3).then_some("signaled"))
        });
        assert_eq!(given, Ok(Some("signaled")));
        assert_eq!(asked.len(), 3);
        assert!(asked.is_sorted_by(|before, after| before > after));

        let start = Instant::now();
        let limit = Duration::from_millis(5);
        assert_eq!(within(limit, |_| Ok(None::<()>)), Ok(None));
        assert!(start.elapsed() >= limit);
    }

    #[test]
    fn a_wait_without_time_asks_once_and_a_failure_ends_it() {
        let mut asked = 0;
        let given = within(Duration::ZERO, |left| {
            asked += 1;
            assert_eq!(left, Duration::ZERO);
            Ok(None::<()>)
        });
        assert_eq!((given, asked), (Ok(None), 1));
        let lost = vk::Result::ERROR_DEVICE_LOST;
        assert_eq!(within(PATIENCE, |_| Err::<Option<()>, _>(lost)), Err(lost));
    }
}
