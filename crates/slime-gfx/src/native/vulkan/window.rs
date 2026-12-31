//! A window: how Vulkan knows it, and the format and the pace of its images, which [`frames`] lends.

mod frames;

use std::collections::VecDeque;
use std::ffi::CStr;
use std::sync::{Arc, Mutex};

#[cfg(test)]
use ash::ext;
use ash::{khr, vk};
use raw_window_handle::{HandleError, RawDisplayHandle, RawWindowHandle};

use super::adapter::Adapter;
use super::device::{Device, Opened, Opening, lock};
use super::instance::{Instance, validation_is_asked};
use super::pipeline::format;
use crate::error::GfxError;
use crate::native::submissions::{Lost, Number};
use crate::render_target::TextureFormat;
use crate::surface::{Acquired, MOST_UNFINISHED, PresentMode, WindowHandles, choose_present_mode};

use frames::Chain;
pub(crate) use frames::{Frame, Loan};

/// The windowing systems that the engine opens windows on by its own Vulkan: those of Linux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum System {
    Wayland,
    Xlib,
    Xcb,
    /// No system: images shown to nobody, for the tests without a compositor.
    #[cfg(test)]
    Headless,
}

impl System {
    /// That of `window`.
    fn of(window: &dyn WindowHandles) -> Result<Self, HandleError> {
        match window.display_handle()?.as_raw() {
            RawDisplayHandle::Wayland(_) => Ok(Self::Wayland),
            RawDisplayHandle::Xlib(_) => Ok(Self::Xlib),
            RawDisplayHandle::Xcb(_) => Ok(Self::Xcb),
            // A system where the engine does not run stands for none.
            #[cfg(test)]
            RawDisplayHandle::Haiku(_) => Ok(Self::Headless),
            _ => Err(HandleError::NotSupported),
        }
    }

    /// The extension by which Vulkan knows its windows.
    pub(super) fn extension(self) -> &'static CStr {
        match self {
            Self::Wayland => khr::wayland_surface::NAME,
            Self::Xlib => khr::xlib_surface::NAME,
            Self::Xcb => khr::xcb_surface::NAME,
            #[cfg(test)]
            Self::Headless => ext::headless_surface::NAME,
        }
    }
}

/// A window, as Vulkan knows it. The images shown there hold it, and it holds what must outlive it: the
/// window and the instance.
pub(super) struct Surface {
    functions: khr::surface::Instance,
    raw: vk::SurfaceKHR,
    window: Arc<dyn WindowHandles>,
    instance: Arc<Instance>,
}

