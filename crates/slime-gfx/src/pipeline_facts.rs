//! What the crate remembers of a pipeline, and the checks of its own that rest on it: of the
//! pipeline's description, then of the passes that draw with it.

use std::fmt;
use std::sync::Arc;

use crate::bindings::{LayoutFacts, few_enough};
use crate::pipeline::{RenderPipelineDescriptor, VertexLayout};
use crate::render_target::TextureFormat;

/// What a pass draws into, and what a pipeline draws into: a pipeline draws only in the passes of
/// its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Attachments {
    /// The format of the render target, if there is one.
    pub(crate) color: Option<TextureFormat>,
    /// Whether there is a depth target.
    pub(crate) depth: bool,
    /// Whether they have several samples per pixel.
    pub(crate) multisampled: bool,
}

impl fmt::Display for Attachments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.color {
            Some(format) => write!(f, "a render target of {format:?}")?,
            None => write!(f, "no render target")?,
        }
        write!(
            f,
            ", {} depth target, {} per pixel",
            if self.depth { "a" } else { "no" },
            if self.multisampled {
                "several samples"
            } else {
                "one sample"
            }
        )
    }
}

/// What a [`RenderPipeline`](crate::RenderPipeline) asks of the passes that draw with it.
#[derive(Debug)]
pub(crate) struct PipelineFacts {
    pub(crate) label: String,
    pub(crate) attachments: Attachments,
    /// The layouts of the groups that it reads, by `@group` number.
    pub(crate) layouts: Vec<Arc<LayoutFacts>>,
    /// How it reads its vertex buffer, if it reads one.
    pub(crate) vertices: Option<VertexReach>,
}

/// How far a pipeline reads into its vertex buffer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct VertexReach {
    /// The distance from one vertex to the next, in bytes: zero when all are the same.
    stride: u64,
    /// The end of a vertex's last attribute, in bytes from the start of the vertex.
    end: u64,
}

impl VertexReach {
    /// How many whole vertices a buffer of `size` bytes holds.
    pub(crate) fn vertices_in(self, size: u64) -> u64 {
        let Some(beyond_the_first) = size.checked_sub(self.end) else {
            return 0;
        };
        // Vertices that are all the same never end.
        beyond_the_first
            .checked_div(self.stride)
            .map_or(u64::MAX, |others| others + 1)
    }
}

impl PipelineFacts {
    /// The facts of the pipeline that `descriptor` describes.
    ///
    /// # Errors
    ///
    /// Why the device, whose limits are `limits`, makes no such pipeline, whatever its shaders:
    /// [`shader_interface::fits`](crate::shader_interface::fits) checks these.
    pub(crate) fn new(
        descriptor: &RenderPipelineDescriptor<'_>,
        limits: &wgpu::Limits,
    ) -> Result<Self, String> {
        let color = descriptor
            .fragment
            .and_then(|fragment| fragment.target_format);
        if color.is_none() && descriptor.depth.is_none() {
            return Err("it has no render target and no depth test: it draws nothing".to_owned());
        }
        if let Some(depth) = descriptor.depth
            && !depth.bias.slope_scale.is_finite()
        {
            return Err(format!(
                "its depth bias has a slope scale of {}, which is not finite",
                depth.bias.slope_scale
            ));
        }
        if let Some(format) = color {
            check_target(descriptor, format)?;
        }
        let vertices = descriptor
            .vertex_layout
            .as_ref()
            .map(|layout| reach(layout, limits))
            .transpose()?;
        let layouts: Vec<Arc<LayoutFacts>> = descriptor
            .bind_group_layouts
            .iter()
            .map(|layout| Arc::clone(&layout.facts))
            .collect();
        if layouts.len() > limits.max_bind_groups as usize {
            return Err(format!(
                "it reads {} bind groups, where the device allows {}",
                layouts.len(),
                limits.max_bind_groups
            ));
        }
        few_enough(
            layouts.iter().map(|layout| &**layout),
            u32::from(vertices.is_some()),
            limits,
        )
        .map_err(|excess| format!("its bind group layouts hold together {excess}"))?;
        Ok(Self {
            label: descriptor.label.to_owned(),
            attachments: Attachments {
                color,
                depth: descriptor.depth.is_some(),
                multisampled: descriptor.multisampled,
            },
            layouts,
            vertices,
        })
    }
}

/// Checks that the pipeline that `descriptor` describes can draw into a target of `format`.
fn check_target(
    descriptor: &RenderPipelineDescriptor<'_>,
    format: TextureFormat,
) -> Result<(), String> {
    if let Some(reason) = format.not_a_target() {
        return Err(format!("it draws into {format:?}, which {reason}"));
    }
    if format.is_integer() {
        let blended = descriptor
            .fragment
            .is_some_and(|fragment| fragment.blend.is_some());
        if blended {
            return Err(format!(
                "it blends its colors into {format:?}, which holds integers"
            ));
        }
        if descriptor.multisampled {
            return Err(format!(
                "it draws several samples per pixel into {format:?}, which holds integers"
            ));
        }
    }
    Ok(())
}

