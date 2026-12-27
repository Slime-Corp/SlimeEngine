//! The images that the renderer makes for its shader to read, and the barriers that put them in their
//! layouts.

use std::sync::Arc;

use ash::vk;

use super::device::{Device, Near, Owned, refused};
use crate::error::Error;

/// The layout and the accesses of an image between two commands that use it.
pub(super) type Use = (vk::ImageLayout, vk::AccessFlags);

/// An image just made, or whose content is of no use anymore: its texels are not kept.
pub(super) const NOTHING: Use = (vk::ImageLayout::UNDEFINED, vk::AccessFlags::empty());
/// Read by the canvas's fragment shader.
pub(super) const READ: Use = (
    vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    vk::AccessFlags::SHADER_READ,
);
/// Copied into.
pub(super) const WRITTEN: Use = (
    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
    vk::AccessFlags::TRANSFER_WRITE,
);

/// An image of the renderer's own, of one level, which its shader reads, and its memory.
pub(super) struct Image {
    // Before the image that it names.
    view: Owned<vk::ImageView>,
    image: Owned<vk::Image>,
    _memory: Owned<vk::DeviceMemory>,
}

impl Image {
    /// An image named `label`, of `side` × `side` texels of `format`, one that every device samples
    /// and filters, read by the shader and used as `usage` says besides. It holds nothing yet, in no
    /// layout.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold it, or what else the driver answers.
    pub(super) fn new(
        device: &Arc<Device>,
        label: &str,
        side: u32,
        format: vk::Format,
        usage: vk::ImageUsageFlags,
    ) -> Result<Self, Error> {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: side,
                height: side,
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::SAMPLED | usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED);
        // SAFETY: the device is live, every one samples that format, and the image goes to its owner
        // alone.
        let (image, needs) = unsafe {
            let made = device.functions().create_image(&info, None);
            let image = device.own(label, made, ash::Device::destroy_image)?;
            let needs = device
                .functions()
                .get_image_memory_requirements(image.get());
            (image, needs)
        };
        let memory = device.allocate(label, needs, vk::MemoryPropertyFlags::empty(), Near::Gpu)?;
        // SAFETY: the memory is of a type and a size that the image asks for, bound to nothing yet.
        unsafe {
            device
                .functions()
                .bind_image_memory(image.get(), memory.get(), 0)
        }
        .map_err(|result| refused(label, result))?;
        let info = vk::ImageViewCreateInfo::default()
            .image(image.get())
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(whole_image());
        // SAFETY: the device and the image, bound to its memory, are live, and the view goes to its
        // owner alone.
        let view = unsafe {
            let made = device.functions().create_image_view(&info, None);
            device.own(label, made, ash::Device::destroy_image_view)?
        };
        Ok(Self {
            view,
            image,
            _memory: memory,
        })
    }

    /// The image, live as long as this.
    pub(super) fn get(&self) -> vk::Image {
        self.image.get()
    }

    /// The view of the whole of it, live as long as this.
    pub(super) fn view(&self) -> vk::ImageView {
        self.view.get()
    }
}

/// What makes the whole of `image` ready for `next`, after its use as `last`: a barrier between the
/// stages of the two.
pub(super) fn barrier(
    image: vk::Image,
    (last_layout, last_access): Use,
    (next_layout, next_access): Use,
) -> vk::ImageMemoryBarrier<'static> {
    vk::ImageMemoryBarrier::default()
        .src_access_mask(last_access)
        .dst_access_mask(next_access)
        .old_layout(last_layout)
        .new_layout(next_layout)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(whole_image())
}

/// The first level and layer of an image of colors.
pub(super) fn whole_image() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange {
        aspect_mask: vk::ImageAspectFlags::COLOR,
        base_mip_level: 0,
        level_count: 1,
        base_array_layer: 0,
        layer_count: 1,
    }
}
