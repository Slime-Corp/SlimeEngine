//! Documents damaged (`docs/rules/engine/files-read.md`): a valid document, as a text and in the
//! binary encoding, cut at every byte, its bytes changed and mutated at random, is refused or read,
//! leniently and strictly, and its comments kept, and never makes the reader panic.

#[path = "../../slime-assets/tests/common/damage.rs"]
mod damage;
#[path = "common/fuzzed.rs"]
mod fuzzed;

use damage::try_reader;

#[test]
fn a_damaged_document_is_refused_or_read_never_a_panic() {
    try_reader("document", &fuzzed::documents(), fuzzed::document);
}

#[test]
fn a_damaged_binary_document_is_refused_or_read_never_a_panic() {
    try_reader(
        "binary_document",
        &fuzzed::binary_documents(),
        fuzzed::binary_document,
    );
}
