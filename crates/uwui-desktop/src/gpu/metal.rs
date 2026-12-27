//! The host's device and its windows' images on Metal itself, on macOS
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): the host of
//! `uwui_render::metal`'s contract.
//!
//! - `choice`: which GPU draws, in plain values;
//! - `open`: the device, its two frames in flight, the wait for one of them, and its loss;
//! - `chain`: a window's images, taken from the Metal layer of its view, shown or given back.
//!
//! *One thread* makes every call, AppKit's main one: nothing here is shared, and no call needs a lock.
//! Nothing of this module runs by itself: no thread, no timer, no block that Metal calls back.
//!
//! *A loss.* Metal has no answer that says that a device is lost. A frame that failed says it, once the
//! GPU has ended it, and the host asks at each of its turns ([`Device::lost`]). Whatever the failure, a
//! GPU unplugged or closed to the program, work that took too long, a memory too small, the device then
//! counts as lost and is replaced, so that the window's next image is drawn whole. So does one whose GPU
//! was unplugged at rest, found as a layer gives no image. Nothing wakes the host for a loss: one that
//! comes after the last turn is heard at the next one, and the window shows what it has.
//!
//! *What the GPU still uses.* Each frame's command buffer retains the images and the renderer's objects
//! that it names until the GPU has ended it. So neither a window nor the device waits for the GPU as it
//! goes, be the GPU lost or silent, and nothing is kept for good.
//!
//! *Objective-C's memory.* Each function that the host calls has a pool of its own, whose end frees what
//! Metal and Core Animation leave to the thread's: an image above all, of which a layer has three.

#![expect(
    unsafe_code,
    reason = "the window's pointer, and the renderer's contract"
)]

mod chain;
mod choice;
mod open;
#[cfg(test)]
mod tests;

use std::ptr::NonNull;
use std::rc::Rc;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_core_graphics::{CGDirectDisplayCopyCurrentMetalDevice, CGMainDisplayID};
use objc2_foundation::ns_string;
use objc2_metal::{
    MTLCommandBuffer, MTLCommandQueue, MTLCopyAllDevices, MTLCreateSystemDefaultDevice, MTLDevice,
};
use raw_window_handle::RawDisplayHandle;
use uwui::display::DisplayList;
use uwui::text::Fonts;
use uwui_render::Error;
use uwui_render::metal::{DrawContext, LentDevice, Target, TargetFormat, UiRenderer};

use super::{GpuError, Handles, Preference, error};
use chain::Window;
use open::{Frame, Open};

pub(super) use chain::{Chain, Image};
/// What outlives a lost device: which GPU the environment asks for, read once.
pub(super) type Instance = Preference;

/// A layer is given its images' size before the first one, once the window's first frame has decided it.
pub(super) const CONFIGURED_AS_OPENED: bool = false;

/// The choice of the GPU that opens the device.
#[expect(
    clippy::unnecessary_wraps,
    reason = "Vulkan's module may fail to make its own"
)]
pub(super) fn instance(_: RawDisplayHandle) -> Result<Instance, GpuError> {
    Ok(Instance::from_env())
}

/// The device, its queue and the renderer that draws every window.
pub(super) struct Device {
    renderer: UiRenderer,
    preference: Instance,
    /// The GPU and Metal, as a crash report tells them.
    described: String,
    open: Rc<Open>,
}

impl Device {
    /// Opens the device that draws into the window of `handles`, with its chain, on the GPU that
    /// `instance` prefers. Metal has no GPU on the processor to refuse.
    ///
    /// # Safety
    ///
    /// `handles` are a live display and a window of it, which outlive the chain returned.
    pub(super) unsafe fn open(
        instance: Instance,
        handles: Handles,
        _hardware: bool,
    ) -> Result<(Self, Chain), GpuError> {
        autoreleasepool(|_| {
            // SAFETY: the caller's word.
            let window = unsafe { Window::of(handles) }?;
            Self::on(window, instance)
        })
    }

    /// Opens the device that draws into `window`, with its chain, on the GPU that `preference` prefers.
    fn on(window: Window, preference: Instance) -> Result<(Self, Chain), GpuError> {
        autoreleasepool(|_| {
            let gpu = preferred(preference)
                .ok_or_else(|| GpuError("no GPU of this Mac draws with Metal".to_owned()))?;
            let described = format!("{}, Metal", gpu.name());
            let open = Open::new(gpu)?;
            let lent = LentDevice {
                device: NonNull::from(&*open.device).cast(),
            };
            // SAFETY: the device is live, held by `open`, which this value holds. It keeps the contract:
            // every command buffer that it gives retains what it uses, which outlives the renderer so.
            let renderer = unsafe { UiRenderer::new(&lent, TargetFormat::Bgra8Unorm) }
                .map_err(|cause| error("the interface's renderer cannot be made", cause))?;
            tracing::info!(gpu = %described, "the windows' device");
            let chain = Chain::new(&open, window);
            let device = Self {
                renderer,
                preference,
                described,
                open,
            };
            Ok((device, chain))
        })
    }