impl Surface {
    /// Makes that of `window`, by an instance opened for its system.
    ///
    /// # Errors
    ///
    /// [`GfxError::CreateSurface`] if the window is gone, or if the driver refuses it.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn new(instance: &Arc<Instance>, window: &Arc<dyn WindowHandles>) -> Result<Self, GfxError> {
        let gone = |error: HandleError| GfxError::CreateSurface(Box::new(error));
        let (entry, of) = (&instance.entry, &instance.raw);
        let display = window.display_handle().map_err(gone)?.as_raw();
        #[cfg(test)]
        let headless = matches!(display, RawDisplayHandle::Haiku(_)).then(|| {
            let info = vk::HeadlessSurfaceCreateInfoEXT::default();
            // SAFETY: the instance has the extension of this system.
            unsafe {
                ext::headless_surface::Instance::new(entry, of).create_headless_surface(&info, None)
            }
        });
        #[cfg(not(test))]
        let headless: Option<Result<vk::SurfaceKHR, vk::Result>> = None;
        let made = if let Some(made) = headless {
            made
        } else {
            match (display, window.window_handle().map_err(gone)?.as_raw()) {
                (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(window)) => {
                    let info = vk::WaylandSurfaceCreateInfoKHR::default()
                        .display(display.display.as_ptr())
                        .surface(window.surface.as_ptr());
                    // SAFETY: here and below, the instance has the extension of this system, and what the
                    // window's handles name lives as long as the window, which this holds.
                    unsafe {
                        khr::wayland_surface::Instance::new(entry, of)
                            .create_wayland_surface(&info, None)
                    }
                }
                (RawDisplayHandle::Xlib(display), RawWindowHandle::Xlib(window)) => {
                    let display = display
                        .display
                        .ok_or_else(|| gone(HandleError::Unavailable))?;
                    let info = vk::XlibSurfaceCreateInfoKHR::default()
                        .dpy(display.as_ptr())
                        .window(window.window);
                    // SAFETY: as above.
                    unsafe {
                        khr::xlib_surface::Instance::new(entry, of).create_xlib_surface(&info, None)
                    }
                }
                (RawDisplayHandle::Xcb(display), RawWindowHandle::Xcb(window)) => {
                    let connection = display.connection;
                    let connection = connection.ok_or_else(|| gone(HandleError::Unavailable))?;
                    let info = vk::XcbSurfaceCreateInfoKHR::default()
                        .connection(connection.as_ptr())
                        .window(window.window.get());
                    // SAFETY: as above.
                    unsafe {
                        khr::xcb_surface::Instance::new(entry, of).create_xcb_surface(&info, None)
                    }
                }
                _ => return Err(gone(HandleError::NotSupported)),
            }
        };
        Ok(Self {
            functions: khr::surface::Instance::new(entry, of),
            raw: made.map_err(|error| GfxError::CreateSurface(Box::new(error)))?,
            window: Arc::clone(window),
            instance: Arc::clone(instance),
        })
    }

    /// Whether the queues `family` of `adapter` show images there. Not if the driver cannot tell, as for a
    /// window that is gone, which the log says.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn takes(&self, adapter: vk::PhysicalDevice, family: u32) -> bool {
        // SAFETY: the adapter is one of the instance's, and has such a family.
        let takes = unsafe {
            self.functions
                .get_physical_device_surface_support(adapter, family, self.raw)
        };
        takes.unwrap_or_else(|error| {
            tracing::warn!(%error, "a GPU does not tell whether it shows images in the window");
            false
        })
    }

    /// What the window allows now of the images of `adapter`, their count and their size among others.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn allowed(
        &self,
        adapter: vk::PhysicalDevice,
    ) -> Result<vk::SurfaceCapabilitiesKHR, vk::Result> {
        // SAFETY: the adapter is one of the instance's, which shows images there.
        unsafe {
            self.functions
                .get_physical_device_surface_capabilities(adapter, self.raw)
        }
    }
}

impl Drop for Surface {
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn drop(&mut self) {
        // SAFETY: made by the instance, which still lives; every swapchain made there held this, and so is
        // destroyed; destroyed once, here.
        unsafe { self.functions.destroy_surface(self.raw, None) };
    }
}

/// What the images of a window are like, whatever their size.
#[derive(Clone, Copy, Debug)]
struct Look {
    format: TextureFormat,
    pace: vk::PresentModeKHR,
    usage: vk::ImageUsageFlags,
    alpha: vk::CompositeAlphaFlagsKHR,
}

impl Look {
    /// What `surface` offers of what the engine asks, on `adapter`.
    ///
    /// # Errors
    ///
    /// [`GfxError::SurfaceFormat`] if it has no format of the engine's; [`GfxError::CreateSurface`] if it
    /// does not tell.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn choose(
        surface: &Surface,
        adapter: vk::PhysicalDevice,
        asked: PresentMode,
    ) -> Result<Self, GfxError> {
        let failed = |error: vk::Result| GfxError::CreateSurface(Box::new(error));
        let functions = &surface.functions;
        // SAFETY: here and below, the adapter is one of the instance's, which shows images there.
        let formats =
            unsafe { functions.get_physical_device_surface_formats(adapter, surface.raw) }
                .map_err(failed)?;
        // SAFETY: as above.
        let paces =
            unsafe { functions.get_physical_device_surface_present_modes(adapter, surface.raw) }
                .map_err(failed)?;
        let allowed = surface.allowed(adapter).map_err(failed)?;

        let taken = first_taken(&formats).ok_or_else(|| GfxError::SurfaceFormat {
            offered: format!("{formats:?}"),
        })?;
        let mailbox = paces.contains(&vk::PresentModeKHR::MAILBOX);
        let pace = match choose_present_mode(asked, mailbox) {
            PresentMode::Mailbox => vk::PresentModeKHR::MAILBOX,
            PresentMode::Fifo => vk::PresentModeKHR::FIFO,
        };
        // Drawn into, which every window allows, and copied where this one does.
        let usage = vk::ImageUsageFlags::COLOR_ATTACHMENT
            | (allowed.supported_usage_flags & vk::ImageUsageFlags::TRANSFER_SRC);
        let opaque = vk::CompositeAlphaFlagsKHR::OPAQUE;
        let alphas = allowed.supported_composite_alpha;
        tracing::info!(format = ?taken, present_mode = ?pace, "window surface");
        tracing::debug!(
            ?formats,
            ?paces,
            ?allowed,
            "what the window's surface supports"
        );
        Ok(Self {
            format: taken,
            pace,
            usage,
            alpha: if alphas.contains(opaque) {
                opaque
            } else {
                // Set by the windowing system, where a window has no other: the engine asks for none.
                vk::CompositeAlphaFlagsKHR::INHERIT
            },
        })
    }
}

