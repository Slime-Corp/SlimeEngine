//! The host's device and its windows' images on Direct3D 12 and DXGI themselves, on Windows
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): the host of
//! `uwui_render::d3d12`'s contract.
//!
//! It asks for Direct3D 12 at its lowest level of features, 11_0, and for DXGI 1.6, which Windows 10 has
//! since its version 1803, of 2018. Without a GPU that has it, Windows' own renderer on the processor
//! draws, WARP.
//!
//! - `instance`: DXGI, which outlives a lost device, and the GPU that it opens;
//! - `debug_layer`: Direct3D's debug layer and DXGI's, heard in a debug build where they are installed;
//! - `choice`: which GPU, in plain values;
//! - `open`: the device, its two frames in flight, its waits, each with a limit, and its loss;
//! - `swap_chain`: a window's images, resized, taken, shown and given back, and when they showed.
//!
//! The host has one thread, which makes every call: nothing here is shared, and no call needs a lock. No
//! thread is started here and no timer set: once a frame is shown, nothing runs until the next.
//!
//! What the GPU uses is released once it has finished with it, waited for as it is let go. A GPU that
//! never answers keeps what it was given until the process ends. A lost device is let go whole, for
//! Direct3D opens its GPU again only then.

#![expect(unsafe_code, reason = "Direct3D's calls and DXGI's, through windows")]

mod choice;
mod debug_layer;
mod instance;
mod open;
mod swap_chain;
#[cfg(test)]
mod tests;

use std::mem::ManuallyDrop;
use std::rc::Rc;

use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use uwui::display::DisplayList;
use uwui::text::Fonts;
use uwui_render::Error;
use uwui_render::d3d12::{DrawContext, LentDevice, Target, TargetFormat, UiRenderer};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET,
};
use windows::Win32::Graphics::Dxgi::DXGI_ERROR_DEVICE_REMOVED;
use windows::core::Interface;

use super::{GpuError, Handles, error};
use choice::Preference;
use instance::Opened;
use open::Open;

pub(super) use instance::Instance;
pub(super) use swap_chain::{Chain, Image};

/// A window that cannot be drawn into is told as it opens.
pub(super) const CONFIGURED_AS_OPENED: bool = true;

/// Opens DXGI.
pub(super) fn instance(_: RawDisplayHandle) -> Result<Instance, GpuError> {
    Instance::new()
}

/// The device, its queue and the renderer that draws every window.
pub(super) struct Device {
    /// Dropped before the device, once the GPU has finished every frame that it drew in.
    renderer: ManuallyDrop<UiRenderer>,
    software: bool,
    described: String,
    open: Rc<Open>,
}

impl Device {
    /// Opens the device that draws into the window of `handles`, with its chain, through `instance`;
    /// never on the processor where `hardware`.
    ///
    /// # Safety
    ///
    /// `handles` are those of a live window, which outlives the chain returned.
    pub(super) unsafe fn open(
        instance: Instance,
        handles: Handles,
        hardware: bool,
    ) -> Result<(Self, Chain), GpuError> {
        let window = window_of(handles)?;
        let device = Self::new(instance, Preference::from_env(), hardware)?;
        let chain = Chain::new(&device.open, window);
        Ok((device, chain))
    }

    /// Opens the first GPU of `preference` that draws, never the processor where `hardware`.
    fn new(instance: Instance, preference: Preference, hardware: bool) -> Result<Self, GpuError> {
        let instance = instance.up_to_date()?;
        let Opened {
            device,
            software,
            described,
        } = instance.open(preference, hardware)?;
        let open = Open::new(instance, device)
            .map_err(|cause| error("the GPU's device cannot make its frames", cause))?;
        let lent = LentDevice {
            device: open.device.as_raw(),
            // Nothing reads the GPU's times of its passes.
            timestamp_frequency: 0,
        };
        // SAFETY: the device is live, which this value holds open. It drops the renderer once the GPU has
        // finished every frame, or never.
        let renderer = unsafe { UiRenderer::new(&lent, TargetFormat::Bgra8Unorm) }
            .map_err(|cause| error("the interface's renderer cannot be made", cause))?;
        tracing::info!(gpu = %described, "the windows' device");
        Ok(Self {
            renderer: ManuallyDrop::new(renderer),
            software,
            described,
            open,
        })
    }

