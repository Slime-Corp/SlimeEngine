//! Drawing into a window: its surface, and the image of each frame.

mod by_wgpu;

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::backed::Backed;
use crate::choice::GpuBackend;
use crate::error::GfxError;
use crate::gpu::{Gpu, Loss, Lost, asked_memory_budget};
use crate::native::own;
use crate::render_target::{RenderTarget, TextureFormat};

/// What a window must provide to be drawn into: the `raw-window-handle` traits, and being usable
/// from any thread.
pub(crate) trait WindowHandles: HasWindowHandle + HasDisplayHandle + Send + Sync {}

impl<W: HasWindowHandle + HasDisplayHandle + Send + Sync> WindowHandles for W {}

/// How a window shows the images presented to it (`docs/adr/0021-frame-pacing.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PresentMode {
    /// Each image presented replaces the one waiting to be shown, which the display shows at its
    /// next refresh: presenting never waits, and images the display had no time to show are
    /// dropped. A window that does not offer it uses [`Fifo`](Self::Fifo) instead, which the log
    /// says. The default.
    #[default]
    Mailbox,
    /// Every image presented is shown, in order, one per refresh of the display: presenting waits
    /// while earlier images are still to be shown. Every window offers it. On compositors that show
    /// a hidden window's images only from time to time (once per second on niri), each frame then
    /// waits that long.
    Fifo,
}

/// How many losses in a row the surface is created again after; the next loss in a row, with no
/// image acquired in between, gives it up: a surface lost again at once every time will not come
/// back.
const MAX_LOSSES_IN_A_ROW: u32 = 3;

/// The most images presented that the GPU may have to finish, a new frame's own included: one that
/// it draws, and one ready behind it, so that it never waits for the processor
/// (`docs/adr/0344-images-that-never-queue-up.md`).
pub(crate) const MOST_UNFINISHED: usize = 2;

/// How a window that offers the mailbox, or not, shows the images of one that asks for `requested`. Every
/// window offers the other.
pub(crate) fn choose_present_mode(requested: PresentMode, mailbox: bool) -> PresentMode {
    if requested == PresentMode::Mailbox && !mailbox {
        tracing::info!("the window does not offer the Mailbox present mode; Fifo is used");
        return PresentMode::Fifo;
    }
    requested
}

/// What asking for a window's next image gives.
pub(crate) enum Acquired<I> {
    Image {
        image: I,
        /// Whether the window's images no longer suit it, though they are still shown.
        suboptimal: bool,
    },
    /// It was not ready in time.
    Late,
    /// The window is hidden.
    Occluded,
    /// The window's images no longer fit it: it is to be configured again.
    Outdated,
    /// The window's surface is lost: it is to be renewed.
    Lost,
    /// The device is lost, or wgpu refused.
    Refused,
}

impl<I> Acquired<I> {
    fn map<T>(self, with: impl FnOnce(I) -> T) -> Acquired<T> {
        match self {
            Self::Image { image, suboptimal } => Acquired::Image {
                image: with(image),
                suboptimal,
            },
            Self::Late => Acquired::Late,
            Self::Occluded => Acquired::Occluded,
            Self::Outdated => Acquired::Outdated,
            Self::Lost => Acquired::Lost,
            Self::Refused => Acquired::Refused,
        }
    }
}