/// The first of `offered` that the engine draws a window in, by an sRGB encoding, shown as sRGB.
fn first_taken(offered: &[vk::SurfaceFormatKHR]) -> Option<TextureFormat> {
    const TAKEN: [TextureFormat; 2] =
        [TextureFormat::Bgra8UnormSrgb, TextureFormat::Rgba8UnormSrgb];
    let shown_as = vk::ColorSpaceKHR::SRGB_NONLINEAR;
    offered
        .iter()
        .filter(|offered| offered.color_space == shown_as)
        .find_map(|offered| {
            TAKEN
                .into_iter()
                .find(|&ours| format(ours) == offered.format)
        })
}

/// How many images a window has, of what it `allows`: those that the GPU has not finished, and the one that
/// it shows.
fn image_count(allowed: &vk::SurfaceCapabilitiesKHR) -> u32 {
    let most = match allowed.max_image_count {
        0 => u32::MAX,
        most => most,
    };
    (MOST_UNFINISHED as u32 + 1).clamp(allowed.min_image_count, most)
}

/// A window that the engine's own Vulkan draws into.
pub(crate) struct Window {
    /// Its images, once it is configured.
    chain: Option<Arc<Chain>>,
    surface: Arc<Surface>,
    device: Arc<Device>,
    adapter: vk::PhysicalDevice,
    look: Look,
    /// The last submission of each image shown, those that ended aside.
    shown: Arc<Mutex<VecDeque<Number>>>,
}

impl std::fmt::Debug for Window {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Window")
            .field("look", &self.look)
            .finish_non_exhaustive()
    }
}

impl Window {
    /// Opens the best card that shows images in `window`, as `opening` says, and what draws there, to be
    /// [configured](Self::configure) first.
    ///
    /// # Errors
    ///
    /// Why none opens, as [`Gpu::new_for_window`](crate::Gpu::new_for_window) says.
    pub(crate) fn open(
        window: &Arc<dyn WindowHandles>,
        pace: PresentMode,
        opening: Opening<'_>,
    ) -> Result<(Opened, Self), GfxError> {
        let system = System::of(window.as_ref());
        let system = system.map_err(|error| GfxError::CreateSurface(Box::new(error)))?;
        let validation = validation_is_asked();
        let instance = match Instance::open(validation, Some(system)) {
            Err(error @ GfxError::CreateSurface(_)) => {
                // Without any driver the loader knows no window either: that is then what is told.
                Adapter::choose(&Instance::open(validation, None)?, None)?;
                return Err(error);
            }
            opened => Arc::new(opened?),
        };
        Self::open_by(instance, window, pace, opening)
    }

    /// As [`open`](Self::open), by an instance opened before.
    pub(super) fn open_by(
        instance: Arc<Instance>,
        window: &Arc<dyn WindowHandles>,
        pace: PresentMode,
        opening: Opening<'_>,
    ) -> Result<(Opened, Self), GfxError> {
        let surface = Arc::new(Surface::new(&instance, window)?);
        let (opened, adapter) = Device::open_by(instance, Some(&surface), opening)?;
        let window = Self {
            chain: None,
            look: Look::choose(&surface, adapter, pace)?,
            surface,
            device: Arc::clone(&opened.device),
            adapter,
            shown: Arc::default(),
        };
        Ok((opened, window))
    }

    pub(crate) fn format(&self) -> TextureFormat {
        self.look.format
    }

    /// Whether its images can be copied.
    pub(crate) fn is_copied(&self) -> bool {
        self.look.usage.contains(vk::ImageUsageFlags::TRANSFER_SRC)
    }

