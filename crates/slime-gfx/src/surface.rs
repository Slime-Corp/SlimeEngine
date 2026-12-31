//! Drawing into a window: its surface, and the image of each frame.

use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::choice::GpuBackend;
use crate::error::GfxError;
use crate::gpu::{Gpu, Loss, Lost, still_valid, within_error_scopes};
use crate::queue::{Queue, TargetState};
use crate::render_target::{RenderTarget, TextureFormat};

/// What a window must provide to be drawn into: the `raw-window-handle` traits, and being usable
/// from any thread.
trait WindowHandles: HasWindowHandle + HasDisplayHandle + Send + Sync {}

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
const MOST_UNFINISHED: usize = 2;

/// The usage of a window's images: the GPU draws into them, and they cannot be sampled
/// (ADR-0033); the stand-in of the tests, `window_image`, relies on this very value. Where the
/// window lets them be copied, they can be read back too ([`READ_BACK_USAGE`]).
pub(crate) const WINDOW_IMAGE_USAGE: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT;
/// What a window's images can do besides, where the window offers it: be copied, which reads them
/// back, for a capture of what a game shows (`docs/adr/0122-the-development-channel.md`).
const READ_BACK_USAGE: wgpu::TextureUsages = wgpu::TextureUsages::COPY_SRC;

/// The wgpu present mode for `requested`, among those the window offers. Every window offers
/// FIFO.
fn choose_present_mode(requested: PresentMode, offered: &[wgpu::PresentMode]) -> wgpu::PresentMode {
    match requested {
        PresentMode::Mailbox if offered.contains(&wgpu::PresentMode::Mailbox) => {
            wgpu::PresentMode::Mailbox
        }
        PresentMode::Mailbox | PresentMode::Fifo => wgpu::PresentMode::Fifo,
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
    surface: Arc<WindowSurface>,
    instance: wgpu::Instance,
    /// Kept to create the surface again if it is lost.
    window: Arc<dyn WindowHandles>,
    device: wgpu::Device,
    /// The [`Gpu`]'s queue, and its lock, which a configuration takes.
    queue: Queue,
    /// Why the device was lost, once it has been: the [`Gpu`]'s record.
    device_loss: Arc<OnceLock<Loss>>,
    config: wgpu::SurfaceConfiguration,
    /// The present mode asked for, which a surface created again for a new device asks for too.
    present_mode: PresentMode,
    format: TextureFormat,
    /// The largest width or height the device accepts for an image (8192 at least: the engine's
    /// floor).
    max_dimension: u32,
    /// Whether the window is larger than that, so that its images are smaller than it.
    oversize: bool,
    /// Whether `config` must be applied before the next image is acquired.
    stale: bool,
    /// How many times in a row the surface was lost, with no image acquired in between.
    losses_in_a_row: u32,
    /// Why the surface was given up, until it is made again: it could not be created again, or was
    /// lost again each time it was.
    lost: Option<String>,
    /// Whether the [`SurfaceFrame`] of the last image acquired still exists.
    frame_outstanding: Arc<AtomicBool>,
    /// How many images presented the GPU has not finished drawing, as wgpu last told.
    unfinished: Arc<AtomicUsize>,
}

impl Gpu {
    /// Opens the most capable GPU that can draw into `window`, and creates the window's surface
    /// for images of `width` × `height` physical pixels (limited as [`Surface::resize`] says), shown
    /// as `present_mode` says.
    ///
    /// The GPU is chosen as by [`Gpu::new`], among the adapters that can present to the window.
    /// The surface uses the first sRGB format the window offers among the engine's
    /// [`TextureFormat`]s. The format and the present mode in use are logged at the `info` level.
    ///
    /// # Errors
    ///
    /// - [`GfxError::NoAdapter`] if no graphics API is available at all (no Vulkan driver on Linux)
    ///   or no adapter can present to the window; [`GfxError::BelowFloor`] if the adapter offers
    ///   less than the engine's floor of one of its limits ([`Gpu::new`]); and
    ///   [`GfxError::RequestDevice`] if the adapter refuses to open a device.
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
        if GpuBackend::asked() == GpuBackend::Own {
            tracing::warn!(
                "the engine's own backend draws into no window yet: wgpu draws this one"
            );
        }
        let instance = crate::gpu::create_instance();
        let window: Arc<dyn WindowHandles> = Arc::new(window);
        Surface::open(instance, window, (width, height), present_mode, None)
    }
}

