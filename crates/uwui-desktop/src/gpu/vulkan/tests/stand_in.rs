//! Functions that stand in for Vulkan's own, between the host and the driver, and imitate what no
//! driver of CI's does: a window that a compositor's handles name, or that has a size of its own, as
//! X11's, a driver that signals no present's fence, a GPU that never answers, a device that is lost, a
//! present refused. They also keep what the host asked for.
//!
//! All is a thread's own: a test and its device run on one.

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char};
use std::sync::OnceLock;
use std::time::Duration;

use ash::vk;

thread_local! {
    /// The size of every window, as an X11 surface tells it; none where the images decide it.
    pub(super) static WINDOW: Cell<Option<[u32; 2]>> = const { Cell::new(None) };
    /// Whether the driver never signals the fence of a present.
    pub(super) static FORGETS: Cell<bool> = const { Cell::new(false) };
    /// Whether the GPU never answers: no fence is seen signaled.
    pub(super) static SILENT: Cell<bool> = const { Cell::new(false) };
    /// Whether the device is lost, as each wait answers.
    pub(super) static LOST: Cell<bool> = const { Cell::new(false) };
    /// What the next present answers, whatever became of it.
    pub(super) static REFUSES: Cell<Option<vk::Result>> = const { Cell::new(None) };
    /// Whether the drivers say that they passed no version of Vulkan's conformance tests.
    pub(super) static UNTESTED: Cell<bool> = const { Cell::new(false) };
    /// Whether no queue shows images in any window.
    pub(super) static UNSHOWN: Cell<bool> = const { Cell::new(false) };
    /// Whether the windows take images of floats alone, which the canvas does not draw.
    pub(super) static FLOATS: Cell<bool> = const { Cell::new(false) };

    /// Whether the test copies the images of the swap chains made, which the host never asks.
    pub(super) static COPIED: Cell<bool> = const { Cell::new(false) };

    /// The time spent waiting for fences that were not signaled by then.
    pub(super) static IN_VAIN: Cell<Duration> = const { Cell::new(Duration::ZERO) };
    /// The waits for an idle queue, which have no limit.
    pub(super) static IDLE_WAITS: Cell<u32> = const { Cell::new(0) };
    /// The swap chains asked for.
    pub(super) static MADE: RefCell<Vec<Made>> = const { RefCell::new(Vec::new()) };

    static OWN: Own = const { Own {
        device: Cell::new(None),
        properties: Cell::new(None),
        support: Cell::new(None),
        formats: Cell::new(None),
        capabilities: Cell::new(None),
        make: Cell::new(None),
        present: Cell::new(None),
        wait: Cell::new(None),
        status: Cell::new(None),
        queue_idle: Cell::new(None),
        device_idle: Cell::new(None),
    } };
}

/// A swap chain asked for.
pub(super) struct Made {
    pub(super) alpha: vk::CompositeAlphaFlagsKHR,
    /// Whether it is given the one whose place it takes.
    pub(super) replaces: bool,
}

/// The functions behind those that stand in, once they are found.
struct Own {
    device: Cell<Option<vk::PFN_vkGetDeviceProcAddr>>,
    properties: Cell<Option<vk::PFN_vkGetPhysicalDeviceProperties2>>,
    support: Cell<Option<vk::PFN_vkGetPhysicalDeviceSurfaceSupportKHR>>,
    formats: Cell<Option<vk::PFN_vkGetPhysicalDeviceSurfaceFormatsKHR>>,
    capabilities: Cell<Option<vk::PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR>>,
    make: Cell<Option<vk::PFN_vkCreateSwapchainKHR>>,
    present: Cell<Option<vk::PFN_vkQueuePresentKHR>>,
    wait: Cell<Option<vk::PFN_vkWaitForFences>>,
    status: Cell<Option<vk::PFN_vkGetFenceStatus>>,
    queue_idle: Cell<Option<vk::PFN_vkQueueWaitIdle>>,
    device_idle: Cell<Option<vk::PFN_vkDeviceWaitIdle>>,
}

