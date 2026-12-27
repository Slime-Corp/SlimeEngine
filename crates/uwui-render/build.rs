//! Turns the canvas's shader into SPIR-V, the form that Vulkan reads, for the `vulkan` feature
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`). Without
//! it, this script does nothing: the other interfaces' forms are kept in the repository, or made by the
//! browser.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    #[cfg(feature = "vulkan")]
    spirv::write();
}

#[cfg(feature = "vulkan")]
mod spirv {
    use std::path::Path;

    use naga::back::spv;
    use naga::proc::{BoundsCheckPolicies, BoundsCheckPolicy};
    use naga::valid::{Capabilities, ValidationFlags, Validator};
    use naga::{ShaderStage, front::wgsl};

    /// The shader, and the function `word` that reads the store from a storage buffer, which every
    /// Vulkan device reads in both stages.
    const SOURCES: [&str; 2] = ["src/canvas.wgsl", "src/read_buffer.wgsl"];

    /// Writes each stage of the canvas's shader into the build's folder, as a Rust array of the
    /// words of its SPIR-V: `canvas.vert.rs` and `canvas.frag.rs`.
    ///
    /// Each stage is a module of its own: drivers of Qualcomm's compile a module of two wrongly.
    pub fn write() {
        let mut source = String::new();
        for path in SOURCES {
            println!("cargo::rerun-if-changed={path}");
            source += &std::fs::read_to_string(path).expect("the crate holds its shaders");
            source.push('\n');
        }
        let module = wgsl::parse_str(&source)
            .unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));
        let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));
        let options = spv::Options {
            // What Vulkan 1.1 reads, the oldest version that the renderer draws with.
            lang_version: (1, 3),
            // y down, as Vulkan's clip space has it. No name on the values that go from a stage to
            // the other: some drivers read them as part of the interface.
            flags: spv::WriterFlags::ADJUST_COORDINATE_SPACE,
            bounds_check_policies: BoundsCheckPolicies {
                // The store's words are read by indices that the canvas writes itself, each within what
                // it wrote: a batch's items, their fields, and the constant transforms that they
                // name. A check of each, once a pixel, took a fifth of the GPU's time
                // (`docs/measurements.md`).
                buffer: BoundsCheckPolicy::Unchecked,
                // The six corners of a quad alone, indexed modulo six.
                index: BoundsCheckPolicy::Unchecked,
                ..BoundsCheckPolicies::default()
            },
            // The shader divides by constants alone.
            emit_int_div_checks: false,
            // The groups and bindings of the WGSL, which naga calls missing where nothing maps them.
            fake_missing_bindings: true,
            ..spv::Options::default()
        };
        let folder = std::env::var_os("OUT_DIR").expect("cargo gives a build script its folder");
        for (stage, entry_point, file) in [
            (ShaderStage::Vertex, "vs_main", "canvas.vert.rs"),
            (ShaderStage::Fragment, "fs_main", "canvas.frag.rs"),
        ] {
            let stage = spv::PipelineOptions {
                shader_stage: stage,
                entry_point: entry_point.to_owned(),
            };
            let words = spv::write_vec(&module, &info, &options, Some(&stage))
                .unwrap_or_else(|error| panic!("{entry_point}: {error}"));
            std::fs::write(Path::new(&folder).join(file), format!("{words:?}"))
                .expect("the build's folder is written");
        }
    }
}
