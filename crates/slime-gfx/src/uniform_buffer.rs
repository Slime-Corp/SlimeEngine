//! Buffers of uniform data: values that a whole draw reads, such as a camera's matrices.

use crate::error::GfxError;
use crate::gpu::Gpu;

/// A buffer of uniform data, which shaders read through a bind group
/// ([`BindingResource::UniformBuffer`](crate::BindingResource::UniformBuffer)) and which the CPU
/// writes again whenever its content changes ([`Gpu::write_uniform_buffer`]).
///
/// Clones refer to the same buffer, which is freed when the last clone is dropped and the GPU no
/// longer uses it.
#[derive(Clone, Debug)]
pub struct UniformBuffer {
    /// The identity of the device that created it, which each use checks.
    pub(crate) gpu: crate::gpu::GpuId,
    pub(crate) buffer: wgpu::Buffer,
    pub(crate) label: String,
    /// The length of the contents given at creation, in bytes, which every write has.
    size: usize,
}

impl UniformBuffer {
    /// The size of the buffer, in bytes: the length of the contents it was created with.
    pub fn size(&self) -> usize {
        self.size
    }
}

impl Gpu {
    /// Creates a uniform buffer holding `contents`, laid out as the shader that reads it declares:
    /// WGSL's uniform layout rules, where vectors of three or four components and matrices are
    /// aligned to 16 bytes. `label` names it in error messages and in GPU capture tools.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU's memory cannot hold it, and [`GfxError::DeviceLost`]
    /// once the device is lost ([`Gpu::check`]): nothing is created then.
    ///
    /// # Panics
    ///
    /// If `contents` is empty or its length is not a multiple of 4 bytes, which GPU copies
    /// require, or if it is larger than the device allows (256 MiB at least: the engine's floor). A
    /// binding of the whole buffer is limited to 64 KiB at the floor; a buffer holding
    /// the values of many draws, bound one range at a time, can be larger.
    #[track_caller]
    pub fn create_uniform_buffer(
        &self,
        label: &str,
        contents: &[u8],
    ) -> Result<UniformBuffer, GfxError> {
        assert!(
            !contents.is_empty() && contents.len().is_multiple_of(4),
            "uniform buffer `{label}` holds {} bytes; it needs at least 4, in multiples of 4",
            contents.len()
        );
        self.check_buffer_size("uniform buffer", label, contents.len() as u64);
        let buffer = self.create(label, || {
            self.create_buffer_with(
                label,
                contents,
                wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            )
        })?;
        Ok(UniformBuffer {
            gpu: self.id,
            buffer,
            label: label.to_owned(),
            size: contents.len(),
        })
    }

    /// Replaces the content of `buffer` with `contents`. The draws of work submitted after this
    /// call ([`Gpu::render`]) read the new content; those of work submitted before read the
    /// previous one.
    ///
    /// # Panics
    ///
    /// If `contents` does not have the size the buffer was created with.
    ///
    /// If an object that it is given belongs to another `Gpu` than this one and its clones.
    #[track_caller]
    pub fn write_uniform_buffer(&self, buffer: &UniformBuffer, contents: &[u8]) {
        self.id.owns(buffer.gpu, "a uniform buffer");
        assert!(
            contents.len() == buffer.size,
            "uniform buffer `{}` holds {} bytes, but {} were written",
            buffer.label,
            buffer.size,
            contents.len()
        );
        self.queue.write_buffer(&buffer.buffer, 0, contents);
    }
}
