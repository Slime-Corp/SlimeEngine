//! What a shader module asks of a pipeline: its entry points, the resources that they read and the
//! values that they pass on, read from its WGSL, and the check of a pipeline's description against
//! them.

use std::fmt;

use wgpu::naga;

use crate::bind_group::{BindingType, ShaderStages};
use crate::bindings::LayoutFacts;
use crate::pipeline::RenderPipelineDescriptor;

/// The entry points of a shader module, as far as a pipeline that runs them is concerned.
#[derive(Debug)]
pub(crate) struct ShaderInterface {
    entry_points: Vec<EntryPoint>,
}

/// An entry point of a module.
#[derive(Debug)]
struct EntryPoint {
    name: String,
    stage: naga::ShaderStage,
    /// The resources that it or what it calls reads.
    resources: Vec<Resource>,
    /// Its `@location` inputs and outputs.
    inputs: Vec<Variable>,
    outputs: Vec<Variable>,
    /// How many of its inputs that the GPU gives, such as `@builtin(front_facing)`, take the place
    /// of a `@location` one.
    counted_builtins: u32,
    /// Whether it writes `@builtin(frag_depth)`.
    writes_depth: bool,
}

/// A resource that an entry point reads.
#[derive(Clone, Debug)]
struct Resource {
    group: u32,
    binding: u32,
    name: String,
    /// What a layout must hold there: a buffer's size is the bytes that the shader reads, whatever
    /// the length of an array that ends it. `None` for what no [`BindingType`] stands for, such as
    /// a buffer that the shader writes.
    ty: Option<BindingType>,
}