    /// The chain of another window, of the raw handles `handles`: every GPU of Metal's draws into every
    /// window.
    ///
    /// # Safety
    ///
    /// As [`Device::open`]: `handles` outlive the chain returned.
    pub(super) unsafe fn chain(&self, handles: Handles) -> Result<Chain, GpuError> {
        autoreleasepool(|_| {
            // SAFETY: the caller's word.
            let window = unsafe { Window::of(handles) }?;
            Ok(Chain::new(&self.open, window))
        })
    }

    /// Lets go of the device, its frames in flight ended by the GPU on their own, and gives back the choice
    /// of its GPU, made anew among those left.
    pub(super) fn close(self) -> Instance {
        self.preference
    }

    /// The GPU and Metal, as a crash report tells them.
    pub(super) fn described(&self) -> &str {
        &self.described
    }

    /// Never on the processor.
    #[expect(clippy::unused_self, reason = "Vulkan's may be the processor")]
    pub(super) fn software(&self) -> bool {
        false
    }

    /// Whether the device is lost, by what the GPU has ended up to now.
    pub(super) fn lost(&self) -> bool {
        self.open.lost()
    }

    /// Draws `list` over a clear image, then `person` over it, in one command buffer, which is committed
    /// as the image is shown or given back; at once where `lose`, the device lost after it.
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
        autoreleasepool(|_| {
            let Some(commands) = self.open.queue.commandBuffer() else {
                self.open.lose("Metal gives no command buffer");
                return Ok(());
            };
            commands.setLabel(Some(ns_string!("uwui-desktop frame")));
            let frame = Frame {
                number: self.open.begin(),
                commands,
            };
            let drawn = self
                .record(image, &frame, fonts, list, true)
                .and_then(|()| match person {
                    Some(person) => self.record(image, &frame, fonts, person, false),
                    None => Ok(()),
                });
            if lose {
                self.open.commit(frame);
                self.open.lose("it was asked to be lost");
                return Ok(());
            }
            image.drawn = Some(frame);
            drawn.map_err(|cause| error("the frame cannot be drawn whole", cause))
        })
    }

    /// Records `list` into the commands of `frame`, drawn over what `image` holds, or over a clear one
    /// where it is the `first`.
    fn record(
        &mut self,
        image: &Image,
        frame: &Frame,
        fonts: &Fonts,
        list: &DisplayList,
        first: bool,
    ) -> Result<(), Error> {
        let context = DrawContext {
            commands: NonNull::from(&*frame.commands).cast(),
            frame: frame.number,
            finished: self.open.finished(),
        };
        let texture = image.texture();
        let target = Target {
            texture: NonNull::from(&*texture).cast(),
            fresh: first,
        };
        // SAFETY: the command buffer is of the device's queue, not committed, without an encoder open. It
        // is committed after those of the frames before, unless the device is lost: nothing is drawn
        // anymore then. The GPU has finished the frames up to `finished`, and none failed. The texture is
        // the layer's, of the device and the format of the renderer, made to be drawn into, and lives as
        // long as `image`; the command buffer retains it.
        unsafe {
            self.renderer
                .draw(&context, fonts, list, |_| None, &target)?
        };
        Ok(())
    }
}

/// The GPU that `preference` prefers, among those that the Mac has now.
fn preferred(preference: Instance) -> Option<Retained<ProtocolObject<dyn MTLDevice>>> {
    match preference {
        // Not Metal's own default, which wakes the discrete GPU of a Mac that has two.
        Instance::LowPower => {
            let gpus = MTLCopyAllDevices();
            let kinds: Vec<_> = gpus
                .iter()
                .map(|gpu| choice::Kind {
                    low_power: gpu.isLowPower(),
                    headless: gpu.isHeadless(),
                    removable: gpu.isRemovable(),
                })
                .collect();
            let least = choice::least_power(&kinds)?;
            Some(gpus.objectAtIndex(least))
        }
        // The one that drives the display shows its images without a copy to another GPU.
        Instance::HighPerformance => CGDirectDisplayCopyCurrentMetalDevice(CGMainDisplayID())
            .or_else(|| MTLCreateSystemDefaultDevice()),
    }
}
