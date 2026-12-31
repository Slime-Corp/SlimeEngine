//! Shaders and pipelines.

use std::sync::Arc;

use ash::vk;
use slime_shader::{Code, ShaderPackage};

use super::device::{DEPTH_FORMAT, Device, c_string};
use super::{GroupLayout, Held, KEPT_BY_THE_DRIVER, Object, samples};
use crate::bound::MOST_GROUPS;
use crate::native::Failure;
use crate::pipeline::{
    Blend, CullMode, DepthCompare, DepthState, RenderPipelineDescriptor, VertexFormat, VertexLayout,
};
use crate::render_target::TextureFormat;

/// The code of a shader: a module of SPIR-V for each entry point, by its name. Vulkan makes its own
/// modules of it as a pipeline is made, and needs them no longer.
///
/// One entry point for each module is what every driver reads well: wgpu-hal always cuts them so (30.0.2,
/// `SEPARATE_ENTRY_POINTS` of `vulkan/mod.rs`).
#[derive(Debug)]
pub(crate) struct Shader {
    modules: Vec<(String, Vec<u32>)>,
}

impl Shader {
    /// The code of `package`.
    ///
    /// # Errors
    ///
    /// Why there is none, if it was not compiled for Vulkan.
    pub(crate) fn new(package: &ShaderPackage) -> Result<Self, String> {
        let Code::SpirV(modules) = &package.code else {
            return Err("it was not compiled for Vulkan".to_owned());
        };
        let names = package.entry_points.iter().map(|entry| entry.name.clone());
        Ok(Self {
            modules: names.zip(modules.iter().cloned()).collect(),
        })
    }

    fn module(&self, entry_point: &str) -> &[u32] {
        let mut modules = self.modules.iter();
        let found = modules.find(|(name, _)| name == entry_point);
        let (_, code) = found.expect("the caller checked that the shader has the entry point");
        code
    }
}

/// A pipeline.
#[derive(Debug)]
pub(crate) struct Pipeline {
    pub(super) raw: vk::Pipeline,
    pub(super) layout: vk::PipelineLayout,
    /// The layouts of the groups that it reads, by their numbers, then nulls.
    pub(super) set_layouts: [vk::DescriptorSetLayout; MOST_GROUPS],
    /// Whether each of those has bindings: a group is bound there alone.
    pub(super) reads: [bool; MOST_GROUPS],
    _held: Held,
    /// Alive, so that no other layout takes the name of one, by which a pass tells them apart.
    _layouts: Vec<Arc<GroupLayout>>,
}

/// The format of a render target, in Vulkan's words.
pub(super) fn format(format: TextureFormat) -> vk::Format {
    match format {
        TextureFormat::Rgba8UnormSrgb => vk::Format::R8G8B8A8_SRGB,
        TextureFormat::Bgra8UnormSrgb => vk::Format::B8G8R8A8_SRGB,
        TextureFormat::Bgra8Unorm => vk::Format::B8G8R8A8_UNORM,
        TextureFormat::Rgba8Unorm => vk::Format::R8G8B8A8_UNORM,
        TextureFormat::R8Unorm => vk::Format::R8_UNORM,
        TextureFormat::Rgba16Float => vk::Format::R16G16B16A16_SFLOAT,
        TextureFormat::Bc7RgbaUnormSrgb => vk::Format::BC7_SRGB_BLOCK,
        TextureFormat::Bc7RgbaUnorm => vk::Format::BC7_UNORM_BLOCK,
        TextureFormat::Bc5RgUnorm => vk::Format::BC5_UNORM_BLOCK,
        TextureFormat::Rg32Uint => vk::Format::R32G32_UINT,
    }
}

/// The formats by which a target of the format `target` is seen: its own, then the same without its sRGB
/// encoding, if it has one, by which uwui's canvas blends.
pub(super) fn seen_as(target: TextureFormat) -> Vec<vk::Format> {
    let seen = [Some(target), target.without_srgb()];
    seen.into_iter().flatten().map(format).collect()
}

