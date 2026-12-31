//! Reading a render target back to the CPU without waiting for the GPU
//! (`docs/adr/0130-picking.md`).

use std::sync::mpsc;

use crate::backed::Backed;
use crate::error::GfxError;
use crate::gpu::Gpu;
use crate::native::own;
use crate::render_target::RenderTarget;

/// The texels of a render target on their way to the CPU ([`Gpu::read_render_target_later`]): the
/// GPU copies them after the work submitted before, and wgpu maps them for the CPU once it sees the
/// copy done, which it checks whenever later work is submitted, the next frame's for example.
/// Asking for them never waits.
///
/// Dropping it before they come back gives up the copy.
#[derive(Debug)]
pub struct Readback {
    /// The identity of the device that copies the texels, which each read checks.
    gpu: crate::gpu::GpuId,
    label: String,
    texels: Backed<Mapping, own::Reading>,
}

/// The copy that wgpu makes.
#[derive(Debug)]
struct Mapping {
    buffer: wgpu::Buffer,
    /// What wgpu said of the mapping, once it said it.
    mapped: mpsc::Receiver<Result<(), wgpu::BufferAsyncError>>,
    /// Whether the mapping succeeded, once it is known.
    state: std::cell::Cell<Option<bool>>,
    /// The bytes of a row of texels, and of a row as the copy pads it, and the rows.
    row_bytes: u32,
    padded_row_bytes: u32,
    rows: u32,
}

impl Gpu {
    /// Starts copying the texels of `target` to the CPU, after the work submitted before, and
    /// returns at once: [`Readback::try_read`] gives them once they have come back, a frame or
    /// more later. `target` may be dropped meanwhile.
    ///
    /// # Errors
    ///
    /// [`GfxError::DeviceLost`] once the device is lost ([`Gpu::check`]); [`GfxError::OutOfMemory`]
    /// if the GPU's memory cannot hold the buffer the texels are copied into;
    /// [`GfxError::NotReadable`] for the image of a window whose platform does not let it be
    /// copied, as [`Gpu::read_render_target`] says.
    ///
    /// # Panics
    ///
    /// If `target` is multisampled, or is the image of a window that has taken it back; or if its
    /// texels, each row padded to 256 bytes, take more than the largest buffer the device allows
    /// (256 MiB at least: an `Rg32Uint` target of 4096 × 4096 texels takes 128 MiB).
    ///
    /// If an object that it is given belongs to another `Gpu` than this one and its clones.
    #[track_caller]
    pub fn read_render_target_later(&self, target: &RenderTarget) -> Result<Readback, GfxError> {
        self.id.owns(target.gpu, "a render target");
        self.check()?;
        target.check_copy()?;
        let (width, height) = (target.width(), target.height());
        let row_bytes = width * target.format().texel_size();
        // Copies from a texture to a buffer need rows aligned to 256 bytes.
        let padded_row_bytes = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let size = u64::from(padded_row_bytes) * u64::from(height);
        assert!(
            size <= self.max_buffer_size(),
            "render target `{}` takes {size} bytes to read back, more than the device's largest \
             buffer",
            target.label()
        );
        let label = format!("{} readback", target.label());
        if let Backed::Own(device) = &self.way {
            let image = target.image.own();
            let copy = || device.read_rows(&label, image, 0..height, row_bytes);
            return Ok(Readback {
                gpu: self.id,
                label: target.label().to_owned(),
                texels: Backed::Own(self.make(&label, copy)?),
            });
        }
        let buffer = self.create(&label, || {
            self.device().create_buffer(&wgpu::BufferDescriptor {
                label: Some(&label),
                size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            })
        })?;
        let mut encoder = self
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some(&label),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target.image.wgpu().texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row_bytes),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue()
            .submit([encoder.finish()], std::slice::from_ref(&target.state));
        let (sender, mapped) = mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |result| {
            // The readback may be gone by then: nobody wants the texels.
            let _ = sender.send(result);
        });
        Ok(Readback {
            gpu: self.id,
            label: target.label().to_owned(),
            texels: Backed::Wgpu(Mapping {
                buffer,
                mapped,
                state: std::cell::Cell::new(None),
                row_bytes,
                padded_row_bytes,
                rows: height,
            }),
        })
    }
}

impl Readback {
    /// The texels, rows from top to bottom, without the padding that GPU copies add to rows, in
    /// the target's format, once they have come back; `None` until then. It never waits, nor polls
    /// the device: wgpu sees the copy done when later work is submitted. Once they have come back,
    /// each call gives them again.
    ///
    /// # Errors
    ///
    /// [`GfxError::DeviceLost`] once the device is lost, whether the texels came back or not:
    /// nothing read from a lost device is trusted; [`GfxError::Readback`] if wgpu could not map
    /// them otherwise.
    ///
    /// # Panics
    ///
    /// If `gpu` is not the `Gpu` that made the readback, nor one of its clones.
    #[track_caller]
    pub fn try_read(&self, gpu: &Gpu) -> Option<Result<Vec<u8>, GfxError>> {
        gpu.id.owns(self.gpu, "a readback");
        if let Err(error) = gpu.check() {
            return Some(Err(error));
        }
        match &self.texels {
            Backed::Wgpu(mapping) => mapping.try_read(&self.label),
            Backed::Own(reading) => gpu
                .make(&self.label, || Ok(gpu.way.own().try_read(reading)?))
                .transpose(),
        }
    }
}

impl Mapping {
    /// The texels of the target `label`, as [`Readback::try_read`] gives them.
    fn try_read(&self, label: &str) -> Option<Result<Vec<u8>, GfxError>> {
        if self.state.get().is_none()
            && let Ok(result) = self.mapped.try_recv()
        {
            if let Err(error) = result {
                self.state.set(Some(false));
                return Some(Err(GfxError::Readback {
                    label: label.to_owned(),
                    source: Box::new(error),
                }));
            }
            self.state.set(Some(true));
        }
        match self.state.get()? {
            false => Some(Err(GfxError::Readback {
                label: label.to_owned(),
                source: "the copy could not be mapped".into(),
            })),
            true => Some(
                self.buffer
                    .get_mapped_range(..)
                    .map_err(|error| GfxError::Readback {
                        label: label.to_owned(),
                        source: Box::new(error),
                    })
                    .map(|mapped| {
                        mapped
                            .chunks(self.padded_row_bytes as usize)
                            .take(self.rows as usize)
                            .flat_map(|row| &row[..self.row_bytes as usize])
                            .copied()
                            .collect()
                    }),
            ),
        }
    }
}
