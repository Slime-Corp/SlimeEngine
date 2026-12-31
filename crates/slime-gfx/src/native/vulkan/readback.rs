//! Copying what the GPU drew back to the processor.

use std::ops::Range;
use std::sync::Arc;

use ash::vk;

use super::commands::Commands;
use super::device::Device;
use super::memory::Purpose;
use super::{Buffer, Image, Target};
use crate::native::Failure;
use crate::native::states::{Access, Use};
use crate::native::submissions::{Lost, Number};

/// Rows of an image on their way to the processor.
#[derive(Debug)]
pub(crate) struct Reading {
    buffer: Buffer,
    /// The submission that copies them.
    copied: Number,
}

impl Device {
    /// Starts to copy the rows `rows` of `target`, a color, of `row_bytes` bytes each, after all that was
    /// submitted before.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is copied.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(crate) fn read_rows(
        self: &Arc<Self>,
        label: &str,
        target: &Target,
        rows: Range<u32>,
        row_bytes: u32,
    ) -> Result<Reading, Failure> {
        let image: Image = target.image;
        let height = rows.end - rows.start;
        let size = u64::from(row_bytes) * u64::from(height);
        let usage = vk::BufferUsageFlags::TRANSFER_DST;
        let buffer = self.create_buffer_for(label, size, usage, Purpose::Read)?;
        let mut commands = Commands::begin(self, label)?;
        let into = commands.uses(&[Use {
            image,
            access: Access::CopiedFrom,
            replaces: false,
        }]);
        let region = vk::BufferImageCopy::default()
            .image_subresource(
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .layer_count(1),
            )
            .image_offset(vk::Offset3D {
                x: 0,
                y: i32::try_from(rows.start).expect("within an image"),
                z: 0,
            })
            .image_extent(vk::Extent3D {
                width: image.width,
                height,
                depth: 1,
            });
        // The processor reads the copy only after this, which a wait for the submission does not bring.
        let seen = [vk::MemoryBarrier2::default()
            .src_stage_mask(vk::PipelineStageFlags2::ALL_TRANSFER)
            .src_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
            .dst_stage_mask(vk::PipelineStageFlags2::HOST)
            .dst_access_mask(vk::AccessFlags2::HOST_READ)];
        let seen = vk::DependencyInfo::default().memory_barriers(&seen);
        // SAFETY: `into` is being recorded, outside of a pass; the image is ready to be copied from, has the
        // rows, and lives until the submission ends, as does the buffer, which holds them without a gap.
        unsafe {
            self.raw.cmd_copy_image_to_buffer(
                into,
                image.raw,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                buffer.raw,
                &[region],
            );
            self.raw.cmd_pipeline_barrier2(into, &seen);
        }
        let copied = commands.finish()?;
        Ok(Reading { buffer, copied })
    }

    /// Waits for `reading`, then gives its bytes, rows from top to bottom without a gap.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is lost, before or meanwhile.
    pub(crate) fn wait_for(&self, reading: &Reading) -> Result<Vec<u8>, Lost> {
        self.wait(reading.copied)?;
        self.try_read(reading)
            .map(|bytes| bytes.expect("the wait is over"))
    }

    /// The bytes of `reading`, as [`wait_for`](Self::wait_for) gives them, or `None` if they have not come
    /// back.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is lost: nothing that it wrote is trusted.
    #[expect(unsafe_code, reason = "a read of the memory shared with the GPU")]
    pub(crate) fn try_read(&self, reading: &Reading) -> Result<Option<Vec<u8>>, Lost> {
        if !self.has_ended(reading.copied)? {
            return Ok(None);
        }
        let Buffer { seen, size, .. } = &reading.buffer;
        let seen = seen.expect("such memory is seen by the processor");
        // SAFETY: the buffer lives, and only the submission that ended wrote it, whole, then made it
        // visible.
        Ok(Some(unsafe { seen.read(*size) }))
    }
}