impl Device {
    /// Makes the pipeline that `descriptor` describes, of objects of this device, which the caller checked:
    /// its shaders fit together, and with its layouts and its targets.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(crate) fn create_pipeline(
        self: &Arc<Self>,
        descriptor: &RenderPipelineDescriptor<'_>,
    ) -> Result<Pipeline, Failure> {
        let failed = |error| self.refused("creating a pipeline", error);
        let layouts: Vec<Arc<GroupLayout>> = (descriptor.bind_group_layouts.iter())
            .map(|layout| Arc::clone(layout.layout.own()))
            .collect();
        let mut set_layouts = [vk::DescriptorSetLayout::null(); MOST_GROUPS];
        let mut reads = [false; MOST_GROUPS];
        for (index, layout) in layouts.iter().enumerate() {
            set_layouts[index] = layout.raw;
            reads[index] = !layout.is_empty();
        }
        let info =
            vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts[..layouts.len()]);
        // SAFETY: the layouts are the device's, and no more than it takes.
        let layout = unsafe { self.raw.create_pipeline_layout(&info, None) }.map_err(failed)?;

        let shader = descriptor.shader.module.own();
        let vertex = (vk::ShaderStageFlags::VERTEX, descriptor.vertex_entry_point);
        let fragment = (descriptor.fragment)
            .map(|fragment| (vk::ShaderStageFlags::FRAGMENT, fragment.entry_point));
        let entry_points: Vec<_> = [Some(vertex), fragment].into_iter().flatten().collect();
        let mut modules = Vec::with_capacity(entry_points.len());
        let mut made = Ok(vk::Pipeline::null());
        for (_, entry_point) in &entry_points {
            let info = vk::ShaderModuleCreateInfo::default().code(shader.module(entry_point));
            // SAFETY: the code is that of a package of the engine's compiler, which Khronos's validator
            // accepts, and asks for nothing that the device lacks.
            match unsafe { self.raw.create_shader_module(&info, None) } {
                Ok(module) => modules.push(module),
                Err(error) => {
                    made = Err(error);
                    break;
                }
            }
        }
        if made.is_ok() {
            made = self.assemble(descriptor, layout, &entry_points, &modules);
        }
        for module in modules {
            // SAFETY: the pipeline, made or not, does not keep it.
            unsafe { self.raw.destroy_shader_module(module, None) };
        }
        let raw = made.map_err(|error| {
            // SAFETY: nothing was made of it.
            unsafe { self.raw.destroy_pipeline_layout(layout, None) };
            failed(error)
        })?;
        self.name(raw, descriptor.label);
        self.name(layout, descriptor.label);
        Ok(Pipeline {
            raw,
            layout,
            set_layouts,
            reads,
            _held: Held::new(
                self,
                Object::Pipeline(raw, layout),
                KEPT_BY_THE_DRIVER,
                None,
            ),
            _layouts: layouts,
        })
    }

    /// Makes the pipeline of `entry_points`, whose code `modules` hold in the same order.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn assemble(
        &self,
        descriptor: &RenderPipelineDescriptor<'_>,
        layout: vk::PipelineLayout,
        entry_points: &[(vk::ShaderStageFlags, &str)],
        modules: &[vk::ShaderModule],
    ) -> Result<vk::Pipeline, vk::Result> {
        let names: Vec<_> = entry_points
            .iter()
            .map(|(_, name)| c_string(name))
            .collect();
        let stages: Vec<_> = (entry_points.iter().zip(modules).zip(&names))
            .map(|(((stage, _), module), name)| {
                vk::PipelineShaderStageCreateInfo::default()
                    .stage(*stage)
                    .module(*module)
                    .name(name)
            })
            .collect();
        let (bindings, attributes) = vertices(descriptor.vertex_layout.as_ref());
        let vertices = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&bindings)
            .vertex_attribute_descriptions(&attributes);
        let triangles = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        let viewport = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let samples = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(samples(descriptor.multisampled));
        let color = descriptor
            .fragment
            .and_then(|fragment| Some((fragment.target_format?, fragment.blend)));
        let written = color.map(|(_, blend)| written(blend));
        let blend =
            vk::PipelineColorBlendStateCreateInfo::default().attachments(written.as_slice());
        let dynamic = vk::PipelineDynamicStateCreateInfo::default()
            .dynamic_states(&[vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR]);
        let (rasterization, depth) = (rasterization(descriptor), depth(descriptor.depth));
        let color = color.map(|(color, _)| format(color));
        let mut targets =
            vk::PipelineRenderingCreateInfo::default().color_attachment_formats(color.as_slice());
        if descriptor.depth.is_some() {
            targets = targets.depth_attachment_format(DEPTH_FORMAT);
        }
        let info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertices)
            .input_assembly_state(&triangles)
            .viewport_state(&viewport)
            .rasterization_state(&rasterization)
            .multisample_state(&samples)
            .depth_stencil_state(&depth)
            .color_blend_state(&blend)
            .dynamic_state(&dynamic)
            .layout(layout)
            .push_next(&mut targets);
        // SAFETY: all that `info` points to lives until the call returns; the shaders, the layout and the
        // targets fit together, as the caller checked.
        let made = unsafe {
            self.raw
                .create_graphics_pipelines(vk::PipelineCache::null(), &[info], None)
        };
        // One was asked: on an error, there is none.
        made.map(|pipelines| pipelines[0])
            .map_err(|(_, error)| error)
    }
}

