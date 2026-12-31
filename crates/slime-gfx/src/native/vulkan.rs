//! The engine's own Vulkan (`docs/rules/engine/gpu-backends.md`): what it draws so far, a pass of the
//! scene's depths and one that reads them back, is in `docs/plan/n.md`.
//!
//! Each use of an object is checked before it comes here, by this crate's public functions: no call of
//! Vulkan's is given what it could not take. What the GPU still uses is told by
//! [`Submissions`](super::submissions::Submissions): every object is a [`Held`], which goes through it
//! when it is dropped.

mod adapter;
mod barriers;
mod commands;
mod descriptors;
mod device;
mod instance;
mod memory;
mod pipeline;
mod readback;
mod timer;

#[cfg(all(test, not(windows)))]
mod tests;

use std::sync::Arc;

use ash::vk;

use super::Handles;
use super::memory::Allocation;

pub(crate) use commands::{Commands, Drawn, Pass};
pub(crate) use descriptors::{Group, GroupLayout, Resource};
pub(crate) use device::Device;
pub(crate) use pipeline::{Pipeline, Shader};
pub(crate) use readback::Reading;
pub(crate) use timer::{Pair, Queries};

pub(crate) use super::submissions::{Lost, Number};

/// The names that Vulkan gives things.
#[derive(Debug)]
pub(crate) enum Vulkan {}

impl Handles for Vulkan {
    type Image = Image;
    type Buffer = vk::Buffer;
    type Object = Object;
}

/// An image, with what a command needs to know of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Image {
    raw: vk::Image,
    view: vk::ImageView,
    /// Whether it holds depths, or colors.
    depth: bool,
    /// Whether its colors are integers.
    integers: bool,
    width: u32,
    height: u32,
}

/// What is destroyed once the GPU has finished with it.
#[derive(Debug)]
pub(crate) enum Object {
    Buffer(vk::Buffer, Allocation<memory::Block>),
    Image(Image, Allocation<memory::Block>),
    GroupLayout(vk::DescriptorSetLayout),
    Group(descriptors::Place),
    Pipeline(vk::Pipeline, vk::PipelineLayout),
    Queries(vk::QueryPool),
}

/// The memory that the driver keeps for an object that has none of its own, by a rough guess, in bytes.
const KEPT_BY_THE_DRIVER: u64 = 1024;

/// An object and its device, which destroys it once this is dropped and the GPU has finished with it.
#[derive(Debug)]
struct Held {
    device: Arc<Device>,
    /// There until the drop.
    object: Option<Object>,
    size: u64,
    /// The image that it is, if it is one, whose state is followed until it is destroyed.
    image: Option<Image>,
}

impl Held {
    /// Holds `object`, of `size` bytes, the image `image` if it is one.
    fn new(device: &Arc<Device>, object: Object, size: u64, image: Option<Image>) -> Self {
        Self {
            device: Arc::clone(device),
            object: Some(object),
            size,
            image,
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(object) = self.object.take() {
            let submissions = &self.device.submissions;
            submissions.drop_later(object, self.size, self.image);
        }
    }
}

/// A buffer.
#[derive(Debug)]
pub(crate) struct Buffer {
    raw: vk::Buffer,
    size: u64,
    /// Where the processor sees its memory, if it does.
    seen: Option<memory::Seen>,
    _held: Held,
}

/// An image that passes draw into.
#[derive(Debug)]
pub(crate) struct Target {
    pub(crate) image: Image,
    _held: Held,
}
