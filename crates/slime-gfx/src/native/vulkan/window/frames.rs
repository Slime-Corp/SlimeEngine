//! The images of a window, each lent for a frame, and what orders their use: the window, then the
//! submissions that draw them, then the window again.
//!
//! Between the GPU and the window, Vulkan orders by semaphores alone. The window signals one as it lends an
//! image, for which the first submission that uses it waits; each of those that use it signals one of its
//! own, and the window waits for them all before it shows the image.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use ash::vk;

use super::super::commands::Commands;
use super::super::device::{Device, lock};
use super::super::pipeline::format;
use super::super::{Image, Target};
use super::{Look, Surface};
use crate::native::submissions::{Alone, Lost, Number};
use crate::surface::Acquired;

/// How long the window's next image is waited for, in nanoseconds: a second, as wgpu does.
const PATIENCE: u64 = 1_000_000_000;

/// The images of a window, of one size. Destroyed once nothing holds them: the window, a frame that was
/// lent, and each recording that draws one.
pub(super) struct Chain {
    device: Arc<Device>,
    surface: Arc<Surface>,
    raw: vk::SwapchainKHR,
    /// Those of the driver, with the view by which each is drawn. Their name of the moment is that of their
    /// loan.
    images: Vec<Image>,
    semaphores: Mutex<Semaphores>,
    /// Why the window gives no more of them, once it does not: they are out of date, or lost.
    over: OnceLock<vk::Result>,
}

/// The semaphores between the window and the submissions, whose number settles after a few frames.
#[derive(Default)]
struct Semaphores {
    /// Those that the window signals, free again once the submission that waits for each has ended.
    waited: VecDeque<(Number, vk::Semaphore)>,
    /// Those that no submission has to wait for.
    free: Vec<vk::Semaphore>,
    /// Those that the submissions of each image signal. The window has waited for them once it lends the image
    /// again, which the first submission of that loan waits for: they then serve again.
    drawn: Vec<Vec<vk::Semaphore>>,
    /// All of them, to destroy.
    made: Vec<vk::Semaphore>,
}

impl Semaphores {
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn make(&mut self, device: &Device) -> Result<vk::Semaphore, vk::Result> {
        let info = vk::SemaphoreCreateInfo::default();
        // SAFETY: the device lives.
        let made = unsafe { device.raw.create_semaphore(&info, None) }?;
        self.made.push(made);
        Ok(made)
    }
}

