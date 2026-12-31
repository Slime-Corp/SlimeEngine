//! Sources damaged (`docs/rules/engine/files-read.md`): a GLB file, PNG and JPEG images, and a
//! metadata file, each valid, cut at every byte, its bytes changed and mutated at random, are refused
//! or imported, as the cooker imports them, into what a game reads, and never make it panic.

#[path = "../../slime-assets/tests/common/damage.rs"]
mod damage;
#[path = "common/fuzzed.rs"]
mod fuzzed;

use damage::try_reader;

#[test]
fn damaged_images_are_refused_or_decoded_never_a_panic() {
    try_reader("png_image", &fuzzed::pngs(), fuzzed::png_image);
    try_reader("jpeg_image", &fuzzed::jpegs(), fuzzed::jpeg_image);
}

#[test]
fn a_damaged_metadata_file_is_refused_or_read_never_a_panic() {
    try_reader(
        "metadata_file",
        &fuzzed::metadata_files(),
        fuzzed::metadata_file,
    );
}

#[test]
fn a_damaged_glb_file_is_refused_or_imported_never_a_panic() {
    try_reader("glb", &fuzzed::glbs(), fuzzed::glb);
}