    /// The chain of another window, of the raw handles `handles`.
    ///
    /// # Safety
    ///
    /// As [`Device::open`]: the window outlives the chain returned.
    pub(super) unsafe fn chain(&self, handles: Handles) -> Result<Chain, GpuError> {
        Ok(Chain::new(&self.open, window_of(handles)?))
    }

    /// Lets go of the device, and gives back DXGI.
    pub(super) fn close(self) -> Instance {
        self.open.instance.clone()
    }

    /// The GPU, its driver and Direct3D, as a crash report tells them.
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
    /// When the GPU's memory cannot hold what the frame draws: the image is drawn in part. A device lost
    /// meanwhile is no error: [`Device::lost`] tells it.
    pub(super) fn draw(
        &mut self,
        image: &mut Image,
        fonts: &Fonts,
        list: &DisplayList,
        person: Option<&DisplayList>,
        lose: bool,
    ) -> Result<(), GpuError> {
        let open = Rc::clone(&self.open);
        let frame = match open.begin() {
            Ok(Some(frame)) => frame,
            // The image was taken for a frame that had room.
            Ok(None) => return Err(GpuError("the GPU still draws the frames before".to_owned())),
            Err(cause) => {
                open.lose("a frame's commands", &cause);
                return Ok(());
            }
        };
        // SAFETY: the frame was just begun. The image is the swap chain's, which shows it or has not used
        // it yet, and keeps it until the frame is finished.
        unsafe {
            open.turn(
                &image.buffer,
                D3D12_RESOURCE_STATE_PRESENT,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
            );
        }
        let drawn = self
            .record(image, frame, fonts, list, true)
            .and_then(|()| match person {
                Some(person) => self.record(image, frame, fonts, person, false),
                None => Ok(()),
            });
        if matches!(drawn, Err(Error::DeviceLost)) {
            open.lose("a frame's drawing", &DXGI_ERROR_DEVICE_REMOVED.into());
            return Ok(());
        }
        // SAFETY: as above, the renderer having left the image in the state that it asks for.
        unsafe {
            open.turn(
                &image.buffer,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
                D3D12_RESOURCE_STATE_PRESENT,
            );
        }
        // An image drawn in part is submitted too: the glyphs that it copied are the next frame's.
        if let Err(cause) = open.submit(frame, lose) {
            open.lose("a frame's submission", &cause);
            return Ok(());
        }
        open.messages.tell();
        image.whole = drawn.is_ok();
        // What the canvas clears the image with, black without a window.
        image.around = list.window().map_or([0.0; 3], |window| {
            let color = window.background;
            [color.r, color.g, color.b].map(choice::encoded)
        });
        drawn.map_err(|cause| error("the frame cannot be drawn whole", cause))
    }

    /// Records `list` in the frame `frame`, drawn over what `image` holds, or over a clear one where it is
    /// the `first`.
    fn record(
        &mut self,
        image: &Image,
        frame: u64,
        fonts: &Fonts,
        list: &DisplayList,
        first: bool,
    ) -> Result<(), Error> {
        let context = DrawContext {
            commands: self.open.commands.as_raw(),
            frame,
            finished: self.open.passed(),
        };
        let target = Target {
            resource: image.buffer.as_raw(),
            format: TargetFormat::Bgra8Unorm,
            fresh: first,
        };
        // SAFETY: the commands are the device's, being recorded, and are submitted in this frame, after
        // those of the frames before, unless the device is lost: nothing is drawn anymore then, and the
        // renderer is dropped. The GPU has finished the frames up to `finished`. The image is of the
        // device's, a buffer of a window's in this format, turned to the state of a target; it lives until
        // the frame is finished, as its swap chain waits for it.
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
        if self.open.done() {
            // SAFETY: the GPU has finished every frame, the device is still open, and the renderer is
            // dropped once, here, and not used after.
            unsafe { ManuallyDrop::drop(&mut self.renderer) };
        } else {
            // The GPU may still use the renderer's memory: it is kept, with the device.
            std::mem::forget(Rc::clone(&self.open));
        }
    }
}

/// The window of `handles`.
fn window_of((_, window): Handles) -> Result<HWND, GpuError> {
    match window {
        RawWindowHandle::Win32(window) => Ok(HWND(window.hwnd.get() as *mut _)),
        other => Err(error(
            "Direct3D draws into windows of Windows' alone",
            format!("not into {other:?}"),
        )),
    }
}