impl Chain {
    /// Makes `count` images of `size` for `surface`, in the place of `before`, which lends none any more.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn new(
        device: &Arc<Device>,
        surface: &Arc<Surface>,
        look: &Look,
        ((width, height), count): ((u32, u32), u32),
        before: Option<&Self>,
    ) -> Result<Self, vk::Result> {
        let swapchains = device.swapchains();
        // Seen without their encoding too: uwui's canvas blends so.
        let seen = [Some(look.format), look.format.without_srgb()];
        let seen: Vec<_> = seen.into_iter().flatten().map(format).collect();
        let mut seen = vk::ImageFormatListCreateInfo::default().view_formats(&seen);
        let info = vk::SwapchainCreateInfoKHR::default()
            .flags(vk::SwapchainCreateFlagsKHR::MUTABLE_FORMAT)
            .surface(surface.raw)
            .min_image_count(count)
            .image_format(format(look.format))
            .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
            .image_extent(vk::Extent2D { width, height })
            .image_array_layers(1)
            .image_usage(look.usage)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(vk::SurfaceTransformFlagsKHR::IDENTITY)
            .composite_alpha(look.alpha)
            .present_mode(look.pace)
            .clipped(true)
            .old_swapchain(before.map_or(vk::SwapchainKHR::null(), |before| before.raw))
            .push_next(&mut seen);
        // SAFETY: the format, the pace, the usage and the count are among those that the window offers, on a
        // queue that shows images there; one thread alone, which owns the window, uses its surface and the
        // images before. The size is the one last told of the window, which may have changed since: the
        // drivers then say that the images are out of date.
        let raw = unsafe { swapchains.create_swapchain(&info, None) }?;
        // From here on, what is made goes with this.
        let mut chain = Self {
            device: Arc::clone(device),
            surface: Arc::clone(surface),
            raw,
            images: Vec::new(),
            semaphores: Mutex::default(),
            over: OnceLock::new(),
        };
        // SAFETY: just made.
        let images = unsafe { swapchains.get_swapchain_images(raw) }?;
        for raw in images {
            device.name(raw, "window image");
            let mut image = Image {
                raw,
                color: Some(look.format),
                width,
                height,
                ..Image::default()
            };
            let info = vk::ImageViewCreateInfo::default()
                .image(raw)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format(look.format))
                .subresource_range(image.whole());
            // SAFETY: the image lives as long as its swapchain, and has this format.
            image.view = unsafe { device.raw.create_image_view(&info, None) }?;
            chain.images.push(image);
        }
        let drawn = vec![Vec::new(); chain.images.len()];
        lock(&chain.semaphores).drawn = drawn;
        Ok(chain)
    }

    /// Lends the next image, `copied` telling whether it can be copied, which is counted in `shown` once
    /// the window shows it.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn lend(
        self: &Arc<Self>,
        copied: bool,
        shown: &Arc<Mutex<VecDeque<Number>>>,
    ) -> Acquired<Frame> {
        match self.over.get() {
            None => {}
            Some(&vk::Result::ERROR_SURFACE_LOST_KHR) => return Acquired::Lost,
            Some(_) => return Acquired::Outdated,
        }
        let refused = |error: vk::Result| {
            self.device
                .lost_by("asking for the window's next image", error);
            Acquired::Refused
        };
        let signalled = match self.free_semaphore() {
            Ok(semaphore) => semaphore,
            Err(error) => return refused(error),
        };
        // SAFETY: the window's one thread uses the swapchain; the semaphore is not signalled, and nothing
        // waits for it any more.
        let acquired = unsafe {
            self.device.swapchains().acquire_next_image(
                self.raw,
                PATIENCE,
                signalled,
                vk::Fence::null(),
            )
        };
        let (index, suboptimal) = match acquired {
            Ok((index, suboptimal)) => (index as usize, suboptimal),
            Err(error) => {
                // It was not signalled.
                lock(&self.semaphores).free.push(signalled);
                return match error {
                    vk::Result::TIMEOUT => Acquired::Late,
                    vk::Result::NOT_READY | vk::Result::ERROR_OUT_OF_DATE_KHR => Acquired::Outdated,
                    vk::Result::ERROR_SURFACE_LOST_KHR => Acquired::Lost,
                    error => refused(error),
                };
            }
        };
        let Some(&image) = self.images.get(index) else {
            // A number out of range, by which Intel's drivers say on Windows that the window is minimized
            // (wgpu-hal 30.0.2, `acquire` of `vulkan/swapchain/native.rs`): the images are made again.
            let _ = self.over.set(vk::Result::ERROR_OUT_OF_DATE_KHR);
            return Acquired::Outdated;
        };
        // A name that no loan had: what drew the last one is not taken for this.
        static LOANS: AtomicU64 = AtomicU64::new(1);
        let image = Image {
            loan: LOANS.fetch_add(1, Ordering::Relaxed),
            ..image
        };
        let loan = Arc::new(Loan {
            chain: Arc::clone(self),
            index,
            image,
            lending: Mutex::new(Lending {
                signalled: Some(signalled),
                submissions: 0,
                last: None,
                held: true,
            }),
        });
        self.device.submissions.follow(image);
        lock(&self.device.loans).push(Arc::clone(&loan));
        Acquired::Image {
            suboptimal,
            image: Frame {
                loan: Some(loan),
                copied,
                shown: Arc::clone(shown),
            },
        }
    }

    /// A semaphore that nothing signals nor waits for.
    fn free_semaphore(&self) -> Result<vk::Semaphore, vk::Result> {
        let has_ended = |&mut (number, _): &mut (Number, _)| {
            self.device.submissions.has_ended(number) == Ok(true)
        };
        let mut semaphores = lock(&self.semaphores);
        while let Some((_, semaphore)) = semaphores.waited.pop_front_if(has_ended) {
            semaphores.free.push(semaphore);
        }
        match semaphores.free.pop() {
            Some(semaphore) => Ok(semaphore),
            None => semaphores.make(&self.device),
        }
    }
}

