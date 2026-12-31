//! A scene file of the layout before, converted.
#![no_main]

#[path = "../../crates/slime-world/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::earlier_scenes, fuzzed::earlier_scene);