/// The link between the GPU and a window: the images the window shows, which the GPU draws into.
///
/// Each frame, [`acquire`](Self::acquire) gives the image to draw into, and
/// [`SurfaceFrame::present`] hands it to the window once drawn. The images are in an sRGB format
/// ([`format`](Self::format)), and are shown as the [`PresentMode`] chosen at creation says.
///
/// The surface keeps the window alive, and so does a [`SurfaceFrame`] of it: drop them before the
/// windowing system's connection closes.
pub struct Surface {
    /// The device that draws into it, whose identity its images carry.
    gpu: crate::gpu::GpuId,
    /// What draws there: wgpu, or the engine's own backend.
    way: Backed<by_wgpu::Window, own::Window>,
    /// Kept to make the surface again for a new device.
    window: Arc<dyn WindowHandles>,
    /// Why the device was lost, once it has been: the [`Gpu`]'s record.
    device_loss: Arc<OnceLock<Loss>>,
    /// The size of the window's images, in pixels.
    size: (u32, u32),
    /// The present mode asked for, which a surface created again for a new device asks for too.
    present_mode: PresentMode,
    format: TextureFormat,
    /// The largest width or height the device accepts for an image (8192 at least: the engine's
    /// floor).
    max_dimension: u32,
    /// Whether the window is larger than that, so that its images are smaller than it.
    oversize: bool,
    /// Whether the window must be configured before its next image is acquired.
    stale: bool,
    /// How many times in a row the surface was lost, with no image acquired in between.
    losses_in_a_row: u32,
    /// Why the surface was given up, until it is made again: it could not be created again, or was
    /// lost again each time it was.
    lost: Option<String>,
    /// Whether the [`SurfaceFrame`] of the last image acquired still exists.
    frame_outstanding: Arc<AtomicBool>,
}

impl Gpu {
    /// Opens the most capable GPU that can draw into `window`, and creates the window's surface
    /// for images of `width` × `height` physical pixels (limited as [`Surface::resize`] says), shown
    /// as `present_mode` says.
    ///
    /// The GPU is chosen as by [`Gpu::new`], among the adapters that can present to the window, and
    /// `SLIME_GPU_BACKEND` says by what it draws, as there: by the engine's own Vulkan, into the windows of
    /// Wayland and X11.
    /// The surface uses the first sRGB format the window offers among the engine's
    /// [`TextureFormat`]s. The format and the present mode in use are logged at the `info` level.
    ///
    /// # Errors
    ///
    /// - [`GfxError::NoAdapter`] if no graphics API is available at all (no Vulkan driver on Linux)
    ///   or no adapter can present to the window; [`GfxError::BelowFloor`] if the adapter offers
    ///   less than the engine's floor of one of its limits, and [`GfxError::Lacks`] if it lacks what the
    ///   engine's own backend needs ([`Gpu::new`]); and [`GfxError::RequestDevice`] if the adapter
    ///   refuses to open a device.
    /// - [`GfxError::CreateSurface`] if the graphics API cannot draw into this window.
    /// - [`GfxError::SurfaceFormat`] if the window offers no sRGB format that the engine supports.
    /// - [`GfxError::SurfaceWithoutEncoding`] if the window's images cannot be seen without their
    ///   sRGB encoding, as uwui's canvas draws into them through the door (`Gpu::with_wgpu`).
    pub fn new_for_window<W>(
        window: W,
        width: u32,
        height: u32,
        present_mode: PresentMode,
    ) -> Result<(Self, Surface), GfxError>
    where
        W: HasWindowHandle + HasDisplayHandle + Send + Sync + 'static,
    {
        let window = Arc::new(window);
        Self::new_for_window_by(GpuBackend::asked(), window, (width, height), present_mode)
    }

    /// As [`Gpu::new_for_window`], by `backend` whatever `SLIME_GPU_BACKEND` says.
    pub(crate) fn new_for_window_by(
        backend: GpuBackend,
        window: Arc<dyn WindowHandles>,
        size: (u32, u32),
        present_mode: PresentMode,
    ) -> Result<(Self, Surface), GfxError> {
        let way = match backend {
            GpuBackend::Wgpu => Backed::Wgpu(crate::gpu::create_instance()),
            GpuBackend::Own => Backed::Own(()),
        };
        Surface::open(way, window, size, present_mode, None)
    }
}

