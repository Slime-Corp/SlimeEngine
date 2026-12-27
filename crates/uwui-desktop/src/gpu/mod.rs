//! The host's own device and its windows' surfaces, which uwui-render draws each frame into, on the
//! graphics interface of the system
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`).
//!
//! This file knows no graphics interface. It holds what is the same on each: what the host sees,
//! what a loss leads to, when a surface is given up, when a window's images showed, how long the GPU is
//! waited for, and which one the environment asks for. Below it, one module calls the interface, chosen
//! as the crate is built: `vulkan` on Linux, `direct3d` on Windows, `metal` on macOS.
//!
//! One device draws every window, each window a surface of its own ([`Surface`]): the device holds
//! no window's handles, which each surface keeps
//! (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`).
//! A lost device is let go of ([`Device::let_go`]) and replaced by a new one, every surface made on
//! it ([`Lost::replace`]), and a lost surface made again ([`Surface::make_again`]); the host decides
//! when, within its budget (`crate::recovery`). A surface's alpha is part of its configuration:
//! premultiplied while its window shows what lies behind it, in a frame's margins or rounded corners,
//! where the surface offers it; opaque otherwise. The host tells it before each image, so that a
//! surface made again, or on a new device, has its window's
//! (`docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md`).
//! Nothing of the interface lives on the device but what `uwui-render`
//! makes again at its first frame: the atlas of glyphs and the canvas's buffers. The program gives
//! no image yet; once it does, the host makes them again from their source
//! (`docs/adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md`).
//!
//! # The shape of an interface's module
//!
//! Each has the same names, which this file alone uses. The compiler checks them for the system that
//! it builds for.
//!
//! - `Instance`: what outlives a lost device, and opens the next one: the first attempt to replace it
//!   alone, each later one through an instance of its own, which sees the GPUs as they are then.
//!   - `fn instance(display: RawDisplayHandle) -> Result<Instance, GpuError>` makes it, for windows of
//!     that display.
//! - `CONFIGURED_AS_OPENED: bool`: whether a window's surface is configured as it opens, rather than
//!   before its first image, whose size its first frame may still change.
//! - `Device`: the device, its queue, the renderer that draws every window and the frames in flight.
//!   It opens on the GPU that uses the least power among those that can draw into the window, unless
//!   the environment names the other choice.
//!   - `unsafe fn open(instance: Instance, handles: Handles, hardware: bool) -> Result<(Device,
//!     Chain), GpuError>` opens it, with the chain of the window of `handles`. Where `hardware`, it
//!     refuses a GPU on the processor, by [`only_software`].
//!   - `unsafe fn chain(&self, handles: Handles) -> Result<Chain, GpuError>` makes another window's.
//!   - `fn close(self) -> Instance` lets go of all of it but its instance, once the GPU is done with
//!     it. The chains are gone already.
//!   - `fn described(&self) -> &str` names the GPU, its driver and the interface for a crash report;
//!     `fn software(&self) -> bool` says whether the GPU is the processor.
//!   - `fn lost(&self) -> bool`: whether the loss of the device was found, by any call.
//!   - `fn draw(&mut self, image: &mut Image, fonts: &Fonts, list: &DisplayList, person:
//!     Option<&DisplayList>, lose: bool) -> Result<(), GpuError>` draws `list` over a cleared image,
//!     black where the list draws no window, then `person` over it, and submits both. An error says
//!     that the image was drawn in part. A loss is no error: `lost` tells it. Where `lose`, the
//!     device is lost at the submission, as a reset of the driver found there: the tests' door.
//! - `Chain`: a window's surface and its swap chain.
//!   - `fn configure(&mut self, device: &Device, size: [u32; 2], translucent: bool) -> Configured`
//!     gives it images of `size`, or of the size that the surface imposes, premultiplied where
//!     `translucent`, opaque otherwise.
//!   - `fn take(&mut self, device: &Device) -> Taken` takes the next image, within a second. Each
//!     image taken is drawn into once, then presented or discarded, before the next one is taken.
//!   - `fn present(&mut self, device: &Device, image: Image)` shows it; what it finds wrong, the next
//!     `take` tells, or `lost`.
//!   - `fn discard(&mut self, image: Image) -> bool` gives it back without showing it: whether the
//!     chain must be configured again for that. On a lost device, the image is dropped instead.
//!   - `unsafe fn remake(&mut self, device: &Device, handles: Handles) -> Result<(), GpuError>` makes
//!     the surface again on the same window, to be configured. The old one stays where it fails.
//!   - `fn offers_translucency(&self) -> bool`: whether the surface offers premultiplied alpha.
//!   - `fn last_present(&self) -> Option<u32>` and `fn reading(&self) -> Option<Result<Reading,
//!     Disjoint>>`: the last present's number, and what the interface tells of the images shown
//!     (`crate::statistics`); none where it tells nothing.
//!   - `fn failed(&self) -> bool`, Metal's alone: whether the GPU failed the image presented last, as
//!     [`Surface::failed`] tells it. Elsewhere a device that fails a frame is lost.
//! - `Image`: an image taken.
//!
//! A chain may be dropped while its frames are in flight, before its device and before its window's
//! handles go: it waits for the GPU itself, as `close` does, but where the interface keeps what the GPU
//! uses, as Metal does.

