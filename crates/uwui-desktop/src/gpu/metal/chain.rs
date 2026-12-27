//! A window's images, which the Metal layer of its view makes and shows.
//!
//! The platform's layer (`uwui-windowing`) makes the view and its `CAMetalLayer`. It alone says how large
//! a pixel is there (`contentsScale`), and whether the images show within Core Animation's transactions
//! (`presentsWithTransaction`), as they do while the window's size changes: an image then shows with the
//! edges that it was drawn for, neither stretched nor late. This module gives the layer the rest: the
//! device, the format, the color space, and the images' size.

use std::cell::Cell;
use std::rc::Rc;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSView, NSWindowOcclusionState};
use objc2_core_foundation::CGSize;
use objc2_core_graphics::{CGColorSpace, kCGColorSpaceSRGB};
use objc2_metal::{MTLCommandBuffer, MTLDrawable, MTLPixelFormat, MTLTexture};
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer};
use raw_window_handle::RawWindowHandle;

use super::super::{Configured, Disjoint, GpuError, Handles, PATIENCE, Taken};
use super::Device;
use super::choice::image_size;
use super::open::{Frame, Open};
use crate::statistics::Reading;

/// A window's view and its Metal layer: all that this module asks of AppKit is that layer, and whether
/// some of the window shows.
pub(super) struct Window {
    layer: Retained<CAMetalLayer>,
    /// None for the tests' layers, which lie in no window.
    view: Option<Retained<NSView>>,
}

impl Window {
    /// The window of `handles`.
    ///
    /// # Safety
    ///
    /// `handles` are a live window's, on AppKit's thread.
    pub(super) unsafe fn of(handles: Handles) -> Result<Self, GpuError> {
        let RawWindowHandle::AppKit(handle) = handles.1 else {
            return Err(GpuError("the window is not AppKit's".to_owned()));
        };
        // SAFETY: the caller's word: the handle points to a live `NSView`.
        let view = unsafe { Retained::retain(handle.ns_view.as_ptr().cast::<NSView>()) };
        let layer = view
            .as_ref()
            .and_then(|view| view.layer())
            .and_then(|layer| layer.downcast::<CAMetalLayer>().ok())
            .ok_or_else(|| GpuError("the window's view has no Metal layer".to_owned()))?;
        Ok(Self { layer, view })
    }

    /// The window of a layer that lies in none.
    #[cfg(test)]
    pub(super) fn nowhere(layer: Retained<CAMetalLayer>) -> Self {
        Self { layer, view: None }
    }

    /// Whether AppKit says that no part of the window shows: covered, minimized, or on a display that
    /// sleeps. A view that is not in its window yet, as before the first image, hides nothing.
    fn hidden(&self) -> bool {
        self.view
            .as_ref()
            .and_then(|view| view.window())
            .is_some_and(|window| {
                !window
                    .occlusionState()
                    .contains(NSWindowOcclusionState::Visible)
            })
    }
}

/// A window's images on the open device.
pub(in crate::gpu) struct Chain {
    window: Window,
    open: Rc<Open>,
    /// Whether the GPU failed the image shown last: its frame's own word, until it is told.
    failed: Rc<Cell<bool>>,
}

/// An image taken from a window's layer.
#[derive(Debug)]
pub(crate) struct Image {
    drawable: Retained<ProtocolObject<dyn CAMetalDrawable>>,
    /// The frame drawn into it, not committed yet.
    pub(super) drawn: Option<Frame>,
}

impl Image {
    pub(super) fn texture(&self) -> Retained<ProtocolObject<dyn MTLTexture>> {
        self.drawable.texture()
    }
}