impl Surface {
    /// Opens a device to replace `lost`, which drew into this surface's window, and creates the
    /// window's surface again for it, of the same size and present mode: the most capable adapter that can
    /// draw into the window, the lost device's again after a driver reset, by what drew the lost one: the
    /// same wgpu instance, or the engine's own backend. It takes the lost `Gpu` and the lost device's surface, and releases
    /// both before the new device opens: a window has one swap chain at a time on Vulkan and on
    /// Direct3D 12, and Direct3D 12 opens no device on an adapter while a removed one still exists
    /// in the process. Every other clone of `lost`, and every object it created, must be dropped
    /// first, as [`Gpu::restore`] says, then created again with the new device, for targets of the
    /// new surface's [`format`](Self::format), which another adapter may change; using one of the
    /// lost device's with it panics. The size is the surface's last, limited to what the lost device
    /// accepted until the window is next resized. Applications built on `slime-app` say
    /// whether the run does it for them (`Presentation::restores_lost_device`, ADR-0075).
    ///
    /// # Errors
    ///
    /// [`GfxError::CannotRestore`] as [`Gpu::restore`] says, and as [`Gpu::new_for_window`] when
    /// no device or surface opens. The window then has no surface left.
    ///
    /// # Panics
    ///
    /// If `lost` is not lost ([`Gpu::check`]) or is not this surface's device, or a
    /// [`SurfaceFrame`] of this surface still exists.
    pub fn restore(self, lost: Gpu) -> Result<(Gpu, Surface), GfxError> {
        assert!(
            !self.frame_outstanding.load(Ordering::Acquire),
            "the window's image is still held: present each SurfaceFrame before restoring the \
             device"
        );
        assert!(
            Arc::ptr_eq(&self.device_loss, &lost.loss),
            "the lost device given to Surface::restore is not the one that drew into the window"
        );
        let lost = Lost::of(lost)?;
        let way = match &self.way {
            Backed::Wgpu(window) => Backed::Wgpu(window.instance()),
            Backed::Own(_) => Backed::Own(()),
        };
        let (window, size, present_mode) = (Arc::clone(&self.window), self.size, self.present_mode);
        // Every reference to the lost device goes before the new one opens.
        drop(self);
        Surface::open(way, window, size, present_mode, Some(&lost))
    }

    /// Opens the most capable GPU that can draw into `window`, by `way`, with wgpu's instance if it is
    /// wgpu, and what draws there, as [`Gpu::new_for_window`] says, to replace `lost` if it is given.
    fn open(
        way: Backed<wgpu::Instance, ()>,
        window: Arc<dyn WindowHandles>,
        (width, height): (u32, u32),
        present_mode: PresentMode,
        lost: Option<&Lost>,
    ) -> Result<(Gpu, Surface), GfxError> {
        let (gpu, way, format) = match way {
            Backed::Wgpu(instance) => {
                let (gpu, drawn) = by_wgpu::Window::open(instance, &window, present_mode, lost)?;
                let format = drawn.format();
                (gpu, Backed::Wgpu(drawn), format)
            }
            Backed::Own(()) => {
                let loss = Arc::new(OnceLock::new());
                let opening = own::Opening {
                    loss: Arc::clone(&loss),
                    memory_budget: asked_memory_budget(),
                    lost,
                };
                let (opened, drawn) = own::Window::open(&window, present_mode, opening)?;
                let format = drawn.format();
                (
                    Gpu::by_own_backend(opened, loss),
                    Backed::Own(drawn),
                    format,
                )
            }
        };
        let mut surface = Surface {
            gpu: gpu.id,
            way,
            window,
            device_loss: Arc::clone(&gpu.loss),
            // Set by `resize` below, which limits it to what the device accepts.
            size: (0, 0),
            present_mode,
            format,
            max_dimension: gpu.max_texture_dimension(),
            oversize: false,
            stale: true,
            losses_in_a_row: 0,
            lost: None,
            frame_outstanding: Arc::new(AtomicBool::new(false)),
        };
        surface.resize(width, height);
        Ok((gpu, surface))
    }

    /// The format of the window's images: the format of every target that
    /// [`acquire`](Self::acquire) returns, for which pipelines must be created.
    pub fn format(&self) -> TextureFormat {
        self.format
    }

