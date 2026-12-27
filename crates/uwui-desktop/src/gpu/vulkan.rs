//! The host's device and its windows' surfaces on Vulkan itself, on Linux, for Wayland's windows and
//! X11's (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): the host of
//! `uwui_render::vulkan`'s contract.
//!
//! It asks for Vulkan 1.1, `VK_KHR_swapchain` and the platform's surface, and no more. Where the
//! driver has `VK_EXT_swapchain_maintenance1`, an image drawn and not shown is given back, and the
//! end of each present is told; without it, the swap chain is made again, and its presents are
//! waited for as all programs did before. So are they once a driver that has it is seen to leave a
//! present's end untold.
//!
//! - `instance`: Vulkan's library and its instance, which outlive a lost device, and the windows'
//!   surfaces;
//! - `validation`: the validation layer, heard in a debug build where it is installed;
//! - `choice`: which GPU, which format, how images are shown, in plain values;
//! - `open`: the device, its two frames in flight, its waits, each with a limit, and its loss;
//! - `swap_chain`: a window's images, taken, shown and given back.
//!
//! The host has one thread, which makes every call: nothing here is shared, and no call needs a lock.
//! What the GPU uses is destroyed once it has finished with it, waited for as it is let go. A GPU that
//! never answers keeps what it was given until the process ends.

#![expect(unsafe_code, reason = "Vulkan's calls, through ash")]

mod choice;
mod instance;
mod open;
mod swap_chain;
#[cfg(test)]
mod tests;
mod validation;

use std::collections::VecDeque;
use std::ffi::CStr;
use std::mem::ManuallyDrop;
use std::rc::Rc;

use ash::vk::{self, Handle};
use ash::{ext, khr};
use raw_window_handle::RawDisplayHandle;
use uwui::display::DisplayList;
use uwui::text::Fonts;
use uwui_render::Error;
use uwui_render::vulkan::{
    DrawContext, GetInstanceProcAddr, LentDevice, Target, TargetFormat, UiRenderer,
};

use super::{GpuError, Handles, error, only_software};
use choice::{Candidate, Preference};
use instance::Window;
use open::{Chosen, Open};
use swap_chain::Offers;

pub(super) use swap_chain::{Chain, Image};

/// A window's first frame may still change its size, by its margins: its swap chain is made before
/// its first image alone.
pub(super) const CONFIGURED_AS_OPENED: bool = false;

/// Vulkan, opened: what outlives a lost device.
pub(super) type Instance = Rc<instance::Instance>;

/// Opens Vulkan for the windows of `display`.
pub(super) fn instance(display: RawDisplayHandle) -> Result<Instance, GpuError> {
    instance::Instance::new(display)
}

/// The device, its queue and the renderer that draws every window.
pub(super) struct Device {
    /// Dropped before the device, once the GPU has finished every frame that it drew in.
    renderer: ManuallyDrop<UiRenderer>,
    /// The images' format, which the renderer draws in: every window's surface offers it.
    format: (vk::Format, TargetFormat),
    /// Whether the GPU is the processor.
    software: bool,
    /// The GPU, its driver and Vulkan, as a crash report tells them.
    described: String,
    open: Rc<Open>,
}

/// A GPU of Vulkan 1.1 at least, and what Vulkan tells of it.
struct Gpu {
    physical: vk::PhysicalDevice,
    kind: vk::PhysicalDeviceType,
    name: String,
    extensions: Vec<vk::ExtensionProperties>,
    /// Its driver's name and version, as a crash report tells them.
    driver: String,
    /// Whether the driver passed a version of Vulkan's conformance tests, or says nothing of it.
    conformant: bool,
}

/// A GPU that can draw into a window, and what the window's surface offers it.
struct Fit {
    chosen: Chosen,
    format: (vk::Format, TargetFormat),
    offers: Offers,
}

impl Device {
    /// Opens the device that draws into the window of `handles`, with its chain, through `instance`;
    /// never on the processor where `hardware`.
    ///
    /// # Safety
    ///
    /// `handles` are a live display, the instance's, and a window of it, which outlive the chain
    /// returned.
    pub(super) unsafe fn open(
        instance: Instance,
        handles: Handles,
        hardware: bool,
    ) -> Result<(Self, Chain), GpuError> {
        // SAFETY: the caller keeps the handles live while the chain returned lives.
        let window = unsafe { Window::new(&instance, handles) }?;
        Self::on(window, Preference::from_env(), hardware)
    }