impl Surface {
    /// Opens a device to replace `lost`, which drew into this surface's window, and creates the
    /// window's surface again for it, of the same size and present mode: the most capable adapter
    /// of the same wgpu instance that can draw into the window, the lost device's adapter again
    /// after a driver reset. It takes the lost `Gpu` and the lost device's surface, and releases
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
            !self.frame_outstanding.load(Ordering::Relaxed),
            "the window's image is still held: present each SurfaceFrame before restoring the \
             device"
        );
        assert!(
            Arc::ptr_eq(&self.device_loss, &lost.loss),
            "the lost device given to Surface::restore is not the one that drew into the window"
        );
        let lost = Lost::of(lost)?;
        let (instance, window, size, present_mode) = (
            self.instance.clone(),
            Arc::clone(&self.window),
            (self.config.width, self.config.height),
            self.present_mode,
        );
        // Every reference to the lost device goes before the new one opens.
        drop(self);
        Surface::open(instance, window, size, present_mode, Some(&lost))
    }

    /// Creates the surface of `window` with `instance`, and opens the most capable GPU that can
    /// draw into it, as [`Gpu::new_for_window`] says, to replace `lost` if it is given.
    fn open(
        instance: wgpu::Instance,
        window: Arc<dyn WindowHandles>,
        (width, height): (u32, u32),
        present_mode: PresentMode,
        lost: Option<&Lost>,
    ) -> Result<(Gpu, Surface), GfxError> {
        let surface = match instance.create_surface(Arc::clone(&window)) {
            Ok(surface) => surface,
            Err(error) => {
                // Without any usable graphics API (no Vulkan driver, a `WGPU_BACKEND` this build
                // does not have), wgpu fails to create the surface with an empty list of causes;
                // asking for an adapter then gives the message that names what is missing.
                let options = wgpu::RequestAdapterOptions::default();
                pollster::block_on(instance.request_adapter(&options))
                    .map_err(|error| GfxError::NoAdapter(Box::new(error)))?;
                return Err(GfxError::CreateSurface(Box::new(error)));
            }
        };
        let (gpu, adapter) = Gpu::open(&instance, Some(&surface), lost)?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .find_map(|&format| TextureFormat::from_wgpu(format).filter(|format| format.is_srgb()))
            .ok_or_else(|| GfxError::SurfaceFormat {
                offered: format!("{:?}", capabilities.formats),
            })?;
        // The canvas blends through the view of a window's image without its encoding: Direct3D 12
        // always allows it, Vulkan with `VK_KHR_swapchain_mutable_format`.
        if !adapter
            .get_downlevel_capabilities()
            .flags
            .contains(wgpu::DownlevelFlags::SURFACE_VIEW_FORMATS)
        {
            return Err(GfxError::SurfaceWithoutEncoding);
        }
        let chosen_mode = choose_present_mode(present_mode, &capabilities.present_modes);
        tracing::info!(?format, present_mode = ?chosen_mode, width, height, "window surface");
        if present_mode == PresentMode::Mailbox && chosen_mode != wgpu::PresentMode::Mailbox {
            tracing::info!("the window does not offer the Mailbox present mode; Fifo is used");
        }
        tracing::debug!(
            formats = ?capabilities.formats,
            present_modes = ?capabilities.present_modes,
            alpha_modes = ?capabilities.alpha_modes,
            usages = ?capabilities.usages,
            "what the window's surface supports"
        );
        let usage = WINDOW_IMAGE_USAGE | (capabilities.usages & READ_BACK_USAGE);
        let config = wgpu::SurfaceConfiguration {
            usage,
            format: format.to_wgpu(),
            color_space: wgpu::SurfaceColorSpace::Auto,
            // Set by `resize` below, which limits the size to what the device accepts.
            width: 0,
            height: 0,
            present_mode: chosen_mode,
            desired_maximum_frame_latency: MOST_UNFINISHED as u32,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: format
                .without_srgb()
                .map(TextureFormat::to_wgpu)
                .into_iter()
                .collect(),
        };
        let mut surface = Surface {
            gpu: gpu.id,
            surface: WindowSurface::new(surface, gpu.queue()),
            instance,
            window,
            device: gpu.device().clone(),
            queue: gpu.queue().clone(),
            device_loss: Arc::clone(&gpu.loss),
            config,
            present_mode,
            format,
            max_dimension: gpu.max_texture_dimension(),
            oversize: false,
            stale: true,
            losses_in_a_row: 0,
            lost: None,
            frame_outstanding: Arc::new(AtomicBool::new(false)),
            unfinished: Arc::new(AtomicUsize::new(0)),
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
        [self.config.width, self.config.height]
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
        let (width, height) = (
            width.min(self.max_dimension),
            height.min(self.max_dimension),
        );
        if (width, height) != (self.config.width, self.config.height) {
            self.config.width = width;
            self.config.height = height;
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
    /// It does not wait for the GPU. While the answer is no, each call submits an empty piece of
    /// work, by which wgpu learns what the GPU has finished: that waits, as every submission, for
    /// what another thread submits. Once the device is lost, the answer is yes: the frame
    /// then finds the loss.
    pub fn has_room(&self) -> bool {
        self.finished_down_to(if self.stale { 0 } else { MOST_UNFINISHED - 1 })
    }

    /// Whether the GPU has at most `left` of the images presented to finish, or the device is lost.
    fn finished_down_to(&self, left: usize) -> bool {
        let finished = || self.unfinished.load(Ordering::Acquire) <= left;
        if finished() || self.device_loss.get().is_some() {
            return true;
        }
        self.queue.submit([], &[]);
        // A device lost before wgpu told it never finishes its work.
        finished() || !still_valid(&self.device)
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
                // A reference left to the device keeps wgpu from waiting as the others drop.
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
    /// When it returns `None`, it submits an empty piece of work to the GPU, as
    /// [`SurfaceFrame::present`] does for an image that nothing drew into: wgpu keeps each write
    /// to a buffer or a texture ([`Gpu::write_uniform_buffer`], [`Gpu::create_texture`]) until the
    /// next submission, so the writes of frames that get no image, for as long as the window is
    /// minimized for example, would otherwise pile up.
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
        if image.is_none() {
            // wgpu keeps each write to a buffer or a texture, with a staging buffer of its own,
            // until a submission. A frame that draws gives it one, as does presenting an image
            // that nothing drew into; a frame without an image must give it one too.
            self.queue.submit([], &[]);
        }
        image
    }

    /// The image of [`acquire`](Self::acquire), without the submission it makes when there is
    /// none.
    fn next_image(&mut self, label: &str) -> Option<SurfaceFrame> {
        assert!(
            !self.frame_outstanding.load(Ordering::Relaxed),
            "the window's previous image ({label} asked for the next one) is still held: present \
             each SurfaceFrame before acquiring the next image"
        );
        if self.lost.is_some() || self.config.width == 0 || self.config.height == 0 {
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
        let mut current = self.surface.get().get_current_texture();
        if matches!(current, wgpu::CurrentSurfaceTexture::Outdated) {
            // The window changed since the surface was configured, typically a resize that has
            // not been reported yet: configure again and retry once.
            self.stale = true;
            if !self.configure() {
                return None;
            }
            current = self.surface.get().get_current_texture();
        }
        let texture = match current {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                // Still usable; configure again once it has been presented.
                self.stale = true;
                texture
            }
            wgpu::CurrentSurfaceTexture::Timeout => {
                tracing::debug!("frame not drawn: the window's next image was not ready in time");
                return None;
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                tracing::debug!("frame not drawn: the window is occluded");
                return None;
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                tracing::debug!("frame not drawn: the window's surface is outdated");
                return None;
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.recreate(None);
                return None;
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                // Reached when the device was lost, whose errors the engine's error handler
                // records instead of panicking (ADR-0022), or when an error scope caught the error.
                tracing::debug!("frame not drawn: wgpu rejected the acquisition of the image");
                return None;
            }
        };
        self.losses_in_a_row = 0;
        let target = RenderTarget::new(self.gpu, texture.texture.clone(), label, self.format);
        self.frame_outstanding.store(true, Ordering::Relaxed);
        self.surface
            .hold(texture.texture.clone(), Arc::clone(&target.state));
        Some(SurfaceFrame {
            texture: Some(texture),
            target,
            queue: self.queue.clone(),
            unfinished: Arc::clone(&self.unfinished),
            _outstanding: Outstanding(Arc::clone(&self.frame_outstanding)),
            _surface: Arc::clone(&self.surface),
        })
    }

    /// Applies `config` to the surface, and whether an image can be acquired from it next. Not
    /// when the device is lost: configuring then fails, and can be what finds the loss, since it
    /// waits for the GPU, and wgpu treats acquiring an image from a surface never configured (the
    /// first one, or one created again) as fatal. Not either when the graphics API refuses the
    /// configuration, which the window's environment causes rather than the engine (the window or
    /// the display went away, a swap chain that cannot be created): the surface then counts as
    /// lost, and is created again, or given up (`docs/adr/0025-giving-up-a-lost-surface.md`).
    fn configure(&mut self) -> bool {
        // On Direct3D 12, the swap chain's images cannot be resized while a texture of one exists:
        // the last image goes first.
        self.surface.release_image();
        // wgpu waits for the GPU to finish its work, then fails if work came meanwhile: no thread
        // submits until the surface is configured. The thread that owns the surface makes its own
        // submissions, and those of the frames, outside of this call.
        let ((), error) = self.queue.alone(|| {
            within_error_scopes(&self.device, || {
                self.surface.get().configure(&self.device, &self.config);
            })
        });
        if self.device_loss.get().is_some() {
            tracing::debug!("frame not drawn: the GPU device is lost");
            return false;
        }
        if let Some(error) = error {
            tracing::warn!(%error, "the window's surface cannot be configured");
            self.recreate(Some(error.to_string()));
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
            !self.frame_outstanding.load(Ordering::Relaxed),
            "the window's image is still held: present each SurfaceFrame before making the surface \
             again"
        );
        match self.instance.create_surface(Arc::clone(&self.window)) {
            Ok(surface) => {
                tracing::warn!("the window's surface, given up, was made again");
                self.replace(surface);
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
    /// otherwise be created again, with a warning, at every frame. `refusal` is wgpu's message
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
        match self.instance.create_surface(Arc::clone(&self.window)) {
            Ok(surface) => {
                tracing::warn!("the window's surface was lost; it was created again");
                self.replace(surface);
            }
            Err(error) => self.give_up(format!("it cannot be created again: {error}")),
        }
    }

    /// Draws into the window through `surface` from now on, to be configured first. The one before
    /// goes at once: no frame holds it, which the callers know.
    fn replace(&mut self, surface: wgpu::Surface<'static>) {
        self.surface = WindowSurface::new(surface, &self.queue);
        self.stale = true;
    }

    fn give_up(&mut self, message: String) {
        tracing::error!(reason = %message, "the window's surface was given up");
        self.lost = Some(message);
    }
}

/// wgpu's surface of a window, with the last image acquired from it. The [`Surface`] and each
/// [`SurfaceFrame`] share it, since wgpu panics on an image whose surface went first.
///
/// It goes while no other thread submits: its swap chain goes with it, for which Vulkan waits for
/// the device, whose queue nobody may use meanwhile.
struct WindowSurface {
    /// There until it is dropped.
    surface: Option<wgpu::Surface<'static>>,
    /// The last image acquired: its texture and the state of its target.
    image: Mutex<Option<(wgpu::Texture, Arc<TargetState>)>>,
    queue: Queue,
}

impl WindowSurface {
    fn new(surface: wgpu::Surface<'static>, queue: &Queue) -> Arc<Self> {
        Arc::new(Self {
            surface: Some(surface),
            image: Mutex::default(),
            queue: queue.clone(),
        })
    }

    fn get(&self) -> &wgpu::Surface<'static> {
        self.surface.as_ref().expect("there until it is dropped")
    }

    /// Keeps `texture`, the image just acquired, whose target has the state `state`.
    fn hold(&self, texture: wgpu::Texture, state: Arc<TargetState>) {
        *self.image.lock().unwrap_or_else(PoisonError::into_inner) = Some((texture, state));
    }

    /// Lets the window's swap chain go, or be configured again, with the last image acquired, which
    /// may still hold its synchronization: wgpu keeps an image acquired when the device refused to
    /// present it, lost before the engine knew, and work still in flight holds an image that a
    /// panic left unpresented. On Vulkan, wgpu panics when it destroys a swap chain whose
    /// synchronization an image holds, and during a panic, that aborts the process. Destroying the
    /// image's texture releases it, and does nothing to an image already presented; dropping the
    /// texture lets Direct3D 12 resize the swap chain's images, which it refuses while one is
    /// referred to.
    fn release_image(&self) {
        let image = self
            .image
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some((texture, state)) = image {
            self.queue.release(&texture, &state);
        }
    }
}

impl fmt::Debug for WindowSurface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WindowSurface").finish_non_exhaustive()
    }
}

impl Drop for WindowSurface {
    fn drop(&mut self) {
        self.release_image();
        let surface = self.surface.take();
        self.queue.alone(|| drop(surface));
    }
}

impl fmt::Debug for Surface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Surface")
            .field("format", &self.format)
            .field("width", &self.config.width)
            .field("height", &self.config.height)
            .finish_non_exhaustive()
    }
}

