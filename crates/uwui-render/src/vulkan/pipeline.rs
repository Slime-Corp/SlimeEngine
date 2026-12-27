//! What the canvas draws with, made once for a renderer: the layouts of what its shader reads, its
//! passes and its pipelines.

use std::sync::Arc;

use ash::vk;

use super::device::{Device, Owned, refused};
use crate::error::Error;

/// The stages of `canvas.wgsl`, as `build.rs` turned them into SPIR-V.
const VERTEX: &[u32] = &include!(concat!(env!("OUT_DIR"), "/canvas.vert.rs"));
const FRAGMENT: &[u32] = &include!(concat!(env!("OUT_DIR"), "/canvas.frag.rs"));

/// What the shader reads, by the groups and bindings that `canvas.wgsl` gives it.
pub(super) struct Layouts {
    /// Group 0: the frame's values, then the store.
    pub(super) frame: Owned<vk::DescriptorSetLayout>,
    /// Group 1: an image, then the sampler, which the layout holds itself.
    pub(super) image: Owned<vk::DescriptorSetLayout>,
    pub(super) pipeline: Owned<vk::PipelineLayout>,
    /// Read by every set of `image`, and so dropped after it.
    _sampler: Owned<vk::Sampler>,
}

impl Layouts {
    pub(super) fn new(device: &Arc<Device>) -> Result<Self, Error> {
        let label = "canvas layout";
        // Level 0 alone: the shader reads an image's own texels, filtered between them.
        let sampler = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE);
        // SAFETY: the device is live, the description asks for no feature, and the sampler goes to
        // its owner alone.
        let sampler = unsafe {
            let made = device.functions().create_sampler(&sampler, None);
            device.own("canvas sampler", made, ash::Device::destroy_sampler)?
        };
        let set = |bindings: &[vk::DescriptorSetLayoutBinding<'_>]| {
            let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(bindings);
            // SAFETY: the device is live, the bindings' samplers too, and the layout goes to its
            // owner alone.
            unsafe {
                let made = device.functions().create_descriptor_set_layout(&info, None);
                device.own(label, made, ash::Device::destroy_descriptor_set_layout)
            }
        };
        let both = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
        let binding = |index, kind, stages| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(index)
                .descriptor_type(kind)
                .descriptor_count(1)
                .stage_flags(stages)
        };
        let frame = set(&[
            binding(0, vk::DescriptorType::UNIFORM_BUFFER, both),
            binding(1, vk::DescriptorType::STORAGE_BUFFER, both),
        ])?;
        let fragment = vk::ShaderStageFlags::FRAGMENT;
        let image = set(&[
            binding(0, vk::DescriptorType::SAMPLED_IMAGE, fragment),
            binding(1, vk::DescriptorType::SAMPLER, fragment).immutable_samplers(&[sampler.get()]),
        ])?;
        let sets = [frame.get(), image.get()];
        let info = vk::PipelineLayoutCreateInfo::default().set_layouts(&sets);
        // SAFETY: the device and the two layouts are live, and the layout made goes to its owner
        // alone.
        let pipeline = unsafe {
            let made = device.functions().create_pipeline_layout(&info, None);
            device.own(label, made, ash::Device::destroy_pipeline_layout)?
        };
        Ok(Self {
            frame,
            image,
            pipeline,
            _sampler: sampler,
        })
    }
}

/// The canvas's pass over a target, in its two forms, which one pipeline draws in alike.
pub(super) struct Passes {
    /// Over what the target holds.
    pub(super) keep: Owned<vk::RenderPass>,
    /// Over a color that the target is cleared with first.
    pub(super) clear: Owned<vk::RenderPass>,
}

impl Passes {
    /// The passes over targets of `format`.
    pub(super) fn new(device: &Arc<Device>, format: vk::Format) -> Result<Self, Error> {
        Ok(Self {
            keep: pass(device, format, vk::AttachmentLoadOp::LOAD)?,
            clear: pass(device, format, vk::AttachmentLoadOp::CLEAR)?,
        })
    }
}