#[cfg(windows)]
mod direct3d;
#[cfg(target_os = "macos")]
mod metal;
#[cfg(target_os = "linux")]
mod vulkan;

#[cfg(windows)]
use direct3d as interface;
#[cfg(target_os = "macos")]
use metal as interface;
#[cfg(target_os = "linux")]
use vulkan as interface;

use std::time::Duration;

use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use uwui::display::DisplayList;
use uwui::text::Fonts;
use uwui::time::Instant;

use crate::statistics::{Reading, Statistics, Told};

/// A window's raw handles: its display, and itself.
pub(crate) type Handles = (RawDisplayHandle, RawWindowHandle);

/// Why the device or the surface failed.
#[derive(Debug)]
pub(crate) struct GpuError(String);

impl std::fmt::Display for GpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GpuError {}

fn error(what: &str, cause: impl std::fmt::Display) -> GpuError {
    GpuError(format!("{what}: {cause}"))
}

/// The refusal of the GPU `name`, which draws on the processor, to replace one that did not: it would
/// draw each frame many times slower.
#[cfg_attr(
    target_os = "macos",
    expect(dead_code, reason = "Metal has no GPU on the processor")
)]
fn only_software(name: &str) -> GpuError {
    GpuError(format!(
        "the only adapter left, {name}, draws on the processor, where the lost device did not"
    ))
}

/// The frames that the GPU may have unfinished at once, every window's together: one that it draws,
/// and one that the program records meanwhile.
const FRAMES: usize = 2;

/// How long a frame waits for the GPU, or for an image, before it is put off.
const PATIENCE: Duration = Duration::from_secs(1);

/// How long what the GPU uses is kept for it to finish, once it is let go: longer than the system takes
/// to reset a GPU that hangs, 10 s on Linux, 2 s and the driver's own time on Windows (`TdrDelay`,
/// `TdrDdiDelay`). The unit tests, one of which waits for a GPU that never answers, have less. Metal
/// keeps what its GPU uses by itself.
#[cfg(any(target_os = "linux", windows))]
const LAST_PATIENCE: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 15 });

/// The environment variable that names which GPU draws, where the machine has several: `low`, the one
/// that uses the least power, as without it, or `high`, the one that draws the fastest.
const PREFERENCE_VARIABLE: &str = "UWUI_POWER_PREFERENCE";

/// Which GPU draws the windows, where several can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Preference {
    /// The one that uses the least power: an integrated GPU before a discrete one.
    LowPower,
    /// The one that draws the fastest: a discrete GPU before an integrated one.
    HighPerformance,
}

impl Preference {
    /// What the environment asks: the least power where it asks nothing.
    fn from_env() -> Self {
        let Some(asked) = std::env::var_os(PREFERENCE_VARIABLE) else {
            return Self::LowPower;
        };
        asked.to_str().and_then(Self::named).unwrap_or_else(|| {
            tracing::warn!(
                ?asked,
                "{PREFERENCE_VARIABLE} is `low` or `high`: the GPU that uses the least power draws"
            );
            Self::LowPower
        })
    }

    /// The preference that the variable's value names.
    fn named(value: &str) -> Option<Self> {
        match value {
            "low" => Some(Self::LowPower),
            "high" => Some(Self::HighPerformance),
            _ => None,
        }
    }
}