impl fmt::Display for Resource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}`, at @group({}) @binding({})",
            self.name, self.group, self.binding
        )
    }
}

/// A value that an entry point takes or gives at a `@location`.
#[derive(Clone, Copy, Debug)]
struct Variable {
    location: u32,
    ty: ValueType,
    interpolation: Option<naga::Interpolation>,
    sampling: Option<naga::Sampling>,
}

/// The type of such a value: a number, or a vector of 2 to 4.
#[derive(Clone, Copy, Debug)]
struct ValueType {
    scalar: naga::Scalar,
    components: u8,
}

impl ValueType {
    /// Whether what gives an `other` gives a value of this type: numbers of the same kind, as wide
    /// at least and as many at least.
    fn is_within(self, other: Self) -> bool {
        self.scalar.kind == other.scalar.kind
            && self.scalar.width <= other.scalar.width
            && self.components <= other.components
    }
}

impl fmt::Display for ValueType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self.scalar.kind {
            naga::ScalarKind::Float | naga::ScalarKind::AbstractFloat => "f",
            naga::ScalarKind::Sint | naga::ScalarKind::AbstractInt => "i",
            naga::ScalarKind::Uint => "u",
            naga::ScalarKind::Bool => "bool",
        };
        let bits = u32::from(self.scalar.width) * 8;
        match self.components {
            1 => write!(f, "{kind}{bits}"),
            components => write!(f, "vec{components}<{kind}{bits}>"),
        }
    }
}

/// Everything that WGSL may ask for: wgpu refuses what the device lacks.
const CAPABILITIES: naga::valid::Capabilities = naga::valid::Capabilities::all();

/// Parses `wgsl`.
///
/// # Errors
///
/// The message of naga, the compiler.
pub(crate) fn parse(wgsl: &str) -> Result<naga::Module, String> {
    let mut options = naga::front::wgsl::Options::new();
    options.capabilities = CAPABILITIES;
    naga::front::wgsl::Frontend::new_with_options(options)
        .parse(wgsl)
        .map_err(|error| error.emit_to_string(wgsl))
}

/// Checks that `module` asks for nothing that the engine never gives a shader, on a device whose
/// limits are `limits`. An `override` without a value is refused even where no entry point reads it,
/// which wgpu lets through: nothing would ever give it one.
///
/// # Errors
///
/// What it asks for.
pub(crate) fn asks_for_what_is_given(
    module: &naga::Module,
    limits: &wgpu::Limits,
) -> Result<(), String> {
    for (_, variable) in module.global_variables.iter() {
        if let Some(at) = variable.binding
            && at.group >= limits.max_bind_groups
        {
            return Err(format!(
                "`{}` is at @group({}), where the device numbers them below {}",
                variable.name.as_deref().unwrap_or_default(),
                at.group,
                limits.max_bind_groups
            ));
        }
    }
    for (_, constant) in module.overrides.iter() {
        if constant.init.is_none() {
            return Err(format!(
                "the override `{}` has no value, and the engine gives it none",
                constant.name.as_deref().unwrap_or_default()
            ));
        }
    }
    Ok(())
}

impl ShaderInterface {
    /// Reads the interface of `module`, parsed from `wgsl`, which wgpu has compiled: only what reads
    /// it again could refuse it, a fault of the engine's.
    ///
    /// # Errors
    ///
    /// The message of naga, the compiler, if it does.
    pub(crate) fn read(module: &naga::Module, wgsl: &str) -> Result<Self, String> {
        // wgpu has checked the module: what is wanted is which entry point reads what.
        let info = naga::valid::Validator::new(naga::valid::ValidationFlags::empty(), CAPABILITIES)
            .validate(module)
            .map_err(|error| error.emit_to_string(wgsl))?;
        let entry_points = module
            .entry_points
            .iter()
            .enumerate()
            .map(|(index, entry_point)| {
                EntryPoint::read(module, entry_point, info.get_entry_point(index))
            })
            .collect();
        Ok(Self { entry_points })
    }

    /// Checks that the pipeline that `descriptor` describes gives its two shaders what they ask
    /// for, on a device whose limits are `limits`.
    ///
    /// # Errors
    ///
    /// What does not fit.
    pub(crate) fn fits(
        &self,
        descriptor: &RenderPipelineDescriptor<'_>,
        limits: &wgpu::Limits,
    ) -> Result<(), String> {
        let layouts: Vec<&LayoutFacts> = descriptor
            .bind_group_layouts
            .iter()
            .map(|layout| &*layout.facts)
            .collect();
        let vertex = self.entry_point(descriptor.vertex_entry_point, naga::ShaderStage::Vertex)?;
        vertex.reads_from(&layouts)?;
        vertex.takes_attributes(descriptor)?;
        vertex.passes_on(limits)?;
        let Some(state) = descriptor.fragment else {
            return Ok(());
        };
        let fragment = self.entry_point(state.entry_point, naga::ShaderStage::Fragment)?;
        fragment.reads_from(&layouts)?;
        fragment.takes_from(vertex, limits)?;
        if fragment.writes_depth && descriptor.depth.is_none() {
            return Err(format!(
                "{fragment} writes @builtin(frag_depth), but the pipeline has no depth test"
            ));
        }
        for output in &fragment.outputs {
            if output.location >= limits.max_color_attachments {
                return Err(format!(
                    "{fragment} writes @location({}), where the device numbers them below {}",
                    output.location, limits.max_color_attachments
                ));
            }
        }
        // What it writes elsewhere than into the pipeline's one target is ignored.
        let written = fragment.outputs.iter().find(|output| output.location == 0);
        if let (Some(format), Some(written)) = (state.target_format, written) {
            let (scalar, components) = if format.is_integer() {
                (naga::Scalar::U32, 2)
            } else {
                (naga::Scalar::F32, 4)
            };
            let held = ValueType { scalar, components };
            if !held.is_within(written.ty) {
                return Err(format!(
                    "{fragment} writes a {} into the render target, where {format:?} takes a {held}",
                    written.ty
                ));
            }
        }
        Ok(())
    }

    /// The entry point `name` of `stage`.
    fn entry_point(&self, name: &str, stage: naga::ShaderStage) -> Result<&EntryPoint, String> {
        self.entry_points
            .iter()
            .find(|entry_point| entry_point.stage == stage && entry_point.name == name)
            .ok_or_else(|| format!("its module has no {} shader `{name}`", stage_name(stage)))
    }
}

impl fmt::Display for EntryPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "its {} shader `{}`", stage_name(self.stage), self.name)
    }
}

/// The name of `stage` in a message.
fn stage_name(stage: naga::ShaderStage) -> &'static str {
    match stage {
        naga::ShaderStage::Vertex => "vertex",
        naga::ShaderStage::Fragment => "fragment",
        _ => "other",
    }
}

impl EntryPoint {
    /// What `entry_point` of `module` asks for, whose use of the module's globals `info` tells.
    fn read(
        module: &naga::Module,
        entry_point: &naga::EntryPoint,
        info: &naga::valid::FunctionInfo,
    ) -> Self {
        let mut read = Self {
            name: entry_point.name.clone(),
            stage: entry_point.stage,
            resources: Vec::new(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            counted_builtins: 0,
            writes_depth: false,
        };
        for (handle, variable) in module.global_variables.iter() {
            if let Some(at) = variable.binding
                && !info[handle].is_empty()
            {
                read.resources.push(Resource {
                    group: at.group,
                    binding: at.binding,
                    name: variable.name.clone().unwrap_or_default(),
                    ty: binding_type(module, variable),
                });
            }
        }
        for argument in &entry_point.function.arguments {
            each_value(
                module,
                argument.ty,
                argument.binding.as_ref(),
                &mut |value| match value {
                    Value::Location(variable) => read.inputs.push(variable),
                    // Those that wgpu counts, among the inputs that its features let in.
                    Value::BuiltIn(
                        naga::BuiltIn::FrontFacing
                        | naga::BuiltIn::SampleIndex
                        | naga::BuiltIn::SampleMask,
                    ) => read.counted_builtins += 1,
                    Value::BuiltIn(_) => {}
                },
            );
        }
        if let Some(result) = &entry_point.function.result {
            each_value(
                module,
                result.ty,
                result.binding.as_ref(),
                &mut |value| match value {
                    Value::Location(variable) => read.outputs.push(variable),
                    Value::BuiltIn(naga::BuiltIn::FragDepth) => read.writes_depth = true,
                    Value::BuiltIn(_) => {}
                },
            );
        }
        read
    }

    /// Checks that `layouts`, by `@group` number, hold each resource that it reads, as it reads it.
    fn reads_from(&self, layouts: &[&LayoutFacts]) -> Result<(), String> {
        for resource in &self.resources {
            let Some(asked) = resource.ty else {
                return Err(format!(
                    "{self} declares {resource}, in a way that no binding of the engine's takes"
                ));
            };
            let layout = layouts.get(resource.group as usize);
            let held = layout.and_then(|layout| Some((layout, layout.entry(resource.binding)?)));
            let Some((layout, held)) = held else {
                return Err(format!(
                    "{self} reads {resource}, a binding that none of its bind group layouts holds"
                ));
            };
            let shown = match held.visible_to {
                ShaderStages::VertexAndFragment => true,
                ShaderStages::Vertex => self.stage == naga::ShaderStage::Vertex,
                ShaderStages::Fragment => self.stage == naga::ShaderStage::Fragment,
            };
            if !shown {
                return Err(format!(
                    "{self} reads {resource}, a binding that the layout `{}` does not show to it",
                    layout.label
                ));
            }
            let (read, given) = match (asked, held.ty) {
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
                        "{self} reads {resource}, as {}, a binding where the layout `{}` holds {}",
                        asked.described(),
                        layout.label,
                        held.described()
                    ));
                }
            };
            if read > given {
                return Err(format!(
                    "{self} reads {read} bytes of {resource}, a binding where the layout `{}` \
                     holds {given}",
                    layout.label
                ));
            }
        }
        Ok(())
    }

    /// Checks that the vertex layout of `descriptor` gives each input of this vertex shader. The
    /// GPU completes a vector that has fewer numbers than the input.
    fn takes_attributes(&self, descriptor: &RenderPipelineDescriptor<'_>) -> Result<(), String> {
        let attributes = descriptor
            .vertex_layout
            .map_or(&[][..], |layout| layout.attributes);
        for input in &self.inputs {
            let given = attributes
                .iter()
                .find(|attribute| attribute.location == input.location);
            let Some(given) = given else {
                return Err(format!(
                    "{self} reads @location({}), a {}, which its vertex layout does not give",
                    input.location, input.ty
                ));
            };
            // Every vertex format of the engine holds floats.
            if input.ty.scalar.kind != naga::ScalarKind::Float {
                return Err(format!(
                    "{self} reads @location({}) as a {}, where its vertex layout gives {:?}",
                    input.location, input.ty, given.format
                ));
            }
        }
        Ok(())
    }

    /// Checks that this vertex shader passes on no more than the device, whose limits are `limits`,
    /// carries from one shader to the next.
    fn passes_on(&self, limits: &wgpu::Limits) -> Result<(), String> {
        let most = limits.max_inter_stage_shader_variables;
        // The locations of one shader are distinct, so that these below the limit are few enough.
        match self.outputs.iter().find(|output| output.location >= most) {
            Some(output) => Err(format!(
                "{self} gives @location({}), where the device numbers them below {most}",
                output.location
            )),
            None => Ok(()),
        }
    }

    /// Checks that `vertex` gives each input of this fragment shader, as it reads it.
    fn takes_from(&self, vertex: &EntryPoint, limits: &wgpu::Limits) -> Result<(), String> {
        for input in &self.inputs {
            let location = input.location;
            let given = vertex
                .outputs
                .iter()
                .find(|output| output.location == location);
            let Some(given) = given else {
                return Err(format!(
                    "{self} reads @location({location}), a {}, which {vertex} does not give",
                    input.ty
                ));
            };
            if !input.ty.is_within(given.ty) {
                return Err(format!(
                    "{self} reads @location({location}) as a {}, where {vertex} gives a {}",
                    input.ty, given.ty
                ));
            }
            if (input.interpolation, input.sampling) != (given.interpolation, given.sampling) {
                return Err(format!(
                    "{self} reads @location({location}) with another @interpolate than {vertex} \
                     gives it"
                ));
            }
        }
        let most = limits.max_inter_stage_shader_variables;
        let read = self.inputs.len() as u32 + self.counted_builtins;
        if read > most {
            return Err(format!(
                "{self} reads {read} values, those that the GPU gives included, where the device \
                 allows {most}"
            ));
        }
        Ok(())
    }
}

/// What a layout holds for `variable`, a resource of `module`; `None` for what the engine has no
/// binding for.
fn binding_type(module: &naga::Module, variable: &naga::GlobalVariable) -> Option<BindingType> {
    use naga::{AddressSpace, ImageClass, ImageDimension, ScalarKind, StorageAccess, TypeInner};
    let inner = &module.types[variable.ty].inner;
    let size = || u64::from(inner.size(module.to_ctx()));
    match (variable.space, inner) {
        (AddressSpace::Uniform, TypeInner::BindingArray { .. })
        | (AddressSpace::Storage { .. }, TypeInner::BindingArray { .. }) => None,
        (AddressSpace::Uniform, _) => Some(BindingType::UniformBuffer {
            dynamic_offset: false,
            size: size(),
        }),
        (AddressSpace::Storage { access }, _) if access == StorageAccess::LOAD => {
            Some(BindingType::StorageBuffer { size: size() })
        }
        (_, TypeInner::Sampler { comparison }) => Some(if *comparison {
            BindingType::ComparisonSampler
        } else {
            BindingType::Sampler
        }),
        (
            _,
            &TypeInner::Image {
                dim,
                arrayed: false,
                class,
            },
        ) => match (dim, class) {
            (
                ImageDimension::D2,
                ImageClass::Sampled {
                    kind: ScalarKind::Float,
                    multi,
                },
            ) => Some(if multi {
                BindingType::MultisampledTexture
            } else {
                BindingType::Texture
            }),
            (
                ImageDimension::Cube,
                ImageClass::Sampled {
                    kind: ScalarKind::Float,
                    multi: false,
                },
            ) => Some(BindingType::CubeTexture),
            (ImageDimension::D2, ImageClass::Depth { multi }) => Some(if multi {
                BindingType::MultisampledDepthTexture
            } else {
                BindingType::DepthTexture
            }),
            _ => None,
        },
        _ => None,
    }
}

/// A value that an entry point takes or gives.
enum Value {
    Location(Variable),
    BuiltIn(naga::BuiltIn),
}

/// Calls `each` with every value of `ty`, bound as `binding` says: itself, or its members if it is
/// a structure.
fn each_value(
    module: &naga::Module,
    ty: naga::Handle<naga::Type>,
    binding: Option<&naga::Binding>,
    each: &mut impl FnMut(Value),
) {
    let ty = match (&module.types[ty].inner, binding) {
        (naga::TypeInner::Struct { members, .. }, None) => {
            for member in members {
                each_value(module, member.ty, member.binding.as_ref(), each);
            }
            return;
        }
        (_, Some(&naga::Binding::BuiltIn(builtin))) => return each(Value::BuiltIn(builtin)),
        (&naga::TypeInner::Scalar(scalar), _) => ValueType {
            scalar,
            components: 1,
        },
        (&naga::TypeInner::Vector { size, scalar }, _) => ValueType {
            scalar,
            components: size as u8,
        },
        // WGSL gives a `@location` to numbers and vectors alone.
        _ => return,
    };
    if let Some(&naga::Binding::Location {
        location,
        interpolation,
        sampling,
        ..
    }) = binding
    {
        each(Value::Location(Variable {
            location,
            ty,
            interpolation,
            sampling,
        }));
    }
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

    /// Whether a pipeline of [`SHADER`], with this fragment shader, fits a device that numbers the
    /// values between the shaders below `values`, and the outputs below `outputs`.
    fn fits(fragment: &str, values: u32, outputs: u32) -> Result<(), String> {
        let limits = wgpu::Limits {
            max_inter_stage_shader_variables: values,
            max_color_attachments: outputs,
            ..wgpu::Limits::default()
        };
        let gpu =
            Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers");
        let shader = gpu
            .create_shader_module("values", SHADER)
            .expect("the shader compiles");
        shader.interface.fits(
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
        assert_eq!(fits("fs_main", 3, 8), Ok(()));
        assert_eq!(
            fits("fs_main", 2, 8),
            Err(
                "its vertex shader `vs_main` gives @location(2), where the device numbers them \
                 below 2"
                    .to_owned()
            )
        );
    }

    #[test]
    fn what_the_gpu_gives_a_fragment_shader_counts_among_its_values() {
        let shader = parse(SHADER)
            .and_then(|module| ShaderInterface::read(&module, SHADER))
            .expect("wgpu takes it");
        let vertex = shader.entry_point("vs_main", naga::ShaderStage::Vertex);
        let fragment = shader.entry_point("fs_main", naga::ShaderStage::Fragment);
        let limits = wgpu::Limits {
            max_inter_stage_shader_variables: 2,
            ..wgpu::Limits::default()
        };
        assert_eq!(
            fragment
                .expect("in the module")
                .takes_from(vertex.expect("in the module"), &limits),
            Err(
                "its fragment shader `fs_main` reads 3 values, those that the GPU gives included, \
                 where the device allows 2"
                    .to_owned()
            )
        );
    }

    #[test]
    fn an_output_beyond_the_device_s_is_refused_and_another_below_ignored() {
        assert_eq!(fits("fs_far", 16, 4), Ok(()));
        assert_eq!(
            fits("fs_far", 16, 3),
            Err(
                "its fragment shader `fs_far` writes @location(3), where the device numbers them \
                 below 3"
                    .to_owned()
            )
        );
    }
}
