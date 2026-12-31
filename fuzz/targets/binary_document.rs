//! A document in the engine's binary encoding.
#![no_main]

#[path = "../../crates/slime-serialize/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::binary_documents, fuzzed::binary_document);
