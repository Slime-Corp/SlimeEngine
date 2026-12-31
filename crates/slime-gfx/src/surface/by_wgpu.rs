//! A window that wgpu draws into.

use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use super::{Acquired, MOST_UNFINISHED, PresentMode, WindowHandles, choose_present_mode};
use crate::error::GfxError;
use crate::gpu::{Gpu, GpuId, Loss, Lost, still_valid, within_error_scopes};
use crate::queue::{Queue, TargetState};
use crate::render_target::{RenderTarget, TextureFormat};

/// The usage of a window's images: the GPU draws into them, and they cannot be sampled
/// (ADR-0033); the stand-in of the tests, `window_image`, relies on this very value. Where the
/// window lets them be copied, they can be read back too ([`READ_BACK_USAGE`]).
pub(super) const WINDOW_IMAGE_USAGE: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT;
/// What a window's images can do besides, where the window offers it: be copied, which reads them
/// back, for a capture of what a game shows (`docs/adr/0122-the-development-channel.md`).
const READ_BACK_USAGE: wgpu::TextureUsages = wgpu::TextureUsages::COPY_SRC;

/// wgpu's surface of a window, and what it is configured with.
pub(super) struct Window {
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
    format: TextureFormat,
    /// How many images presented the GPU has not finished drawing, as wgpu last told.
    unfinished: Arc<AtomicUsize>,
}

impl Window {
    /// Creates the surface of `window` with `instance`, and opens the most capable GPU that can draw into
    /// it, to replace `lost` if it is given. It is to be [configured](Self::configure) first.
    pub(super) fn open(
        instance: wgpu::Instance,
        window: &Arc<dyn WindowHandles>,
        present_mode: PresentMode,
        lost: Option<&Lost>,
    ) -> Result<(Gpu, Self), GfxError> {
        let surface = match instance.create_surface(Arc::clone(window)) {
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
        let modes = &capabilities.present_modes;
        let mailbox = modes.contains(&wgpu::PresentMode::Mailbox);
        let chosen_mode = match choose_present_mode(present_mode, mailbox) {
            PresentMode::Mailbox => wgpu::PresentMode::Mailbox,
            PresentMode::Fifo => wgpu::PresentMode::Fifo,
        };
        tracing::info!(?format, present_mode = ?chosen_mode, "window surface");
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
            // Set as it is configured.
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
        let window = Self {
            surface: WindowSurface::new(surface, gpu.queue()),
            instance,
            window: Arc::clone(window),
            device: gpu.device().clone(),
            queue: gpu.queue().clone(),
            device_loss: Arc::clone(&gpu.loss),
            config,
            format,
            unfinished: Arc::new(AtomicUsize::new(0)),
        };
        Ok((gpu, window))
    }

    pub(super) fn format(&self) -> TextureFormat {
        self.format
    }

    pub(super) fn instance(&self) -> wgpu::Instance {
        self.instance.clone()
    }

    /// Gives the window images of `size`, no side of which is 0. It waits until the GPU has finished all its
    /// work.
    ///
    /// # Errors
    ///
    /// Why the graphics API refuses. The caller asks first whether the device is lost, on which this
    /// succeeds without a configuration.
    pub(super) fn configure(&mut self, (width, height): (u32, u32)) -> Result<(), String> {
        (self.config.width, self.config.height) = (width, height);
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
        error.map_or(Ok(()), |error| Err(error.to_string()))
    }

    /// The next image, and the target of `gpu` named `label` by which it is drawn.
    pub(super) fn acquire(&mut self, gpu: GpuId, label: &str) -> Acquired<(Frame, RenderTarget)> {
        let (texture, suboptimal) = match self.surface.get().get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => (texture, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => (texture, true),
            wgpu::CurrentSurfaceTexture::Timeout => return Acquired::Late,
            wgpu::CurrentSurfaceTexture::Occluded => return Acquired::Occluded,
            wgpu::CurrentSurfaceTexture::Outdated => return Acquired::Outdated,
            wgpu::CurrentSurfaceTexture::Lost => return Acquired::Lost,
            // Reached when the device was lost, whose errors the engine's error handler records instead
            // of panicking (ADR-0022), or when an error scope caught the error.
            wgpu::CurrentSurfaceTexture::Validation => return Acquired::Refused,
        };
        let target = RenderTarget::new(gpu, texture.texture.clone(), label, self.format);
        self.surface
            .hold(texture.texture.clone(), Arc::clone(&target.state));
        let frame = Frame {
            texture: Some(texture),
            state: Arc::clone(&target.state),
            queue: self.queue.clone(),
            unfinished: Arc::clone(&self.unfinished),
            _surface: Arc::clone(&self.surface),
        };
        Acquired::Image {
            image: (frame, target),
            suboptimal,
        }
    }

    /// Submits an empty piece of work in the place of a frame that has no image: wgpu keeps each write to a
    /// buffer or a texture, with a staging buffer of its own, until a submission.
    pub(super) fn submit_writes(&self) {
        self.queue.submit([], &[]);
    }

    /// Creates the surface again, to be configured first. The one before goes at once: no frame holds it,
    /// which the callers know.
    ///
    /// # Errors
    ///
    /// Why the graphics API refuses.
    pub(super) fn renew(&mut self) -> Result<(), String> {
        let surface = (self.instance.create_surface(Arc::clone(&self.window)))
            .map_err(|error| error.to_string())?;
        self.surface = WindowSurface::new(surface, &self.queue);
        Ok(())
    }

    /// Whether the GPU has at most `left` of the images presented to finish, or the device is lost. While
    /// the answer is no, each call submits an empty piece of work, by which wgpu learns what the GPU has
    /// finished.
    pub(super) fn finished_down_to(&self, left: usize) -> bool {
        let finished = || self.unfinished.load(Ordering::Acquire) <= left;
        if finished() || self.device_loss.get().is_some() {
            return true;
        }
        self.queue.submit([], &[]);
        // A device lost before wgpu told it never finishes its work.
        finished() || !still_valid(&self.device)
    }
}

/// wgpu's surface of a window, with the last image acquired from it. The [`Window`] and each
/// [`Frame`] share it, since wgpu panics on an image whose surface went first.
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

/// The image of a window for a frame, as wgpu lends it.
#[derive(Debug)]
pub(super) struct Frame {
    /// There until it is presented, or dropped.
    texture: Option<wgpu::SurfaceTexture>,
    /// That of its target.
    state: Arc<TargetState>,
    queue: Queue,
    /// The window's count of the images that the GPU has not finished.
    unfinished: Arc<AtomicUsize>,
    /// Kept while its image is.
    _surface: Arc<WindowSurface>,
}

impl Frame {
    /// Hands the image to the window.
    pub(super) fn present(mut self) {
        // Always there: only this and the drop take it.
        let Some(texture) = self.texture.take() else {
            return;
        };
        self.queue.present(texture, &self.state);
        // Counted until the GPU has finished all that was submitted so far, this image's work last.
        let counted = Unfinished::count(Arc::clone(&self.unfinished));
        self.queue.on_submitted_work_done(move || drop(counted));
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        if let Some(texture) = self.texture.take() {
            self.queue.discard(texture, &self.state);
        }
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
}
