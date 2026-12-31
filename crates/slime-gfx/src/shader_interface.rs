//! The check of a pipeline's description against what the entry points of its shader ask for, which
//! the shader's package tells.

use slime_shader::{EntryPoint, NumberKind, ResourceType, Stage, ValueType};

use crate::bind_group::{BindingType, ShaderStages};
use crate::bindings::LayoutFacts;
use crate::pipeline::RenderPipelineDescriptor;

/// Checks that the pipeline that `descriptor` describes gives its two shaders what they ask for, on
/// a device whose limits are `limits`.
///
/// # Errors
///
/// What does not fit.
pub(crate) fn fits(
    descriptor: &RenderPipelineDescriptor<'_>,
    limits: &wgpu::Limits,
) -> Result<(), String> {
    let layouts: Vec<&LayoutFacts> = descriptor
        .bind_group_layouts
        .iter()
        .map(|layout| &*layout.facts)
        .collect();
    let entry_points = &descriptor.shader.entry_points;
    let vertex = entry_point(entry_points, descriptor.vertex_entry_point, Stage::Vertex)?;
    reads_from(vertex, &layouts)?;
    takes_attributes(vertex, descriptor)?;
    passes_on(vertex, limits)?;
    let Some(state) = descriptor.fragment else {
        return Ok(());
    };
    let fragment = entry_point(entry_points, state.entry_point, Stage::Fragment)?;
    reads_from(fragment, &layouts)?;
    takes_from(fragment, vertex, limits)?;
    if fragment.writes_depth && descriptor.depth.is_none() {
        return Err(format!(
            "its {fragment} writes @builtin(frag_depth), but the pipeline has no depth test"
        ));
    }
    for output in &fragment.outputs {
        if output.location >= limits.max_color_attachments {
            return Err(format!(
                "its {fragment} writes @location({}), where the device numbers them below {}",
                output.location, limits.max_color_attachments
            ));
        }
    }
    // What it writes elsewhere than into the pipeline's one target is ignored.
    let written = fragment.outputs.iter().find(|output| output.location == 0);
    if let (Some(format), Some(written)) = (state.target_format, written) {
        let (kind, components) = if format.is_integer() {
            (NumberKind::Unsigned, 2)
        } else {
            (NumberKind::Float, 4)
        };
        let held = ValueType { kind, components };
        if !held.is_within(written.ty) {
            return Err(format!(
                "its {fragment} writes a {} into the render target, where {format:?} takes a {held}",
                written.ty
            ));
        }
    }
    Ok(())
}

/// The entry point `name` of `stage`.
fn entry_point<'e>(
    entry_points: &'e [EntryPoint],
    name: &str,
    stage: Stage,
) -> Result<&'e EntryPoint, String> {
    entry_points
        .iter()
        .find(|entry_point| entry_point.stage == stage && entry_point.name == name)
        .ok_or_else(|| format!("its module has no {stage} shader `{name}`"))
}

/// Checks that `layouts`, by `@group` number, hold each resource that it reads, as it reads it.
fn reads_from(asks: &EntryPoint, layouts: &[&LayoutFacts]) -> Result<(), String> {
    for resource in &asks.resources {
        let layout = layouts.get(resource.group as usize);
        let held = layout.and_then(|layout| Some((layout, layout.entry(resource.binding)?)));
        let Some((layout, held)) = held else {
            return Err(format!(
                "its {asks} reads {resource}, a binding that none of its bind group layouts holds"
            ));
        };
        let shown = match held.visible_to {
            ShaderStages::VertexAndFragment => true,
            ShaderStages::Vertex => asks.stage == Stage::Vertex,
            ShaderStages::Fragment => asks.stage == Stage::Fragment,
        };
        if !shown {
            return Err(format!(
                "its {asks} reads {resource}, a binding that the layout `{}` does not show to it",
                layout.label
            ));
        }
        let (read, given) = match (binding_type(resource.ty), held.ty) {
            (
                BindingType::UniformBuffer { size: read, .. },
                BindingType::UniformBuffer { size: given, .. },
            )
            | (
                BindingType::StorageBuffer { size: read },
                BindingType::StorageBuffer { size: given },
            ) => (read, given),
            (asked, held) if asked == held => continue,
            (asked, held) => {
                return Err(format!(
                    "its {asks} reads {resource}, as {}, a binding where the layout `{}` holds {}",
                    asked.described(),
                    layout.label,
                    held.described()
                ));
            }
        };
        if read > given {
            return Err(format!(
                "its {asks} reads {read} bytes of {resource}, a binding where the layout `{}` \
                 holds {given}",
                layout.label
            ));
        }
    }
    Ok(())
}