    /// Opens the device that draws into `window`, with its chain: the first GPU of `preference` that
    /// can, never on the processor where `hardware`.
    fn on(
        window: Window,
        preference: Preference,
        hardware: bool,
    ) -> Result<(Self, Chain), GpuError> {
        let instance = Rc::clone(&window.instance);
        let functions = &instance.functions;
        // SAFETY: the instance is live, and the call only reads what its GPUs are.
        let found = unsafe { functions.enumerate_physical_devices() }
            .map_err(|cause| error("the GPUs cannot be listed", cause))?;
        let gpus: Vec<_> = found
            .iter()
            .filter_map(|&physical| Gpu::read(&instance, physical))
            .collect();
        let candidates: Vec<_> = gpus
            .iter()
            .map(|gpu| Candidate {
                kind: gpu.kind,
                conformant: gpu.conformant,
            })
            .collect();
        let Some((gpu, fit)) = preference.first(&candidates, |at| {
            Fit::of(&window, &gpus[at]).map(|fit| (&gpus[at], fit))
        }) else {
            return Err(GpuError(format!(
                "no GPU can draw into the window with Vulkan 1.1, of the {} found",
                found.len()
            )));
        };
        let software = gpu.kind == vk::PhysicalDeviceType::CPU;
        if hardware && software {
            return Err(only_software(&gpu.name));
        }
        let open = Open::new(&instance, &fit.chosen)?;
        // SAFETY: the two types are one function pointer under two names: `vk::Instance` is a
        // transparent wrapper of a pointer.
        let get_instance_proc_addr = unsafe {
            std::mem::transmute::<vk::PFN_vkGetInstanceProcAddr, GetInstanceProcAddr>(
                instance.get_instance_proc_addr(),
            )
        };
        let lent = LentDevice {
            get_instance_proc_addr,
            instance: functions.handle().as_raw(),
            physical_device: open.physical.as_raw(),
            device: open.functions.handle().as_raw(),
            queue_family: open.family,
        };
        // SAFETY: the handles are the open device's, made from one another, of Vulkan 1.1 at least,
        // which this value holds open. It drops the renderer once the GPU has finished every frame, or
        // never.
        let renderer = unsafe { UiRenderer::new(&lent, fit.format.1) }
            .map_err(|cause| error("the interface's renderer cannot be made", cause))?;
        let described = format!("{}, driver {}, Vulkan", gpu.name, gpu.driver);
        tracing::info!(
            gpu = %described,
            format = ?fit.format.0,
            present_mode = ?fit.offers.present_mode(),
            "the windows' device"
        );
        let chain = Chain::new(&open, window, fit.offers, fit.format.0);
        let device = Self {
            renderer: ManuallyDrop::new(renderer),
            format: fit.format,
            software,
            described,
            open,
        };
        Ok((device, chain))
    }

    /// The chain of another window, of the raw handles `handles`.
    ///
    /// # Safety
    ///
    /// As [`Device::open`]: `handles` outlive the chain returned.
    pub(super) unsafe fn chain(&self, handles: Handles) -> Result<Chain, GpuError> {
        // SAFETY: the caller keeps the handles live while the chain returned lives.
        let window = unsafe { Window::new(&self.open.instance, handles) }?;
        self.chain_of(window)
    }

    /// The chain of `window`, another one.
    fn chain_of(&self, window: Window) -> Result<Chain, GpuError> {
        let format = self.format.0;
        let offers = Offers::to(&self.open, &window, format)?;
        Ok(Chain::new(&self.open, window, offers, format))
    }

    /// Lets go of the device, and gives back the instance.
    pub(super) fn close(self) -> Instance {
        Rc::clone(&self.open.instance)
    }

    /// The GPU, its driver and Vulkan, as a crash report tells them.
    pub(super) fn described(&self) -> &str {
        &self.described
    }

    /// Whether the GPU is the processor.
    pub(super) fn software(&self) -> bool {
        self.software
    }

    /// Whether the device is lost.
    pub(super) fn lost(&self) -> bool {
        self.open.lost()
    }

