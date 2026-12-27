//! Vulkan's library and its instance, which outlive a lost device, and the windows' surfaces, which
//! the instance makes.

use std::ffi::CStr;
use std::rc::Rc;

use ash::{khr, vk};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

use super::super::{GpuError, Handles, error};
use super::validation::{self, Heard, Installed};

/// Vulkan, opened for the windows of one platform.
pub(in crate::gpu) struct Instance {
    pub(super) functions: ash::Instance,
    pub(super) surfaces: khr::surface::Instance,
    /// Whether the instance gives what the device's `VK_EXT_swapchain_maintenance1` needs of it.
    pub(super) maintained: bool,
    /// Where the validation layer speaks, if it is installed.
    listener: Option<Listener>,
    /// What the layer counts its messages in, by its address, until the instance is destroyed.
    _heard: Heard,
    /// The library, whose functions all the others are.
    pub(super) library: ash::Entry,
}

struct Listener {
    functions: ash::ext::debug_utils::Instance,
    messenger: vk::DebugUtilsMessengerEXT,
}

impl Instance {
    /// Opens Vulkan for the windows of `display`.
    pub(super) fn new(display: RawDisplayHandle) -> Result<Rc<Self>, GpuError> {
        let platform = match display {
            RawDisplayHandle::Wayland(_) => khr::wayland_surface::NAME,
            RawDisplayHandle::Xcb(_) => khr::xcb_surface::NAME,
            other => {
                return Err(error(
                    "Vulkan is opened on Wayland or X11 alone",
                    format!("not on {other:?}"),
                ));
            }
        };
        // SAFETY: the library is the system's loader of Vulkan, whose start and end do as Vulkan
        // says.
        let library = unsafe { ash::Entry::load() }
            .map_err(|cause| error("Vulkan's library cannot be opened", cause))?;
        Self::with(library, platform, true, Heard::default()).map(Rc::new)
    }

    /// Opens Vulkan, of `library`, with `platform`, the extension that makes the windows' surfaces,
    /// and, where `maintenance`, with what the device's `VK_EXT_swapchain_maintenance1` needs, if it is
    /// there. The validation layer, if it is, counts its messages in `heard`.
    pub(super) fn with(
        library: ash::Entry,
        platform: &CStr,
        maintenance: bool,
        heard: Heard,
    ) -> Result<Self, GpuError> {
        // SAFETY: the library is loaded, and the call only reads its version.
        let version = unsafe { library.try_enumerate_instance_version() }
            .ok()
            .flatten()
            .unwrap_or(vk::API_VERSION_1_0);
        if version < vk::API_VERSION_1_1 {
            return Err(GpuError(
                "Vulkan's library knows Vulkan 1.0 alone, and uwui draws with 1.1".to_owned(),
            ));
        }
        // SAFETY: the library is loaded, and the call only reads what is installed.
        let offered = unsafe { library.enumerate_instance_extension_properties(None) }
            .map_err(|cause| error("Vulkan's extensions cannot be read", cause))?;
        let offers = |name: &CStr| {
            offered
                .iter()
                .any(|each| each.extension_name_as_c_str() == Ok(name))
        };
        let mut extensions = vec![khr::surface::NAME, platform];
        if let Some(missing) = extensions.iter().find(|name| !offers(name)) {
            return Err(error(
                "no driver of Vulkan's draws into windows here",
                format!("none offers {}", missing.to_string_lossy()),
            ));
        }
        let maintenances = [
            vk::EXT_SURFACE_MAINTENANCE1_NAME,
            khr::get_surface_capabilities2::NAME,
        ];
        let maintained = maintenance && maintenances.iter().all(|name| offers(name));
        if maintained {
            extensions.extend(maintenances);
        }

        let Installed { layer, settings } = Installed::found(&library);
        let layers = [validation::LAYER.as_ptr()];
        let yes = vk::TRUE;
        let checks = [vk::LayerSettingEXT {
            // The layer reads one `VkBool32` there, at its alignment, as the instance is made.
            value_count: 1,
            p_values: (&raw const yes).cast(),
            ..vk::LayerSettingEXT::default()
                .layer_name(validation::LAYER)
                .setting_name(c"validate_sync")
                .ty(vk::LayerSettingTypeEXT::BOOL32)
        }];
        let mut checks = vk::LayerSettingsCreateInfoEXT::default().settings(&checks);
        let listening = validation::listening(&heard);
        // Hears what is wrong as the instance is made and destroyed, which its own does not.
        let mut listening_around = listening;
        let program = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_1);
        let mut info = vk::InstanceCreateInfo::default().application_info(&program);
        if layer {
            extensions.push(ash::ext::debug_utils::NAME);
            info = info
                .enabled_layer_names(&layers)
                .push_next(&mut listening_around);
        }
        if settings {
            extensions.push(vk::EXT_LAYER_SETTINGS_NAME);
            info = info.push_next(&mut checks);
        }
        let extensions: Vec<_> = extensions.iter().map(|name| name.as_ptr()).collect();
        let info = info.enabled_extension_names(&extensions);
        // SAFETY: the description is whole, and what it points to lives for the call, but for the
        // counter of messages, which this instance holds. Every extension is offered by the library, or
        // by the layer, which is there.
        let functions = unsafe { library.create_instance(&info, None) }
            .map_err(|cause| error("Vulkan does not start", cause))?;
        let surfaces = khr::surface::Instance::new(&library, &functions);
        let mut instance = Self {
            functions,
            surfaces,
            maintained,
            listener: None,
            _heard: heard,
            library,
        };
        if layer {
            let functions =
                ash::ext::debug_utils::Instance::new(&instance.library, &instance.functions);
            // SAFETY: the instance is live, its extension turned on, and it holds the counter that the
            // messenger writes.
            match unsafe { functions.create_debug_utils_messenger(&listening, None) } {
                Ok(messenger) => {
                    tracing::info!("Vulkan's validation layer checks every call");
                    instance.listener = Some(Listener {
                        functions,
                        messenger,
                    });
                }
                Err(cause) => {
                    tracing::warn!(%cause, "Vulkan's validation layer cannot be heard");
                }
            }
        }
        Ok(instance)
    }

    /// Vulkan's own function that finds every other, for the renderer.
    pub(super) fn get_instance_proc_addr(&self) -> vk::PFN_vkGetInstanceProcAddr {
        self.library.static_fn().get_instance_proc_addr
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        // SAFETY: every device and every surface holds this instance, so all are gone; the messenger is
        // the instance's, and each is destroyed once. The counter of messages goes after this.
        unsafe {
            if let Some(listener) = &self.listener {
                listener
                    .functions
                    .destroy_debug_utils_messenger(listener.messenger, None);
            }
            self.functions.destroy_instance(None);
        }
    }
}