impl Drop for Chain {
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn drop(&mut self) {
        let device = &self.device;
        // For the submissions, and for what shows the last images: Vulkan 1.3 has no other way to know when
        // the window has waited for their semaphores.
        let alone = device.submissions.alone();
        if !device.wait_to_destroy() {
            tracing::error!("a window whose images cannot be waited for keeps them");
            // Neither may go before the images.
            std::mem::forget((Arc::clone(device), Arc::clone(&self.surface)));
            return;
        }
        drop(alone);
        let semaphores = std::mem::take(&mut *lock(&self.semaphores));
        // SAFETY: the GPU works no more, for this at least, no recording names what goes, since it would hold
        // this, and each is destroyed once, here.
        unsafe {
            for semaphore in semaphores.made {
                device.raw.destroy_semaphore(semaphore, None);
            }
            for image in &self.images {
                device.raw.destroy_image_view(image.view, None);
            }
            device.swapchains().destroy_swapchain(self.raw, None);
        }
    }
}

/// An image that a window lent, from then on until the window takes it back, and as long as a recording
/// names it.
pub(crate) struct Loan {
    chain: Arc<Chain>,
    index: usize,
    /// Named after this loan.
    pub(in super::super) image: Image,
    /// Changed by the one thread that is alone in the queue.
    lending: Mutex<Lending>,
}

struct Lending {
    /// What the window signals once the image is free, until a submission waits for it.
    signalled: Option<vk::Semaphore>,
    /// How many submissions used the image, each with the semaphore of its own that it signals.
    submissions: usize,
    /// The last of them.
    last: Option<Number>,
    /// Whether the window has not taken the image back.
    held: bool,
}

impl std::fmt::Debug for Loan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Loan").field(&self.image.loan).finish()
    }
}

/// What a use of a window's image too late panics with.
const TAKEN_BACK: &str = "the image of a window was used after the window took it back: a window's image lasts \
                          until its `SurfaceFrame` is presented";

impl Loan {
    /// Checks that the window has not taken the image back, by the thread that is alone in the queue.
    ///
    /// # Panics
    ///
    /// If it has: a bug of the program, which kept a clone of the target.
    pub(in super::super) fn expect_held(&self, _alone: &Alone<'_>) {
        // Told once the lock is free: others ask too.
        let held = lock(&self.lending).held;
        assert!(held, "{TAKEN_BACK}");
    }

    /// Notes that the submission `number` uses the image, by the thread that is alone in the queue: gives the
    /// semaphore for which it waits, if it is the first, and the one that it signals.
    pub(in super::super) fn submitted(
        &self,
        number: Number,
    ) -> Result<(Option<vk::Semaphore>, vk::Semaphore), vk::Result> {
        let mut lending = lock(&self.lending);
        let mut semaphores = lock(&self.chain.semaphores);
        let drawn = semaphores.drawn[self.index]
            .get(lending.submissions)
            .copied();
        let signals = match drawn {
            Some(semaphore) => semaphore,
            None => {
                let made = semaphores.make(&self.chain.device)?;
                semaphores.drawn[self.index].push(made);
                made
            }
        };
        let waits = lending.signalled.take();
        semaphores
            .waited
            .extend(waits.map(|semaphore| (number, semaphore)));
        lending.submissions += 1;
        lending.last = Some(number);
        Ok((waits, signals))
    }

    /// Takes the image back: no submission uses it from now on. Gives the last that did.
    fn take_back(&self, _alone: &Alone<'_>) -> Option<Number> {
        let device = &self.chain.device;
        let mut lending = lock(&self.lending);
        lending.held = false;
        lock(&device.loans).retain(|loan| loan.image != self.image);
        device.submissions.forget(self.image);
        lending.last
    }
}