/// The image of a window for one frame, from [`Surface::acquire`]. Draw into
/// [`target`](Self::target), then [`present`](Self::present) it.
///
/// Every frame acquired must be presented, even one that nothing drew into (it is shown cleared
/// to black); to keep the window's current image, do not acquire a new one. Dropping a frame
/// without presenting it is a misuse that nothing reports, but for a frame that a panic drops: on
/// Vulkan, wgpu cannot give such an image back to the window (its discard does nothing), so each
/// drop takes one of the window's images until the surface is configured again, and leaves wgpu's
/// synchronization of that image in a state that Vulkan forbids. Once the window has no image
/// left, [`acquire`](Surface::acquire) waits one second at every call and returns `None`. The
/// [`Surface`] releases the last image when it is configured again, created again, dropped or
/// restored, so that a panic that drops a frame ends as a panic does, not as an abort.
#[derive(Debug)]
pub struct SurfaceFrame {
    /// There until it is presented, or dropped.
    texture: Option<wgpu::SurfaceTexture>,
    target: RenderTarget,
    queue: Queue,
    /// The surface's count of the images that the GPU has not finished.
    unfinished: Arc<AtomicUsize>,
    /// Kept while its image is. Declared before the flag, so that it goes first: whoever finds the
    /// flag cleared finds the surface free.
    _surface: Arc<WindowSurface>,
    /// Tells the surface that the frame is gone, when it is presented or dropped.
    _outstanding: Outstanding,
}

