//! A document as a text, which most of the engine's files are.
#![no_main]

#[path = "../../crates/slime-serialize/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::documents, fuzzed::document);
