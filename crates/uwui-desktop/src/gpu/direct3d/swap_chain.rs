//! A window's images: its swap chain, how it is made and resized, how an image is taken, shown or given
//! back, and when they showed.

use std::rc::Rc;
use std::time::Instant;

use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Graphics::Direct3D12::ID3D12Resource;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_UNKNOWN,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_FRAME_STATISTICS, DXGI_MWA_NO_ALT_ENTER, DXGI_MWA_NO_WINDOW_CHANGES, DXGI_PRESENT,
    DXGI_RGBA, DXGI_SCALING_NONE, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG,
    DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIFactory6, IDXGIOutput, IDXGISwapChain3,
};
use windows::core::{Interface, Owned, Result};

use super::super::{Configured, Disjoint, GpuError, Handles, Taken};
use super::open::{FRAMES, Open, PATIENCE, is_loss, signaled};
use super::{Device, window_of};
use crate::statistics::Reading;

/// The images' format: of 8 bits a channel, without an encoding of its own, since the canvas writes its
/// colors encoded as sRGB, which is how DXGI shows them unless asked otherwise.
const FORMAT: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;

/// How many images a window has: one shown, one waiting to be and one drawn.
const IMAGES: u32 = 3;

/// The images shown wait for one another in a queue whose room is told by a handle of Windows' to wait
/// on: a full one would otherwise block the thread in `Present`, for as long as it takes and after the
/// frame read its input. The same each time the images are resized, as DXGI asks.
const FLAGS: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;

/// A color encoded as sRGB, without its alpha.
pub(super) type Encoded = [f32; 3];

/// The next image of a window's swap chain, taken for one frame.
#[derive(Debug)]
pub(crate) struct Image {
    pub(super) buffer: ID3D12Resource,
    /// The color of the window past its images' edges, once it shows this one.
    pub(super) around: Encoded,
    /// Whether the frame drew it whole.
    pub(super) whole: bool,
}

/// A window and its swap chain.
pub(in crate::gpu) struct Chain {
    /// None before the first configuration, and once the window's is to be made again.
    images: Option<SwapChain>,
    window: HWND,
    open: Rc<Open>,
}

impl Chain {
    /// The chain of `window`, to be configured.
    pub(super) fn new(open: &Rc<Open>, window: HWND) -> Self {
        Self {
            images: None,
            window,
            open: Rc::clone(open),
        }
    }

    /// Gives the window images of `size`: those that it has, resized, or its first ones. They are opaque
    /// ([`Chain::offers_translucency`]).
    pub(in crate::gpu) fn configure(
        &mut self,
        _: &Device,
        size: [u32; 2],
        _translucent: bool,
    ) -> Configured {
        // Of zero, DXGI takes the window's own.
        let size = size.map(|side| side.max(1));
        let configured = match &mut self.images {
            Some(images) => images.resize(size),
            None => SwapChain::new(&self.open, self.window, size).map(|made| {
                self.images = Some(made);
                true
            }),
        };
        self.open.messages.tell();
        match configured {
            Ok(true) => Configured::Done,
            Ok(false) => Configured::Late,
            Err(cause) => {
                if is_loss(&cause) {
                    self.open.lose("the window's images", &cause);
                }
                Configured::Refused(cause.to_string())
            }
        }
    }

    /// Takes the next image, for a frame that has room: within [`PATIENCE`] in all.
    pub(in crate::gpu) fn take(&mut self, _: &Device) -> Taken {
        if self.open.lost() {
            return Taken::Late;
        }
        let Some(images) = &mut self.images else {
            return Taken::Outdated;
        };
        if images.broken {
            return Taken::Lost;
        }
        match images.take() {
            Ok(Some(image)) => Taken::Image(image),
            Ok(None) => Taken::Late,
            Err(cause) => {
                self.open.lose("taking an image", &cause);
                Taken::Late
            }
        }
    }

