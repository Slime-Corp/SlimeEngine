//! The editor's journal, played again.
#![no_main]

#[path = "../../crates/slime-editor/tests/common/fuzzed.rs"]
#[allow(dead_code)]
mod fuzzed;

slime_fuzz::target!(fuzzed::journals, read);

/// Reads `bytes` as they are, then with their seals made again: a change within a sealed entry is
/// else read as a cut, and goes no further.
fn read(bytes: &[u8]) {
    fuzzed::journal(bytes);
    fuzzed::journal_resealed(bytes);
}
