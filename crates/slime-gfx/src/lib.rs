#![doc = include_str!("../README.md")]

mod backed;
mod bind_group;
mod bindings;
mod bound;
mod buffer;
mod choice;
mod depth_target;
#[cfg(feature = "wgpu")]
mod door;
mod error;
mod float16;
mod gpu;
mod image;
mod index_buffer;
#[cfg(feature = "uwui")]
mod interface;
mod native;
mod pass;
mod pass_use;
mod pipeline;
mod pipeline_facts;
mod queue;
mod readback;
mod render_target;
mod sampler;
mod shader;
mod shader_interface;
mod staged;
mod storage_buffer;
mod surface;
mod texture;
mod timer;
mod uniform_buffer;
mod upload;
mod vertex_buffer;

pub use bind_group::{
    BindGroup, BindGroupEntry, BindGroupLayout, BindGroupLayoutEntry, BindingResource, BindingType,
    ShaderStages,
};
#[doc(hidden)]
pub use choice::GpuBackend;
pub use depth_target::DepthTarget;
#[cfg(feature = "wgpu")]
pub use door::{EngineObjects, WgpuLoan};
pub use error::GfxError;
pub use float16::f32_to_f16;
pub use gpu::{Gpu, GpuId, LossKind, MEMORY_BUDGET_ENV_VAR};
pub use image::{FloatImage, Image};
pub use index_buffer::IndexBuffer;
#[cfg(feature = "uwui")]
pub use interface::{InterfaceImage, InterfacePainter};
pub use pass::{ColorTarget, Commands, DepthPassDescriptor, RenderPass, RenderPassDescriptor};
pub use pass_use::PassUse;
pub use pipeline::{
    Blend, CullMode, DepthBias, DepthCompare, DepthState, FragmentState, RenderPipeline,
    RenderPipelineDescriptor, VertexAttribute, VertexFormat, VertexLayout,
};
pub use readback::Readback;
pub use render_target::{MULTISAMPLE_COUNT, RenderTarget, TextureFormat};
pub use sampler::{AddressMode, ComparisonSampler, Filter, Sampler, SamplerDescriptor};
pub use shader::ShaderModule;
/// A shader compiled ahead, which [`Gpu::create_shader_module`] takes, and the bytes of one kept beside
/// its source.
pub use slime_shader::{ShaderPackage, compiled_shader};
pub use storage_buffer::StorageBuffer;
pub use surface::{PresentMode, Surface, SurfaceFrame};
pub use texture::Texture;
pub use timer::GpuTimer;
pub use uniform_buffer::UniformBuffer;
pub use upload::{UploadRank, UploadTarget, Uploader};
pub use vertex_buffer::VertexBuffer;
/// wgpu itself, in whose types the door lends the device ([`Gpu::with_wgpu`]): whoever goes through
/// the door names them by this, and depends on wgpu no other way.
#[cfg(feature = "wgpu")]
#[doc(no_inline)]
pub use wgpu;

/// Which types may cross threads (`docs/rules/engine/threads.md`): checked when the tests are
/// compiled, so that a field added later cannot take it away unnoticed.
#[cfg(test)]
mod threads {
    use super::*;

    fn send_and_sync<T: Send + Sync>() {}
    fn send<T: Send>() {}

    #[test]
    fn the_gpu_and_its_objects_can_be_shared_between_threads() {
        send_and_sync::<Gpu>();
        send_and_sync::<GpuId>();
        send_and_sync::<Surface>();
        send_and_sync::<SurfaceFrame>();
        send_and_sync::<RenderTarget>();
        send_and_sync::<DepthTarget>();
        send_and_sync::<Texture>();
        send_and_sync::<Sampler>();
        send_and_sync::<ComparisonSampler>();
        send_and_sync::<VertexBuffer>();
        send_and_sync::<IndexBuffer>();
        send_and_sync::<UniformBuffer>();
        send_and_sync::<StorageBuffer>();
        send_and_sync::<Uploader>();
        send_and_sync::<BindGroupLayout>();
        send_and_sync::<BindGroup>();
        send_and_sync::<ShaderModule>();
        send_and_sync::<RenderPipeline>();
        send_and_sync::<Image>();
        send_and_sync::<FloatImage>();
        send_and_sync::<GfxError>();
        #[cfg(feature = "uwui")]
        send_and_sync::<InterfacePainter>();
        // A timer reads its times back through a cell: it moves between threads, but one thread
        // uses it at a time.
        send::<GpuTimer>();
        // A readback keeps what wgpu said of its copy in a cell.
        send::<Readback>();
    }
}
