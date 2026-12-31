//! What the buffers of every kind are made of: their creation, and the writes into them.

use std::sync::Arc;

use crate::backed::Backed;
use crate::error::GfxError;
use crate::gpu::Gpu;
use crate::native::own;

/// A buffer of a [`Gpu`], of any kind.
pub(crate) type Buffer = Backed<wgpu::Buffer, Arc<own::Buffer>>;

/// What the GPU reads in a buffer. Every one is also copied into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BufferKind {
    Vertices,
    Indices,
    Uniforms,
    Storage,
}

impl BufferKind {
    fn to_wgpu(self) -> wgpu::BufferUsages {
        let read = match self {
            Self::Vertices => wgpu::BufferUsages::VERTEX,
            Self::Indices => wgpu::BufferUsages::INDEX,
            Self::Uniforms => wgpu::BufferUsages::UNIFORM,
            Self::Storage => wgpu::BufferUsages::STORAGE,
        };
        read | wgpu::BufferUsages::COPY_DST
    }
}

impl Gpu {
    /// Creates a buffer that holds `contents`, not empty, then zeros up to a multiple of 4 bytes.
    ///
    /// # Errors
    ///
    /// As [`Gpu::create`] says.
    pub(crate) fn create_buffer_with(
        &self,
        label: &str,
        contents: &[u8],
        kind: BufferKind,
    ) -> Result<Buffer, GfxError> {
        // Every size is a multiple of 4 bytes, which copies ask.
        let size = (contents.len() as u64).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT);
        match &self.way {
            Backed::Wgpu(wgpu) => {
                let buffer = self.create(label, || {
                    let buffer = wgpu.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some(label),
                        size,
                        usage: kind.to_wgpu(),
                        mapped_at_creation: true,
                    });
                    // wgpu's own `create_buffer_init` panics here when the buffer could not be created,
                    // on a lost device or out of memory: it is invalid and cannot be mapped. Such a
                    // buffer is returned as it is, and `create` reports why (ADR-0022, ADR-0044).
                    if let Ok(mut mapped) = buffer.get_mapped_range_mut(..) {
                        mapped.slice(..contents.len()).copy_from_slice(contents);
                        drop(mapped);
                        buffer.unmap();
                    }
                    buffer
                })?;
                Ok(Backed::Wgpu(buffer))
            }
            Backed::Own(device) => {
                let buffer = self.make(label, || {
                    let buffer = device.create_buffer(label, size, kind)?;
                    device.fill(&buffer, contents)?;
                    Ok(buffer)
                })?;
                Ok(Backed::Own(Arc::new(buffer)))
            }
        }
    }

    /// Creates a buffer of `size` bytes, a multiple of 4 but 0, all zero.
    ///
    /// # Errors
    ///
    /// As [`Gpu::create`] says.
    pub(crate) fn create_zeroed_buffer(
        &self,
        label: &str,
        size: u64,
        kind: BufferKind,
    ) -> Result<Buffer, GfxError> {
        match &self.way {
            Backed::Wgpu(wgpu) => {
                // wgpu zeroes what is not written.
                let buffer = self.create(label, || {
                    wgpu.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some(label),
                        size,
                        usage: kind.to_wgpu(),
                        mapped_at_creation: false,
                    })
                })?;
                Ok(Backed::Wgpu(buffer))
            }
            Backed::Own(device) => {
                let buffer = self.make(label, || {
                    let buffer = device.create_buffer(label, size, kind)?;
                    device.zero(&buffer)?;
                    Ok(buffer)
                })?;
                Ok(Backed::Own(Arc::new(buffer)))
            }
        }
    }

    /// Writes `contents` into `buffer` from byte `offset`, before the work submitted next: a range that
    /// [`write_range`](crate::storage_buffer::write_range) accepts. A lost device writes nothing, and one
    /// whose memory cannot carry the write is lost.
    pub(crate) fn write_buffer(&self, buffer: &Buffer, offset: u64, contents: &[u8]) {
        match &self.way {
            Backed::Wgpu(wgpu) => wgpu.queue.write_buffer(buffer.wgpu(), offset, contents),
            Backed::Own(device) => {
                if let Err(failure) = device.write(buffer.own(), offset, contents) {
                    self.unheard(failure, "writing a buffer");
                }
            }
        }
    }
}
