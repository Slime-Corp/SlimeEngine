//! A material as cooked.
#![no_main]

#[path = "../../crates/slime-assets/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::materials, fuzzed::material);
