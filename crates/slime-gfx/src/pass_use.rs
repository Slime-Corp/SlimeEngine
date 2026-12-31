//! What a pass declares that it uses.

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

    /// Checks that the image belongs to the device `gpu`, as [`GpuId::owns`] says, and that shaders
    /// can read it.
    ///
    /// # Panics
    ///
    /// If not: the image of a window is only drawn into.
    #[track_caller]
    pub(crate) fn check(&self, gpu: GpuId) {
        match self {
            Self::SampledTarget(target) => {
                gpu.owns(target.gpu, "a render target");
                assert!(
                    target.sampled(),
                    "`{}`, the image of a window, is declared as sampled, but no shader reads it",
                    target.label()
                );
            }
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