/// What a layout holds for a resource of the type `ty`.
fn binding_type(ty: ResourceType) -> BindingType {
    match ty {
        ResourceType::UniformBuffer { size } => BindingType::UniformBuffer {
            dynamic_offset: false,
            size,
        },
        ResourceType::StorageBuffer { size } => BindingType::StorageBuffer { size },
        ResourceType::Texture => BindingType::Texture,
        ResourceType::MultisampledTexture => BindingType::MultisampledTexture,
        ResourceType::CubeTexture => BindingType::CubeTexture,
        ResourceType::DepthTexture => BindingType::DepthTexture,
        ResourceType::MultisampledDepthTexture => BindingType::MultisampledDepthTexture,
        ResourceType::Sampler => BindingType::Sampler,
        ResourceType::ComparisonSampler => BindingType::ComparisonSampler,
    }
}

/// Checks that the vertex layout of `descriptor` gives each input of this vertex shader. The
/// GPU completes a vector that has fewer numbers than the input.
fn takes_attributes(
    asks: &EntryPoint,
    descriptor: &RenderPipelineDescriptor<'_>,
) -> Result<(), String> {
    let attributes = descriptor
        .vertex_layout
        .map_or(&[][..], |layout| layout.attributes);
    for input in &asks.inputs {
        let given = attributes
            .iter()
            .find(|attribute| attribute.location == input.location);
        let Some(given) = given else {
            return Err(format!(
                "its {asks} reads @location({}), a {}, which its vertex layout does not give",
                input.location, input.ty
            ));
        };
        // Every vertex format of the engine holds floats.
        if input.ty.kind != NumberKind::Float {
            return Err(format!(
                "its {asks} reads @location({}) as a {}, where its vertex layout gives {:?}",
                input.location, input.ty, given.format
            ));
        }
    }
    Ok(())
}

/// Checks that this vertex shader passes on no more than the device, whose limits are `limits`,
/// carries from one shader to the next.
fn passes_on(asks: &EntryPoint, limits: &wgpu::Limits) -> Result<(), String> {
    let most = limits.max_inter_stage_shader_variables;
    // The locations of one shader are distinct, so that these below the limit are few enough.
    match asks.outputs.iter().find(|output| output.location >= most) {
        Some(output) => Err(format!(
            "its {asks} gives @location({}), where the device numbers them below {most}",
            output.location
        )),
        None => Ok(()),
    }
}

