//! A command of the editor's journal and of its tools.
#![no_main]

#[path = "../../crates/slime-world/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::commands, fuzzed::command);
