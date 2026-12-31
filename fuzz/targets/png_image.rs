//! A PNG image, decoded and cooked.
#![no_main]

#[path = "../../crates/slime-cook/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::pngs, fuzzed::png_image);
