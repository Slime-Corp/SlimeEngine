//! A level's own file, beside its part.
#![no_main]

#[path = "../../crates/slime-world/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::levels, fuzzed::level);
