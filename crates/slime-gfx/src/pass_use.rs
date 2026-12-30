//! What a pass declares that it uses, and the check of what its bind groups hold against it.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::depth_target::DepthTarget;
use crate::gpu::GpuId;
use crate::render_target::RenderTarget;

/// An image that a pass uses besides those it draws into, and how it uses it: one entry of
/// [`RenderPassDescriptor::uses`](crate::RenderPassDescriptor::uses) or
/// [`DepthPassDescriptor::uses`](crate::DepthPassDescriptor::uses).
///
/// A pass declares every render target and depth target that the bind groups it binds hold, whether
/// its shaders read them or not, and whether an earlier pass drew into them or not: the GPU must
/// have finished drawing them, and hold them in the form that shaders read, before the pass starts.
/// The other resources need no declaration: a pass only reads them, and nothing draws into them.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum PassUse<'a> {
    /// A render target that a bind group holds
    /// ([`BindingResource::RenderTarget`](crate::BindingResource::RenderTarget)), for shaders to
    /// read, through a sampler or texel by texel.
    SampledTarget(&'a RenderTarget),
    /// A depth target that a bind group holds
    /// ([`BindingResource::DepthTarget`](crate::BindingResource::DepthTarget)), for shaders to read,
    /// compared through a sampler or texel by texel.
    SampledDepth(&'a DepthTarget),
}

impl PassUse<'_> {
    /// The identity of the image.
    pub(crate) fn image(&self) -> ImageId {
        match self {
            Self::SampledTarget(target) => target.id,
            Self::SampledDepth(depth) => depth.id,
        }
    }

    /// Checks that the image belongs to the device `gpu`, as [`GpuId::owns`] says.
    #[track_caller]
    pub(crate) fn owned_by(&self, gpu: GpuId) {
        match self {
            Self::SampledTarget(target) => gpu.owns(target.gpu, "a render target"),
            Self::SampledDepth(depth) => gpu.owns(depth.gpu, "a depth target"),
        }
    }
}

/// The identity of an image that passes draw into, which its clones share and no other image of the
/// process has had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ImageId(u64);

impl ImageId {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// The images that passes draw into, among what a bind group holds: what a pass that binds it
/// declares.
#[derive(Debug)]
pub(crate) struct HeldImages {
    /// The label of the group.
    pub(crate) group: String,
    /// Each image, with its label.
    pub(crate) images: Vec<(ImageId, String)>,
}

impl HeldImages {
    /// Checks that `uses`, what the pass named `pass` declares, has each of these images.
    ///
    /// # Panics
    ///
    /// If one is missing: a bug of the caller, which could read an image still being drawn.
    #[track_caller]
    pub(crate) fn declared_in(&self, uses: &[PassUse<'_>], pass: &str) {
        for (image, label) in &self.images {
            assert!(
                uses.iter().any(|declared| declared.image() == *image),
                "the pass `{pass}` binds the group `{}`, which holds `{label}`, but does not declare \
                 that it uses `{label}`",
                self.group
            );
        }
    }
}