impl Device {
    /// The loan of `image`, that of a window.
    ///
    /// # Panics
    ///
    /// If the window took it back: a bug of the program, which kept a clone of the target.
    pub(in super::super) fn loan(&self, image: Image) -> Arc<Loan> {
        let loans = lock(&self.loans);
        let loan = loans.iter().find(|loan| loan.image == image).cloned();
        drop(loans);
        loan.expect(TAKEN_BACK)
    }
}

/// The image of a window for a frame, which goes back to the window as this is dropped.
#[derive(Debug)]
pub(crate) struct Frame {
    /// There until it is shown.
    loan: Option<Arc<Loan>>,
    copied: bool,
    /// Where the window counts the images shown.
    shown: Arc<Mutex<VecDeque<Number>>>,
}

impl Frame {
    /// What passes draw into.
    pub(crate) fn target(&self) -> Target {
        let loan = self.loan.as_ref().expect("there until it is shown");
        Target {
            image: loan.image,
            is_copied: self.copied,
            _held: None,
        }
    }

    /// Has the window show the image, black if nothing drew into it, unless the device is lost. It may wait
    /// for the display, and every submission of the other threads with it.
    pub(crate) fn present(mut self) {
        let loan = self.loan.take().expect("there until it is shown");
        let device = &loan.chain.device;
        if lock(&loan.lending).last.is_none() {
            // As every image that nothing drew, it is zeros. On a lost device, nothing is shown.
            let _ = Commands::begin(device, "a window that nothing drew into").and_then(
                |mut commands| {
                    commands.uses(&[loan.image.shown()]);
                    commands.finish()
                },
            );
        }
        let alone = device.submissions.alone();
        let last = loan.take_back(&alone);
        let shown = last.filter(|_| !device.is_lost() && loan.show(&alone).is_ok());
        drop(alone);
        device.collect();
        // Those that ended go here too, for a program that never asks whether there is room.
        let mut counted = lock(&self.shown);
        while let Some(&first) = counted.front()
            && device.has_ended(first) == Ok(true)
        {
            counted.pop_front();
        }
        counted.extend(shown);
    }
}

impl Loan {
    /// Queues the image, which submissions drew, for the window to show it.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is, or if the window does not take it: its images are then over.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn show(&self, _alone: &Alone<'_>) -> Result<(), Lost> {
        let Chain {
            device,
            raw,
            semaphores,
            over,
            ..
        } = &*self.chain;
        let submissions = lock(&self.lending).submissions;
        let waits = lock(semaphores).drawn[self.index][..submissions].to_vec();
        let (chains, indices) = ([*raw], [self.index as u32]);
        let info = vk::PresentInfoKHR::default()
            .wait_semaphores(&waits)
            .swapchains(&chains)
            .image_indices(&indices);
        // SAFETY: this thread is alone in the queue, and in the window's images: the window asks for no other
        // image and changes nothing of them until this frame is gone (`SurfaceFrame`). The image was lent, and
        // every submission that used it left it ready to be shown, then signals one of the semaphores, for
        // each of which nothing else waits.
        let shown = unsafe { device.swapchains().queue_present(device.queue, &info) };
        match shown {
            // Images that no longer suit the window, which the next loan says too, are shown all the same.
            Ok(_suboptimal) => Ok(()),
            Err(error @ vk::Result::ERROR_DEVICE_LOST) => {
                Err(device.lost_by("showing the window's image", error))
            }
            Err(error) => {
                tracing::debug!(%error, "the window did not take an image");
                let _ = over.set(error);
                Err(Lost)
            }
        }
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        if let Some(loan) = self.loan.take() {
            // Vulkan 1.3 gives no image back but by showing it: the window makes others, once the GPU has
            // finished with these.
            let _ = loan.chain.over.set(vk::Result::ERROR_OUT_OF_DATE_KHR);
            let alone = loan.chain.device.submissions.alone();
            loan.take_back(&alone);
        }
    }
}