/// A pass over a target of `format`, whose colors `load` keeps or clears. The target is in the
/// layout of a target before it and after it, and the pass waits for what earlier passes of the
/// queue wrote into it.
fn pass(
    device: &Arc<Device>,
    format: vk::Format,
    load: vk::AttachmentLoadOp,
) -> Result<Owned<vk::RenderPass>, Error> {
    let layout = vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL;
    let attachments = [vk::AttachmentDescription::default()
        .format(format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(load)
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(layout)
        .final_layout(layout)];
    let colors = [vk::AttachmentReference {
        attachment: 0,
        layout,
    }];
    let subpasses = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&colors)];
    let output = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
    let written = vk::AccessFlags::COLOR_ATTACHMENT_WRITE;
    let dependencies = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(output)
        .src_access_mask(written)
        .dst_stage_mask(output)
        .dst_access_mask(written | vk::AccessFlags::COLOR_ATTACHMENT_READ)];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpasses)
        .dependencies(&dependencies);
    // SAFETY: the device is live, the description names its one attachment and its one subpass by
    // their indices, and the pass goes to its owner alone.
    unsafe {
        let made = device.functions().create_render_pass(&info, None);
        device.own("canvas pass", made, ash::Device::destroy_render_pass)
    }
}

/// A pipeline of the canvas in the passes `passes`: its items lie over the target, or replace what
/// it holds where `replacing`.
///
/// # Errors
///
/// [`Error::Pipeline`] if the driver refuses its shader or itself, [`Error::OutOfMemory`] or
/// [`Error::DeviceLost`] if that is why.
pub(super) fn pipeline(
    device: &Arc<Device>,
    layouts: &Layouts,
    passes: &Passes,
    replacing: bool,
) -> Result<Owned<vk::Pipeline>, Error> {
    let label = if replacing {
        "canvas replacing"
    } else {
        "canvas"
    };
    let refused = |result| match refused(label, result) {
        Error::Refused { label, message } => Error::Pipeline { label, message },
        error => error,
    };
    let module = |words: &[u32]| {
        let info = vk::ShaderModuleCreateInfo::default().code(words);
        // SAFETY: the device is live, the words are SPIR-V 1.3, which Vulkan 1.1 reads, validated
        // and written by naga as the crate was built, and the module goes to its owner alone.
        unsafe {
            let made = device.functions().create_shader_module(&info, None);
            let made = made.map_err(refused)?;
            device.own(label, Ok(made), ash::Device::destroy_shader_module)
        }
    };
    let (vertex, fragment) = (module(VERTEX)?, module(FRAGMENT)?);
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vertex.get())
            .name(c"vs_main"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(fragment.get())
            .name(c"fs_main"),
    ];
    // The shader places its vertices from their index alone.
    let vertices = vk::PipelineVertexInputStateCreateInfo::default();
    let triangles = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    // The target's size and the area drawn are given as a draw is recorded.
    let viewport = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let given = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let given = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&given);
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .line_width(1.0);
    let samples = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let mut written = vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA);
    if !replacing {
        // Colors come multiplied by their alpha.
        let (over, under) = (vk::BlendFactor::ONE, vk::BlendFactor::ONE_MINUS_SRC_ALPHA);
        written = written
            .blend_enable(true)
            .color_blend_op(vk::BlendOp::ADD)
            .src_color_blend_factor(over)
            .dst_color_blend_factor(under)
            .alpha_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(over)
            .dst_alpha_blend_factor(under);
    }
    let written = [written];
    let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&written);
    let info = [vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertices)
        .input_assembly_state(&triangles)
        .viewport_state(&viewport)
        .rasterization_state(&raster)
        .multisample_state(&samples)
        .color_blend_state(&blend)
        .dynamic_state(&given)
        .layout(layouts.pipeline.get())
        // The two passes load the target's colors alone in two ways: a pipeline of one draws in
        // the other.
        .render_pass(passes.keep.get())];
    // SAFETY: the device, the modules, the layout and the pass are live; the shader reads what the
    // layout holds, by the same groups and bindings, and writes the pass's one color; the state
    // asks for no feature. The pipeline goes to its owner alone; with an error, none was made.
    unsafe {
        let made =
            device
                .functions()
                .create_graphics_pipelines(vk::PipelineCache::null(), &info, None);
        let made = made.map_err(|(_, result)| refused(result))?;
        device.own(label, Ok(made[0]), ash::Device::destroy_pipeline)
    }
}
