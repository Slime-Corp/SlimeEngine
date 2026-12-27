//! A window's images: its swap chain, how it is made, how an image is taken, shown or given back,
//! and when an old one may be destroyed.

use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Instant;

use ash::vk;

use super::super::{Configured, Disjoint, GpuError, Handles, Taken, error};
use super::instance::Window;
use super::open::{Open, PATIENCE, nanoseconds, within};
use super::{Device, choice};
use crate::statistics::Reading;

/// What a window's surface offers a GPU that shows images there.
pub(super) struct Offers {
    surface: vk::SurfaceCapabilitiesKHR,
    present_mode: vk::PresentModeKHR,
    pub(super) formats: Vec<vk::SurfaceFormatKHR>,
}

impl Offers {
    /// What the surface of `window` offers the GPU `physical`, whose queues of the family `family`
    /// draw: none if they show no image there.
    pub(super) fn read(
        window: &Window,
        physical: vk::PhysicalDevice,
        family: u32,
    ) -> Result<Option<Self>, vk::Result> {
        let (surfaces, surface) = (&window.instance.surfaces, window.surface);
        // SAFETY: the surface and the GPU are the instance's, and the family one of the GPU's. What the
        // surface offers is asked once a queue of the GPU is known to present to it.
        unsafe {
            if !surfaces.get_physical_device_surface_support(physical, family, surface)? {
                return Ok(None);
            }
            Ok(Some(Self {
                surface: surfaces.get_physical_device_surface_capabilities(physical, surface)?,
                present_mode: choice::present_mode(
                    &surfaces.get_physical_device_surface_present_modes(physical, surface)?,
                ),
                formats: surfaces.get_physical_device_surface_formats(physical, surface)?,
            }))
        }
    }

    /// What the surface of `window`, a window opened after the device or a surface made again, offers
    /// the device `open`, which draws images of `format`.
    ///
    /// # Errors
    ///
    /// Where the device cannot draw into it.
    pub(super) fn to(open: &Open, window: &Window, format: vk::Format) -> Result<Self, GpuError> {
        let Some(offers) = Self::read(window, open.physical, open.family)
            .map_err(|cause| error("the window's surface cannot be read", cause))?
        else {
            return Err(GpuError(
                "the windows' GPU cannot draw into this window".to_owned(),
            ));
        };
        if !offers.formats.contains(&vk::SurfaceFormatKHR {
            format,
            color_space: vk::ColorSpaceKHR::SRGB_NONLINEAR,
        }) {
            return Err(error(
                "the window offers not the device's format",
                format!("{format:?} among {:?}", offers.formats),
            ));
        }
        Ok(offers)
    }

    pub(super) fn present_mode(&self) -> vk::PresentModeKHR {
        self.present_mode
    }
}

/// An image taken from a window's swap chain, for one frame.
#[derive(Debug)]
pub(crate) struct Image {
    pub(super) handle: vk::Image,
    /// Its place in its swap chain.
    index: u32,
    pub(super) extent: vk::Extent2D,
    /// The number of the frame that draws into it.
    pub(super) frame: u64,
    /// What the frame signals once it is drawn, and its present waits for.
    pub(super) drawn: vk::Semaphore,
    /// Whether the frame was submitted and signals `drawn`: not where it was drawn in part.
    pub(super) whole: bool,
}

/// A window's surface and its swap chain.
pub(in crate::gpu) struct Chain {
    /// None before the first configuration, and after one that was refused.
    images: Option<SwapChain>,
    offers: Offers,
    format: vk::Format,
    window: Rc<Window>,
    open: Rc<Open>,
}

impl Chain {
    /// The chain of `window`, which `offers` what it says to the GPU of `open`, images of `format`
    /// among it; to be configured.
    pub(super) fn new(open: &Rc<Open>, window: Window, offers: Offers, format: vk::Format) -> Self {
        Self {
            images: None,
            offers,
            format,
            window: Rc::new(window),
            open: Rc::clone(open),
        }
    }

