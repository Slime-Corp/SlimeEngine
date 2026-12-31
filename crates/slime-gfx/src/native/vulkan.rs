//! The engine's own Vulkan (`docs/rules/engine/gpu-backends.md`): what it does so far is in
//! `docs/plan/n.md`.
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
mod fault;
mod images;
mod instance;
#[cfg(feature = "uwui")]
mod interface;
mod memory;
mod pipeline;
mod readback;
mod samplers;
mod timer;
mod window;

#[cfg(all(test, not(windows)))]
mod tests;

use std::sync::Arc;

use ash::vk;

use super::Handles;
use super::memory::Allocation;
use super::states::{Access, Use};
use crate::render_target::{MULTISAMPLE_COUNT, TextureFormat};

pub(crate) use commands::{Color, Commands, Drawn, Pass};
pub(crate) use descriptors::{Group, GroupLayout, Resource};
pub(crate) use device::{Device, Opened, Opening};
#[cfg(feature = "uwui")]
pub(crate) use interface::{Painter, Picture, target_format};
pub(crate) use memory::Staging;
pub(crate) use pipeline::{Pipeline, Shader};
pub(crate) use readback::Reading;
pub(crate) use samplers::{Sampler, Sampling};
pub(crate) use timer::{Pair, Queries};
pub(crate) use window::{Frame, Window};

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
    /// How its colors are laid out, or none if it holds depths.
    color: Option<TextureFormat>,
    width: u32,
    height: u32,
    /// Each level is half the size of the one before.
    levels: u32,
    /// The images of each level: 1, or the 6 of a cube.
    layers: u32,
    /// Whether each pixel has [`MULTISAMPLE_COUNT`] samples, or one.
    multisampled: bool,
    /// The number of the loan by which it is a window's, for a frame: 0 for the engine's own images. A window
    /// lends the same image again and again, and each loan is another image.
    loan: u64,
}

impl Image {
    /// Whether it is a window's.
    fn is_lent(&self) -> bool {
        self.loan != 0
    }

    /// Its use by the window that shows it, which is that of what it holds.
    fn shown(self) -> Use<Self> {
        Use {
            image: self,
            access: Access::Shown,
            replaces: false,
        }
    }
}

/// One level of one image, of nothing yet.
impl Default for Image {
    fn default() -> Self {
        Self {
            raw: vk::Image::null(),
            view: vk::ImageView::null(),
            color: None,
            width: 0,
            height: 0,
            levels: 1,
            layers: 1,
            multisampled: false,
            loan: 0,
        }
    }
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
    #[cfg(feature = "uwui")]
    Interface(interface::Renderer),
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
    /// Whether it can be copied: a window's image may not be.
    pub(crate) is_copied: bool,
    /// None for the image of a window, which takes it back.
    _held: Option<Held>,
}

impl Target {
    /// Whether shaders read it, which they do not the image of a window.
    pub(crate) fn is_sampled(&self) -> bool {
        !self.image.is_lent()
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.image.width, self.image.height)
    }

    pub(crate) fn is_multisampled(&self) -> bool {
        self.image.multisampled
    }
}

/// The samples of each pixel, in Vulkan's words, whose bits are the counts themselves.
fn samples(multisampled: bool) -> vk::SampleCountFlags {
    vk::SampleCountFlags::from_raw(if multisampled { MULTISAMPLE_COUNT } else { 1 })
}

/// An image that copies fill, and that shaders read.
#[derive(Debug)]
pub(crate) struct Texture {
    image: Image,
    held: Held,
}