    /// Shows `image`.
    pub(in crate::gpu) fn present(&mut self, _: &Device, image: Image) {
        let Some(images) = &mut self.images else {
            return;
        };
        if let Err(cause) = images.present(image) {
            if is_loss(&cause) {
                self.open.lose("presenting an image", &cause);
            } else {
                tracing::warn!(%cause, "DXGI shows no image in the window");
                images.broken = true;
            }
        }
        self.open.messages.tell();
    }

    /// Gives `image` back unshown: the next one taken is the same, which its frame clears.
    #[expect(
        clippy::unused_self,
        reason = "Vulkan's module gives it back to its chain"
    )]
    pub(in crate::gpu) fn discard(&mut self, image: Image) -> bool {
        drop(image);
        false
    }

    /// Lets the window's swap chain go, to be made again as it is configured: a window has one at a time.
    ///
    /// # Safety
    ///
    /// `handles` are those of the live window that the chain was made on, which outlives it.
    pub(in crate::gpu) unsafe fn remake(
        &mut self,
        _: &Device,
        handles: Handles,
    ) -> std::result::Result<(), GpuError> {
        self.window = window_of(handles)?;
        self.images = None;
        Ok(())
    }

    /// Whether the window's images can show what lies behind it: DXGI shows those of a swap chain made on
    /// a window itself opaque alone, and what lies around a window of uwui's, its shadow and its rounded
    /// corners, is Windows' own to draw.
    #[expect(clippy::unused_self, reason = "Vulkan's module asks its surface")]
    pub(in crate::gpu) fn offers_translucency(&self) -> bool {
        false
    }

    /// The number that DXGI gave the last present.
    pub(in crate::gpu) fn last_present(&self) -> Option<u32> {
        let images = self.images.as_ref()?;
        // SAFETY: the swap chain is live, and this call only reads a number.
        unsafe { images.chain.GetLastPresentCount() }.ok()
    }

    /// What DXGI's statistics tell now, an error where they tell nothing, as at the first reading and at a
    /// change of the display's mode.
    pub(in crate::gpu) fn reading(&self) -> Option<std::result::Result<Reading, Disjoint>> {
        let images = self.images.as_ref()?;
        let mut told = DXGI_FRAME_STATISTICS::default();
        // SAFETY: the swap chain is live, and the statistics are written for the call alone.
        let read = unsafe { images.chain.GetFrameStatistics(&mut told) };
        Some(read.map_err(|_| Disjoint).map(|()| Reading {
            present: told.PresentCount,
            refresh: told.PresentRefreshCount,
            timed: (
                told.SyncRefreshCount,
                uwui_windowing::performance_count(u64::try_from(told.SyncQPCTime).unwrap_or(0)),
            ),
        }))
    }
}

#[cfg(test)]
impl Chain {
    /// The swap chain, once it is made.
    pub(super) fn held(&self) -> Option<&IDXGISwapChain3> {
        self.images.as_ref().map(|images| &images.chain)
    }
}

/// A window's swap chain, of DXGI's flip model: Windows shows its images themselves, without copying
/// them, and keeps the last one shown until the next.
struct SwapChain {
    chain: IDXGISwapChain3,
    /// Signaled while the queue of the images shown has room, once for each.
    room: Owned<HANDLE>,
    /// Whether the wait for room of an image that was not shown stands for the next one.
    waited: bool,
    /// The color that DXGI was given for what lies past the images' edges.
    around: Encoded,
    /// Whether DXGI refused to show an image: none is to be taken anymore.
    broken: bool,
    open: Rc<Open>,
}