    /// Makes the swap chain anew, of images of `size` or of the window's own, and destroys the one
    /// before once nothing uses it.
    pub(in crate::gpu) fn configure(
        &mut self,
        _: &Device,
        size: [u32; 2],
        translucent: bool,
    ) -> Configured {
        let refused = |cause: vk::Result| Configured::Refused(cause.to_string());
        // On X11, the surface's size is its window's, which changes.
        if !choice::follows_the_images(&self.offers.surface) {
            let surfaces = &self.window.instance.surfaces;
            // SAFETY: the surface and the GPU are the instance's, and a queue of the GPU presents to the
            // surface: it was asked as these offers were read.
            let read = unsafe {
                surfaces.get_physical_device_surface_capabilities(
                    self.open.physical,
                    self.window.surface,
                )
            };
            match read {
                Ok(surface) => self.offers.surface = surface,
                Err(cause) => return self.fail("the window's surface", cause, refused),
            }
        }
        let Some(extent) = choice::extent(&self.offers.surface, size) else {
            return Configured::Late;
        };
        // The one before is destroyed as the new one takes its place: nothing may use it by then.
        if let Some(old) = &mut self.images {
            match old.over() {
                Ok(true) => {}
                Ok(false) => return Configured::Late,
                Err(cause) => return self.fail("the wait for the window's images", cause, refused),
            }
        }
        let alpha = choice::alpha(self.offers.surface.supported_composite_alpha, translucent);
        match SwapChain::new(self, extent, alpha) {
            Ok(images) => {
                self.images = Some(images);
                Configured::Done
            }
            Err(cause) => {
                // Vulkan retired it, "even if creation of the new swapchain fails".
                self.images = None;
                self.fail("the window's swap chain", cause, refused)
            }
        }
    }

    /// What `otherwise` says of `cause`, which `what` answered; or the loss of the device, if it is
    /// one.
    fn fail<T>(&self, what: &str, cause: vk::Result, otherwise: impl FnOnce(vk::Result) -> T) -> T {
        if cause == vk::Result::ERROR_DEVICE_LOST {
            self.open.lose(what, cause);
        }
        otherwise(cause)
    }

    /// Takes the next image, for a frame that has room: within [`PATIENCE`] in all.
    pub(in crate::gpu) fn take(&mut self, _: &Device) -> Taken {
        if self.open.lost() {
            return Taken::Late;
        }
        let Some(images) = &mut self.images else {
            return Taken::Outdated;
        };
        match images.take() {
            Ok(taken) => taken,
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Taken::Outdated,
            Err(vk::Result::ERROR_SURFACE_LOST_KHR) => Taken::Lost,
            Err(cause) => {
                self.open.lose("taking an image", cause);
                Taken::Late
            }
        }
    }

    /// Shows `image`.
    pub(in crate::gpu) fn present(&mut self, _: &Device, image: Image) {
        let Some(images) = &mut self.images else {
            return;
        };
        if let Err(cause) = images.present(&image) {
            self.open.lose("presenting an image", cause);
        }
    }

    /// Gives `image` back unshown before the next one is taken, where the GPU has
    /// `VK_EXT_swapchain_maintenance1`; otherwise the chain must be configured again for that.
    pub(in crate::gpu) fn discard(&mut self, image: Image) -> bool {
        if self.open.maintenance.is_none() {
            return true;
        }
        if let Some(images) = &mut self.images {
            images.unshown = Some(image);
        }
        false
    }

    /// Whether the window's images can show what lies behind it.
    pub(in crate::gpu) fn offers_translucency(&self) -> bool {
        self.offers
            .surface
            .supported_composite_alpha
            .contains(vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED)
    }

    /// Makes the surface of the window again, to be configured.
    ///
    /// # Safety
    ///
    /// `handles` are the live display and window that the chain was made on, which outlive it.
    pub(in crate::gpu) unsafe fn remake(
        &mut self,
        _: &Device,
        handles: Handles,
    ) -> Result<(), GpuError> {
        // SAFETY: the caller keeps the handles live while this chain lives, which holds the surface.
        let window = unsafe { Window::new(&self.open.instance, handles) }?;
        self.replace(window)
    }

