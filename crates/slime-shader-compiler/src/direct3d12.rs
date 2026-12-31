//! The DXIL of an entry point: HLSL by naga, then DXC.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, io, process};

use naga::back::hlsl;
use slime_shader::{EntryPoint, MAX_BIND_GROUPS, ResourceType};

use crate::CompileError;
use crate::interface::stage;

/// The register space of what the engine gives each shader beside its groups, which take the spaces
/// of their numbers: the first vertex and the first instance of a draw at `b0`, the samplers' heap at
/// `s0`, and at `t0` to `t3` each group's list of its samplers' places in that heap, by `@binding`.
const ENGINE_SPACE: u8 = MAX_BIND_GROUPS as u8;
/// The space of the same heap, seen as comparison samplers, at `s0`.
const COMPARISON_SPACE: u8 = ENGINE_SPACE + 1;

/// An entry point in HLSL.
pub(crate) struct Hlsl {
    source: String,
    /// Its name there, which naga changes where HLSL keeps it for itself.
    name: String,
}

/// The HLSL of `entry_point`, for shader model 6.6.
///
/// A resource at `@group(g) @binding(b)` is at register `b` of space `g`. What a shader reads out of
/// a buffer is not checked in the code: the engine binds each through a descriptor, which bounds it.
pub(crate) fn hlsl(
    module: &naga::Module,
    info: &naga::valid::ModuleInfo,
    entry_point: &EntryPoint,
) -> Result<Hlsl, CompileError> {
    let at = |space, register| hlsl::BindTarget {
        space,
        register,
        ..hlsl::BindTarget::default()
    };
    let mut binding_map = hlsl::BindingMap::default();
    let mut sampler_buffer_binding_map = hlsl::SamplerIndexBufferBindingMap::default();
    for resource in &entry_point.resources {
        // The compiler has refused a group beyond the engine's.
        let space = resource.group as u8;
        binding_map.insert(
            naga::ResourceBinding {
                group: resource.group,
                binding: resource.binding,
            },
            at(space, resource.binding),
        );
        if let ResourceType::Sampler | ResourceType::ComparisonSampler = resource.ty {
            sampler_buffer_binding_map.insert(
                hlsl::SamplerIndexBufferKey {
                    group: resource.group,
                },
                at(ENGINE_SPACE, resource.group),
            );
        }
    }
    let options = hlsl::Options {
        shader_model: hlsl::ShaderModel::V6_6,
        binding_map,
        fake_missing_bindings: false,
        special_constants_binding: Some(at(ENGINE_SPACE, 0)),
        sampler_heap_target: hlsl::SamplerHeapBindTargets {
            standard_samplers: at(ENGINE_SPACE, 0),
            comparison_samplers: at(COMPARISON_SPACE, 0),
        },
        sampler_buffer_binding_map,
        restrict_indexing: true,
        force_loop_bounding: true,
        ..hlsl::Options::default()
    };
    let refused = |message| CompileError::Write {
        entry_point: entry_point.to_string(),
        language: "HLSL",
        message,
    };
    let (module, info) = crate::alone(module, info, entry_point).map_err(refused)?;
    let pipeline = hlsl::PipelineOptions {
        entry_point: Some((stage(entry_point), entry_point.name.clone())),
    };
    let mut source = String::new();
    // No fragment shader is given to a vertex one: the code of each stands alone, and
    // `slime-gfx` refuses a pipeline whose two do not then fit.
    let written = hlsl::Writer::new(&mut source, &options, &pipeline)
        .write(&module, &info, None)
        .map_err(|error| refused(error.to_string()))?;
    let name = match written.entry_point_names.into_iter().next() {
        Some(Ok(name)) => name,
        Some(Err(error)) => return Err(refused(error.to_string())),
        None => return Err(refused("naga wrote no entry point".to_owned())),
    };
    Ok(Hlsl { source, name })
}

/// DXC, Microsoft's compiler of HLSL, run as a program.
#[derive(Clone, Debug)]
pub struct Dxc {
    program: OsString,
}

