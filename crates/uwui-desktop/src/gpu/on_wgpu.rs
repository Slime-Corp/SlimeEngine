//! The host's device and its windows' surfaces on wgpu, where uwui calls no graphics interface of
//! the system's yet: Direct3D 12 on Windows, Metal on macOS
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`).
//!
//! The device is opened with wgpu's hint `MemoryHints::MemoryUsage`, whose allocator reserves
//! small blocks of video memory rather than the large ones of `Performance`, wgpu's default: an
//! application's interface never fills them. It asks for no optional feature: nothing reads the
//! GPU's times of its passes. The adapter is the one that uses the least power, an integrated GPU
//! where there is one, unless `WGPU_POWER_PREF` names another.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use raw_window_handle::RawDisplayHandle;
use uwui::display::DisplayList;
use uwui::text::Fonts;
use uwui_render::{DrawContext, UiRenderer};

use super::{Configured, Disjoint, GpuError, Handles, Taken, error, only_software};
use crate::statistics::Reading;

pub(super) use wgpu::{Instance, SurfaceTexture as Image};

/// Each surface is configured as it opens: a window that wgpu cannot draw into is told at once.
pub(super) const CONFIGURED_AS_OPENED: bool = true;

/// The instance that opens the device, of the graphics API that the environment or the system names.
#[expect(
    clippy::unnecessary_wraps,
    reason = "Vulkan's module may fail to make its own"
)]
pub(super) fn instance(_: RawDisplayHandle) -> Result<Instance, GpuError> {
    Ok(crate::instance::instance())
}

/// The device, its queue and the renderer that draws every window.
pub(super) struct Device {
    renderer: UiRenderer,
    queue: wgpu::Queue,
    device: wgpu::Device,
    adapter: wgpu::Adapter,
    /// The instance that made the device, which makes the surfaces and the device's replacement.
    instance: Instance,
    /// The images' format, which the renderer draws in: every window's surface takes it.
    format: wgpu::TextureFormat,
    /// Whether the adapter draws on the processor.
    software: bool,
    /// Set when the device is lost, by its callback or on purpose.
    lost: Arc<AtomicBool>,
    /// The adapter, its driver and its API, as a crash report tells them.
    described: String,
}

/// A window's swap chain, its configuration, and the texture of the last image taken from it.
///
/// wgpu 30 keeps an image taken when the device refused to present or discard it, lost before the
/// host knew, and on Vulkan its discard does nothing: the image stays taken from the swap chain,
/// with its synchronization. wgpu panics when it destroys a swap chain whose synchronization an
/// image holds. Destroying the image's texture releases it, and does nothing to an image presented;
/// so the last one is destroyed before the surface is configured again, made again or dropped, as
/// the engine's `Surface::release_image` does (`crates/slime-gfx/src/surface.rs`,
/// `docs/adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md`).
pub(super) struct Chain {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    image: Option<wgpu::Texture>,
    /// The alpha that the surface takes while its window is opaque.
    opaque: wgpu::CompositeAlphaMode,
    /// Whether the surface offers premultiplied alpha, which a translucent window takes.
    premultiplied: bool,
}

impl Device {
    /// Opens the device that draws into the window of `handles`, with its chain, through `instance`;
    /// never on an adapter on the processor where `hardware`.
    ///
    /// # Safety
    ///
    /// `handles` are a live display and a window of it, which outlive the chain returned.
    #[expect(unsafe_code, reason = "its caller keeps the raw handles live")]
    pub(super) unsafe fn open(
        instance: Instance,
        handles: Handles,
        hardware: bool,
    ) -> Result<(Self, Chain), GpuError> {
        #[expect(
            unsafe_code,
            reason = "wgpu makes a surface on the window's raw handles"
        )]
        // SAFETY: the caller keeps the handles live while the chain returned lives.
        let window = unsafe { surface_of(&instance, handles) }?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference:
                wgpu::PowerPreference::from_env().unwrap_or(wgpu::PowerPreference::LowPower),
            compatible_surface: Some(&window),
            ..Default::default()
        }))
        .map_err(|cause| error("no GPU can draw into the window", cause))?;
        let info = adapter.get_info();
        let software = info.device_type == wgpu::DeviceType::Cpu;
        if hardware && software {
            return Err(only_software(&info.name));
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("uwui-desktop"),
            required_limits: adapter.limits(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .map_err(|cause| error("the GPU's device cannot be opened", cause))?;
        let lost = Arc::new(AtomicBool::new(false));
        device.set_device_lost_callback({
            let lost = Arc::clone(&lost);
            move |reason, message| {
                lost.store(true, Ordering::Release);
                tracing::error!(?reason, %message, "the GPU's device is lost");
            }
        });
        // wgpu's own handler panics; an error of the GPU is told, and the frame goes on. Once the
        // device is lost, wgpu refuses what uses it, which tells nothing more (ADR-0103).
        device.on_uncaptured_error(Arc::new({
            let lost = Arc::clone(&lost);
            move |error| {
                if lost.load(Ordering::Acquire) {
                    tracing::debug!(%error, "an error of the lost GPU device");
                } else {
                    tracing::error!(%error, "an error of the GPU");
                }
            }
        }));
        let capabilities = window.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .ok_or_else(|| {
                error(
                    "the window offers no sRGB format",
                    format!("{:?}", capabilities.formats),
                )
            })?;
        // The canvas blends through a view of the image without its encoding: Vulkan allows it
        // with `VK_KHR_swapchain_mutable_format`.
        if !adapter
            .get_downlevel_capabilities()
            .flags
            .contains(wgpu::DownlevelFlags::SURFACE_VIEW_FORMATS)
        {
            return Err(GpuError(
                "the GPU cannot view the window's image without its sRGB encoding".to_owned(),
            ));
        }
        let renderer = UiRenderer::new(&device, &queue, format)
            .map_err(|cause| error("the interface's renderer cannot be made", cause))?;
        let made = Self {
            renderer,
            queue,
            device,
            adapter,
            instance,
            format,
            software,
            lost,
            described: format!(
                "{}, driver {} {}, {:?}",
                info.name, info.driver, info.driver_info, info.backend
            ),
        };
        let chain = made.chain_of(window)?;
        tracing::info!(
            adapter = %info.name,
            api = ?info.backend,
            ?format,
            present_mode = ?chain.config.present_mode,
            "the windows' device"
        );
        Ok((made, chain))
    }

    /// The chain of another window, of the raw handles `handles`.
    ///
    /// # Safety
    ///
    /// As [`Device::open`]: `handles` outlive the chain returned.
    #[expect(unsafe_code, reason = "its caller keeps the raw handles live")]
    pub(super) unsafe fn chain(&self, handles: Handles) -> Result<Chain, GpuError> {
        #[expect(
            unsafe_code,
            reason = "wgpu makes a surface on the window's raw handles"
        )]
        // SAFETY: the caller keeps the handles live while the chain returned lives.
        let window = unsafe { surface_of(&self.instance, handles) }?;
        if !self.adapter.is_surface_supported(&window) {
            return Err(GpuError(
                "the windows' GPU cannot draw into this window".to_owned(),
            ));
        }
        self.chain_of(window)
    }

    /// `window`'s chain, to be configured in the device's format.
    fn chain_of(&self, window: wgpu::Surface<'static>) -> Result<Chain, GpuError> {
        let capabilities = window.get_capabilities(&self.adapter);
        if !capabilities.formats.contains(&self.format) {
            return Err(error(
                "the window offers not the device's format",
                format!("{:?} among {:?}", self.format, capabilities.formats),
            ));
        }
        // Presenting never waits under Mailbox, where the surface offers it (ADR-0021).
        let present_mode = if capabilities
            .present_modes
            .contains(&wgpu::PresentMode::Mailbox)
        {
            wgpu::PresentMode::Mailbox
        } else {
            wgpu::PresentMode::Fifo
        };
        let opaque = if capabilities
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::Opaque)
        {
            wgpu::CompositeAlphaMode::Opaque
        } else {
            wgpu::CompositeAlphaMode::Auto
        };
        // wgpu's `Auto` never chooses it: asked by name.
        let premultiplied = capabilities
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PreMultiplied);
        Ok(Chain {
            surface: window,
            config: wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: self.format,
                width: 1,
                height: 1,
                present_mode,
                color_space: wgpu::SurfaceColorSpace::Auto,
                desired_maximum_frame_latency: 2,
                alpha_mode: opaque,
                view_formats: vec![self.format.remove_srgb_suffix()],
            },
            image: None,
            opaque,
            premultiplied,
        })
    }

    /// Lets go of the device, and gives back the instance.
    pub(super) fn close(self) -> Instance {
        let Self {
            renderer,
            queue,
            device,
            adapter,
            instance,
            ..
        } = self;
        drop(renderer);
        drop(queue);
        drop(device);
        drop(adapter);
        instance
    }

    /// The adapter, its driver and its API, as a crash report tells them.
    pub(super) fn described(&self) -> &str {
        &self.described
    }

    /// Whether the adapter draws on the processor.
    pub(super) fn software(&self) -> bool {
        self.software
    }

    /// Whether the device is lost.
    pub(super) fn lost(&self) -> bool {
        self.lost.load(Ordering::Acquire)
    }

    /// Draws `list` over a clear image, then `person` over it, each in a submission of its own.
    ///
    /// # Errors
    ///
    /// When the GPU's memory cannot hold what the frame draws: the image is drawn in part. A device
    /// lost meanwhile is no error: wgpu drops what it refuses then, and [`Device::lost`] tells it.
    pub(super) fn draw(
        &mut self,
        image: &mut Image,
        fonts: &Fonts,
        list: &DisplayList,
        person: Option<&DisplayList>,
        lose: bool,
    ) -> Result<(), GpuError> {
        let mut drawn = self.draw_over(&image.texture, fonts, list, true, lose);
        if let Some(person) = person
            && !self.lost()
        {
            drawn = drawn.and(self.draw_over(&image.texture, fonts, person, false, false));
        }
        drawn
    }

    /// Draws `list` into `target`, cleared first where it is the `first` drawn there and does not
    /// clear it itself, and submits it; the device lost before the submission where `lose`. A
    /// submission of its own for each list: the renderer draws again only once its
    /// encoder was submitted.
    fn draw_over(
        &mut self,
        target: &wgpu::Texture,
        fonts: &Fonts,
        list: &DisplayList,
        first: bool,
        lose: bool,
    ) -> Result<(), GpuError> {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("uwui-desktop frame"),
            });
        // The canvas clears it itself with the window's color: no pass of its own then.
        if first && list.window().is_none() {
            let view = target.create_view(&wgpu::TextureViewDescriptor::default());
            encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("uwui-desktop clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        }
        let mut context = DrawContext {
            device: &self.device,
            queue: &self.queue,
            encoder: &mut encoder,
        };
        let drawn = self
            .renderer
            .draw(&mut context, fonts, list, |_| None, target)
            .map(|_| ())
            .map_err(|cause| error("the frame cannot be drawn whole", cause));
        if lose {
            self.lost.store(true, Ordering::Release);
            self.device.destroy();
        }
        self.queue.submit([encoder.finish()]);
        drawn
    }
}

impl Chain {
    /// Configures the surface, its last image released first: wgpu's refusal, if it refuses.
    pub(super) fn configure(
        &mut self,
        device: &Device,
        size: [u32; 2],
        translucent: bool,
    ) -> Configured {
        self.release_image();
        [self.config.width, self.config.height] = size;
        self.config.alpha_mode = if translucent {
            wgpu::CompositeAlphaMode::PreMultiplied
        } else {
            self.opaque
        };
        let (surface, config) = (&self.surface, &self.config);
        match within_error_scopes(&device.device, || surface.configure(&device.device, config)) {
            ((), Some(refused)) => Configured::Refused(refused.to_string()),
            ((), None) => Configured::Done,
        }
    }

    /// Takes the window's next image.
    pub(super) fn take(&mut self, _: &Device) -> Taken {
        let (image, suboptimal) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(image) => (image, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(image) => (image, true),
            wgpu::CurrentSurfaceTexture::Outdated => return Taken::Outdated,
            wgpu::CurrentSurfaceTexture::Lost => return Taken::Lost,
            wgpu::CurrentSurfaceTexture::Occluded => return Taken::Hidden,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Validation => {
                return Taken::Late;
            }
        };
        self.image = Some(image.texture.clone());
        if suboptimal {
            Taken::Suboptimal(image)
        } else {
            Taken::Image(image)
        }
    }

    /// Presents a frame's image.
    #[expect(clippy::unused_self, reason = "Vulkan's module presents on its chain")]
    pub(super) fn present(&mut self, device: &Device, image: Image) {
        device.queue.present(image);
    }

    /// Drops a frame's image without presenting it. On Vulkan, wgpu's discard gives the image back to
    /// nothing, so the surface is to be configured again.
    #[expect(
        clippy::unused_self,
        reason = "Vulkan's module gives it back to its chain"
    )]
    pub(super) fn discard(&mut self, image: Image) -> bool {
        drop(image);
        true
    }

    /// Makes the window's surface again, to be configured.
    ///
    /// # Safety
    ///
    /// As [`Device::open`]: `handles` outlive this chain.
    #[expect(unsafe_code, reason = "its caller keeps the raw handles live")]
    pub(super) unsafe fn remake(
        &mut self,
        device: &Device,
        handles: Handles,
    ) -> Result<(), GpuError> {
        self.release_image();
        #[expect(
            unsafe_code,
            reason = "wgpu makes a surface on the window's raw handles"
        )]
        // SAFETY: the caller keeps the handles live while this chain lives.
        let surface = unsafe { surface_of(&device.instance, handles) }?;
        self.surface = surface;
        Ok(())
    }

    /// Whether the surface offers premultiplied alpha.
    pub(super) fn offers_translucency(&self) -> bool {
        self.premultiplied
    }

    /// The number that DXGI gave the last present; none where the surface is not Direct3D 12's.
    ///
    /// Its types, as [`reading`](Self::reading)'s, are the `windows` crate's, which wgpu-hal shows:
    /// used in these two functions alone, never named, so that no dependency of the host's own must
    /// follow wgpu's version of it (ADR-0341).
    #[cfg(windows)]
    pub(super) fn last_present(&self) -> Option<u32> {
        #[expect(unsafe_code, reason = "wgpu's own swap chain, asked for a number")]
        // SAFETY: `swap_chain` gives a counted reference, which keeps wgpu's swap chain alive for the
        // call; the call reads it alone, and nothing here destroys or changes what wgpu owns.
        let number = unsafe {
            let chain = self
                .surface
                .as_hal::<wgpu::hal::api::Dx12>()?
                .swap_chain()?;
            chain.GetLastPresentCount()
        };
        number.ok()
    }

    /// What DXGI's statistics tell now, an error where they tell nothing, as at the first reading
    /// and at a change of the display's mode; none where the surface is not Direct3D 12's.
    #[cfg(windows)]
    pub(super) fn reading(&self) -> Option<Result<Reading, Disjoint>> {
        #[expect(unsafe_code, reason = "wgpu's own swap chain, asked what it showed")]
        // SAFETY: as in `last_present`; the pointer is to a live value of the type that the call
        // fills.
        let (read, told) = unsafe {
            let chain = self
                .surface
                .as_hal::<wgpu::hal::api::Dx12>()?
                .swap_chain()?;
            let mut told = Default::default();
            (chain.GetFrameStatistics(&raw mut told), told)
        };
        Some(read.map_err(|_| Disjoint).map(|()| Reading {
            present: told.PresentCount,
            refresh: told.PresentRefreshCount,
            timed: (
                told.SyncRefreshCount,
                uwui_windowing::performance_count(u64::try_from(told.SyncQPCTime).unwrap_or(0)),
            ),
        }))
    }

    #[cfg(not(windows))]
    #[expect(clippy::unused_self, reason = "Windows' reads its surface")]
    pub(super) fn last_present(&self) -> Option<u32> {
        None
    }

    #[cfg(not(windows))]
    #[expect(clippy::unused_self, reason = "Windows' reads its surface")]
    pub(super) fn reading(&self) -> Option<Result<Reading, Disjoint>> {
        None
    }

    /// Lets the swap chain go, or be configured again, with the last image taken.
    fn release_image(&mut self) {
        if let Some(image) = self.image.take() {
            image.destroy();
        }
    }
}

impl Drop for Chain {
    fn drop(&mut self) {
        self.release_image();
    }
}

/// Makes the surface of the window of `handles` with `instance`.
///
/// # Safety
///
/// `handles` are a live display and a window of it, which outlive the surface returned.
#[expect(unsafe_code, reason = "its caller keeps the raw handles live")]
unsafe fn surface_of(
    instance: &Instance,
    (display, window): Handles,
) -> Result<wgpu::Surface<'static>, GpuError> {
    let target = wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(display),
        raw_window_handle: window,
    };
    #[expect(
        unsafe_code,
        reason = "wgpu makes a surface on the platform's raw handles"
    )]
    // SAFETY: the caller keeps the handles live while the surface lives.
    unsafe { instance.create_surface_unsafe(target) }
        .map_err(|cause| error("the window's surface cannot be made", cause))
}

/// Runs `run` inside error scopes of validation and of internal errors on `device`: what it returns,
/// and the first error that either caught. Adapted from the engine's `within_error_scopes`
/// (`crates/slime-gfx/src/gpu.rs`), under uwui's licence (ADR-0270).
fn within_error_scopes<T>(
    device: &wgpu::Device,
    run: impl FnOnce() -> T,
) -> (T, Option<wgpu::Error>) {
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let result = run();
    // Scopes are popped in the reverse order of their pushes.
    let internal = pollster::block_on(internal.pop());
    let validation = pollster::block_on(validation.pop());
    (result, internal.or(validation))
}
