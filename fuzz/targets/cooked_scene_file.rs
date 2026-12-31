//! A scene file as cooked, spawned in a world.
#![no_main]

#[path = "../../crates/slime-world/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::cooked_scene_files, fuzzed::cooked_scene_file);