/// What `which` holds of the functions behind.
fn own<T: Copy>(which: impl Fn(&Own) -> &Cell<Option<T>>) -> T {
    OWN.with(|own| which(own).get())
        .expect("found before it is called")
}

/// Vulkan's library, never closed: a test whose GPU never answers keeps its device.
fn library() -> &'static ash::Entry {
    static LIBRARY: OnceLock<ash::Entry> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        // SAFETY: the library is the system's loader of Vulkan, whose start and end do as Vulkan says.
        unsafe { ash::Entry::load() }.expect("Vulkan's loader; CONTRIBUTING.md lists the drivers")
    })
}

/// Vulkan's library, some of whose functions are this file's, which imitate nothing yet.
pub(super) fn stand_in() -> ash::Entry {
    WINDOW.set(None);
    for imitated in [
        &FORGETS, &SILENT, &LOST, &UNTESTED, &UNSHOWN, &FLOATS, &COPIED,
    ] {
        imitated.set(false);
    }
    REFUSES.set(None);
    IN_VAIN.set(Duration::ZERO);
    IDLE_WAITS.set(0);
    MADE.take();
    // SAFETY: `find` gives the library's functions, which is never closed, or this file's, each of
    // which does as Vulkan says of the one that it stands in for, on a machine that its test imitates.
    unsafe {
        ash::Entry::from_static_fn(ash::StaticFn {
            get_instance_proc_addr: find,
        })
    }
}

type Any = unsafe extern "system" fn();

/// Keeps `found` in `own`, and gives `stand_in` in its place.
macro_rules! instead {
    ($found:expr, $own:ident: $function:ty, $stand_in:expr) => {{
        let own = std::mem::transmute::<Any, $function>($found);
        OWN.with(|held| held.$own.set(Some(own)));
        std::mem::transmute::<$function, Any>($stand_in)
    }};
}

/// `vkGetInstanceProcAddr`, which finds this file's functions, and the library's others.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn find(
    instance: vk::Instance,
    name: *const c_char,
) -> vk::PFN_vkVoidFunction {
    // SAFETY: the caller's word, which is the same. The function found by a name is of the type that
    // Vulkan gives that name, and so is the one that stands in for it, which goes back to who asked for
    // it by that name.
    unsafe {
        if CStr::from_ptr(name) == c"vkCreateWaylandSurfaceKHR" {
            type Function = vk::PFN_vkCreateWaylandSurfaceKHR;
            return Some(std::mem::transmute::<Function, Any>(wayland_surface));
        }
        let found = (library().static_fn().get_instance_proc_addr)(instance, name)?;
        Some(match CStr::from_ptr(name).to_bytes() {
            b"vkGetDeviceProcAddr" => {
                instead!(found, device: vk::PFN_vkGetDeviceProcAddr, find_of_device)
            }
            b"vkGetPhysicalDeviceProperties2" => {
                instead!(found, properties: vk::PFN_vkGetPhysicalDeviceProperties2, properties)
            }
            b"vkGetPhysicalDeviceSurfaceSupportKHR" => {
                instead!(found, support: vk::PFN_vkGetPhysicalDeviceSurfaceSupportKHR, support)
            }
            b"vkGetPhysicalDeviceSurfaceFormatsKHR" => {
                instead!(found, formats: vk::PFN_vkGetPhysicalDeviceSurfaceFormatsKHR, formats)
            }
            b"vkGetPhysicalDeviceSurfaceCapabilitiesKHR" => {
                type Function = vk::PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR;
                instead!(found, capabilities: Function, capabilities)
            }
            _ => found,
        })
    }
}