    /// Puts `window`, the surface of the same window, in the place of the one before.
    pub(super) fn replace(&mut self, window: Window) -> Result<(), GpuError> {
        self.offers = Offers::to(&self.open, &window, self.format)?;
        // The old swap chain goes, then its surface, before a swap chain is made on the new one: a window
        // has one at a time.
        self.images = None;
        self.window = Rc::new(window);
        Ok(())
    }

    /// The number of the last present: Vulkan's surfaces give none.
    #[expect(clippy::unused_self, reason = "Windows' module reads its swap chain")]
    pub(in crate::gpu) fn last_present(&self) -> Option<u32> {
        None
    }

    /// What tells when images showed: nothing here, where the platform's layer does.
    #[expect(clippy::unused_self, reason = "Windows' module reads its swap chain")]
    pub(in crate::gpu) fn reading(&self) -> Option<Result<Reading, Disjoint>> {
        None
    }
}

#[cfg(test)]
impl Chain {
    /// How many images its swap chain has, and how many presents are not known to be over.
    pub(super) fn held(&self) -> Option<(usize, usize)> {
        let images = self.images.as_ref()?;
        Some((images.images.len(), images.presents.len()))
    }
}

/// A swap chain, with what each of its images needs.
///
/// Its semaphores follow Vulkan's rules. The one that a frame signals and its present waits for is
/// its image's own: "Acquiring the image index from vkAcquireNextImageKHR and then waiting on its
/// semaphore or fence guarantees that the previous presentation operation that used the just-acquired
/// image index has completed, which includes the wait on VkPresentInfoKHR::pWaitSemaphores, so the
/// corresponding semaphores can be reused" (Vulkan Guide, "Swapchain Semaphore Reuse"). A frame waits
/// for the taking of its image before it signals the semaphore again.
struct SwapChain {
    handle: vk::SwapchainKHR,
    extent: vk::Extent2D,
    images: Vec<(vk::Image, vk::Semaphore)>,
    /// What the presents signal once they are over, the oldest first, where Vulkan
    /// [tells it](Open::tells_presents): "The application can destroy the wait semaphores associated with
    /// a given presentation operation when at least one of the associated fences is signaled, and can
    /// destroy the swapchain when the fences associated with all past presentation requests referring to
    /// that swapchain have signaled" (`VkSwapchainPresentFenceInfoKHR`).
    presents: VecDeque<vk::Fence>,
    /// The image that a frame drew and did not show, given back before the next one is taken.
    unshown: Option<Image>,
    /// What the last present answered, where no image is to be taken anymore.
    broken: Option<vk::Result>,
    /// The last frame that took an image; 0 before the first.
    last: u64,
    /// Destroyed after the swap chain, as the device.
    window: Rc<Window>,
    open: Rc<Open>,
}

impl SwapChain {
    /// The swap chain of `chain`'s window, of images of `extent` and `alpha`, which takes the place of
    /// the one that it has.
    fn new(
        chain: &Chain,
        extent: vk::Extent2D,
        alpha: vk::CompositeAlphaFlagsKHR,
    ) -> Result<Self, vk::Result> {
        let (open, offers) = (&chain.open, &chain.offers);
        let identity = vk::SurfaceTransformFlagsKHR::IDENTITY;
        let transform = if offers.surface.supported_transforms.contains(identity) {
            identity
        } else {
            offers.surface.current_transform
        };
        let old = chain.images.as_ref().map(|old| old.handle);
        let info = vk::SwapchainCreateInfoKHR::default()
            .surface(chain.window.surface)
            .min_image_count(choice::image_count(&offers.surface))
            .image_format(chain.format)
            .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
            .image_extent(extent)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(transform)
            .composite_alpha(alpha)
            .present_mode(offers.present_mode)
            .clipped(true)
            .old_swapchain(old.unwrap_or_default());
        // SAFETY: the surface is live and has no other swap chain than the old one; it offers the GPU
        // this format, this alpha, this mode, this count and this extent, all chosen among its offers.
        let handle = unsafe { open.swap_chains.create_swapchain(&info, None) }?;
        let mut made = Self {
            handle,
            extent,
            images: Vec::new(),
            presents: VecDeque::new(),
            unshown: None,
            broken: None,
            last: 0,
            window: Rc::clone(&chain.window),
            open: Rc::clone(open),
        };
        // SAFETY: the swap chain was just made on this device. What is made before a failure is
        // destroyed with it.
        unsafe {
            for image in open.swap_chains.get_swapchain_images(handle)? {
                made.images.push((image, semaphore(open)?));
            }
        }
        Ok(made)
    }

