//! The metadata file of a source.
#![no_main]

#[path = "../../crates/slime-cook/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::metadata_files, fuzzed::metadata_file);