/// `vkGetDeviceProcAddr`, which finds this file's functions, and the others behind them.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn find_of_device(
    device: vk::Device,
    name: *const c_char,
) -> vk::PFN_vkVoidFunction {
    // SAFETY: as in `find`.
    unsafe {
        let found = own(|own| &own.device)(device, name)?;
        Some(match CStr::from_ptr(name).to_bytes() {
            b"vkCreateSwapchainKHR" => {
                instead!(found, make: vk::PFN_vkCreateSwapchainKHR, make)
            }
            b"vkQueuePresentKHR" => instead!(found, present: vk::PFN_vkQueuePresentKHR, present),
            b"vkWaitForFences" => instead!(found, wait: vk::PFN_vkWaitForFences, wait),
            b"vkGetFenceStatus" => instead!(found, status: vk::PFN_vkGetFenceStatus, status),
            b"vkQueueWaitIdle" => {
                instead!(found, queue_idle: vk::PFN_vkQueueWaitIdle, queue_idle)
            }
            b"vkDeviceWaitIdle" => {
                instead!(found, device_idle: vk::PFN_vkDeviceWaitIdle, device_idle)
            }
            _ => found,
        })
    }
}

/// `vkCreateWaylandSurfaceKHR`, which makes a surface without a window: it reads neither the display
/// nor the window that `_info` names.
///
/// # Safety
///
/// As Vulkan's, of an instance with `VK_EXT_headless_surface`, but for the two that `_info` names.
unsafe extern "system" fn wayland_surface(
    instance: vk::Instance,
    _info: *const vk::WaylandSurfaceCreateInfoKHR<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    made: *mut vk::SurfaceKHR,
) -> vk::Result {
    let name = c"vkCreateHeadlessSurfaceEXT".as_ptr();
    // SAFETY: the caller's word, which is the same. The function found is of the type that Vulkan
    // gives its name.
    unsafe {
        let found = (library().static_fn().get_instance_proc_addr)(instance, name);
        let make = std::mem::transmute::<Any, vk::PFN_vkCreateHeadlessSurfaceEXT>(
            found.expect("the instance has the extension"),
        );
        make(instance, &Default::default(), allocator, made)
    }
}

/// `vkGetPhysicalDeviceProperties2`, where [`UNTESTED`] of drivers that passed no test.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn properties(
    gpu: vk::PhysicalDevice,
    told: *mut vk::PhysicalDeviceProperties2<'_>,
) {
    // SAFETY: the caller's word, which is the same. Each structure of the chain starts with its type
    // and the next one, and the one written is of the type that it says, the caller's to be written.
    unsafe {
        own(|own| &own.properties)(gpu, told);
        let mut next = (*told).p_next.cast::<vk::BaseOutStructure<'_>>();
        while UNTESTED.get() && !next.is_null() {
            if (*next).s_type == vk::StructureType::PHYSICAL_DEVICE_DRIVER_PROPERTIES {
                let driver = next.cast::<vk::PhysicalDeviceDriverProperties<'_>>();
                (*driver).conformance_version = vk::ConformanceVersion::default();
            }
            next = (*next).p_next;
        }
    }
}

/// `vkGetPhysicalDeviceSurfaceSupportKHR`, of a surface that may be [`UNSHOWN`].
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn support(
    gpu: vk::PhysicalDevice,
    family: u32,
    surface: vk::SurfaceKHR,
    shown: *mut vk::Bool32,
) -> vk::Result {
    // SAFETY: the caller's word, which is the same: `shown` is theirs to be written.
    unsafe {
        let answered = own(|own| &own.support)(gpu, family, surface, shown);
        if UNSHOWN.get() {
            *shown = vk::FALSE;
        }
        answered
    }
}

/// `vkGetPhysicalDeviceSurfaceFormatsKHR`, of a surface that may take [`FLOATS`] alone.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn formats(
    gpu: vk::PhysicalDevice,
    surface: vk::SurfaceKHR,
    count: *mut u32,
    told: *mut vk::SurfaceFormatKHR,
) -> vk::Result {
    // SAFETY: the caller's word, which is the same: `told` is null, or theirs to be written, of as many
    // formats as `count` says once it is.
    unsafe {
        let answered = own(|own| &own.formats)(gpu, surface, count, told);
        if FLOATS.get() && !told.is_null() {
            for told in std::slice::from_raw_parts_mut(told, *count as usize) {
                told.format = vk::Format::R16G16B16A16_SFLOAT;
            }
        }
        answered
    }
}