/// How the vertices are read.
fn vertices(
    layout: Option<&VertexLayout<'_>>,
) -> (
    Vec<vk::VertexInputBindingDescription>,
    Vec<vk::VertexInputAttributeDescription>,
) {
    let Some(layout) = layout else {
        return (Vec::new(), Vec::new());
    };
    let within = |bytes: u64| u32::try_from(bytes).expect("within the device's limits");
    let binding = vk::VertexInputBindingDescription {
        binding: 0,
        stride: within(layout.stride),
        input_rate: vk::VertexInputRate::VERTEX,
    };
    let attributes =
        layout
            .attributes
            .iter()
            .map(|attribute| vk::VertexInputAttributeDescription {
                location: attribute.location,
                binding: 0,
                format: match attribute.format {
                    VertexFormat::Float32x2 => vk::Format::R32G32_SFLOAT,
                    VertexFormat::Float32x3 => vk::Format::R32G32B32_SFLOAT,
                    VertexFormat::Float32x4 => vk::Format::R32G32B32A32_SFLOAT,
                },
                offset: within(attribute.offset),
            });
    (vec![binding], attributes.collect())
}

/// How triangles become pixels. Those whose corners turn counterclockwise, `y` up, face the camera.
fn rasterization(
    descriptor: &RenderPipelineDescriptor<'_>,
) -> vk::PipelineRasterizationStateCreateInfo<'static> {
    let state = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .cull_mode(match descriptor.cull {
            CullMode::None => vk::CullModeFlags::NONE,
            CullMode::Back => vk::CullModeFlags::BACK,
            CullMode::Front => vk::CullModeFlags::FRONT,
        })
        .line_width(1.0);
    let bias = descriptor.depth.map(|depth| depth.bias).unwrap_or_default();
    if bias.constant == 0 && bias.slope_scale == 0.0 {
        return state;
    }
    state
        .depth_bias_enable(true)
        .depth_bias_constant_factor(bias.constant as f32)
        .depth_bias_slope_factor(bias.slope_scale)
}

/// How the colors of a pipeline reach its render target.
fn written(blend: Option<Blend>) -> vk::PipelineColorBlendAttachmentState {
    let state = vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA);
    match blend {
        None => state,
        Some(Blend::Alpha) => state
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .alpha_blend_op(vk::BlendOp::ADD),
    }
}

fn depth(depth: Option<DepthState>) -> vk::PipelineDepthStencilStateCreateInfo<'static> {
    let state = vk::PipelineDepthStencilStateCreateInfo::default();
    let Some(depth) = depth else {
        return state;
    };
    state
        .depth_test_enable(true)
        .depth_write_enable(depth.write)
        .depth_compare_op(compare(depth.compare))
}

/// A comparison of depths, in Vulkan's words.
pub(super) fn compare(compare: DepthCompare) -> vk::CompareOp {
    match compare {
        DepthCompare::Greater => vk::CompareOp::GREATER,
        DepthCompare::GreaterEqual => vk::CompareOp::GREATER_OR_EQUAL,
        DepthCompare::Always => vk::CompareOp::ALWAYS,
    }
}