/// How many times in a row the surface is lost and made again without an image between before it
/// is given up: a surface lost at every frame is otherwise made again, with a warning, at every
/// frame (`docs/adr/0025-giving-up-a-lost-surface.md`).
const MAX_LOSSES_IN_A_ROW: u32 = 3;

/// What the window's surface gives a frame to draw into.
#[derive(Debug)]
pub(crate) enum Acquired {
    /// An image.
    Image(interface::Image),
    /// None now: it is late, tried again later.
    Late,
    /// None while no part of the window shows, as AppKit tells on macOS: the platform's signal comes
    /// once the window shows again.
    Hidden,
}

/// What a chain gives, asked for its next image.
#[cfg_attr(
    target_os = "macos",
    expect(dead_code, reason = "a layer of macOS' is never lost nor out of date")
)]
#[derive(Debug)]
enum Taken {
    /// An image.
    Image(interface::Image),
    /// An image, drawn as it is: the chain no longer fits its window, and is configured again before
    /// the next one.
    #[cfg_attr(windows, expect(dead_code, reason = "DXGI takes any size"))]
    Suboptimal(interface::Image),
    /// None before the chain is configured again.
    Outdated,
    /// None: the surface is lost, and must be made again.
    Lost,
    /// None now, nor soon, as [`Acquired::Late`]; or the device is lost.
    Late,
    /// None while the window is hidden, as [`Acquired::Hidden`].
    #[cfg_attr(
        any(target_os = "linux", windows),
        expect(dead_code, reason = "neither Vulkan nor DXGI tells it")
    )]
    Hidden,
}

/// What came of a chain's configuration.
#[cfg_attr(
    target_os = "macos",
    expect(dead_code, reason = "a layer of macOS' takes any size at once")
)]
enum Configured {
    /// It gives images as it was asked.
    Done,
    /// Not now: the GPU still works with its images, or its window holds no pixel.
    Late,
    /// The graphics interface refused, for the reason held.
    Refused(String),
}

/// What keeps a window from having an image now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Loss {
    /// The device is lost: the host replaces it ([`Device::let_go`]).
    Device,
    /// The window's surface is given up: the host makes it again after a wait
    /// ([`Surface::make_again`]).
    Surface,
}

/// The interface told no statistics: its refreshes' counts may start anew.
struct Disjoint;

/// The device, its queue and the renderer that draws every window.
pub(crate) struct Device {
    interface: interface::Device,
    /// Whether the next draw loses the device at its submission: the door of the tests.
    lose_at_draw: bool,
    /// How many attempts to replace it fail first: the same door.
    refusals: u32,
}

/// A device lost and let go of, until another replaces it ([`Lost::replace`]).
pub(crate) struct Lost {
    /// Its instance, for the first attempt.
    instance: Option<interface::Instance>,
    /// Whether it drew on a card: none that draws on the processor replaces it.
    hardware: bool,
    /// How many attempts fail still, whatever the machine holds: the door of the tests.
    refusals: u32,
}

/// A window's surface on the device: its chain, its configuration, and its window's raw handles, on
/// which it is made again.
pub(crate) struct Surface {
    chain: interface::Chain,
    /// Of this surface's chain alone: DXGI numbers each one's presents anew.
    statistics: Statistics,
    /// The images' size asked, in physical pixels: one at least each way.
    size: [u32; 2],
    /// Whether the window's images show what lies behind it: premultiplied.
    translucent: bool,
    /// The window's raw handles, live while this value is, as [`Device::surface`]'s caller
    /// promised.
    handles: Handles,
    /// Why the surface was given up, while it is.
    given_up: Option<String>,
    /// The surface's losses since it last gave an image.
    losses_in_a_row: u32,
    /// Whether the surface is configured before its next image is taken: after it is resized, made
    /// again, outdated, suboptimal, or an image that could not be given back. No interface configures
    /// a surface while one of its images is held, so it waits for the next image.
    unconfigured: bool,
}

/// What the surface of a window is made with on the device that replaces a lost one: the window's raw
/// handles, and its images' size, in physical pixels.
pub(crate) struct Remade {
    pub(crate) handles: Handles,
    pub(crate) size: [u32; 2],
}