/// `vkGetPhysicalDeviceSurfaceCapabilitiesKHR`, of a surface that has the size of its [`WINDOW`].
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn capabilities(
    gpu: vk::PhysicalDevice,
    surface: vk::SurfaceKHR,
    told: *mut vk::SurfaceCapabilitiesKHR,
) -> vk::Result {
    // SAFETY: the caller's word, which is the same: `told` is theirs to be written.
    unsafe {
        let answered = own(|own| &own.capabilities)(gpu, surface, told);
        if let Some([width, height]) = WINDOW.get() {
            (*told).current_extent = vk::Extent2D { width, height };
        }
        answered
    }
}

/// `vkCreateSwapchainKHR`, which keeps what was [asked](MADE), of images that may be [`COPIED`].
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn make(
    device: vk::Device,
    info: *const vk::SwapchainCreateInfoKHR<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    made: *mut vk::SwapchainKHR,
) -> vk::Result {
    // SAFETY: the caller's word, which is the same.
    unsafe {
        let asked = Made {
            alpha: (*info).composite_alpha,
            replaces: (*info).old_swapchain != vk::SwapchainKHR::null(),
        };
        MADE.with_borrow_mut(|all| all.push(asked));
        let mut info = *info;
        if COPIED.get() {
            info.image_usage |= vk::ImageUsageFlags::TRANSFER_SRC;
        }
        own(|own| &own.make)(device, &raw const info, allocator, made)
    }
}

/// `vkQueuePresentKHR`, without its fence where the driver [`FORGETS`] it, and which answers what it
/// [`REFUSES`].
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn present(
    queue: vk::Queue,
    info: *const vk::PresentInfoKHR<'_>,
) -> vk::Result {
    // SAFETY: the caller's word, which is the same. The host chains nothing but the fences to a
    // present, which Vulkan does without.
    let answered = unsafe {
        let mut info = *info;
        if FORGETS.get() {
            info.p_next = std::ptr::null();
        }
        own(|own| &own.present)(queue, &raw const info)
    };
    REFUSES.take().unwrap_or(answered)
}

/// `vkWaitForFences`, on a machine that may be [`LOST`] or [`SILENT`]: the wait lasts as long as it
/// is let.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn wait(
    device: vk::Device,
    count: u32,
    fences: *const vk::Fence,
    all: vk::Bool32,
    limit: u64,
) -> vk::Result {
    let given = Duration::from_nanos(limit);
    let answered = if LOST.get() {
        vk::Result::ERROR_DEVICE_LOST
    } else if SILENT.get() {
        std::thread::sleep(given);
        vk::Result::TIMEOUT
    } else {
        // SAFETY: the caller's word, which is the same.
        unsafe { own(|own| &own.wait)(device, count, fences, all, limit) }
    };
    if answered == vk::Result::TIMEOUT {
        IN_VAIN.set(IN_VAIN.get() + given);
    }
    answered
}

/// `vkGetFenceStatus`, on a machine that may be [`LOST`] or [`SILENT`].
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn status(device: vk::Device, fence: vk::Fence) -> vk::Result {
    if LOST.get() {
        vk::Result::ERROR_DEVICE_LOST
    } else if SILENT.get() {
        vk::Result::NOT_READY
    } else {
        // SAFETY: the caller's word, which is the same.
        unsafe { own(|own| &own.status)(device, fence) }
    }
}

/// `vkQueueWaitIdle`, [counted](IDLE_WAITS), of a device that may be [`LOST`].
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn queue_idle(queue: vk::Queue) -> vk::Result {
    IDLE_WAITS.set(IDLE_WAITS.get() + 1);
    // SAFETY: the caller's word, which is the same.
    let answered = unsafe { own(|own| &own.queue_idle)(queue) };
    match LOST.get() {
        true => vk::Result::ERROR_DEVICE_LOST,
        false => answered,
    }
}

/// `vkDeviceWaitIdle`, of a device that may be [`LOST`].
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn device_idle(device: vk::Device) -> vk::Result {
    // SAFETY: the caller's word, which is the same.
    let answered = unsafe { own(|own| &own.device_idle)(device) };
    match LOST.get() {
        true => vk::Result::ERROR_DEVICE_LOST,
        false => answered,
    }
}
