//! A mesh as cooked.
#![no_main]

#[path = "../../crates/slime-assets/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::meshes, fuzzed::mesh);
