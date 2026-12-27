//! What one draw reads with Metal, in the slot that the shared rule gives it
//! ([`Slots`](crate::canvas::slots::Slots)), and what it keeps until its frame is finished.

use std::time::Duration;

use objc2::Message;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSRange;
use objc2_metal::{
    MTLBuffer, MTLDevice, MTLPixelFormat, MTLResource, MTLStorageMode, MTLTexture,
    MTLTextureDescriptor, MTLTextureUsage,
};

use super::device::{Device, out_of_memory};
use crate::canvas::grown_size;
use crate::canvas::slots::{Hold, fits};
use crate::error::Error;

/// What one draw reads: a buffer of its own, which holds its store, then the glyphs that it copies
/// into the atlas. The frame's values, a few bytes, go with the commands.
pub(super) struct Held {
    buffer: Retained<ProtocolObject<dyn MTLBuffer>>,
    /// The bytes that it holds.
    size: u64,
}

// SAFETY: Metal's objects are retained and released from any thread, and this buffer is bound to
// none. Its bytes, which nothing guards, are written through `&mut self` alone, and never read.
unsafe impl Send for Held {}
// SAFETY: as above: a shared reference gives the buffer to an encoder, and reaches none of its
// bytes.
unsafe impl Sync for Held {}

impl Hold for Held {
    type Kept = Texture;

    fn size(&self) -> u64 {
        self.size
    }

    fn time(&self) -> Result<Option<Duration>, Error> {
        Ok(None)
    }
}

impl Held {
    /// What a draw whose store and uploads hold `length` bytes reads.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold it.
    pub(super) fn new(device: &Device, length: u64) -> Result<Self, Error> {
        let size = grown_size(length);
        Ok(Self {
            buffer: device.buffer("canvas items and the glyphs copied with them", size)?,
            size,
        })
    }

    /// Makes its buffer again if it is not of a [size](fits) for `length` bytes. No draw in flight
    /// reads it.
    ///
    /// # Errors
    ///
    /// As [`Held::new`].
    pub(super) fn fit(&mut self, device: &Device, length: u64) -> Result<(), Error> {
        if !fits(self.size, length) {
            *self = Self::new(device, length)?;
        }
        Ok(())
    }

    /// Writes the `parts` of what its draw reads, each at its place in the buffer. The GPU sees them
    /// once the draw's commands are committed.
    ///
    /// # Safety
    ///
    /// Its slot is free.
    pub(super) unsafe fn fill<'a>(&mut self, parts: impl Iterator<Item = (u64, &'a [u8])>) {
        let start = self.buffer.contents().cast::<u8>().as_ptr();
        let mut written = 0;
        for (place, bytes) in parts {
            let end = place + bytes.len() as u64;
            assert!(end <= self.size, "a slot holds what it was asked for");
            // SAFETY: the buffer holds `size` bytes, which the processor reaches, shared or managed,
            // and these lie within them, as checked above; they are this value's alone, no memory of
            // the program's lies in them, and the caller's word: the GPU does not read them now.
            unsafe {
                let there = start.add(place as usize);
                there.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
            }
            written = written.max(end);
        }
        // The GPU reads a copy of its own of a managed buffer, brought up to date by this alone.
        if self.buffer.storageMode() == MTLStorageMode::Managed {
            self.buffer
                .didModifyRange(NSRange::new(0, written as usize));
        }
    }

    pub(super) fn buffer(&self) -> &ProtocolObject<dyn MTLBuffer> {
        &self.buffer
    }
}

/// A texture that the renderer holds for the GPU alone: the view of a target, a page of the atlas,
/// or the image of the items that read none.
pub(super) struct Texture(Retained<ProtocolObject<dyn MTLTexture>>);

// SAFETY: Metal's objects are retained and released from any thread, and a texture is bound to
// none. The renderer reads and writes none of its texels: it gives it to encoders, then releases
// it.
unsafe impl Send for Texture {}
// SAFETY: as above.
unsafe impl Sync for Texture {}

