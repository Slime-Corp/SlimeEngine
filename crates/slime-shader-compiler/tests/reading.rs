//! What the compiler reads of a shader, and what it refuses: what the engine never gives one, so
//! that a shader which compiles draws on every GPU that the engine takes.

use slime_shader::{
    Code, EntryPoint, Interpolation, NumberKind, Resource, ResourceType, Stage, ValueType, Variable,
};
use slime_shader_compiler::{Shader, package};

/// The message with which `wgsl` is refused.
#[track_caller]
fn refused(wgsl: &str) -> String {
    match package(wgsl) {
        Ok(_) => panic!("it compiles:\n{wgsl}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_source_that_does_not_compile_is_refused_with_its_position() {
    for (wgsl, position) in [
        // The language, a name that is unknown, then a type that does not fit, told at its function.
        ("\n@fragment fn main( -> {}", "wgsl:2:20"),
        ("fn main() {\n    let x = unknown;\n}", "wgsl:2:13"),
        ("fn main() -> f32 {\n    return 1u;\n}", "wgsl:1:1"),
    ] {
        let message = refused(wgsl);
        assert!(
            message.contains(position),
            "{message}\nshould hold: {position}"
        );
    }
}

#[test]
fn what_the_engine_never_gives_is_refused() {
    for (wgsl, words) in [
        (
            "@group(4) @binding(0) var<uniform> far: vec4<f32>;",
            "`far` is at @group(4), where the engine numbers them below 4",
        ),
        (
            "override count: u32;",
            "the override `count` has no value, and the engine gives it none",
        ),
        (
            "@compute @workgroup_size(1) fn cs() {}",
            "`cs` is a Compute shader",
        ),
        (
            "@fragment fn fs(@builtin(sample_mask) mask: u32) -> @location(0) vec4<f32> {
                 return vec4<f32>(f32(mask));
             }",
            "@builtin(sample_mask)",
        ),
        (
            "@fragment fn fs() -> @builtin(sample_mask) u32 { return 1u; }",
            "@builtin(sample_mask)",
        ),
        // No binding of the engine's is written by a shader, nor holds integers.
        (
            "@group(0) @binding(2) var<storage, read_write> written: array<u32>;
             @fragment fn fs() { written[0] = 1u; }",
            "fragment shader `fs` declares `written`, at @group(0) @binding(2), in a way that no \
             binding of the engine's takes",
        ),
        (
            "@group(0) @binding(3) var numbers: texture_2d<u32>;
             @fragment fn fs() -> @location(0) vec4<u32> {
                 return textureLoad(numbers, vec2<u32>(0u), 0);
             }",
            "fragment shader `fs` declares `numbers`, at @group(0) @binding(3)",
        ),
    ] {
        let message = refused(wgsl);
        assert!(message.contains(words), "{message}\nshould hold: {words}");
    }
}

/// wgpu refused them, on a device opened without the feature that brings each: nothing may now let
/// them through, since the driver would be the first to see them.
#[test]
fn what_an_optional_feature_of_gpus_brings_is_refused() {
    for wgsl in [
        "enable f16; @fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(f32(1.0h)); }",
        "@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(f32(1.0lf)); }",
        "enable dual_source_blending;
         struct Colors {
             @location(0) @blend_src(0) a: vec4<f32>,
             @location(0) @blend_src(1) b: vec4<f32>,
         }
         @fragment fn fs() -> Colors { return Colors(); }",
        "enable subgroups;
         @fragment fn fs(@location(0) value: f32) -> @location(0) vec4<f32> {
             return vec4<f32>(subgroupAdd(value));
         }",
        "@group(0) @binding(0) var textures: binding_array<texture_2d<f32>, 4>;
         @fragment fn fs() -> @location(0) vec4<f32> {
             return textureLoad(textures[1], vec2<u32>(0u), 0);
         }",
        "enable clip_distances;
         struct Clipped {
             @builtin(position) position: vec4<f32>,
             @builtin(clip_distances) distances: array<f32, 1>,
         }
         @vertex fn vs() -> Clipped { return Clipped(); }",
        "enable primitive_index;
         @fragment fn fs(@builtin(primitive_index) index: u32) -> @location(0) vec4<f32> {
             return vec4<f32>(f32(index));
         }",
        // Shading each sample by itself.
        "@fragment fn fs(@builtin(sample_index) index: u32) -> @location(0) vec4<f32> {
             return vec4<f32>(f32(index));
         }",
        "@fragment fn fs(@location(0) @interpolate(perspective, sample) value: f32)
             -> @location(0) vec4<f32> {
             return vec4<f32>(value);
         }",
    ] {
        refused(wgsl);
    }
}

