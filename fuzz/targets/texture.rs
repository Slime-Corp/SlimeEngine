//! A texture as cooked, a KTX2 file.
#![no_main]

#[path = "../../crates/slime-assets/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::textures, fuzzed::texture);