    /// Draws `list` over a clear image, then `person` over it, and submits both at once.
    ///
    /// # Errors
    ///
    /// When the GPU's memory cannot hold what the frame draws: the image is drawn in part. A device
    /// lost meanwhile is no error: [`Device::lost`] tells it.
    pub(super) fn draw(
        &mut self,
        image: &mut Image,
        fonts: &Fonts,
        list: &DisplayList,
        person: Option<&DisplayList>,
        lose: bool,
    ) -> Result<(), GpuError> {
        let open = Rc::clone(&self.open);
        let commands = open.slot(image.frame).commands;
        if let Err(cause) = open.slot(image.frame).record(&open.functions) {
            open.lose("a frame's commands", cause);
            return Ok(());
        }
        turn(&open.functions, commands, image.handle, ARRIVED, DRAWN);
        let drawn = self
            .record(image, commands, fonts, list, true)
            .and_then(|()| match person {
                Some(person) => self.record(image, commands, fonts, person, false),
                None => Ok(()),
            });
        if matches!(drawn, Err(Error::DeviceLost)) {
            open.lose("a frame's drawing", vk::Result::ERROR_DEVICE_LOST);
            return Ok(());
        }
        turn(&open.functions, commands, image.handle, DRAWN, SHOWN);
        // SAFETY: the command buffer is being recorded, outside a pass.
        let submitted = unsafe { open.functions.end_command_buffer(commands) }.and_then(|()| {
            // An image drawn in part is submitted too, so that what it took from its swap chain is
            // waited for, but no present waits for it.
            open.submit(image.frame, drawn.is_ok().then_some(image.drawn), lose)
        });
        if let Err(cause) = submitted {
            open.lose("a frame's submission", cause);
            return Ok(());
        }
        image.whole = drawn.is_ok();
        drawn.map_err(|cause| error("the frame cannot be drawn whole", cause))
    }

    /// Records `list` into `commands`, drawn over what `image` holds, or over a clear one where it is
    /// the `first`.
    fn record(
        &mut self,
        image: &Image,
        commands: vk::CommandBuffer,
        fonts: &Fonts,
        list: &DisplayList,
        first: bool,
    ) -> Result<(), Error> {
        let context = DrawContext {
            commands: commands.as_raw(),
            frame: image.frame,
            finished: self.open.finished(),
        };
        let target = Target {
            image: image.handle.as_raw(),
            format: self.format.1,
            width: image.extent.width,
            height: image.extent.height,
            samples: 1,
            fresh: first,
        };
        // SAFETY: the commands are the device's, being recorded outside a pass, and are submitted in this
        // frame, after those of the frames before, unless the device is lost: nothing is drawn anymore
        // then, and the renderer is dropped. The GPU has finished the frames up to `finished`. The image
        // is of the device's, made with this format, this size and one sample as an attachment of color;
        // it is in the layout of one, what came before waited for, and lives until the frame is
        // finished, as its swap chain waits for it.
        unsafe {
            self.renderer
                .draw(&context, fonts, list, |_| None, &target)?
        };
        Ok(())
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        // The windows' chains are gone: what is left in flight is what they waited for.
        if self.open.done_with(self.open.last(), &mut VecDeque::new()) {
            // SAFETY: the GPU has finished every frame, the device is still open, and the renderer is
            // dropped once, here, and not used after.
            unsafe { ManuallyDrop::drop(&mut self.renderer) };
        } else {
            // The GPU may still use the renderer's memory: it is kept, with the device.
            std::mem::forget(Rc::clone(&self.open));
        }
    }
}

impl Gpu {
    /// What Vulkan tells of the GPU `physical` of `instance`: none if it draws nothing here.
    fn read(instance: &Instance, physical: vk::PhysicalDevice) -> Option<Self> {
        let functions = &instance.functions;
        // SAFETY: the GPU is the instance's, and the call only reads what it is.
        let told = unsafe { functions.get_physical_device_properties(physical) };
        let name = text(told.device_name_as_c_str());
        if told.api_version < vk::API_VERSION_1_1 {
            tracing::debug!(gpu = name, "a GPU of Vulkan 1.0 draws nothing");
            return None;
        }
        // SAFETY: as above.
        let read = unsafe { functions.enumerate_device_extension_properties(physical) };
        let extensions = match read {
            Ok(extensions) => extensions,
            Err(cause) => {
                tracing::warn!(gpu = name, %cause, "a GPU does not say what it can draw");
                return None;
            }
        };
        let mut gpu = Self {
            physical,
            kind: told.device_type,
            name,
            extensions,
            driver: format!("{:#x}", told.driver_version),
            conformant: true,
        };
        if gpu.has(khr::driver_properties::NAME) {
            let mut driver = vk::PhysicalDeviceDriverProperties::default();
            let mut properties = vk::PhysicalDeviceProperties2::default().push_next(&mut driver);
            // SAFETY: the GPU is the instance's, of Vulkan 1.1 at least, and has the extension whose
            // structure is filled.
            unsafe { functions.get_physical_device_properties2(physical, &mut properties) };
            let (its_name, more) = (
                text(driver.driver_name_as_c_str()),
                text(driver.driver_info_as_c_str()),
            );
            gpu.driver = format!("{its_name} {more}");
            // The version of the conformance tests that it passed: none is of version 0.
            gpu.conformant = driver.conformance_version.major != 0;
        }
        Some(gpu)
    }