const SHADER: &str = "
struct Values {
    color: vec4<f32>,
    strength: f32,
}
struct Passed {
    @builtin(position) position: vec4<f32>,
    @location(1) @interpolate(flat) id: vec2<u32>,
    @location(0) uv: vec2<f32>,
}

override twice: f32 = 2.0;

@group(0) @binding(0) var<uniform> values: Values;
@group(1) @binding(2) var<storage, read> many: array<vec4<f32>>;
@group(1) @binding(3) var image: texture_2d<f32>;
@group(1) @binding(4) var linear: sampler;

@vertex
fn vs_main(@location(3) position: vec3<f32>, @builtin(vertex_index) index: u32) -> Passed {
    return Passed(vec4<f32>(position, 1.0) * many[index], vec2<u32>(index), position.xy);
}

fn shaded(uv: vec2<f32>) -> vec4<f32> {
    return textureSample(image, linear, uv) * values.strength * twice;
}

@fragment
fn fs_main(input: Passed, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    return shaded(input.uv) + select(0.0, 1.0, front) * f32(input.id.x);
}

@fragment
fn fs_depth() -> @builtin(frag_depth) f32 {
    return 0.5;
}
";

fn resource(group: u32, binding: u32, name: &str, ty: ResourceType) -> Resource {
    Resource {
        group,
        binding,
        name: name.to_owned(),
        ty,
    }
}

fn variable(
    location: u32,
    kind: NumberKind,
    components: u8,
    interpolation: Interpolation,
) -> Variable {
    Variable {
        location,
        ty: ValueType { kind, components },
        interpolation,
    }
}

#[test]
fn a_package_tells_what_each_entry_point_asks_for() {
    let passed = vec![
        variable(0, NumberKind::Float, 2, Interpolation::Perspective),
        variable(1, NumberKind::Unsigned, 2, Interpolation::Flat),
    ];
    let package = package(SHADER).expect("it compiles");
    assert_eq!(package.wgsl, SHADER);
    assert_eq!(matches!(package.code, Code::None), cfg!(windows));
    assert_eq!(
        package.entry_points,
        [
            EntryPoint {
                name: "vs_main".to_owned(),
                stage: Stage::Vertex,
                // One element of the array, whatever its length.
                resources: vec![resource(
                    1,
                    2,
                    "many",
                    ResourceType::StorageBuffer { size: 16 }
                )],
                inputs: vec![variable(3, NumberKind::Float, 3, Interpolation::None)],
                outputs: passed.clone(),
                counted_builtins: 0,
                reads_position: false,
                writes_depth: false,
            },
            EntryPoint {
                name: "fs_main".to_owned(),
                stage: Stage::Fragment,
                // Those of what it calls, the uniform values rounded to 16 bytes.
                resources: vec![
                    resource(0, 0, "values", ResourceType::UniformBuffer { size: 32 }),
                    resource(1, 3, "image", ResourceType::Texture),
                    resource(1, 4, "linear", ResourceType::Sampler),
                ],
                inputs: passed,
                outputs: vec![variable(0, NumberKind::Float, 4, Interpolation::None)],
                counted_builtins: 1,
                reads_position: true,
                writes_depth: false,
            },
            EntryPoint {
                name: "fs_depth".to_owned(),
                stage: Stage::Fragment,
                resources: Vec::new(),
                inputs: Vec::new(),
                outputs: Vec::new(),
                counted_builtins: 0,
                reads_position: false,
                writes_depth: true,
            },
        ]
    );
}

#[test]
fn a_package_for_vulkan_holds_a_module_of_spir_v_1_4_for_each_entry_point() {
    let shader = Shader::read(SHADER).expect("it compiles");
    let package = shader.for_vulkan().expect("naga writes it");
    let Code::SpirV(modules) = &package.code else {
        panic!("no SPIR-V");
    };
    assert_eq!(modules.len(), package.entry_points.len());
    for module in modules {
        // The magic number, then the version, as SPIR-V's specification orders them.
        assert_eq!(module[..2], [0x0723_0203, 0x0001_0400]);
    }
}
