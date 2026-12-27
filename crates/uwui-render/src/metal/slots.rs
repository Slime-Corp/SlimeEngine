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
use crate::canvas::slots::Hold;
use crate::error::Error;

/// What one draw reads: a buffer of its own, which holds its store. The frame's values, a few
/// bytes, go with the commands.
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
    /// What a draw whose store holds `length` bytes reads.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold it.
    pub(super) fn new(device: &Device, length: u64) -> Result<Self, Error> {
        let size = grown_size(length);
        Ok(Self {
            buffer: device.buffer("canvas items", size)?,
            size,
        })
    }

    /// Grows it, if it must, to `length` bytes. No draw in flight reads it.
    ///
    /// # Errors
    ///
    /// As [`Held::new`].
    pub(super) fn fit(&mut self, device: &Device, length: u64) -> Result<(), Error> {
        if self.size < length {
            *self = Self::new(device, length)?;
        }
        Ok(())
    }

    /// Writes the `store` that its draw reads. The GPU sees it once the draw's commands are
    /// committed.
    ///
    /// # Safety
    ///
    /// Its slot is free.
    pub(super) unsafe fn fill(&mut self, store: &[u8]) {
        assert!(
            store.len() as u64 <= self.size,
            "a slot holds what it was asked for"
        );
        // SAFETY: the buffer holds `size` bytes, which the processor reaches, shared or managed,
        // and the store lies within them, as checked above; they are this value's alone, no memory
        // of the program's lies in them, and the caller's word: the GPU does not read them now.
        unsafe {
            let bytes = self.buffer.contents().cast::<u8>().as_ptr();
            bytes.copy_from_nonoverlapping(store.as_ptr(), store.len());
        }
        // The GPU reads a copy of its own of a managed buffer, brought up to date by this alone.
        if self.buffer.storageMode() == MTLStorageMode::Managed {
            self.buffer.didModifyRange(NSRange::new(0, store.len()));
        }
    }

    pub(super) fn buffer(&self) -> &ProtocolObject<dyn MTLBuffer> {
        &self.buffer
    }
}

/// A texture that the renderer holds for the GPU alone.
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

    /// An image of one texel, which nothing writes.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the device cannot hold it.
    pub(super) fn blank(device: &ProtocolObject<dyn MTLDevice>) -> Result<Self, Error> {
        // SAFETY: every device has a texture of one texel in this format.
        let descriptor = unsafe {
            MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
                MTLPixelFormat::RGBA8Unorm,
                1,
                1,
                false,
            )
        };
        descriptor.setUsage(MTLTextureUsage::ShaderRead);
        descriptor.setStorageMode(MTLStorageMode::Private);
        device
            .newTextureWithDescriptor(&descriptor)
            .map(Self)
            .ok_or_else(|| out_of_memory("canvas blank"))
    }

    pub(super) fn get(&self) -> &ProtocolObject<dyn MTLTexture> {
        &self.0
    }
}
