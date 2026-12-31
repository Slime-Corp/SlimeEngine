//! What an entry point asks of a pipeline, read from naga's module.

use slime_shader::{
    EntryPoint, Interpolation, NumberKind, Resource, ResourceType, Stage, ValueType, Variable,
};

/// Why a shader that reads or writes which samples it covers is refused: naga writes this value as
/// SPIR-V that Khronos's validator refuses.
const SAMPLE_MASK: &str = "@builtin(sample_mask) is of no shader of the engine's";

/// The stage of `entry_point`, as naga names it.
pub(crate) fn stage(entry_point: &EntryPoint) -> naga::ShaderStage {
    match entry_point.stage {
        Stage::Vertex => naga::ShaderStage::Vertex,
        Stage::Fragment => naga::ShaderStage::Fragment,
    }
}

/// What `entry_point` of `module` asks for, whose use of the module's globals `info` tells.
///
/// # Errors
///
/// What it asks for that the engine never gives.
pub(crate) fn read(
    module: &naga::Module,
    entry_point: &naga::EntryPoint,
    info: &naga::valid::FunctionInfo,
) -> Result<EntryPoint, String> {
    let name = &entry_point.name;
    let stage = match entry_point.stage {
        naga::ShaderStage::Vertex => Stage::Vertex,
        naga::ShaderStage::Fragment => Stage::Fragment,
        other => {
            return Err(format!(
                "`{name}` is a {other:?} shader: the engine's pipelines run a vertex and a fragment \
                 shader"
            ));
        }
    };
    let mut read = EntryPoint {
        name: name.clone(),
        stage,
        resources: Vec::new(),
        inputs: Vec::new(),
        outputs: Vec::new(),
        counted_builtins: 0,
        reads_position: false,
        writes_depth: false,
    };
    for (handle, variable) in module.global_variables.iter() {
        if let Some(at) = variable.binding
            && !info[handle].is_empty()
        {
            let resource = variable.name.clone().unwrap_or_default();
            let Some(ty) = resource_type(module, variable) else {
                return Err(format!(
                    "{read} declares `{resource}`, at @group({}) @binding({}), in a way that no \
                     binding of the engine's takes",
                    at.group, at.binding
                ));
            };
            read.resources.push(Resource {
                group: at.group,
                binding: at.binding,
                name: resource,
                ty,
            });
        }
    }
    for argument in &entry_point.function.arguments {
        each_value(
            module,
            argument.ty,
            argument.binding.as_ref(),
            &mut |value| {
                match value {
                    Value::Location(variable) => read.inputs.push(variable?),
                    Value::BuiltIn(naga::BuiltIn::Position { .. }) => read.reads_position = true,
                    // Those that take the place of a `@location`, among the inputs that every GPU has.
                    Value::BuiltIn(naga::BuiltIn::FrontFacing) => read.counted_builtins += 1,
                    Value::BuiltIn(naga::BuiltIn::SampleMask) => return Err(SAMPLE_MASK.to_owned()),
                    Value::BuiltIn(_) => {}
                }
                Ok(())
            },
        )?;
    }
    if let Some(result) = &entry_point.function.result {
        each_value(module, result.ty, result.binding.as_ref(), &mut |value| {
            match value {
                Value::Location(variable) => read.outputs.push(variable?),
                Value::BuiltIn(naga::BuiltIn::FragDepth) => read.writes_depth = true,
                Value::BuiltIn(naga::BuiltIn::SampleMask) => return Err(SAMPLE_MASK.to_owned()),
                Value::BuiltIn(_) => {}
            }
            Ok(())
        })?;
    }
    // The GPU makes a fragment's inputs from the vertices' outputs: nothing else is interpolated,
    // whatever naga writes there.
    let not_interpolated = match stage {
        Stage::Vertex => &mut read.inputs,
        Stage::Fragment => &mut read.outputs,
    };
    for variable in not_interpolated {
        variable.interpolation = Interpolation::None;
    }
    read.inputs.sort_by_key(|variable| variable.location);
    read.outputs.sort_by_key(|variable| variable.location);
    Ok(read)
}