    /// Whether nothing uses the swap chain anymore, the frames waited for within [`PATIENCE`].
    fn over(&mut self) -> Result<bool, vk::Result> {
        self.open.over(self.last, &mut self.presents, PATIENCE)
    }

    /// Takes the next image once a frame has room; Vulkan's refusal where the swap chain or its surface
    /// gives none anymore.
    fn take(&mut self) -> Result<Taken, vk::Result> {
        if let Some(broken) = self.broken {
            return Err(broken);
        }
        let start = Instant::now();
        let left = || PATIENCE.saturating_sub(start.elapsed());
        let open = Rc::clone(&self.open);
        let Some(slot) = open.next(left())? else {
            return Ok(Taken::Late);
        };
        if let Some(unshown) = self.unshown.take() {
            if !open.finish(unshown.frame, left())? {
                self.unshown = Some(unshown);
                return Ok(Taken::Late);
            }
            self.give_back(&unshown)?;
        }
        let given = within(left(), |left| {
            // SAFETY: the swap chain is live and its images not all taken: each was presented or given
            // back. The slot's semaphore is unsignaled and nothing waits for it: the frame that waited
            // for its last signal is finished.
            let answered = unsafe {
                open.swap_chains.acquire_next_image(
                    self.handle,
                    nanoseconds(left),
                    slot.taken,
                    vk::Fence::null(),
                )
            };
            match answered {
                Ok(given) => Ok(Some(given)),
                Err(vk::Result::TIMEOUT | vk::Result::NOT_READY) => Ok(None),
                Err(cause) => Err(cause),
            }
        })?;
        let Some((index, suboptimal)) = given else {
            return Ok(Taken::Late);
        };
        self.last = open.begin();
        let (handle, drawn) = self.images[index as usize];
        let image = Image {
            handle,
            index,
            extent: self.extent,
            frame: self.last,
            drawn,
            whole: false,
        };
        Ok(if suboptimal {
            Taken::Suboptimal(image)
        } else {
            Taken::Image(image)
        })
    }

    /// Gives back `image`, whose frame is finished, to a swap chain that never showed it.
    fn give_back(&mut self, image: &Image) -> Result<(), vk::Result> {
        let open = &self.open;
        let Some(maintenance) = &open.maintenance else {
            return Ok(());
        };
        let indices = [image.index];
        let info = vk::ReleaseSwapchainImagesInfoEXT::default()
            .swapchain(self.handle)
            .image_indices(&indices);
        // SAFETY: the image was taken from this swap chain and not presented, and all that used it has
        // "completed execution", as `vkReleaseSwapchainImagesEXT` asks: its frame is finished.
        unsafe { maintenance.release_swapchain_images(&info) }?;
        if image.whole {
            // Its frame signaled it, and no present waited for it: it cannot be signaled again.
            let fresh = semaphore(open)?;
            let old = std::mem::replace(&mut self.images[image.index as usize].1, fresh);
            // SAFETY: the semaphore is the device's, and the only frame that used it is finished.
            unsafe { open.functions.destroy_semaphore(old, None) };
        }
        Ok(())
    }