    /// Gives the window images of `size`, no side of which is 0, in the place of those that it has, no one
    /// of which is lent. It waits until the GPU has finished with these.
    ///
    /// # Errors
    ///
    /// Why the driver refuses, which may be the loss of the device: the window is then
    /// [renewed](Self::renew), if the device still works, before it lends an image.
    pub(crate) fn configure(&mut self, size: (u32, u32)) -> Result<(), String> {
        let refused = |what: &str, error: vk::Result| {
            if error == vk::Result::ERROR_DEVICE_LOST {
                self.device.lost_by(what, error);
            }
            format!("{what} failed: {error}")
        };
        let allowed = (self.surface.allowed(self.adapter))
            .map_err(|error| refused("asking what the window allows", error))?;
        let before = self.chain.take();
        let count = image_count(&allowed);
        let chain = Chain::new(
            &self.device,
            &self.surface,
            &self.look,
            (size, count),
            before.as_deref(),
        );
        let chain = chain.map_err(|error| refused("making the window's images", error))?;
        self.chain = Some(Arc::new(chain));
        Ok(())
    }

    /// The next image to draw into, once the window is [configured](Self::configure), and if the one before
    /// was given back. It waits a second at most.
    pub(crate) fn acquire(&mut self) -> Acquired<Frame> {
        let chain = self.chain.as_ref().expect("the window is configured");
        chain.lend(self.is_copied(), &self.shown)
    }

    /// Makes anew what Vulkan knows the window by, which was lost: to be configured first.
    ///
    /// # Errors
    ///
    /// Why the driver refuses: the window is as before, without images.
    pub(crate) fn renew(&mut self) -> Result<(), String> {
        // Before the new one is there: a window has the images of one alone.
        self.chain = None;
        let made = Surface::new(&self.surface.instance, &self.surface.window);
        let made = made.map_err(|error| match error {
            GfxError::CreateSurface(why) => why.to_string(),
            error => error.to_string(),
        })?;
        self.surface = Arc::new(made);
        Ok(())
    }

    /// Whether the GPU has at most `left` of the images shown to finish, or the device is lost.
    pub(crate) fn finished_down_to(&self, left: usize) -> bool {
        finished_down_to(&mut lock(&self.shown), left, |number| {
            self.device.has_ended(number)
        })
    }
}

/// Whether at most `left` of the images `shown` are to be finished, as `has_ended` tells of the submission of
/// each, or the device is lost. Those that are finished go.
fn finished_down_to<N: Copy>(
    shown: &mut VecDeque<N>,
    left: usize,
    has_ended: impl Fn(N) -> Result<bool, Lost>,
) -> bool {
    while shown.len() > left {
        match has_ended(shown[0]) {
            Ok(true) => shown.pop_front(),
            Ok(false) => return false,
            Err(Lost) => return true,
        };
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_drawn_in_the_first_srgb_format_that_it_shows_as_srgb() {
        let offered = |format, color_space| vk::SurfaceFormatKHR {
            format,
            color_space,
        };
        let srgb = vk::ColorSpaceKHR::SRGB_NONLINEAR;
        let wide = vk::ColorSpaceKHR::EXTENDED_SRGB_LINEAR_EXT;
        let (bgra, rgba) = (vk::Format::B8G8R8A8_SRGB, vk::Format::R8G8B8A8_SRGB);
        let formats = [
            offered(vk::Format::B8G8R8A8_UNORM, srgb),
            offered(bgra, wide),
            offered(rgba, srgb),
            offered(bgra, srgb),
        ];
        assert_eq!(first_taken(&formats), Some(TextureFormat::Rgba8UnormSrgb));
        assert_eq!(first_taken(&formats[..2]), None);
    }

    /// lavapipe finishes an image before it shows it, and is never behind.
    #[test]
    fn a_window_has_room_once_the_gpu_keeps_up_or_is_lost() {
        let mut shown = VecDeque::from([1, 2, 3]);
        let ended = |last| move |number| Ok(number <= last);
        assert!(!finished_down_to(&mut shown, 1, ended(0)));
        assert!(!finished_down_to(&mut shown, 1, ended(1)));
        assert_eq!(shown, [2, 3], "those finished are counted no more");
        assert!(finished_down_to(&mut shown, 1, ended(2)));
        assert!(!finished_down_to(&mut shown, 0, ended(2)));
        assert!(finished_down_to(&mut shown, 0, |_| Err(Lost)));
    }

    #[test]
    fn a_window_has_three_images_or_what_it_allows() {
        let count = |min_image_count, max_image_count| {
            image_count(&vk::SurfaceCapabilitiesKHR {
                min_image_count,
                max_image_count,
                ..vk::SurfaceCapabilitiesKHR::default()
            })
        };
        assert_eq!(count(1, 0), 3);
        assert_eq!(count(4, 0), 4);
        assert_eq!(count(1, 2), 2);
    }
}
