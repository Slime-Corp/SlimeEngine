//! The canvas's shader as Metal's path keeps it in `src/metal`: `canvas.metal`, its source in
//! Metal's language, as naga writes it here from `canvas.wgsl` and `read_buffer.wgsl`; and
//! `canvas.metallib`, the library that Apple's compiler made of that source, which the crate holds.
//!
//! On every system, a test says whether the source kept is still what naga writes. When it is not,
//! one command writes both files again, on a Mac with Xcode:
//!
//! ```sh
//! cargo test -p uwui-render --no-default-features --features metal --test shader_metal -- --ignored
//! ```
//!
//! CI runs that command on macOS, with one version of Xcode, which it names, and fails if a file
//! changed: from one source, one version of the compiler writes the same bytes, and another version
//! may not. It gives the files that it wrote as an artifact, for who has no Mac.

use naga::ResourceBinding;
use naga::back::msl::{
    self, BindSamplerTarget, BindTarget, EntryPointResources, Options, PipelineOptions,
};
use naga::front::wgsl;
use naga::proc::{BoundsCheckPolicies, BoundsCheckPolicy};
use naga::valid::{Capabilities, ValidationFlags, Validator};

/// The shader, and the function `word` that reads the store from a storage buffer, which every
/// device of Metal's reads in both stages.
const SHADER: &str = concat!(
    include_str!("../src/canvas.wgsl"),
    "\n",
    include_str!("../src/read_buffer.wgsl")
);

/// The canvas's shader in Metal's language, both stages.
fn written() -> String {
    let module =
        wgsl::parse_str(SHADER).unwrap_or_else(|error| panic!("{}", error.emit_to_string(SHADER)));
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string(SHADER)));
    let at = |group, binding| ResourceBinding { group, binding };
    let buffer = |slot| BindTarget {
        buffer: Some(slot),
        ..BindTarget::default()
    };
    // The places that `src/metal/pipeline.rs` names (`slot`), the same in both stages.
    let resources = EntryPointResources {
        resources: [
            (at(0, 0), buffer(0)),
            (at(0, 1), buffer(1)),
            (
                at(1, 0),
                BindTarget {
                    texture: Some(0),
                    ..BindTarget::default()
                },
            ),
            (
                at(1, 1),
                BindTarget {
                    sampler: Some(BindSamplerTarget::Resource(0)),
                    ..BindTarget::default()
                },
            ),
        ]
        .into(),
        // How many bytes the store holds: naga declares it for every array without a length.
        // Nothing reads it, no read being checked (below), and nothing is bound there.
        sizes_buffer: Some(2),
        ..EntryPointResources::default()
    };
    let options = Options {
        // The language of macOS 15, the oldest that uwui supports (ADR-0342).
        lang_version: (3, 2),
        per_entry_point_map: ["vs_main", "fs_main"]
            .map(|stage| (stage.to_owned(), resources.clone()))
            .into(),
        fake_missing_bindings: false,
        bounds_check_policies: BoundsCheckPolicies {
            // Every read of the store lies within what its draw wrote there, so that none is
            // checked, at each of the many reads of a pixel: a field, of nine, of an item that the
            // draw names by its vertices, all of them below the count written (`Canvas::batches`),
            // or a transform that an item names, written after the items (`store_bytes`). A test of
            // `src/canvas.rs` holds the crate to it.
            buffer: BoundsCheckPolicy::Unchecked,
            // The six corners of a quad alone, indexed modulo six.
            index: BoundsCheckPolicy::Unchecked,
            ..BoundsCheckPolicies::default()
        },
        // The shader divides by constants alone.
        emit_int_div_checks: false,
        ..Options::default()
    };
    let (text, _) = msl::write_string(&module, &info, &options, &PipelineOptions::default())
        .unwrap_or_else(|error| panic!("{error}"));
    text
}

#[test]
fn the_source_kept_is_what_naga_writes_of_the_canvas_s_shader() {
    assert!(
        include_str!("../src/metal/canvas.metal") == written(),
        "the canvas's shader, or what naga makes of it, changed since `src/metal` was written: \
         write it again, as this file says"
    );
}

#[test]
fn the_library_kept_is_one_of_metal_s() {
    assert!(
        include_bytes!("../src/metal/canvas.metallib").starts_with(b"MTLB"),
        "`src/metal/canvas.metallib` is not what Apple's compiler writes: write it again, as this \
         file says"
    );
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "a tool: it writes `src/metal` again with Apple's compiler"]
fn write_what_is_kept() {
    use std::ffi::OsStr;
    use std::path::Path;
    use std::process::Command;

    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/metal");
    // From that folder, by the files' names alone: the compiler may write the path that it is given
    // into what it makes.
    let run = |arguments: &[&OsStr]| {
        let status = Command::new("xcrun")
            .args(["--sdk", "macosx"])
            .args(arguments)
            .current_dir(&folder)
            .status()
            .expect("Xcode is installed");
        assert!(status.success(), "{arguments:?}: {status}");
    };
    let object = Path::new(env!("CARGO_TARGET_TMPDIR")).join("canvas.air");
    std::fs::write(folder.join("canvas.metal"), written()).expect("written");
    run(&["metal", "--version"].map(OsStr::new));
    run(&[
        "metal".as_ref(),
        // The language that naga wrote, and the oldest macOS that uwui supports (ADR-0342).
        "-std=metal3.2".as_ref(),
        "-mmacosx-version-min=15.0".as_ref(),
        "-O2".as_ref(),
        "-c".as_ref(),
        "canvas.metal".as_ref(),
        "-o".as_ref(),
        object.as_ref(),
    ]);
    run(&[
        "metallib".as_ref(),
        object.as_ref(),
        "-o".as_ref(),
        "canvas.metallib".as_ref(),
    ]);
}