/// A frame's image, drawn, to be presented once the platform's signal is asked for
/// ([`Surface::present`]), or discarded ([`Surface::discard`]).
pub(crate) struct Drawn(interface::Image);

impl Device {
    /// Opens a device that can draw into the window of the raw handles `handles`, and that window's
    /// surface, of images of `size`, in physical pixels.
    ///
    /// # Safety
    ///
    /// `handles` are a live display and a window of it, which outlive the surface returned.
    #[expect(unsafe_code, reason = "its caller keeps the raw handles live")]
    pub(crate) unsafe fn new(
        handles: Handles,
        size: [u32; 2],
    ) -> Result<(Self, Surface), GpuError> {
        let instance = interface::instance(handles.0)?;
        #[expect(unsafe_code, reason = "the device draws on the window's raw handles")]
        // SAFETY: the caller keeps the handles live while the surface returned lives.
        unsafe {
            Self::open(instance, handles, size, false)
        }
    }

    /// Lets go of this device, lost, its windows' surfaces dropped by the caller before: every object
    /// of it goes before another opens, its renderer with it, for Direct3D 12 opens no device on an
    /// adapter while a removed one lives in the process.
    pub(crate) fn let_go(self) -> Lost {
        Lost {
            hardware: !self.software(),
            refusals: self.refusals,
            instance: Some(self.interface.close()),
        }
    }

    /// Opens the device that draws into the window of `handles`, with its surface, through
    /// `instance`; never on the processor where `hardware`, as one that replaces a lost device that
    /// did not draw there.
    ///
    /// # Safety
    ///
    /// As [`Device::new`]: `handles` outlive the surface returned.
    #[expect(unsafe_code, reason = "its caller keeps the raw handles live")]
    unsafe fn open(
        instance: interface::Instance,
        handles: Handles,
        size: [u32; 2],
        hardware: bool,
    ) -> Result<(Self, Surface), GpuError> {
        #[expect(unsafe_code, reason = "the device draws on the window's raw handles")]
        // SAFETY: the caller keeps the handles live while the surface returned lives.
        let (interface, chain) = unsafe { interface::Device::open(instance, handles, hardware) }?;
        let device = Self {
            interface,
            lose_at_draw: false,
            refusals: 0,
        };
        let surface = Surface::new(&device, chain, handles, size)?;
        Ok((device, surface))
    }

    /// Makes the surface of another window, of the raw handles `handles`, on this device, of images
    /// of `size`, in physical pixels.
    ///
    /// # Errors
    ///
    /// When the surface cannot be made, the device's GPU cannot draw into it, or it offers not
    /// the device's format.
    ///
    /// # Safety
    ///
    /// As [`Device::new`]: `handles` outlive the surface returned.
    #[expect(unsafe_code, reason = "its caller keeps the raw handles live")]
    pub(crate) unsafe fn surface(
        &self,
        handles: Handles,
        size: [u32; 2],
    ) -> Result<Surface, GpuError> {
        #[expect(unsafe_code, reason = "the chain draws on the window's raw handles")]
        // SAFETY: the caller keeps the handles live while the surface returned lives.
        let chain = unsafe { self.interface.chain(handles) }?;
        Surface::new(self, chain, handles, size)
    }

    /// The GPU, its driver and its graphics interface, as a crash report tells them.
    pub(crate) fn described(&self) -> &str {
        self.interface.described()
    }

    /// Whether the GPU draws on the processor: the lowest tier, whose windows' frames are solid
    /// unless the host forces their shadow.
    pub(crate) fn software(&self) -> bool {
        self.interface.software()
    }

    /// Whether the device is lost, and must be replaced ([`Device::let_go`]).
    pub(crate) fn lost(&self) -> bool {
        self.interface.lost()
    }

    /// Loses the device on purpose in the next draw, while it holds its image, before its
    /// submission, as a reset of the driver found there would, and has the first `refusals` attempts
    /// to replace it fail: the door of the tests
    /// ([`Window::lose_device`](crate::Window::lose_device)).
    pub(crate) fn lose_at_next_draw(&mut self, refusals: u32) {
        self.lose_at_draw = true;
        self.refusals = refusals;
    }