/// The surface's flag that a [`SurfaceFrame`] exists, cleared when the frame is presented or
/// dropped: [`Surface::acquire`] panics while it is set, rather than let wgpu refuse to configure
/// the surface, which it would then take for a surface the environment broke.
#[derive(Debug)]
struct Outstanding(Arc<AtomicBool>);

impl Drop for Outstanding {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

impl Drop for SurfaceFrame {
    fn drop(&mut self) {
        if let Some(texture) = self.texture.take() {
            self.queue.discard(texture, &self.target.state);
        }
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
    /// wgpu 30 refuses to present the image, silently, and keeps it acquired until the [`Surface`]
    /// releases it, when it is configured again, dropped or restored at the latest.
    pub fn present(mut self) {
        // Always there: only this and the drop take it.
        let Some(texture) = self.texture.take() else {
            return;
        };
        self.queue.present(texture, &self.target.state);
        // Counted until the GPU has finished all that was submitted so far, this image's work last.
        let counted = Unfinished::count(Arc::clone(&self.unfinished));
        self.queue.on_submitted_work_done(move || drop(counted));
    }
}

/// An image presented that the GPU has not finished, counted until this is dropped rather than
/// until wgpu calls what holds it: as it configures a surface, wgpu 30 waits for the GPU, then,
/// when the graphics API refuses the configuration, drops without calling them the closures of the
/// work that it found finished. An image left counted would leave no room ever again.
struct Unfinished(Arc<AtomicUsize>);

impl Unfinished {
    fn count(unfinished: Arc<AtomicUsize>) -> Self {
        unfinished.fetch_add(1, Ordering::AcqRel);
        Self(unfinished)
    }
}

impl Drop for Unfinished {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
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
        usage: WINDOW_IMAGE_USAGE,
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
    fn an_image_counts_until_wgpu_tells_that_it_is_finished_or_drops_what_would_have_told() {
        let unfinished = Arc::new(AtomicUsize::new(0));
        let told = Unfinished::count(Arc::clone(&unfinished));
        let never_told = Unfinished::count(Arc::clone(&unfinished));
        assert_eq!(unfinished.load(Ordering::Acquire), 2);
        let tell = move || drop(told);
        tell();
        assert_eq!(unfinished.load(Ordering::Acquire), 1);
        let never_called = move || drop(never_told);
        drop(never_called);
        assert_eq!(unfinished.load(Ordering::Acquire), 0);
    }

    #[test]
    fn mailbox_is_used_when_the_window_offers_it() {
        let offered = [wgpu::PresentMode::Fifo, wgpu::PresentMode::Mailbox];
        assert_eq!(
            choose_present_mode(PresentMode::Mailbox, &offered),
            wgpu::PresentMode::Mailbox
        );
        assert_eq!(
            choose_present_mode(PresentMode::Fifo, &offered),
            wgpu::PresentMode::Fifo
        );
    }

    #[test]
    fn fifo_replaces_mailbox_when_the_window_does_not_offer_it() {
        let offered = [wgpu::PresentMode::Fifo, wgpu::PresentMode::Immediate];
        assert_eq!(
            choose_present_mode(PresentMode::Mailbox, &offered),
            wgpu::PresentMode::Fifo
        );
    }
}