/// How far a pipeline of the vertex layout `layout` reads into its vertex buffer.
///
/// # Errors
///
/// Why the device, whose limits are `limits`, takes no such layout.
fn reach(layout: &VertexLayout<'_>, limits: &wgpu::Limits) -> Result<VertexReach, String> {
    let stride = layout.stride;
    let widest = u64::from(limits.max_vertex_buffer_array_stride);
    if stride > widest || !stride.is_multiple_of(wgpu::VERTEX_ALIGNMENT) {
        return Err(format!(
            "its vertices are {stride} bytes apart, where the device takes a multiple of {} up to \
             {widest}",
            wgpu::VERTEX_ALIGNMENT
        ));
    }
    let room = if stride == 0 { widest } else { stride };
    let mut last = 0;
    for (index, attribute) in layout.attributes.iter().enumerate() {
        let (location, offset) = (attribute.location, attribute.offset);
        if location >= limits.max_vertex_attributes {
            return Err(format!(
                "its vertex layout gives @location({location}), where the device numbers them \
                 below {}",
                limits.max_vertex_attributes
            ));
        }
        if layout.attributes[..index]
            .iter()
            .any(|other| other.location == location)
        {
            return Err(format!(
                "its vertex layout gives @location({location}) twice"
            ));
        }
        if !offset.is_multiple_of(wgpu::VERTEX_ALIGNMENT) {
            return Err(format!(
                "its vertex layout puts @location({location}) at the byte {offset}, which is not a \
                 multiple of {}",
                wgpu::VERTEX_ALIGNMENT
            ));
        }
        let size = attribute.format.size();
        let end = offset.checked_add(size).filter(|&end| end <= room);
        let Some(end) = end else {
            return Err(format!(
                "its vertex layout puts the {size} bytes of @location({location}) at the byte \
                 {offset}, beyond a vertex of {room} bytes"
            ));
        };
        last = last.max(end);
    }
    Ok(VertexReach { stride, end: last })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        BindGroupLayoutEntry, BindingType, CullMode, DepthBias, DepthCompare, DepthState, Gpu,
        ShaderStages,
    };

    #[test]
    fn a_vertex_counts_once_its_last_attribute_is_in_the_buffer() {
        let reach = VertexReach { stride: 16, end: 8 };
        // The bytes, and the whole vertices in them.
        for (size, vertices) in [(0, 0), (7, 0), (8, 1), (23, 1), (24, 2), (40, 3)] {
            assert_eq!(reach.vertices_in(size), vertices, "{size} bytes");
        }
        let same = VertexReach { stride: 0, end: 8 };
        assert_eq!(same.vertices_in(4), 0);
        assert_eq!(same.vertices_in(8), u64::MAX);
    }
    #[test]
    fn a_pipeline_reads_as_many_groups_as_the_device_binds_and_no_more() {
        let gpu =
            Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers");
        let shader = gpu
            .create_shader_module(
                "groups",
                &slime_shader_compiler::package(
                    "@vertex fn vs_main() -> @builtin(position) vec4<f32> { return vec4<f32>(); }",
                )
                .expect("it compiles"),
            )
            .expect("the shader compiles");
        let layout = gpu
            .create_bind_group_layout(
                "uniforms",
                &[BindGroupLayoutEntry {
                    binding: 0,
                    visible_to: ShaderStages::Vertex,
                    ty: BindingType::UniformBuffer {
                        dynamic_offset: false,
                        size: 16,
                    },
                }],
            )
            .expect("the GPU has memory for it");
        let limits = wgpu::Limits {
            max_bind_groups: 3,
            max_uniform_buffers_per_shader_stage: 2,
            ..wgpu::Limits::default()
        };
        let facts = |groups| {
            let descriptor = RenderPipelineDescriptor {
                label: "groups",
                shader: &shader,
                vertex_entry_point: "vs_main",
                vertex_layout: None,
                fragment: None,
                bind_group_layouts: &vec![&layout; groups],
                depth: Some(DepthState {
                    compare: DepthCompare::Greater,
                    write: true,
                    bias: DepthBias::default(),
                }),
                cull: CullMode::None,
                multisampled: false,
            };
            PipelineFacts::new(&descriptor, &limits).map(|_| ())
        };
        assert_eq!(facts(2), Ok(()));
        assert_eq!(
            facts(3),
            Err(
                "its bind group layouts hold together 3 uniform buffers for the vertex shader, \
                 where the device allows 2"
                    .to_owned()
            )
        );
        assert_eq!(
            facts(4),
            Err("it reads 4 bind groups, where the device allows 3".to_owned())
        );
    }
}
