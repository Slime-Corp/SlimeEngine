//! What the processor gives the GPU through buffers of their own: the levels of a texture, and what an
//! uploader brings.

use std::sync::Arc;

use crate::backed::Backed;
use crate::buffer::Buffer;
use crate::error::GfxError;
use crate::gpu::Gpu;
use crate::native::own;
use crate::texture::Band;

/// A staging buffer: the processor writes it once, for the GPU to copy.
pub(crate) type StagingBuffer = Backed<wgpu::Buffer, own::Staging>;

/// A staging buffer, written, and the copies from it.
pub(crate) struct Staged {
    pub(crate) buffer: StagingBuffer,
    pub(crate) copies: Vec<StagedCopy>,
}

/// A copy from a staging buffer, once the bytes it brings are written there.
pub(crate) enum StagedCopy {
    /// A band of rows of a level of a texture.
    Band {
        texture: Backed<wgpu::Texture, Arc<own::Texture>>,
        band: Band,
        /// The width that the copy spans, in texels: the level's, rounded up to whole blocks.
        width: u32,
        /// The side of a block, in texels: 4 for a block-compressed format, otherwise 1.
        block: u32,
    },
    /// A range of a buffer.
    Range {
        to: Buffer,
        /// Where the bytes are in the staging buffer.
        from: u64,
        /// Where they go in `to`.
        offset: u64,
        size: u64,
    },
}

impl StagedCopy {
    /// Records the copy from `buffer`, the staging buffer that holds what it brings, by wgpu.
    fn record(&self, encoder: &mut wgpu::CommandEncoder, buffer: &wgpu::Buffer) {
        match self {
            Self::Band {
                texture,
                band,
                width,
                block,
            } => encoder.copy_buffer_to_texture(
                wgpu::TexelCopyBufferInfo {
                    buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: band.offset,
                        bytes_per_row: Some(band.pitch),
                        rows_per_image: Some(band.rows),
                    },
                },
                wgpu::TexelCopyTextureInfo {
                    texture: texture.wgpu(),
                    mip_level: band.level as u32,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: band.first_row * block,
                        z: band.layer,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d {
                    width: *width,
                    height: band.rows * block,
                    depth_or_array_layers: 1,
                },
            ),
            Self::Range {
                to,
                from,
                offset,
                size,
            } => encoder.copy_buffer_to_buffer(buffer, *from, to.wgpu(), *offset, *size),
        }
    }

    /// The bytes that the copy brings.
    pub(crate) fn bytes(&self) -> u64 {
        match self {
            Self::Band { band, .. } => u64::from(band.pitch) * u64::from(band.rows),
            Self::Range { size, .. } => *size,
        }
    }
}

impl Gpu {
    /// Creates a staging buffer of `size` bytes, not 0, for what `label` names.
    ///
    /// # Errors
    ///
    /// As [`Gpu::create`] says.
    pub(crate) fn create_staging(&self, label: &str, size: u64) -> Result<StagingBuffer, GfxError> {
        match &self.way {
            Backed::Wgpu(wgpu) => {
                let buffer = self.create(label, || {
                    wgpu.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some(label),
                        size,
                        usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
                        mapped_at_creation: true,
                    })
                })?;
                Ok(Backed::Wgpu(buffer))
            }
            Backed::Own(device) => {
                let staging = self.make(label, || device.create_staging(label, size))?;
                Ok(Backed::Own(staging))
            }
        }
    }

    /// Writes `contents` into `staging`, made for `label`, from byte `offset`, a multiple of 8: rows of
    /// `row` bytes, each `pitch` bytes after the one before.
    ///
    /// # Errors
    ///
    /// [`GfxError::DeviceLost`] if the device is lost.
    pub(crate) fn write_staging(
        &self,
        label: &str,
        staging: &mut StagingBuffer,
        offset: u64,
        (row, pitch): (usize, usize),
        contents: &[u8],
    ) -> Result<(), GfxError> {
        let rows = contents.chunks_exact(row).enumerate();
        let buffer = match staging {
            Backed::Wgpu(buffer) => buffer,
            Backed::Own(staging) => {
                for (index, contents) in rows {
                    staging.put(offset + (index * pitch) as u64, contents);
                }
                return Ok(());
            }
        };
        // A mapped range holds a multiple of 4 bytes, which the last row may not fill.
        let size = ((rows.len() - 1) * pitch + row).next_multiple_of(4) as u64;
        // A buffer given mapped is mapped unless the device was lost since it was created, and another
        // thread's submission released its objects; unmapped, a buffer that is not mapped would be a
        // misuse that panics.
        let Ok(mut mapped) = buffer.get_mapped_range_mut(offset..offset + size) else {
            assert!(
                self.check().is_err() || !self.still_valid(),
                "the upload of `{label}` cannot be mapped, on a device that is not lost"
            );
            return Err(self.lost(&format!("mapping the upload of `{label}`")));
        };
        for (index, contents) in rows {
            let start = index * pitch;
            mapped.slice(start..start + row).copy_from_slice(contents);
        }
        Ok(())
    }

    /// Runs the copies of `staged` after the work submitted before, and gives back the buffers of wgpu's
    /// that held them, which can serve again. Named `label` in captures.
    ///
    /// wgpu submits them at once. The engine's own backend makes them wait for the next submission, whose
    /// passes read what they bring.
    ///
    /// # Errors
    ///
    /// [`GfxError::DeviceLost`] if the device is lost, before or by this.
    pub(crate) fn run_copies(
        &self,
        label: &str,
        staged: Vec<Staged>,
    ) -> Result<Vec<wgpu::Buffer>, GfxError> {
        self.check()?;
        let mut buffers = Vec::new();
        match &self.way {
            Backed::Wgpu(wgpu) => {
                let mut encoder = wgpu
                    .device
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) });
                for Staged { buffer, copies } in staged {
                    let buffer = buffer.wgpu();
                    buffer.unmap();
                    for copy in &copies {
                        copy.record(&mut encoder, buffer);
                    }
                    buffers.push(buffer.clone());
                }
                wgpu.queue.submit([encoder.finish()], &[]);
                // Memory that runs out while the copies are submitted loses the device.
                self.check()?;
            }
            Backed::Own(device) => {
                for Staged { buffer, copies } in staged {
                    self.make(label, || Ok(device.copy(buffer.into_own(), &copies)?))?;
                }
            }
        }
        Ok(buffers)
    }

    /// Submits the copies that [`run_copies`](Self::run_copies) left waiting: a frame that comes later
    /// does not run them itself.
    pub(crate) fn submit_waiting_copies(&self) {
        if let Backed::Own(device) = &self.way {
            // Lost, the device says so to whoever asks.
            let _ = device.send_writes();
            device.collect();
        }
    }
}