    /// The width and height of the window's images from the next [`acquire`](Self::acquire), in
    /// physical pixels: the size that [`resize`](Self::resize) last gave, each side limited to what
    /// the device accepts. Zero on a side while the window has no area.
    pub fn size(&self) -> [u32; 2] {
        [self.size.0, self.size.1]
    }

    /// Sets the size of the window's images, in physical pixels; call it whenever the window is
    /// resized. The images change size from the next [`acquire`](Self::acquire). A size of zero,
    /// for example while the window is minimized, means there is nothing to draw. A width or height
    /// above what the device accepts (8192 at least: the engine's floor) is limited to it, and the
    /// log says so once: the images are then smaller than the window.
    pub fn resize(&mut self, width: u32, height: u32) {
        let oversize = width > self.max_dimension || height > self.max_dimension;
        if oversize && !self.oversize {
            tracing::warn!(
                width,
                height,
                max = self.max_dimension,
                "the window is larger than the GPU can draw into; its images are limited to the \
                 largest size the device accepts"
            );
        }
        self.oversize = oversize;
        let size = (
            width.min(self.max_dimension),
            height.min(self.max_dimension),
        );
        if size != self.size {
            self.size = size;
            self.stale = true;
        }
    }

    /// Whether the GPU keeps up, so that a frame may start: at most one of the images presented is
    /// still to be finished. Otherwise a new image would wait behind the others, and show what the
    /// person did that much later: ask again a little later, the window's events handled meanwhile,
    /// rather than call [`acquire`](Self::acquire), which does not hold this bound. On Direct3D 12,
    /// wgpu waits one second for the window's images, then gives one whether or not the GPU keeps
    /// up, so images longer than that to draw would queue up without end
    /// (`docs/adr/0344-images-that-never-queue-up.md`).
    ///
    /// Once the window was resized, it keeps up only when it has finished every image: the surface is
    /// configured again before the next, which waits for that.
    ///
    /// It does not wait for the GPU, unless the engine's own backend finds there that the device is lost. By
    /// wgpu, while the answer is no, each call submits an empty piece of work, by which wgpu learns what the
    /// GPU has finished: that waits, as every submission, for what another thread submits. The engine's own
    /// backend asks the GPU, and may send on that occasion the writes that waited too long. Once the device
    /// is lost, the answer is yes: the frame then finds the loss.
    pub fn has_room(&self) -> bool {
        self.finished_down_to(if self.stale { 0 } else { MOST_UNFINISHED - 1 })
    }

    /// Whether the GPU has at most `left` of the images presented to finish, or the device is lost.
    fn finished_down_to(&self, left: usize) -> bool {
        match &self.way {
            Backed::Wgpu(window) => window.finished_down_to(left),
            Backed::Own(window) => window.finished_down_to(left),
        }
    }

