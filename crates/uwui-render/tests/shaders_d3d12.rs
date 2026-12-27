//! The canvas's shader as Direct3D 12 reads it, kept in the repository (`src/d3d12/`), so that no
//! program holds or calls a compiler
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): `canvas.hlsl`, which
//! naga writes from `canvas.wgsl`, and the two programs that Windows' compiler of HLSL, FXC, makes of
//! it, `canvas.vs.dxbc` and `canvas.ps.dxbc`.
//!
//! On every system, a test says whether the HLSL kept is still what naga writes. On Windows, another
//! compiles it again: the programs kept are the same, byte for byte. After a change of the shader,
//! one command writes the files again:
//!
//! ```sh
//! cargo test -p uwui-render --test shaders_d3d12 -- --ignored
//! ```
//!
//! FXC runs on Windows alone: elsewhere, the command writes the HLSL, and the programs are those that
//! CI's Windows job publishes when its test fails, which leaves them in cargo's folder for tests.
//! A browser, which opens no file, runs none of them.
#![cfg(not(target_family = "wasm"))]
#![cfg_attr(
    windows,
    expect(unsafe_code, reason = "FXC is called through Windows' own library")
)]

use std::path::{Path, PathBuf};

use naga::back::hlsl::{
    BindTarget, Options, PipelineOptions, SamplerIndexBufferKey, ShaderModel, Writer,
};
use naga::front::wgsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};

/// The shader, and the function `word` that reads the store from a storage buffer, a raw buffer of
/// Direct3D's.
const SOURCES: [&str; 2] = ["src/canvas.wgsl", "src/read_buffer.wgsl"];

/// What naga writes from them.
const HLSL: &str = "src/d3d12/canvas.hlsl";

/// The first lines of [`HLSL`].
const HEADER: &str =
    "// Written by naga from canvas.wgsl, never by hand: tests/shaders_d3d12.rs says how.\n";

fn path(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(file)
}

fn read(file: &str) -> String {
    let text =
        std::fs::read_to_string(path(file)).unwrap_or_else(|error| panic!("{file}: {error}"));
    // A checkout on Windows may end lines its own way.
    text.replace("\r\n", "\n")
}

/// The canvas's shader in HLSL, for shader model 5.1, which every device of Direct3D 12 runs. Its
/// registers are those of the root signature that `src/d3d12/pipeline.rs` writes.
fn hlsl() -> String {
    let source: String = SOURCES.map(|file| read(file) + "\n").concat();
    let module = wgsl::parse_str(&source)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));
    let at = |register| BindTarget {
        register,
        ..BindTarget::default()
    };
    let binding = |group, binding| naga::ResourceBinding { group, binding };
    let options = Options {
        shader_model: ShaderModel::V5_1,
        binding_map: [
            (binding(0, 0), at(1)), // b1, the frame's values
            (binding(0, 1), at(0)), // t0, the store
            (binding(1, 0), at(1)), // t1, the image
            (binding(1, 1), at(0)), // the first of naga's samplers, s0 below
        ]
        .into(),
        // b0: Direct3D counts vertices from 0 in every draw, whatever its first one, which the shader
        // is then given apart.
        special_constants_binding: Some(at(0)),
        sampler_buffer_binding_map: [(SamplerIndexBufferKey { group: 1 }, at(9))].into(),
        fake_missing_bindings: false,
        // The shader holds no index within its array. Those of the store stay within what
        // `canvas.rs` wrote there: a draw's vertices are those of its items, and every item names the
        // one transform, whose words follow them; Direct3D holds them to the store's view too, past
        // which it reads zeros. That of a quad's six corners is taken modulo six.
        restrict_indexing: false,
        ..Options::default()
    };
    let mut text = HEADER.to_owned();
    Writer::new(&mut text, &options, &PipelineOptions { entry_point: None })
        .write(&module, &info, None)
        .expect("the shader has a form in HLSL");
    // naga finds samplers in a heap that holds all of a program's, through a buffer of their places.
    // The canvas has one, which its root signature holds.
    let heap = "\
SamplerState nagaSamplerHeap[2048]: register(s0, space0);
SamplerComparisonState nagaComparisonSamplerHeap[2048]: register(s0, space1);
StructuredBuffer<uint> nagaGroup1SamplerIndexArray : register(t9, space0);
static const SamplerState image_sampler = nagaSamplerHeap[nagaGroup1SamplerIndexArray[0]];
";
    assert_eq!(
        text.matches(heap).count(),
        1,
        "naga writes samplers otherwise than this file knows:\n{text}"
    );
    text.replace(heap, "SamplerState image_sampler : register(s0);\n")
}