    /// Draws `list`, laid out with `fonts`, into `image` over a clear one, and submits it: cleared
    /// black, or with its window's color by the canvas where the list draws a window; then
    /// `person`, what the person's roots draw ([`Ui::person_frame`]), over it, in a pass of its own.
    ///
    /// [`Ui::person_frame`]: uwui::tree::Ui::person_frame
    ///
    /// # Errors
    ///
    /// When the GPU's memory cannot hold what the frame draws: the image is drawn in part, and the
    /// host does not present it. A device lost meanwhile is no error: [`Device::lost`] tells it.
    pub(crate) fn draw(
        &mut self,
        mut image: interface::Image,
        fonts: &Fonts,
        list: &DisplayList,
        person: Option<&DisplayList>,
    ) -> (Drawn, Result<(), GpuError>) {
        let lose = std::mem::take(&mut self.lose_at_draw);
        let drawn = self.interface.draw(&mut image, fonts, list, person, lose);
        (Drawn(image), drawn)
    }
}

impl Lost {
    /// Opens a device in place of the lost one, which draws into the windows of `windows`, each with
    /// its surface, in their order: the GPU that [`Device::new`] would choose for the first, the lost
    /// device's again after a reset of the driver. What an attempt that fails opened is let go of.
    ///
    /// # Errors
    ///
    /// When no device opens or a window's surface cannot be made, and when the only GPU left
    /// draws on the processor where the lost device did not.
    ///
    /// # Safety
    ///
    /// As [`Device::new`], for each window's handles.
    #[expect(unsafe_code, reason = "its caller keeps the raw handles live")]
    pub(crate) unsafe fn replace(
        &mut self,
        windows: &[Remade],
    ) -> Result<(Device, Vec<Surface>), GpuError> {
        let kept = self.instance.take();
        if let Some(left) = self.refusals.checked_sub(1) {
            self.refusals = left;
            return Err(GpuError(
                "the application has this attempt refused".to_owned(),
            ));
        }
        let Some((first, rest)) = windows.split_first() else {
            return Err(GpuError("no window to draw into".to_owned()));
        };
        let instance = match kept {
            Some(kept) => kept,
            None => interface::instance(first.handles.0)?,
        };
        #[expect(unsafe_code, reason = "the device draws on the windows' raw handles")]
        // SAFETY: the caller keeps the handles live while the surfaces returned live.
        let (device, surface) =
            unsafe { Device::open(instance, first.handles, first.size, self.hardware) }?;
        // After the device, which made them: they are dropped before it where one fails.
        let mut surfaces = vec![surface];
        for each in rest {
            #[expect(unsafe_code, reason = "the device draws on the windows' raw handles")]
            // SAFETY: as above.
            surfaces.push(unsafe { device.surface(each.handles, each.size) }?);
        }
        Ok((device, surfaces))
    }

    /// Lets go of what was kept of the lost device, where no window is there to draw into: it goes
    /// before the last window does, as a device goes.
    pub(crate) fn close(&mut self) {
        self.instance = None;
    }

    /// A card's device lost, which `refusals` attempts fail to replace.
    #[cfg(test)]
    pub(crate) fn refused(refusals: u32) -> Self {
        Self {
            instance: None,
            hardware: true,
            refusals,
        }
    }
}

impl Surface {
    /// The surface of `chain`, of the window of `handles`, whose images are of `size`: opaque.
    fn new(
        device: &Device,
        chain: interface::Chain,
        handles: Handles,
        size: [u32; 2],
    ) -> Result<Self, GpuError> {
        let mut surface = Self {
            chain,
            statistics: Statistics::default(),
            size: size.map(|side| side.max(1)),
            translucent: false,
            handles,
            given_up: None,
            losses_in_a_row: 0,
            unconfigured: true,
        };
        if interface::CONFIGURED_AS_OPENED
            && let Configured::Refused(refused) = surface.configure(device)
        {
            return Err(error("the window's surface cannot be configured", refused));
        }
        Ok(surface)
    }

    /// The host presented the image that it numbers `image`, the present ended at `ended`: DXGI's
    /// statistics tell later when it showed ([`Surface::told`]). Nothing on another interface.
    pub(crate) fn presented(&mut self, image: u64, ended: Instant) {
        if let Some(number) = self.chain.last_present() {
            self.statistics.presented(number, image, ended);
        }
    }