    /// Lets the surface and its device, `gpu`, go as the program ends, waiting for the GPU for
    /// `patience` at most. Dropping them waits until the GPU has finished every image presented,
    /// however long it takes. Past `patience`, neither is ever dropped, nor what they hold, the
    /// window among it, which may stay on the screen, and the log says so: the system takes them
    /// back as the process ends. A lost device is dropped at once: one that a driver lost has
    /// nothing left to finish, one given up while it works ([`Gpu::lose`], memory that ran out)
    /// waits for its last images, two at most where frames asked [`has_room`](Self::has_room).
    /// Applications built on `slime-app` do not call it: the engine does.
    pub fn close(self, gpu: Gpu, patience: Duration) {
        let end = Instant::now() + patience;
        while !self.finished_down_to(0) {
            if Instant::now() >= end {
                tracing::info!("the GPU is behind: the program ends without waiting for it");
                // A reference left to the device keeps it from waiting as the others drop.
                std::mem::forget((self, gpu));
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The image to draw the next frame into, or `None` when the window cannot show a new image
    /// now; the frame is then not drawn, and the next call tries again. `label` names the image's
    /// target in error messages and, in GPU capture tools, the render passes drawn into the image
    /// and their command buffers; the image itself keeps the name that wgpu and the graphics API
    /// give a window's images. The engine passes `window, frame <index>`.
    ///
    /// It returns `None` while the window has a size of zero, when the next image is not ready
    /// within wgpu's timeout (one second) on Vulkan (on Windows, see below), while the window is
    /// occluded (on platforms that report it), when the surface is still outdated after being
    /// configured again, after the surface was lost or could not be configured (the graphics API
    /// refused the window, which it does when the window or the display goes away), in which case
    /// it is created again for the next call (`docs/adr/0025-giving-up-a-lost-surface.md`), while
    /// the surface is given up ([`check`](Self::check)), and once the device is lost. These
    /// cases are logged at the `debug` level, except a size of zero and a surface given up
    /// (not logged again) and the loss of the surface (`warn`, or `error` for the loss that gives
    /// it up).
    ///
    /// By wgpu, when it returns `None`, it submits an empty piece of work to the GPU, as
    /// [`SurfaceFrame::present`] does for an image that nothing drew into: wgpu keeps each write
    /// to a buffer or a texture ([`Gpu::write_uniform_buffer`], [`Gpu::create_texture`]) until the
    /// next submission, so the writes of frames that get no image, for as long as the window is
    /// minimized for example, would otherwise pile up. The engine's own backend sends by itself the writes
    /// that waited too long (`docs/rules/engine/gpu-order.md`).
    ///
    /// It can block: after a resize, until the GPU has finished every image presented; and until an
    /// image is free, for up to one second, which asking [`has_room`](Self::has_room) first avoids
    /// but for the display's own pace. With [`PresentMode::Fifo`], it does in step with the
    /// display; with [`PresentMode::Mailbox`], it was measured not to (on niri with RADV, and in a
    /// headless Weston with lavapipe). On Direct3D 12, wgpu reports no timeout: it waits up to one
    /// second, then returns the image anyway, and the frame is drawn late rather than skipped,
    /// without a log: the wait shows only in the time this call takes. On Windows with Vulkan
    /// (`WGPU_BACKEND=vulkan`), wgpu also waits, once the driver has handed out an image, until
    /// that image is free, and treats a wait longer than one second as the loss of the device
    /// rather than as a timeout: this call returns `None` and the device is lost
    /// ([`Gpu::check`]), with a reason that blames the driver, so a run built on `slime-app`
    /// stops instead of skipping the frame. A GPU frame that takes more than about one second, or
    /// a compositor that holds the window's images that long, would cause it; neither was
    /// measured.
    ///
    /// # Panics
    ///
    /// If the [`SurfaceFrame`] of the previous call still exists: acquiring a second image, or
    /// configuring the surface, while one is held is a misuse (ADR-0016). Present each frame before
    /// the next call; dropping it instead is a misuse too ([`SurfaceFrame`] says why).
    pub fn acquire(&mut self, label: &str) -> Option<SurfaceFrame> {
        let image = self.next_image(label);
        if let (None, Backed::Wgpu(window)) = (&image, &self.way) {
            // A frame that draws gives wgpu a submission, as does presenting an image that nothing drew
            // into; a frame without an image must give it one too.
            window.submit_writes();
        }
        image
    }

    /// The image of [`acquire`](Self::acquire), without the submission it makes when there is
    /// none.
    fn next_image(&mut self, label: &str) -> Option<SurfaceFrame> {
        assert!(
            !self.frame_outstanding.load(Ordering::Acquire),
            "the window's previous image ({label} asked for the next one) is still held: present \
             each SurfaceFrame before acquiring the next image"
        );
        if self.lost.is_some() || self.size.0 == 0 || self.size.1 == 0 {
            return None;
        }
        if self.stale && !self.configure() {
            return None;
        }
        // Acquiring an image once the device is lost can be fatal in wgpu, as for configuring.
        if self.device_loss.get().is_some() {
            tracing::debug!("frame not drawn: the GPU device is lost");
            return None;
        }
        let mut acquired = self.ask(label);
        if matches!(acquired, Acquired::Outdated) {
            // The window changed since the surface was configured, typically a resize that has
            // not been reported yet: configure again and retry once.
            self.stale = true;
            if !self.configure() {
                return None;
            }
            acquired = self.ask(label);
        }
        let (image, target) = match acquired {
            Acquired::Image { image, suboptimal } => {
                // Still usable; configure again once it has been presented.
                self.stale |= suboptimal;
                image
            }
            Acquired::Late => {
                tracing::debug!("frame not drawn: the window's next image was not ready in time");
                return None;
            }
            Acquired::Occluded => {
                tracing::debug!("frame not drawn: the window is occluded");
                return None;
            }
            Acquired::Outdated => {
                tracing::debug!("frame not drawn: the window's surface is outdated");
                return None;
            }
            Acquired::Lost => {
                self.recreate(None);
                return None;
            }
            Acquired::Refused => {
                tracing::debug!("frame not drawn: the acquisition of the image was refused");
                return None;
            }
        };
        self.losses_in_a_row = 0;
        self.frame_outstanding.store(true, Ordering::Relaxed);
        Some(SurfaceFrame {
            image: Some(image),
            target,
            _outstanding: Outstanding(Arc::clone(&self.frame_outstanding)),
        })
    }

    /// Asks for the next image, and the target named `label` by which it is drawn.
    fn ask(&mut self, label: &str) -> Acquired<(Image, RenderTarget)> {
        let (gpu, format) = (self.gpu, self.format);
        match &mut self.way {
            Backed::Wgpu(window) => window
                .acquire(gpu, label)
                .map(|(frame, target)| (Backed::Wgpu(frame), target)),
            Backed::Own(window) => window.acquire().map(|frame| {
                let target = RenderTarget::of_window(gpu, frame.target(), label, format);
                (Backed::Own(frame), target)
            }),
        }
    }

    /// Gives the window images of its size, and whether one can be acquired next. Not
    /// when the device is lost: configuring then fails, and can be what finds the loss, since it
    /// waits for the GPU, and wgpu treats acquiring an image from a surface never configured (the
    /// first one, or one created again) as fatal. Not either when the graphics API refuses the
    /// configuration, which the window's environment causes rather than the engine (the window or
    /// the display went away, a swap chain that cannot be created): the surface then counts as
    /// lost, and is created again, or given up (`docs/adr/0025-giving-up-a-lost-surface.md`).
    fn configure(&mut self) -> bool {
        let configured = match &mut self.way {
            Backed::Wgpu(window) => window.configure(self.size),
            Backed::Own(window) => window.configure(self.size),
        };
        if self.device_loss.get().is_some() {
            tracing::debug!("frame not drawn: the GPU device is lost");
            return false;
        }
        if let Err(error) = configured {
            tracing::warn!(%error, "the window's surface cannot be configured");
            self.recreate(Some(error));
            return false;
        }
        self.stale = false;
        true
    }

    /// Whether the surface can still show images. It cannot once it is given up: after a loss, it
    /// could not be created again, or it was lost again each time it was. [`acquire`](Self::acquire)
    /// then returns `None` until [`make_again`](Self::make_again); a run built on `slime-app`
    /// holds its frames meanwhile, and stops at the fourth surface given up within five minutes
    /// (`docs/adr/0025-giving-up-a-lost-surface.md`,
    /// `docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
    ///
    /// # Errors
    ///
    /// [`GfxError::SurfaceLost`] while the surface is given up, with the reason.
    pub fn check(&self) -> Result<(), GfxError> {
        match &self.lost {
            Some(message) => Err(GfxError::SurfaceLost {
                message: message.clone(),
            }),
            None => Ok(()),
        }
    }

    /// Makes a surface given up again, as [`check`](Self::check) reports it, so that it shows
    /// images again: a run built on `slime-app` calls it after a wait, rather than stopping at the
    /// first surface given up
    /// (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
    /// It counts its losses afresh, and is configured at the next [`acquire`](Self::acquire). Does
    /// nothing to a surface that was not given up.
    ///
    /// # Errors
    ///
    /// [`GfxError::SurfaceLost`] when the graphics API cannot create it: it stays given up.
    ///
    /// # Panics
    ///
    /// If the surface was given up while a [`SurfaceFrame`] of it still exists.
    pub fn make_again(&mut self) -> Result<(), GfxError> {
        if self.lost.is_none() {
            return Ok(());
        }
        assert!(
            !self.frame_outstanding.load(Ordering::Acquire),
            "the window's image is still held: present each SurfaceFrame before making the surface \
             again"
        );
        match self.renew() {
            Ok(()) => {
                tracing::warn!("the window's surface, given up, was made again");
                self.losses_in_a_row = 0;
                self.lost = None;
                Ok(())
            }
            Err(error) => Err(GfxError::SurfaceLost {
                message: format!("it cannot be made again: {error}"),
            }),
        }
    }

    /// Gives the surface up on purpose, as a loss that comes again each time would: it shows no
    /// image until [`make_again`](Self::make_again), and [`check`](Self::check) reports it. For
    /// the tests and tools that check how a program goes on after a lost surface, as
    /// [`Gpu::lose`] does for a device.
    pub fn lose(&mut self) {
        self.give_up("the program lost it on purpose".to_owned());
    }

    /// Creates the surface again after a loss, or gives it up when that fails or when the losses
    /// follow one another without an image in between: a surface lost at every frame would
    /// otherwise be created again, with a warning, at every frame. `refusal` is the backend's message
    /// when the loss is a configuration that the graphics API refused.
    fn recreate(&mut self, refusal: Option<String>) {
        self.losses_in_a_row += 1;
        if self.losses_in_a_row > MAX_LOSSES_IN_A_ROW {
            let mut message =
                format!("it was lost again {MAX_LOSSES_IN_A_ROW} times after being created again");
            if let Some(refusal) = refusal {
                message.push_str(&format!(
                    ", the last time because it cannot be configured: {refusal}"
                ));
            }
            self.give_up(message);
            return;
        }
        match self.renew() {
            Ok(()) => tracing::warn!("the window's surface was lost; it was created again"),
            Err(error) => self.give_up(format!("it cannot be created again: {error}")),
        }
    }

    /// Creates the surface again, to be configured first. The one before goes at once: no frame holds
    /// it, which the callers know.
    fn renew(&mut self) -> Result<(), String> {
        self.stale = true;
        match &mut self.way {
            Backed::Wgpu(window) => window.renew(),
            Backed::Own(window) => window.renew(),
        }
    }

    fn give_up(&mut self, message: String) {
        tracing::error!(reason = %message, "the window's surface was given up");
        self.lost = Some(message);
    }
}

impl fmt::Debug for Surface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Surface")
            .field("format", &self.format)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// The image of a window for one frame, from [`Surface::acquire`]. Draw into
/// [`target`](Self::target), then [`present`](Self::present) it.
///
/// Every frame acquired must be presented, even one that nothing drew into (it is shown cleared
/// to black); to keep the window's current image, do not acquire a new one. Dropping a frame
/// without presenting it is a misuse that nothing reports, but for a frame that a panic drops. The
/// engine's own backend then makes all the window's images again for the next frame, once the GPU has
/// finished with them, since Vulkan 1.3 gives an image back only by showing it. By wgpu, on Vulkan, it is
/// worse: wgpu cannot give such an image back to the window (its discard does nothing), so each
/// drop takes one of the window's images until the surface is configured again, and leaves wgpu's
/// synchronization of that image in a state that Vulkan forbids. Once the window has no image
/// left, [`acquire`](Surface::acquire) waits one second at every call and returns `None`. The
/// [`Surface`] releases the last image when it is configured again, created again, dropped or
/// restored, so that a panic that drops a frame ends as a panic does, not as an abort.
#[derive(Debug)]
pub struct SurfaceFrame {
    /// There until it is presented, or dropped.
    image: Option<Image>,
    target: RenderTarget,
    /// Tells the surface that the frame is gone, when it is presented or dropped. Declared last, so that
    /// the image goes first: whoever finds the flag cleared finds the surface free.
    _outstanding: Outstanding,
}

/// The image that a window lends, to be given back.
type Image = Backed<by_wgpu::Frame, own::Frame>;

/// The surface's flag that a [`SurfaceFrame`] exists, cleared when the frame is presented or
/// dropped: [`Surface::acquire`] panics while it is set, rather than let wgpu refuse to configure
/// the surface, which it would then take for a surface the environment broke.
#[derive(Debug)]
struct Outstanding(Arc<AtomicBool>);

impl Drop for Outstanding {
    fn drop(&mut self) {
        // A frame may go on another thread: whoever sees it gone sees all that it did to the window.
        self.0.store(false, Ordering::Release);
    }
}

impl Drop for SurfaceFrame {
    fn drop(&mut self) {
        // Told before the window takes it back: a use on another thread then names the image.
        self.target.state.release();
        self.image = None;
    }
}

impl SurfaceFrame {
    /// The target to draw into. It is valid until the frame is presented or dropped, clones of it
    /// too: a pass or a readback that uses one later panics. It cannot be sampled ([`Gpu::create_bind_group`]
    /// panics on it). It can be read back before it is presented ([`Gpu::read_render_target`]) where
    /// the window lets the GPU copy its images, as Vulkan and Direct3D 12 usually do: a capture of
    /// what a game shows reads it (`docs/adr/0122-the-development-channel.md`).
    pub fn target(&self) -> &RenderTarget {
        &self.target
    }

    /// Hands the image to the window, to be shown at one of the display's next refreshes, as the
    /// surface's [`PresentMode`] says. Call it after the work that draws into the target has been
    /// submitted, as [`Gpu::render`] does; an image that nothing drew into is shown cleared to
    /// black. With [`PresentMode::Fifo`], it can wait for the window (one second per frame for a
    /// hidden window on niri), and the submissions of the other threads wait with it, since one
    /// thread at a time reaches the device's queue. Once the GPU device is lost, nothing is shown:
    /// the engine's own backend takes the image back, and wgpu 30 refuses to present the image, silently, and keeps it acquired until the [`Surface`]
    /// releases it, when it is configured again, dropped or restored at the latest.
    pub fn present(mut self) {
        // Always there: only this and the drop take it.
        self.target.state.release();
        match self.image.take() {
            Some(Backed::Wgpu(image)) => image.present(),
            Some(Backed::Own(image)) => image.present(),
            None => {}
        }
    }
}

/// A stand-in for the image of a window: a texture with the usage that `Surface` configures,
/// wrapped as the render target of a frame.
#[cfg(test)]
pub(crate) fn window_image(gpu: &Gpu) -> RenderTarget {
    let texture = gpu.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("window, frame 1"),
        size: wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bgra8UnormSrgb,
        usage: by_wgpu::WINDOW_IMAGE_USAGE,
        view_formats: &[wgpu::TextureFormat::Bgra8Unorm],
    });
    RenderTarget::new(
        gpu.id,
        texture,
        "window, frame 1",
        TextureFormat::Bgra8UnormSrgb,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mailbox_is_used_when_the_window_offers_it() {
        let (mailbox, fifo) = (PresentMode::Mailbox, PresentMode::Fifo);
        assert_eq!(choose_present_mode(mailbox, true), mailbox);
        assert_eq!(choose_present_mode(mailbox, false), fifo);
        assert_eq!(choose_present_mode(fifo, true), fifo);
    }
}