    /// Shows `image`, once its frame has drawn it; an error where the device cannot go on.
    fn present(&mut self, image: &Image) -> Result<(), vk::Result> {
        assert!(image.whole, "an image drawn in part is not shown");
        let open = Rc::clone(&self.open);
        let over = self.fence()?.map(|fence| [fence]);
        let mut tells = vk::SwapchainPresentFenceInfoEXT::default();
        let (drawn, chains, indices) = ([image.drawn], [self.handle], [image.index]);
        let mut info = vk::PresentInfoKHR::default()
            .wait_semaphores(&drawn)
            .swapchains(&chains)
            .image_indices(&indices);
        if let Some(over) = &over {
            tells = tells.fences(over);
            info = info.push_next(&mut tells);
        }
        // SAFETY: the image was taken from this swap chain, and its frame, submitted to this queue,
        // leaves it in the layout that is shown and signals the semaphore, which nothing else waits for.
        // The fence is unsignaled, and nothing else signals it.
        let answered = unsafe { open.swap_chains.queue_present(open.queue, &info) };
        // On a swap chain or a surface that no longer works, "the set of queue operations are still
        // considered to be enqueued", so that the fence is signaled; not where Vulkan lacks memory.
        let refused = matches!(
            answered,
            Err(vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)
        );
        for fence in over.into_iter().flatten() {
            if refused {
                // SAFETY: the fence is the device's, and Vulkan left it as it was: nothing uses it.
                unsafe { open.functions.destroy_fence(fence, None) };
            } else {
                self.presents.push_back(fence);
            }
        }
        match answered {
            // The next image's taking says it again.
            Ok(_suboptimal) => Ok(()),
            Err(
                cause @ (vk::Result::ERROR_OUT_OF_DATE_KHR | vk::Result::ERROR_SURFACE_LOST_KHR),
            ) => {
                self.broken = Some(cause);
                Ok(())
            }
            Err(cause) => Err(cause),
        }
    }

    /// An unsignaled fence, for a present, where Vulkan tells their end: the oldest one's, if it is
    /// over, or a new one. There are thus about as many as images, however many are shown: a driver that
    /// leaves twice as many unsignaled signals none, since an image is given again only once its present
    /// before is over.
    fn fence(&mut self) -> Result<Option<vk::Fence>, vk::Result> {
        let open = &self.open;
        if !open.tells_presents() {
            return Ok(None);
        }
        let functions = &open.functions;
        if let Some(&oldest) = self.presents.front()
            // SAFETY: the fence is the device's, as every one of these.
            && unsafe { functions.get_fence_status(oldest) }?
        {
            // SAFETY: as above; it is signaled, so that the present that had it uses it no more.
            unsafe { functions.reset_fences(&[oldest]) }?;
            self.presents.pop_front();
            return Ok(Some(oldest));
        }
        if self.presents.len() >= 2 * self.images.len() {
            open.forget_presents();
            return Ok(None);
        }
        // SAFETY: the device is live.
        unsafe { functions.create_fence(&vk::FenceCreateInfo::default(), None) }.map(Some)
    }
}

impl Drop for SwapChain {
    fn drop(&mut self) {
        if !self.open.done_with(self.last, &mut self.presents) {
            // The GPU may still use them: they are kept, with the device and the surface.
            std::mem::forget(Rc::clone(&self.window));
            std::mem::forget(Rc::clone(&self.open));
            return;
        }
        let functions = &self.open.functions;
        // SAFETY: the frames that drew into the images are finished, and the presents that showed them
        // over, so that nothing uses the swap chain nor its semaphores; nor its fences, if any is left: the
        // device is lost then, and has no work anymore. Each is the device's, destroyed once.
        unsafe {
            for (_, drawn) in &self.images {
                functions.destroy_semaphore(*drawn, None);
            }
            for present in &self.presents {
                functions.destroy_fence(*present, None);
            }
            self.open.swap_chains.destroy_swapchain(self.handle, None);
        }
    }
}

/// A semaphore of the device's, unsignaled.
fn semaphore(open: &Open) -> Result<vk::Semaphore, vk::Result> {
    // SAFETY: the device is live.
    unsafe {
        open.functions
            .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)
    }
}
