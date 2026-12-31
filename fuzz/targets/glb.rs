//! A glTF file, imported and cooked.
#![no_main]

#[path = "../../crates/slime-cook/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::glbs, fuzzed::glb);