impl Dxc {
    /// The DXC at `program`: a whole path, or a name that the system looks for.
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
        }
    }

    /// The signed container of DXIL that DXC makes of `hlsl`, the source of `entry_point`.
    pub(crate) fn compile(
        &self,
        entry_point: &EntryPoint,
        hlsl: &Hlsl,
    ) -> Result<Vec<u8>, CompileError> {
        let refused = |message| CompileError::Write {
            entry_point: entry_point.to_string(),
            language: "DXIL",
            message,
        };
        let directory = Temporary::new().map_err(CompileError::Dxc)?;
        fs::write(directory.0.join("shader.hlsl"), &hlsl.source).map_err(CompileError::Dxc)?;
        let profile = match entry_point.stage {
            slime_shader::Stage::Vertex => "vs_6_6",
            slime_shader::Stage::Fragment => "ps_6_6",
        };
        let output = Command::new(&self.program)
            // The names that DXC may write in what it makes are then the same on every machine.
            .current_dir(&directory.0)
            // naga writes HLSL 2018, as wgpu asks DXC for.
            .args(["-HV", "2018", "-Ges", "-no-warnings", "-Qstrip_reflect"])
            .args([
                "-T",
                profile,
                "-E",
                &hlsl.name,
                "-Fo",
                "shader.dxil",
                "shader.hlsl",
            ])
            .output()
            .map_err(CompileError::Dxc)?;
        if !output.status.success() {
            return Err(refused(
                String::from_utf8_lossy(&output.stderr)
                    .trim_end()
                    .to_owned(),
            ));
        }
        let container = fs::read(directory.0.join("shader.dxil")).map_err(CompileError::Dxc)?;
        if !is_signed(&container) {
            return Err(refused(
                "DXC left it unsigned, and Direct3D 12 would refuse it".to_owned(),
            ));
        }
        Ok(container)
    }
}

/// Whether `container` is one of DXIL whose digest its validator wrote: 16 bytes after its first 4,
/// zeros where nothing checked it.
fn is_signed(container: &[u8]) -> bool {
    container.starts_with(b"DXBC")
        && container
            .get(4..20)
            .is_some_and(|digest| digest.iter().any(|&byte| byte != 0))
}

/// A directory of its own under the system's temporary one, deleted when it is dropped.
struct Temporary(PathBuf);

impl Temporary {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("slime-shader-{}-{next}", process::id()));
        // It fails where the directory exists: what another program left there is not used.
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        // Nothing is lost but room in the temporary directory, which the system empties.
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Shader;

    const SHADER: &str = "
struct Values { color: vec4<f32> }
struct Passed {
    @builtin(position) position: vec4<f32>,
    @location(1) b: vec2<f32>,
    @location(0) a: vec2<f32>,
}

@group(0) @binding(0) var<uniform> values: Values;
@group(1) @binding(2) var<storage, read> many: array<vec4<f32>>;
@group(2) @binding(3) var image: texture_2d<f32>;
@group(2) @binding(4) var linear: sampler;
@group(3) @binding(5) var depth: texture_depth_2d;
@group(3) @binding(6) var compared: sampler_comparison;

@vertex
fn vs_main(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> Passed {
    return Passed(many[instance], vec2<f32>(f32(vertex)), vec2<f32>());
}

@fragment
fn fs_main(input: Passed) -> @location(0) vec4<f32> {
    let lit = textureSampleCompare(depth, compared, input.b, 0.5);
    return textureSample(image, linear, input.a) * values.color * lit;
}
";

    /// The registers that the Direct3D 12 backend will bind, which the compiled code freezes.
    #[test]
    fn each_resource_is_at_the_register_that_the_rules_say() {
        let shader = Shader::read(SHADER).expect("it compiles");
        let hlsl_of = |index: usize| {
            let entry_point = &shader.entry_points[index];
            hlsl(&shader.module, &shader.info, entry_point)
                .expect("naga writes it")
                .source
        };
        let (vertex, fragment) = (hlsl_of(0), hlsl_of(1));
        for (source, declared) in [
            (
                &vertex,
                "ConstantBuffer<NagaConstants> _NagaConstants: register(b0, space4);",
            ),
            (&vertex, "many : register(t2, space1);"),
            (&fragment, "cbuffer values : register(b0)"),
            (&fragment, "image : register(t3, space2);"),
            (&fragment, "depth : register(t5, space3);"),
            (
                &fragment,
                "SamplerState nagaSamplerHeap[2048]: register(s0, space4);",
            ),
            (
                &fragment,
                "SamplerComparisonState nagaComparisonSamplerHeap[2048]: register(s0, space5);",
            ),
            (
                &fragment,
                "nagaGroup2SamplerIndexArray : register(t2, space4);",
            ),
            (
                &fragment,
                "nagaGroup3SamplerIndexArray : register(t3, space4);",
            ),
            (&fragment, "nagaSamplerHeap[nagaGroup2SamplerIndexArray[4]]"),
            (
                &fragment,
                "nagaComparisonSamplerHeap[nagaGroup3SamplerIndexArray[6]]",
            ),
        ] {
            assert!(
                source.contains(declared),
                "{source}\nshould hold: {declared}"
            );
        }
    }

    #[test]
    fn a_container_without_a_digest_is_not_signed() {
        let mut container = b"DXBC".to_vec();
        assert!(!is_signed(&container));
        container.extend([0; 28]);
        assert!(!is_signed(&container));
        container[19] = 1;
        assert!(is_signed(&container));
        container[0] = b'?';
        assert!(!is_signed(&container));
    }
}