impl Chain {
    /// The images of `window` on the device `open`: opaque, of 8 bits a channel, their colors encoded in
    /// sRGB, which macOS converts to its displays' own.
    ///
    /// The layer keeps its defaults for the rest: three images, a second at most to wait for one of them,
    /// each shown at a refresh of the display, and textures for drawing alone, which Apple's GPUs compress.
    pub(super) fn new(open: &Rc<Open>, window: Window) -> Self {
        let layer = &window.layer;
        layer.setDevice(Some(&open.device));
        // The canvas writes its colors encoded: a format that encodes them again would need a view of
        // each image without it.
        layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        // SAFETY: a name of Core Graphics', constant.
        let srgb = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }));
        layer.setColorspace(srgb.as_deref());
        layer.setOpaque(true);
        Self {
            window,
            open: Rc::clone(open),
            failed: Rc::default(),
        }
    }

    /// Gives the layer images of `size`, or as large as Metal draws, from the next one: those in flight
    /// keep theirs. They are never translucent, since [`offers_translucency`](Self::offers_translucency)
    /// says so.
    pub(in crate::gpu) fn configure(
        &mut self,
        _: &Device,
        size: [u32; 2],
        _translucent: bool,
    ) -> Configured {
        autoreleasepool(|_| {
            let [width, height] = image_size(size).map(f64::from);
            self.window.layer.setDrawableSize(CGSize { width, height });
        });
        Configured::Done
    }

    /// Takes the window's next image, once the GPU has room for a frame: a second at most is waited for
    /// each. The room comes first, so that an image is held no longer than it takes to draw it.
    pub(in crate::gpu) fn take(&mut self, _: &Device) -> Taken {
        autoreleasepool(|_| {
            if self.window.hidden() {
                return Taken::Hidden;
            }
            if !self.open.has_room(PATIENCE) {
                self.open.check_plugged();
                return Taken::Late;
            }
            let Some(drawable) = self.window.layer.nextDrawable() else {
                self.open.check_plugged();
                return Taken::Late;
            };
            Taken::Image(Image {
                drawable,
                drawn: None,
            })
        })
    }

    /// Commits the frame drawn into `image`, which then shows: at the next refresh once the GPU has drawn
    /// it, or, where the layer shows its images within Core Animation's transactions, with the changes of
    /// the current one.
    pub(in crate::gpu) fn present(&mut self, _: &Device, image: Image) {
        autoreleasepool(|_| {
            // Both moved in: a drawable whose last count goes leaves its layer to the pool, which is to be
            // this one, and not the thread's own.
            let Image { drawable, drawn } = image;
            let Some(frame) = drawn else {
                return;
            };
            self.failed = Rc::clone(&frame.failed);
            let drawable: &ProtocolObject<dyn MTLDrawable> = ProtocolObject::from_ref(&*drawable);
            if self.window.layer.presentsWithTransaction() {
                let commands = Retained::clone(&frame.commands);
                self.open.commit(frame);
                // Core Animation is given the image by this thread, which its transaction belongs to: not
                // before Metal has scheduled what draws it.
                commands.waitUntilScheduled();
                drawable.present();
            } else {
                frame.commands.presentDrawable(drawable);
                self.open.commit(frame);
            }
        });
    }

    /// Whether the GPU failed the image shown last, by what [`Open::lost`] heard last: told once. Of an
    /// image that another has replaced since, nothing is left to draw again.
    pub(in crate::gpu) fn failed(&self) -> bool {
        self.failed.take()
    }

    /// Commits the frame drawn into `image`, if any, without showing it, so that the renderer's frames are
    /// all committed; the image goes back to the layer by itself. The layer is as it was.
    pub(in crate::gpu) fn discard(&mut self, image: Image) -> bool {
        autoreleasepool(|_| {
            // Both moved in, as in `present`.
            let Image { drawable, drawn } = image;
            if let Some(frame) = drawn {
                self.open.commit(frame);
            }
            drop(drawable);
        });
        false
    }

    /// Gives the window's layer, the same one, to `device` again.
    ///
    /// # Safety
    ///
    /// As [`Device::chain`]: `handles` outlive this value.
    pub(in crate::gpu) unsafe fn remake(
        &mut self,
        device: &Device,
        handles: Handles,
    ) -> Result<(), GpuError> {
        // SAFETY: the caller's word.
        *self = unsafe { device.chain(handles) }?;
        Ok(())
    }

    /// No: a window of AppKit's is opaque behind its images, and macOS draws its frame and its corners.
    #[expect(clippy::unused_self, reason = "other systems' surfaces are asked")]
    pub(in crate::gpu) fn offers_translucency(&self) -> bool {
        false
    }

    /// None: nothing here tells when an image showed, so that its present needs no number.
    #[expect(clippy::unused_self, reason = "Windows' module reads its swap chain")]
    pub(in crate::gpu) fn last_present(&self) -> Option<u32> {
        None
    }

    /// Nothing, as for [`last_present`](Self::last_present).
    #[expect(clippy::unused_self, reason = "Windows' module reads its swap chain")]
    pub(in crate::gpu) fn reading(&self) -> Option<Result<Reading, Disjoint>> {
        None
    }

    /// The layer that makes the images.
    #[cfg(test)]
    pub(super) fn layer(&self) -> &CAMetalLayer {
        &self.window.layer
    }
}
