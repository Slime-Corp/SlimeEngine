//! A world's files damaged (`docs/rules/engine/files-read.md`): a save, the files of a level, one of
//! the layout before, scenes as cooked and a command, cut at every byte, their bytes changed and
//! mutated at random, are refused or read, say the same once written back, and never make the world
//! panic.

#[path = "../../slime-assets/tests/common/damage.rs"]
mod damage;
#[path = "common/fuzzed.rs"]
mod fuzzed;

use damage::try_reader;

#[test]
fn a_damaged_save_is_refused_or_loaded_never_a_panic() {
    try_reader("save", &fuzzed::saves(), fuzzed::save);
}

#[test]
fn a_level_whose_file_is_damaged_is_refused_or_written_back_the_same() {
    try_reader("level", &fuzzed::levels(), fuzzed::level);
}

#[test]
fn a_level_whose_part_is_damaged_is_refused_or_written_back_the_same() {
    try_reader("part", &fuzzed::parts(), fuzzed::part);
}

#[test]
fn a_damaged_file_of_layout_1_is_refused_or_converted_into_one_that_says_the_same() {
    try_reader(
        "earlier_scene",
        &fuzzed::earlier_scenes(),
        fuzzed::earlier_scene,
    );
}

#[test]
fn a_damaged_cooked_scene_is_refused_or_spawned_never_a_panic() {
    try_reader(
        "cooked_scene",
        &fuzzed::cooked_scenes(),
        fuzzed::cooked_scene,
    );
}

#[test]
fn a_damaged_cooked_scene_file_is_refused_or_spawned_never_a_panic() {
    try_reader(
        "cooked_scene_file",
        &fuzzed::cooked_scene_files(),
        fuzzed::cooked_scene_file,
    );
}

#[test]
fn a_damaged_command_is_refused_or_applied_and_undone() {
    try_reader("command", &fuzzed::commands(), fuzzed::command);
}
