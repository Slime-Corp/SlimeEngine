//! The record of a save of a level that was cut, followed.
#![no_main]

#[path = "../../crates/slime-editor/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::save_records, fuzzed::save_record);