    /// The last image shown, where DXGI's statistics tell it and it was not told before; none on
    /// another interface.
    pub(crate) fn told(&mut self) -> Option<Told> {
        let reading: Result<Reading, Disjoint> = self.chain.reading()?;
        match reading {
            Ok(reading) => self.statistics.told(reading),
            Err(Disjoint) => {
                self.statistics.disjoint();
                None
            }
        }
    }

    /// Whether the GPU failed the image that the window shows, by what [`Device::lost`] heard last: told
    /// once, and the image is to be drawn again.
    #[cfg(target_os = "macos")]
    pub(crate) fn failed(&self) -> bool {
        self.chain.failed()
    }

    /// Never: a device that fails a frame is lost.
    #[cfg(not(target_os = "macos"))]
    #[expect(clippy::unused_self, reason = "Metal's fails a frame and goes on")]
    pub(crate) fn failed(&self) -> bool {
        false
    }

    /// Whether the surface is given up, and must be made again ([`Surface::make_again`]).
    pub(crate) fn given_up(&self) -> bool {
        self.given_up.is_some()
    }

    /// Whether the surface offers premultiplied alpha, through which its window may show what lies
    /// behind it.
    pub(crate) fn offers_translucency(&self) -> bool {
        self.chain.offers_translucency()
    }

    /// Makes the window's images premultiplied from the next frame, where `translucent` and the
    /// surface offers it; opaque otherwise.
    pub(crate) fn set_translucent(&mut self, translucent: bool) {
        let translucent = translucent && self.offers_translucency();
        if translucent != self.translucent {
            self.translucent = translucent;
            self.unconfigured = true;
        }
    }

    /// Gives the surface up, for `reason`: it shows no image until it is made again.
    pub(crate) fn give_up(&mut self, reason: impl Into<String>) {
        let reason = reason.into();
        tracing::error!(%reason, "the window's surface is given up");
        self.given_up = Some(reason);
    }

    /// Makes the surface given up again, on the same window, with `device`, to be configured
    /// before its next image; nothing for a surface that is not given up.
    ///
    /// # Errors
    ///
    /// When the graphics interface cannot make it: it stays given up.
    pub(crate) fn make_again(&mut self, device: &Device) -> Result<(), GpuError> {
        if self.given_up.is_none() {
            return Ok(());
        }
        self.remake(device)?;
        tracing::warn!("the window's surface, given up, is made again");
        self.given_up = None;
        self.losses_in_a_row = 0;
        Ok(())
    }

    /// Makes the window's surface again, configured before its first image. The old one goes, its
    /// last image released, before the new one is configured: a window has one swap chain at a
    /// time.
    fn remake(&mut self, device: &Device) -> Result<(), GpuError> {
        #[expect(unsafe_code, reason = "the chain draws on the window's raw handles")]
        // SAFETY: `Device::surface`'s caller keeps the handles live while this value lives, which
        // drops its chain first.
        unsafe { self.chain.remake(&device.interface, self.handles) }?;
        self.statistics = Statistics::default();
        self.unconfigured = true;
        Ok(())
    }

    /// Configures the surface on `device`, as it was last asked.
    fn configure(&mut self, device: &Device) -> Configured {
        let (size, translucent) = (self.size, self.translucent);
        let configured = self.chain.configure(&device.interface, size, translucent);
        self.unconfigured = !matches!(configured, Configured::Done);
        configured
    }

    /// Sizes the window's images at `size`, in physical pixels, from the next frame.
    pub(crate) fn resize(&mut self, size: [u32; 2]) {
        let size = size.map(|side| side.max(1));
        if size != self.size {
            self.size = size;
            self.unconfigured = true;
        }
    }