#[test]
fn the_hlsl_kept_is_what_naga_writes_from_the_shader() {
    assert!(
        read(HLSL) == hlsl(),
        "{HLSL} is not what naga writes from {SOURCES:?} anymore: `cargo test -p uwui-render --test \
         shaders_d3d12 -- --ignored` writes it again"
    );
}

/// The programs kept, each with its stage's entry point and profile.
#[cfg(windows)]
mod programs {
    use std::ffi::c_void;

    use windows::Win32::Graphics::Direct3D::Fxc::{
        D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCOMPILER_STRIP_DEBUG_INFO,
        D3DCOMPILER_STRIP_REFLECTION_DATA, D3DCompile, D3DStripShader,
    };
    use windows::Win32::Graphics::Direct3D::{ID3DBlob, ID3DInclude};
    use windows::core::{PCSTR, s};

    use super::*;

    const PROGRAMS: [(&str, PCSTR, PCSTR); 2] = [
        ("canvas.vs.dxbc", s!("vs_main"), s!("vs_5_1")),
        ("canvas.ps.dxbc", s!("fs_main"), s!("ps_5_1")),
    ];

    /// The bytes of `blob`.
    fn bytes(blob: &ID3DBlob) -> &[u8] {
        // SAFETY: a blob is a buffer of that size, which lives as long as it and which nothing writes
        // once a compiler gave it.
        unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize()) }
    }

    /// What FXC makes of the kept HLSL: each program by its file's name.
    pub fn compiled() -> [(&'static str, Vec<u8>); 2] {
        let hlsl = read(HLSL);
        PROGRAMS.map(|(file, entry_point, profile)| {
            let (mut program, mut said) = (None, None);
            // SAFETY: the source is that many bytes, the names end with a nul, the two results are
            // written if they are made, and all live for the call.
            let made = unsafe {
                D3DCompile(
                    hlsl.as_ptr().cast::<c_void>(),
                    hlsl.len(),
                    s!("canvas.hlsl"),
                    None,
                    None::<&ID3DInclude>,
                    entry_point,
                    profile,
                    D3DCOMPILE_OPTIMIZATION_LEVEL3,
                    0,
                    &mut program,
                    Some(&mut said),
                )
            };
            if let Some(said) = &said {
                println!("{file}:\n{}", String::from_utf8_lossy(bytes(said)));
            }
            made.unwrap_or_else(|error| panic!("{file}: {error}"));
            let program = program.expect("a program compiled");
            // What names the source and its variables, for tools alone.
            let stripped = D3DCOMPILER_STRIP_DEBUG_INFO.0 | D3DCOMPILER_STRIP_REFLECTION_DATA.0;
            // SAFETY: the program is a live blob of that size.
            let program = unsafe {
                D3DStripShader(
                    program.GetBufferPointer(),
                    program.GetBufferSize(),
                    stripped as u32,
                )
            }
            .unwrap_or_else(|error| panic!("{file}: {error}"));
            (file, bytes(&program).to_vec())
        })
    }

    #[test]
    fn the_programs_kept_are_what_fxc_makes_of_the_hlsl() {
        let mut differ = Vec::new();
        for (file, program) in compiled() {
            let kept = std::fs::read(path("src/d3d12").join(file)).unwrap_or_default();
            println!("{file}: {} bytes, {} kept", program.len(), kept.len());
            if kept != program {
                let made = Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
                std::fs::write(&made, program).expect("cargo's folder for tests is written");
                differ.push(made);
            }
        }
        assert!(
            differ.is_empty(),
            "FXC makes other programs of {HLSL} than those kept beside it; it made {differ:?}, to be \
             kept in their place"
        );
    }
}

#[test]
#[ignore = "writes the files that the other tests read"]
fn write_the_files_again() {
    std::fs::write(path(HLSL), hlsl()).expect("written");
    #[cfg(windows)]
    for (file, program) in programs::compiled() {
        std::fs::write(path("src/d3d12").join(file), program).expect("written");
    }
    if !cfg!(windows) {
        eprintln!("{HLSL} is written; its programs are compiled on Windows alone");
    }
}