    /// Whether the GPU has the extension `name`.
    fn has(&self, name: &CStr) -> bool {
        self.extensions
            .iter()
            .any(|each| each.extension_name_as_c_str() == Ok(name))
    }
}

impl Fit {
    /// What makes `gpu` draw into `window`: none if it cannot.
    fn of(window: &Window, gpu: &Gpu) -> Option<Self> {
        Self::read(window, gpu).unwrap_or_else(|cause| {
            tracing::warn!(gpu = gpu.name, %cause, "a GPU does not say what it can draw");
            None
        })
    }

    fn read(window: &Window, gpu: &Gpu) -> Result<Option<Self>, vk::Result> {
        let instance = &window.instance;
        let (functions, physical) = (&instance.functions, gpu.physical);
        if !gpu.has(khr::swapchain::NAME) {
            return Ok(None);
        }
        // SAFETY: the GPU is the instance's, and the call only reads what it is.
        let families = unsafe { functions.get_physical_device_queue_family_properties(physical) };
        // One family draws and shows: every driver of a desktop has one.
        let mut shows = None;
        for (family, each) in (0_u32..).zip(&families) {
            if each.queue_flags.contains(vk::QueueFlags::GRAPHICS)
                && let Some(offers) = Offers::read(window, physical, family)?
            {
                shows = Some((family, offers));
                break;
            }
        }
        let Some((family, offers)) = shows else {
            return Ok(None);
        };
        let Some(format) = choice::format(&offers.formats) else {
            return Ok(None);
        };
        let maintained = instance.maintained && gpu.has(ext::swapchain_maintenance1::NAME) && {
            let mut maintenance = vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default();
            let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut maintenance);
            // SAFETY: the GPU is the instance's, of Vulkan 1.1, and has the extension whose structure is
            // filled.
            unsafe { functions.get_physical_device_features2(physical, &mut features) };
            maintenance.swapchain_maintenance1 == vk::TRUE
        };
        Ok(Some(Self {
            chosen: Chosen {
                physical,
                family,
                maintained,
            },
            format,
            offers,
        }))
    }
}

/// A name that Vulkan gives.
fn text<E>(name: Result<&CStr, E>) -> String {
    name.unwrap_or(c"unnamed").to_string_lossy().into_owned()
}

/// Where a window's image is in its frame: its layout, and what used it last in that layout.
#[derive(Clone, Copy)]
struct Use {
    layout: vk::ImageLayout,
    access: vk::AccessFlags,
    stage: vk::PipelineStageFlags,
}

/// Just taken, whatever it held: the frame waits for its taking at the stage where it draws.
const ARRIVED: Use = Use {
    layout: vk::ImageLayout::UNDEFINED,
    access: vk::AccessFlags::empty(),
    stage: vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
};

/// Drawn into, as the renderer asks for it and leaves it.
const DRAWN: Use = Use {
    layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
    access: vk::AccessFlags::from_raw(
        vk::AccessFlags::COLOR_ATTACHMENT_READ.as_raw()
            | vk::AccessFlags::COLOR_ATTACHMENT_WRITE.as_raw(),
    ),
    stage: vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
};

/// Ready to be shown: the present waits for the frame's semaphore, which makes what was drawn
/// visible.
const SHOWN: Use = Use {
    layout: vk::ImageLayout::PRESENT_SRC_KHR,
    access: vk::AccessFlags::empty(),
    stage: vk::PipelineStageFlags::BOTTOM_OF_PIPE,
};

/// Records into `commands`, being recorded outside a pass, that `image` turns from `from` to `to`.
fn turn(
    functions: &ash::Device,
    commands: vk::CommandBuffer,
    image: vk::Image,
    from: Use,
    to: Use,
) {
    let barrier = [vk::ImageMemoryBarrier::default()
        .old_layout(from.layout)
        .new_layout(to.layout)
        .src_access_mask(from.access)
        .dst_access_mask(to.access)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        })];
    // SAFETY: the command buffer is being recorded, by the slot that `Open` gave; the image is the
    // frame's own, in the layout `from`, and lives until the frame is finished.
    unsafe {
        functions.cmd_pipeline_barrier(
            commands,
            from.stage,
            to.stage,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &barrier,
        );
    }
}