    /// Takes the window's next image on `device`, if the surface gives one now ([`Acquired`]), the
    /// frame drawing nothing otherwise. A surface lost, or whose configuration the graphics
    /// interface refuses, is made again at once, and given up at its fourth loss in a row without an
    /// image between (`docs/adr/0025-giving-up-a-lost-surface.md`).
    ///
    /// # Errors
    ///
    /// When the device is lost, or the surface given up: the host makes them again.
    pub(crate) fn acquire(&mut self, device: &Device) -> Result<Acquired, Loss> {
        for _ in 0..2 {
            if device.lost() {
                return Err(Loss::Device);
            }
            if self.given_up() {
                return Err(Loss::Surface);
            }
            if self.unconfigured {
                match self.configure(device) {
                    Configured::Done => {}
                    // Configuring waits for the GPU, which may find the loss.
                    _ if device.lost() => return Err(Loss::Device),
                    Configured::Late => break,
                    Configured::Refused(refused) => {
                        tracing::warn!(%refused, "the window's surface cannot be configured");
                        self.lost(device, Some(refused));
                        continue;
                    }
                }
            }
            let image = match self.chain.take(&device.interface) {
                Taken::Image(image) => image,
                Taken::Suboptimal(image) => {
                    // Drawn as it is; the surface is configured again before the next image.
                    self.unconfigured = true;
                    image
                }
                Taken::Outdated => {
                    self.unconfigured = true;
                    continue;
                }
                Taken::Lost => {
                    self.lost(device, None);
                    continue;
                }
                Taken::Hidden => return Ok(Acquired::Hidden),
                Taken::Late => break,
            };
            self.losses_in_a_row = 0;
            return Ok(Acquired::Image(image));
        }
        if device.lost() {
            return Err(Loss::Device);
        }
        Ok(Acquired::Late)
    }

    /// The surface was lost, or its configuration `refused`: it is made again on `device`, or given
    /// up when it cannot be, or when the losses follow one another without an image between.
    fn lost(&mut self, device: &Device, refused: Option<String>) {
        self.losses_in_a_row += 1;
        if self.losses_in_a_row > MAX_LOSSES_IN_A_ROW {
            let mut reason =
                format!("it was lost again {MAX_LOSSES_IN_A_ROW} times after being made again");
            if let Some(refused) = refused {
                reason.push_str(&format!(
                    ", the last because its configuration was refused: {refused}"
                ));
            }
            self.give_up(reason);
            return;
        }
        match self.remake(device) {
            Ok(()) => tracing::warn!("the window's surface was lost; it is made again"),
            Err(cause) => self.give_up(format!("it cannot be made again: {cause}")),
        }
    }

    /// Presents a frame's image, which `device` drew: on Wayland, the driver commits the window's
    /// surface.
    pub(crate) fn present(&mut self, drawn: Drawn, device: &Device) {
        self.chain.present(&device.interface, drawn.0);
    }

    /// Drops a frame's image without presenting it: the window keeps showing the image before. The
    /// swap chain gets the image back; where it cannot, the surface is configured again before the
    /// next image, which gives the swap chain its images back; not on a lost device, which the host
    /// replaces.
    pub(crate) fn discard(&mut self, drawn: Drawn, device: &Device) {
        if !device.lost() {
            self.unconfigured |= self.chain.discard(drawn.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use uwui::display::Primitive;
    use uwui::host::{TargetId, TargetSize};
    use uwui::tree::{Element, RootSettings, Ui};

    use super::*;

    /// An interface of `size` which says a few words, with its fonts, and the list that draws them.
    pub(super) fn words(size: [u32; 2]) -> (Ui, DisplayList) {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../uwui/tests/fonts/NotoSans.ttf"
        );
        let mut fonts = Fonts::new();
        fonts
            .register(std::fs::read(path).expect("the test font"))
            .expect("a font");
        let mut ui = Ui::new(fonts);
        let size = TargetSize::new(size, 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
        ui.build(root, 0, |children| {
            let words = Element::label("A few words");
            let words = words.style(|style| style.fonts(vec!["Noto Sans".to_owned()]));
            children.add("words", words, |_| {});
        });
        let (list, _) = ui.frame(TargetId::MAIN);
        // Without a font that has its letters, a text is in the list and draws nothing.
        let drawn = list.items().iter().any(|item| match &item.primitive {
            Primitive::Text(text) => text.layout.runs().iter().any(|run| !run.glyphs.is_empty()),
            _ => false,
        });
        assert!(drawn, "the words have glyphs");
        (ui, list)
    }

    #[test]
    fn the_preference_is_named_low_or_high() {
        assert_eq!(Preference::named("low"), Some(Preference::LowPower));
        assert_eq!(Preference::named("high"), Some(Preference::HighPerformance));
        for other in ["", "none", "LOW", "low "] {
            assert_eq!(Preference::named(other), None, "{other:?}");
        }
    }
}
