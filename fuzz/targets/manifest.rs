//! The manifest of a directory of cooked data.
#![no_main]

#[path = "../../crates/slime-assets/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::manifests, fuzzed::manifest);