impl SwapChain {
    /// The swap chain of `window`, which has no other, of images of `size`.
    ///
    /// Presenting never waits for the display, as ADR-0021 has it: the last image shown before a refresh
    /// takes the place of those before it, whole, for tearing is not asked for.
    fn new(open: &Rc<Open>, window: HWND, [width, height]: [u32; 2]) -> Result<Self> {
        let description = DXGI_SWAP_CHAIN_DESC1 {
            Width: width,
            Height: height,
            Format: FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: IMAGES,
            // Until the window's next image, the last one keeps its size as the window changes its own.
            Scaling: DXGI_SCALING_NONE,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_IGNORE,
            Flags: FLAGS.0 as u32,
            ..DXGI_SWAP_CHAIN_DESC1::default()
        };
        // SAFETY: the queue is live, and so is the window, by the word of those who gave its handle; the
        // description lives for the call. The handle that DXGI gives is ours to close.
        unsafe {
            let chain: IDXGISwapChain3 = open
                .instance
                .factory
                .CreateSwapChainForHwnd(
                    &open.queue,
                    window,
                    &description,
                    None,
                    None::<&IDXGIOutput>,
                )?
                .cast()?;
            // The window is the platform layer's: DXGI is not to read its messages, nor to make it fill
            // the display at Alt+Enter. Asked of the factory that made the chain, which alone hears it.
            chain.GetParent::<IDXGIFactory6>()?.MakeWindowAssociation(
                window,
                DXGI_MWA_NO_WINDOW_CHANGES | DXGI_MWA_NO_ALT_ENTER,
            )?;
            chain.SetMaximumFrameLatency(FRAMES as u32)?;
            let room = Owned::new(chain.GetFrameLatencyWaitableObject());
            Ok(Self {
                chain,
                room,
                waited: false,
                around: [0.0; 3],
                broken: false,
                open: Rc::clone(open),
            })
        }
    }

    /// Resizes the images, once the GPU is done with them: whether it is within [`PATIENCE`]. The window
    /// shows the last image until the next.
    fn resize(&mut self, [width, height]: [u32; 2]) -> Result<bool> {
        if !self.open.drained(PATIENCE)? {
            return Ok(false);
        }
        // SAFETY: the swap chain is live, the GPU is done with its images, and none is held: each was shown
        // or given back.
        unsafe {
            self.chain
                .ResizeBuffers(0, width, height, DXGI_FORMAT_UNKNOWN, FLAGS)
        }?;
        Ok(true)
    }

    /// The next image, once a frame and the queue of the images shown have room, within [`PATIENCE`] in
    /// all: none if they have not.
    fn take(&mut self) -> Result<Option<Image>> {
        let start = Instant::now();
        if !self.open.has_room(PATIENCE)? {
            return Ok(None);
        }
        if !self.waited {
            self.waited = signaled(&self.room, PATIENCE.saturating_sub(start.elapsed()))?;
        }
        if !self.waited {
            // A device taken away meanwhile shows nothing, nor makes room.
            self.open.has_room(PATIENCE)?;
            return Ok(None);
        }
        // SAFETY: the swap chain is live, and the image is one of its own.
        let buffer = unsafe { self.chain.GetBuffer(self.chain.GetCurrentBackBufferIndex()) }?;
        Ok(Some(Image {
            buffer,
            around: self.around,
            whole: false,
        }))
    }

    /// Shows `image`, once its frame has drawn it.
    ///
    /// DXGI does not say here that the window is covered or minimized: "You will not receive
    /// DXGI_STATUS_OCCLUDED if you're using a flip model swap chain" (`DXGI_STATUS`). The platform layer
    /// tells it, and gives such a window no frame
    /// (`docs/adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md`).
    fn present(&mut self, image: Image) -> Result<()> {
        assert!(image.whole, "an image drawn in part is not shown");
        if image.around != self.around {
            let [r, g, b] = image.around;
            let color = DXGI_RGBA { r, g, b, a: 1.0 };
            // SAFETY: the swap chain is live, and the color lives for the call.
            if let Err(cause) = unsafe { self.chain.SetBackgroundColor(&color) } {
                tracing::warn!(%cause, "a window resized shows another color past its image");
            }
            self.around = image.around;
        }
        drop(image);
        self.waited = false;
        // SAFETY: the swap chain is live. The frame that drew the image leaves it in the state that DXGI
        // shows, and was submitted to the queue that the swap chain was made with.
        unsafe { self.chain.Present(0, DXGI_PRESENT(0)) }.ok()
    }
}

impl Drop for SwapChain {
    fn drop(&mut self) {
        if !self.open.done() {
            // The GPU may still draw into its images: they are kept, with the device.
            std::mem::forget((self.chain.clone(), Rc::clone(&self.open)));
        }
    }
}