/// Checks that `vertex` gives each input of this fragment shader, as it reads it.
///
/// It must read them all, or the first ones and then no `@builtin(position)`: Direct3D 12 numbers
/// by their order what one shader passes to the next, the position last, and each shader is compiled
/// without the other.
fn takes_from(asks: &EntryPoint, vertex: &EntryPoint, limits: &wgpu::Limits) -> Result<(), String> {
    for input in &asks.inputs {
        let location = input.location;
        let given = vertex
            .outputs
            .iter()
            .find(|output| output.location == location);
        let Some(given) = given else {
            return Err(format!(
                "its {asks} reads @location({location}), a {}, which its {vertex} does not give",
                input.ty
            ));
        };
        if input.ty != given.ty {
            return Err(format!(
                "its {asks} reads @location({location}) as a {}, where its {vertex} gives a {}",
                input.ty, given.ty
            ));
        }
        if input.interpolation != given.interpolation {
            return Err(format!(
                "its {asks} reads @location({location}) with another @interpolate than its {vertex} \
                 gives it"
            ));
        }
    }
    let is_read = |location| asks.inputs.iter().any(|input| input.location == location);
    let left = vertex
        .outputs
        .iter()
        .map(|output| output.location)
        .find(|&location| !is_read(location));
    if let Some(left) = left {
        let after = asks.inputs.iter().find(|input| input.location > left);
        let read = match after {
            Some(input) => format!("@location({})", input.location),
            None if asks.reads_position => "@builtin(position)".to_owned(),
            None => String::new(),
        };
        if !read.is_empty() {
            return Err(format!(
                "its {asks} reads {read} but not @location({left}), which its {vertex} gives before \
                 it: it may leave only the last ones"
            ));
        }
    }
    let most = limits.max_inter_stage_shader_variables;
    let read = asks.inputs.len() as u32 + asks.counted_builtins;
    if read > most {
        return Err(format!(
            "its {asks} reads {read} values, those that the GPU gives included, where the device \
             allows {most}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CullMode, FragmentState, Gpu, TextureFormat};

    /// Its vertex shader gives three values, of which its fragment shader reads two, beside one of
    /// the GPU's.
    const SHADER: &str = "
struct Passed {
    @builtin(position) position: vec4<f32>,
    @location(0) a: f32,
    @location(1) b: f32,
    @location(2) c: f32,
}

@vertex
fn vs_main() -> Passed {
    return Passed(vec4<f32>(0.0), 1.0, 2.0, 3.0);
}

@fragment
fn fs_main(@location(0) a: f32, @location(1) b: f32, @builtin(front_facing) front: bool)
    -> @location(0) vec4<f32> {
    return vec4<f32>(a, b, f32(front), 1.0);
}

@fragment
fn fs_far() -> @location(3) vec4<f32> {
    return vec4<f32>(1.0);
}
";

    fn package() -> slime_shader::ShaderPackage {
        slime_shader_compiler::package(SHADER).expect("the shader compiles")
    }

    /// Whether a pipeline of [`SHADER`], with this fragment shader, fits a device that numbers the
    /// values between the shaders below `values`, and the outputs below `outputs`.
    fn fitting(fragment: &str, values: u32, outputs: u32) -> Result<(), String> {
        let limits = wgpu::Limits {
            max_inter_stage_shader_variables: values,
            max_color_attachments: outputs,
            ..wgpu::Limits::default()
        };
        let gpu =
            Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers");
        let shader = gpu
            .create_shader_module("values", &package())
            .expect("the shader compiles");
        fits(
            &RenderPipelineDescriptor {
                label: "values",
                shader: &shader,
                vertex_entry_point: "vs_main",
                vertex_layout: None,
                fragment: Some(FragmentState {
                    entry_point: fragment,
                    target_format: Some(TextureFormat::Rgba8Unorm),
                    blend: None,
                }),
                bind_group_layouts: &[],
                depth: None,
                cull: CullMode::None,
                multisampled: false,
            },
            &limits,
        )
    }

    #[test]
    fn as_many_values_pass_between_the_shaders_as_the_device_carries_and_no_more() {
        assert_eq!(fitting("fs_main", 3, 8), Ok(()));
        assert_eq!(
            fitting("fs_main", 2, 8),
            Err(
                "its vertex shader `vs_main` gives @location(2), where the device numbers them \
                 below 2"
                    .to_owned()
            )
        );
    }

    #[test]
    fn what_the_gpu_gives_a_fragment_shader_counts_among_its_values() {
        let entry_points = package().entry_points;
        let vertex = entry_point(&entry_points, "vs_main", Stage::Vertex);
        let fragment = entry_point(&entry_points, "fs_main", Stage::Fragment);
        let limits = wgpu::Limits {
            max_inter_stage_shader_variables: 2,
            ..wgpu::Limits::default()
        };
        assert_eq!(
            takes_from(
                fragment.expect("in the module"),
                vertex.expect("in the module"),
                &limits
            ),
            Err(
                "its fragment shader `fs_main` reads 3 values, those that the GPU gives included, \
                 where the device allows 2"
                    .to_owned()
            )
        );
    }

    #[test]
    fn an_output_beyond_the_device_s_is_refused_and_another_below_ignored() {
        assert_eq!(fitting("fs_far", 16, 4), Ok(()));
        assert_eq!(
            fitting("fs_far", 16, 3),
            Err(
                "its fragment shader `fs_far` writes @location(3), where the device numbers them \
                 below 3"
                    .to_owned()
            )
        );
    }
}
