//! The editor's journal, played again.
#![no_main]

#[path = "../../crates/slime-editor/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::journals, fuzzed::journal);
