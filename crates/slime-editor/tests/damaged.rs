//! What the editor reads beside a level, damaged (`docs/rules/engine/files-read.md`): its journal, and
//! the record of a save cut, which comes with a folder that anyone may have made. Cut at every byte,
//! their bytes changed and mutated at random, they are refused, the level untouched, or followed
//! within its directory, and never make the editor panic.

#[path = "../../slime-assets/tests/common/damage.rs"]
mod damage;
#[path = "common/fuzzed.rs"]
mod fuzzed;

use damage::try_reader;

#[test]
fn a_damaged_journal_is_refused_or_played_never_a_panic() {
    try_reader("journal", &fuzzed::journals(), fuzzed::journal);
}

/// What is changed in a sealed entry is read only once it is sealed again.
#[test]
fn a_damaged_journal_sealed_again_is_refused_or_played_never_a_panic() {
    let sealed = fuzzed::journals().swap_remove(0);
    try_reader("journal", &[sealed], fuzzed::journal_resealed);
}

#[test]
fn a_damaged_record_of_a_save_is_refused_or_followed_within_the_level() {
    try_reader("save_record", &fuzzed::save_records(), fuzzed::save_record);
}