impl Texture {
    /// `target` as a pass draws into it, of the format `drawn`: itself, or, of an sRGB format, a
    /// view of it without its encoding, the shader encoding the colors, so that they mix as sRGB
    /// values.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the device gives no view.
    pub(super) fn seen(
        target: &ProtocolObject<dyn MTLTexture>,
        drawn: MTLPixelFormat,
    ) -> Result<Self, Error> {
        if target.pixelFormat() == drawn {
            return Ok(Self(target.retain()));
        }
        target
            .newTextureViewWithPixelFormat(drawn)
            .map(Self)
            .ok_or_else(|| out_of_memory("canvas target"))
    }

    /// The image `label` of `side` texels a side, which shaders read, in the GPU's own memory; it
    /// holds nothing yet.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the device cannot hold it.
    pub(super) fn new(
        device: &ProtocolObject<dyn MTLDevice>,
        label: &str,
        side: u32,
        format: MTLPixelFormat,
    ) -> Result<Self, Error> {
        // SAFETY: a size that every device has in the renderer's formats, an atlas's page at most.
        let descriptor = unsafe {
            MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
                format,
                side as usize,
                side as usize,
                false,
            )
        };
        descriptor.setUsage(MTLTextureUsage::ShaderRead);
        descriptor.setStorageMode(MTLStorageMode::Private);
        device
            .newTextureWithDescriptor(&descriptor)
            .map(Self)
            .ok_or_else(|| out_of_memory(label))
    }

    pub(super) fn get(&self) -> &ProtocolObject<dyn MTLTexture> {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::ffi::c_void;
    use std::ptr::NonNull;

    use objc2::runtime::NSObject;
    use objc2::{AnyThread, DefinedClass, define_class, msg_send};

    use super::*;

    /// What a managed buffer of this module's tests holds, and what it was told.
    struct Managed {
        bytes: RefCell<[u8; 64]>,
        modified: Cell<Option<NSRange>>,
    }

    define_class!(
        /// Stands in for a managed buffer, for what [`Held::fill`] asks of one: on a GPU that shares
        /// the processor's memory, as CI's, Metal keeps a single copy, and nothing drawn would show
        /// that it was not told of a change.
        // SAFETY: `NSObject` asks nothing of its subclasses, and this one does not implement `Drop`.
        #[unsafe(super(NSObject))]
        #[ivars = Managed]
        struct ManagedBuffer;

        impl ManagedBuffer {
            #[unsafe(method(contents))]
            fn contents(&self) -> NonNull<c_void> {
                NonNull::new(self.ivars().bytes.as_ptr().cast()).expect("a cell's address")
            }

            #[unsafe(method(storageMode))]
            fn storage_mode(&self) -> MTLStorageMode {
                MTLStorageMode::Managed
            }

            #[unsafe(method(didModifyRange:))]
            fn did_modify_range(&self, range: NSRange) {
                self.ivars().modified.set(Some(range));
            }
        }
    );

    #[test]
    fn a_managed_buffer_is_told_of_all_that_is_written_the_glyphs_too() {
        let managed = ManagedBuffer::alloc().set_ivars(Managed {
            bytes: RefCell::new([0; 64]),
            modified: Cell::new(None),
        });
        // SAFETY: the initializer of `NSObject`, which takes nothing.
        let managed: Retained<ManagedBuffer> = unsafe { msg_send![super(managed), init] };
        let mut held = Held {
            // SAFETY: it answers all that `fill` asks of a buffer, and nothing else is asked of it.
            buffer: unsafe { Retained::cast_unchecked(managed.clone()) },
            size: 64,
        };
        // The store, then two glyphs, the first of 3 bytes: the next one starts at a multiple of 4.
        let parts: [(u64, &[u8]); 3] = [(0, &[1; 32]), (32, &[2; 3]), (36, &[3; 6])];
        // SAFETY: no GPU knows of this buffer.
        unsafe { held.fill(parts.into_iter()) };
        assert_eq!(managed.ivars().modified.get(), Some(NSRange::new(0, 42)));
        let bytes = *managed.ivars().bytes.borrow();
        assert_eq!(bytes[..32], [1; 32]);
        assert_eq!(bytes[32..42], [2, 2, 2, 0, 3, 3, 3, 3, 3, 3]);
        assert_eq!(bytes[42..], [0; 22]);
    }
}