/// A window, as Vulkan's surface of it.
pub(super) struct Window {
    pub(super) surface: vk::SurfaceKHR,
    pub(super) instance: Rc<Instance>,
}

impl Window {
    /// The surface of the window of `handles`.
    ///
    /// # Safety
    ///
    /// `handles` are a live display and a window of it, which outlive the value returned.
    pub(super) unsafe fn new(instance: &Rc<Instance>, handles: Handles) -> Result<Self, GpuError> {
        let (library, functions) = (&instance.library, &instance.functions);
        // SAFETY: the caller keeps the handles live while the surface lives; the instance was opened for
        // the display's platform, whose extension it turned on.
        let made = unsafe {
            match handles {
                (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(window)) => {
                    let info = vk::WaylandSurfaceCreateInfoKHR::default()
                        .display(display.display.as_ptr())
                        .surface(window.surface.as_ptr());
                    khr::wayland_surface::Instance::new(library, functions)
                        .create_wayland_surface(&info, None)
                }
                (RawDisplayHandle::Xcb(display), RawWindowHandle::Xcb(window)) => {
                    let connection = display.connection.ok_or_else(|| {
                        GpuError("the X server's connection is not known".to_owned())
                    })?;
                    let info = vk::XcbSurfaceCreateInfoKHR::default()
                        .connection(connection.as_ptr())
                        .window(window.window.get());
                    khr::xcb_surface::Instance::new(library, functions)
                        .create_xcb_surface(&info, None)
                }
                (_, window) => {
                    return Err(error(
                        "Vulkan draws into windows of Wayland or X11 alone",
                        format!("not into {window:?}"),
                    ));
                }
            }
        };
        let surface = made.map_err(|cause| error("the window's surface cannot be made", cause))?;
        Ok(Self {
            surface,
            instance: Rc::clone(instance),
        })
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: the surface is the instance's, destroyed once; each swap chain made on it holds this
        // window, so none is left.
        unsafe { self.instance.surfaces.destroy_surface(self.surface, None) };
    }
}
