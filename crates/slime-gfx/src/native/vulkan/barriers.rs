//! The barriers that `native` decides, in Vulkan's words, and the commands that come before the passes
//! of a submission.

use ash::vk;

use super::device::Device;
use super::{Image, Vulkan};
use crate::native::states::{Access, Barrier};
use crate::native::writes::{Command, Copied};

/// What an access is to the GPU: the stages where it happens, and how it reaches the memory.
fn meaning(access: Access) -> (vk::PipelineStageFlags2, vk::AccessFlags2) {
    use vk::{AccessFlags2 as To, PipelineStageFlags2 as Stage};
    match access {
        Access::Drawn => (
            Stage::COLOR_ATTACHMENT_OUTPUT
                | Stage::EARLY_FRAGMENT_TESTS
                | Stage::LATE_FRAGMENT_TESTS,
            To::COLOR_ATTACHMENT_READ
                | To::COLOR_ATTACHMENT_WRITE
                | To::DEPTH_STENCIL_ATTACHMENT_READ
                | To::DEPTH_STENCIL_ATTACHMENT_WRITE,
        ),
        Access::Read => (
            Stage::VERTEX_INPUT | Stage::VERTEX_SHADER | Stage::FRAGMENT_SHADER,
            To::INDEX_READ
                | To::VERTEX_ATTRIBUTE_READ
                | To::UNIFORM_READ
                | To::SHADER_STORAGE_READ
                | To::SHADER_SAMPLED_READ,
        ),
        Access::CopiedInto => (Stage::ALL_TRANSFER, To::TRANSFER_WRITE),
        Access::CopiedFrom => (Stage::ALL_TRANSFER, To::TRANSFER_READ),
        // No memory is reached: what drew the image is made visible by the semaphore that the window waits
        // for, and what comes from the window waits, at this stage, for the one that it signals (`send`).
        Access::Shown => (Stage::COLOR_ATTACHMENT_OUTPUT, To::NONE),
    }
}

impl Image {
    /// How its texels are laid out during `access`. Those of colors by the names that uwui's renderer asks
    /// for (`uwui_render::vulkan`): Vulkan takes two names for two layouts, though a driver may not.
    pub(super) fn layout(&self, access: Access) -> vk::ImageLayout {
        use vk::ImageLayout as Layout;
        match access {
            Access::Drawn if self.is_depth() => Layout::ATTACHMENT_OPTIMAL,
            Access::Drawn => Layout::COLOR_ATTACHMENT_OPTIMAL,
            Access::Read if self.is_depth() => Layout::READ_ONLY_OPTIMAL,
            Access::Read => Layout::SHADER_READ_ONLY_OPTIMAL,
            Access::CopiedInto => Layout::TRANSFER_DST_OPTIMAL,
            Access::CopiedFrom => Layout::TRANSFER_SRC_OPTIMAL,
            Access::Shown => Layout::PRESENT_SRC_KHR,
        }
    }
}

/// The barrier of an image.
pub(super) fn of_image(barrier: &Barrier<Image>) -> vk::ImageMemoryBarrier2<'static> {
    // An image never used waits for nothing: what had its memory before is destroyed, so that the GPU had
    // finished with it. One just lent by a window waits for the window, whatever it held.
    let image = barrier.image;
    let last = barrier.before.or(image.is_lent().then_some(Access::Shown));
    let nothing = (vk::PipelineStageFlags2::NONE, vk::AccessFlags2::NONE);
    let (before, written) = last.map_or(nothing, meaning);
    let (after, reached) = meaning(barrier.after);
    let kept = last.filter(|_| barrier.keeps);
    vk::ImageMemoryBarrier2::default()
        .image(image.raw)
        .subresource_range(image.whole())
        .src_stage_mask(before)
        .src_access_mask(written)
        .dst_stage_mask(after)
        .dst_access_mask(reached)
        .old_layout(kept.map_or(vk::ImageLayout::UNDEFINED, |last| image.layout(last)))
        .new_layout(image.layout(barrier.after))
        // One queue: nothing changes hands.
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
}

/// The barrier of all buffers at once.
fn of_buffers((before, after): (Access, Access)) -> vk::MemoryBarrier2<'static> {
    let ((before, written), (after, reached)) = (meaning(before), meaning(after));
    vk::MemoryBarrier2::default()
        .src_stage_mask(before)
        .src_access_mask(written)
        .dst_stage_mask(after)
        .dst_access_mask(reached)
}

impl Device {
    /// Records `images`, and `buffers` if there is one, as one barrier, in `into`, outside of any pass.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn barrier(
        &self,
        into: vk::CommandBuffer,
        images: &[Barrier<Image>],
        buffers: Option<(Access, Access)>,
    ) {
        if images.is_empty() && buffers.is_none() {
            return;
        }
        let images: Vec<_> = images.iter().map(of_image).collect();
        let buffers: Vec<_> = buffers.into_iter().map(of_buffers).collect();
        let info = vk::DependencyInfo::default()
            .image_memory_barriers(&images)
            .memory_barriers(&buffers);
        // SAFETY: `into` is being recorded, by this thread alone, outside of a pass; the images live until
        // its submission ends, and are in the layouts named, which `States` follows.
        unsafe { self.raw.cmd_pipeline_barrier2(into, &info) };
    }

    /// Records `command`, one of those that come before a submission's passes, in `into`.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn command(&self, into: vk::CommandBuffer, command: &Command<Vulkan>) {
        match command {
            Command::Barrier { images, buffers } => self.barrier(into, images, *buffers),
            // From its start: NVIDIA's driver fills the wrong bytes when a fill of over 4,096 starts off a
            // multiple of 16 (wgpu-hal 30.0.2, `Workarounds` of `vulkan/mod.rs`).
            // SAFETY: `into` is being recorded, outside of a pass, and the buffer, of a multiple of 4
            // bytes, was made to be copied into.
            Command::ZeroBuffer(buffer) => unsafe {
                self.raw
                    .cmd_fill_buffer(into, *buffer, 0, vk::WHOLE_SIZE, 0);
            },
            Command::ZeroImage(image, Access::Drawn) => {
                // A pass that clears it to zeros, colors and depths alike, and draws nothing.
                self.begin_drawing(into, &super::commands::Drawn::zeroed(*image));
                // SAFETY: the pass begun just above.
                unsafe { self.raw.cmd_end_rendering(into) };
            }
            Command::Copy(Copied::Range {
                from,
                start,
                to,
                offset,
                size,
            }) => {
                let regions = [vk::BufferCopy::default()
                    .src_offset(*start)
                    .dst_offset(*offset)
                    .size(*size)];
                // SAFETY: as above; the ranges are within the buffers, which are two.
                unsafe { self.raw.cmd_copy_buffer(into, *from, *to, &regions) };
            }
            Command::ZeroImage(texture, _) => self.clear_texture(into, texture),
            Command::Copy(Copied::Band { from, band, to }) => self.copy_band(into, *from, band, to),
        }
    }
}