/// What a layout holds for `variable`, a resource of `module`; `None` for what the engine has no
/// binding for.
fn resource_type(module: &naga::Module, variable: &naga::GlobalVariable) -> Option<ResourceType> {
    use naga::{AddressSpace, ImageClass, ImageDimension, ScalarKind, StorageAccess, TypeInner};
    let inner = &module.types[variable.ty].inner;
    let size = || u64::from(inner.size(module.to_ctx()));
    match (variable.space, inner) {
        (_, TypeInner::BindingArray { .. }) => None,
        (AddressSpace::Uniform, _) => Some(ResourceType::UniformBuffer { size: size() }),
        (AddressSpace::Storage { access }, _) if access == StorageAccess::LOAD => {
            Some(ResourceType::StorageBuffer { size: size() })
        }
        (_, TypeInner::Sampler { comparison: false }) => Some(ResourceType::Sampler),
        (_, TypeInner::Sampler { comparison: true }) => Some(ResourceType::ComparisonSampler),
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
                    multi: false,
                },
            ) => Some(ResourceType::Texture),
            (
                ImageDimension::D2,
                ImageClass::Sampled {
                    kind: ScalarKind::Float,
                    multi: true,
                },
            ) => Some(ResourceType::MultisampledTexture),
            (
                ImageDimension::Cube,
                ImageClass::Sampled {
                    kind: ScalarKind::Float,
                    multi: false,
                },
            ) => Some(ResourceType::CubeTexture),
            (ImageDimension::D2, ImageClass::Depth { multi: false }) => {
                Some(ResourceType::DepthTexture)
            }
            (ImageDimension::D2, ImageClass::Depth { multi: true }) => {
                Some(ResourceType::MultisampledDepthTexture)
            }
            _ => None,
        },
        _ => None,
    }
}

/// A value that an entry point takes or gives: at a `@location`, or why the engine refuses it
/// there.
enum Value {
    Location(Result<Variable, String>),
    BuiltIn(naga::BuiltIn),
}

/// Calls `each` with every value of `ty`, bound as `binding` says: itself, or its members if it is
/// a structure.
fn each_value(
    module: &naga::Module,
    ty: naga::Handle<naga::Type>,
    binding: Option<&naga::Binding>,
    each: &mut impl FnMut(Value) -> Result<(), String>,
) -> Result<(), String> {
    let (scalar, components) = match (&module.types[ty].inner, binding) {
        (naga::TypeInner::Struct { members, .. }, None) => {
            for member in members {
                each_value(module, member.ty, member.binding.as_ref(), each)?;
            }
            return Ok(());
        }
        (_, Some(&naga::Binding::BuiltIn(builtin))) => return each(Value::BuiltIn(builtin)),
        (&naga::TypeInner::Scalar(scalar), _) => (scalar, 1),
        (&naga::TypeInner::Vector { size, scalar }, _) => (scalar, size as u8),
        // WGSL gives a `@location` to numbers and vectors alone.
        _ => return Ok(()),
    };
    let Some(&naga::Binding::Location {
        location,
        interpolation,
        sampling,
        ..
    }) = binding
    else {
        return Ok(());
    };
    let variable = number_kind(scalar)
        .zip(interpolation_of(interpolation, sampling))
        .map(|(kind, interpolation)| Variable {
            location,
            ty: ValueType { kind, components },
            interpolation,
        })
        .ok_or_else(|| {
            format!(
                "@location({location}) holds numbers of {} bits or is interpolated in a way that the \
                 engine does not take",
                u32::from(scalar.width) * 8
            )
        });
    each(Value::Location(variable))
}

/// The kind of a number of 32 bits; `None` for another.
fn number_kind(scalar: naga::Scalar) -> Option<NumberKind> {
    match scalar {
        naga::Scalar::F32 => Some(NumberKind::Float),
        naga::Scalar::I32 => Some(NumberKind::Signed),
        naga::Scalar::U32 => Some(NumberKind::Unsigned),
        _ => None,
    }
}

/// What `@interpolate` says, its defaults written out; `None` for what only optional features of
/// GPUs give.
fn interpolation_of(
    interpolation: Option<naga::Interpolation>,
    sampling: Option<naga::Sampling>,
) -> Option<Interpolation> {
    use naga::{Interpolation as From, Sampling};
    Some(match (interpolation, sampling) {
        (None | Some(From::Perspective), None | Some(Sampling::Center)) => {
            Interpolation::Perspective
        }
        (None | Some(From::Perspective), Some(Sampling::Centroid)) => {
            Interpolation::PerspectiveCentroid
        }
        (Some(From::Linear), None | Some(Sampling::Center)) => Interpolation::Linear,
        (Some(From::Linear), Some(Sampling::Centroid)) => Interpolation::LinearCentroid,
        (Some(From::Flat), None | Some(Sampling::First)) => Interpolation::Flat,
        (Some(From::Flat), Some(Sampling::Either)) => Interpolation::FlatEither,
        _ => return None,
    })
}
