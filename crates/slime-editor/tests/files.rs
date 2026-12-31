//! A level of several files in the editor's core: opened whole, changed, cut, saved and recovered
//! (`docs/adr/0362-levels-of-several-files.md`,
//! `docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`).

#[path = "common/seals.rs"]
mod seals;

use std::fs;
use std::path::PathBuf;

use seals::resealed;
use slime_assets::AssetId;
use slime_editor::{EditError, Editor, Signature};
use slime_files::HeldFile;
use slime_world::{Command, PersistentId, SceneLibrary, World};

/// The yard: a well of its own, a gate and a lamp in the north, a pond in the south. The north was
/// written by hand, in another way than the engine's.
const FILES: [(&str, u128, &str); 3] = [
    (
        "yard.scene",
        1,
        r#"# The yard.

layout = 2

[assets]
north = { id = "00000000-0000-0000-0000-000000000002", path = "parts/north.scene" }
south = { id = "00000000-0000-0000-0000-000000000003", path = "south.scene" }

[parts.north]
scene = "north"

[parts.south]
scene = "south"

# Deep.
[entities.well]
components = { Name = "well" }
"#,
    ),
    (
        "parts/north.scene",
        2,
        r#"# The north, by hand.
layout = 2
[entities]
gate = { components = { Name = 'gate' } } # oak
# It flickers.
lamp = { components = { Name = 'lamp' } }
"#,
    ),
    (
        "south.scene",
        3,
        "layout = 2\n\n# Cold.\n[entities.pond]\ncomponents = { Name = \"pond\" }\n",
    ),
];

/// A directory of the test's own, which holds the yard's files and their metadata.
struct Yard {
    directory: PathBuf,
}

impl Yard {
    fn new(name: &str) -> Self {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-files-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(directory.join("parts")).expect("a directory of the test's own");
        for (file, id, text) in FILES {
            fs::write(directory.join(file), text).expect("written");
            let id = slime_cook::metadata::write(AssetId::from_u128(id));
            fs::write(directory.join(format!("{file}.meta")), id).expect("written");
        }
        Self { directory }
    }

    fn at(&self, file: &str) -> PathBuf {
        self.directory.join(file)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.at(file)).unwrap_or_else(|error| panic!("{file}: {error}"))
    }

    /// Whether the file `file` holds what it did as the test started.
    fn untouched(&self, file: &str) -> bool {
        FILES
            .iter()
            .any(|(name, _, text)| *name == file && self.read(file) == *text)
    }

    /// The names of the files of the directory and its parts', sorted, but the journal's.
    fn names(&self) -> Vec<String> {
        let mut files = Vec::new();
        for directory in [self.directory.clone(), self.at("parts")] {
            for entry in fs::read_dir(directory).expect("listed") {
                let path = entry.expect("an entry").path();
                if path.is_file() && !path.to_string_lossy().contains("journal") {
                    let name = path.strip_prefix(&self.directory).expect("within");
                    files.push(name.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        files.sort();
        files
    }

    fn open(&self) -> (World, Editor) {
        self.try_open().expect("opened")
    }

    fn try_open(&self) -> Result<(World, Editor), EditError> {
        let mut world = World::new();
        let file = self.at("yard.scene");
        let editor = Editor::open(&mut world, SceneLibrary::new(), &file, "yard")?;
        Ok((world, editor))
    }

    /// The yard opened with a journal kept in `journal`.
    fn journaled(&self) -> (World, Editor) {
        let (world, mut editor) = self.open();
        let held = HeldFile::hold(self.at("journal")).expect("held");
        editor.keep_journal(&world, held).expect("kept");
        (world, editor)
    }

    /// An editor recovered from the journal, which goes on with it.
    fn recover(&self) -> Result<(World, Editor), EditError> {
        let mut world = World::new();
        let held = HeldFile::hold(self.at("journal")).expect("held");
        let (scenes, file) = (SceneLibrary::new(), self.at("yard.scene"));
        let editor = Editor::resume(&mut world, scenes, &file, "yard", held)?;
        Ok((world, editor))
    }

    fn cook(&self) -> Result<(), String> {
        let cooked = self.directory.with_extension("cooked");
        let _ = fs::remove_dir_all(&cooked);
        let done = slime_cook::cook(&self.directory, &cooked);
        let _ = fs::remove_dir_all(&cooked);
        done.map(drop).map_err(|error| error.to_string())
    }
}

impl Drop for Yard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

fn id(text: &str) -> PersistentId {
    text.parse().expect("an identity")
}

fn step(world: &mut World, editor: &mut Editor, commands: Vec<Command>) {
    editor
        .apply(world, Signature::person(), "A step", commands, None)
        .expect("made");
}

fn undo(world: &mut World, editor: &mut Editor) {
    assert!(editor.undo(world, Signature::person()).expect("undone"));
}

fn redo(world: &mut World, editor: &mut Editor) {
    assert!(editor.redo(world, Signature::person()).expect("done again"));
}

fn to_file(entity: &str, file: &str) -> Command {
    Command::Reparent {
        entity: id(entity),
        parent: Some(id("yard")),
        rank: None,
        file: Some(file.to_owned()),
    }
}

fn rename(world: &mut World, editor: &mut Editor, entity: &str, name: &str) {
    let text = format!(
        "[SetProperty]\nentity = \"{entity}\"\ncomponent = \"Name\"\npath = \"0\"\n\
         value = \"{name}\"\n"
    );
    editor
        .apply_text(world, Signature::person(), "Rename", &[&text], None)
        .expect("made");
}

fn new_part(world: &mut World, editor: &mut Editor, part: &str) {
    let command = editor.new_part(world, part).expect("a file it can have");
    step(world, editor, vec![command]);
}

/// The level as the editor would write it: the text of each file.
fn texts(world: &mut World, editor: &Editor) -> Vec<String> {
    let texts = editor.texts(world).expect("written");
    texts.into_iter().map(|(_, text)| text).collect()
}

fn names(files: &[PathBuf], yard: &Yard) -> Vec<String> {
    let within = |file: &PathBuf| {
        let file = file.strip_prefix(&yard.directory).expect("within");
        file.to_string_lossy().replace('\\', "/")
    };
    files.iter().map(within).collect()
}

#[test]
fn a_level_opens_whole_and_a_save_writes_the_files_that_changed_alone() {
    let yard = Yard::new("whole");
    let (mut world, mut editor) = yard.open();
    assert_eq!(
        names(&editor.files(&world), &yard),
        ["yard.scene", "parts/north.scene", "south.scene"]
    );
    for entity in ["yard/well", "yard/gate", "yard/lamp", "yard/pond"] {
        assert!(world.find(&id(entity)).is_some(), "{entity}");
    }
    // Nothing changed: nothing is written, whatever way each file is written in.
    let saved = editor.write(&mut world).expect("written");
    assert_eq!(saved.files, [""; 0].map(PathBuf::from));
    assert!(FILES.iter().all(|(file, ..)| yard.untouched(file)));

    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    let saved = editor.write(&mut world).expect("written");
    assert_eq!(names(&saved.files, &yard), ["south.scene"]);
    assert_eq!(
        yard.read("south.scene"),
        "layout = 2\n\n# Cold.\n[entities.pond]\ncomponents = { Name = \"deep pond\" }\n"
    );
    assert!(yard.untouched("yard.scene") && yard.untouched("parts/north.scene"));
    assert_eq!(yard.names().len(), 6, "no record stays: {:?}", yard.names());
}

#[test]
fn an_entity_moved_to_another_file_goes_there_with_its_comments_and_comes_back() {
    let yard = Yard::new("moved");
    let (mut world, mut editor) = yard.open();
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "south")]);
    let saved = editor.write(&mut world).expect("written");
    assert_eq!(
        names(&saved.files, &yard),
        ["parts/north.scene", "south.scene"]
    );
    assert!(yard.untouched("yard.scene"));
    assert_eq!(
        yard.read("south.scene"),
        "layout = 2\n\n# Cold.\n[entities.pond]\ncomponents = { Name = \"pond\" }\n\n\
         # It flickers.\n[entities.lamp]\ncomponents = { Name = \"lamp\" }\n"
    );
    let north = yard.read("parts/north.scene");
    assert!(north.starts_with("# The north, by hand."), "{north}");
    assert!(
        north.contains("# oak") && !north.contains("flickers"),
        "{north}"
    );
    yard.cook().expect("the cooker takes it");
    undo(&mut world, &mut editor);
    editor.write(&mut world).expect("written");
    let north = yard.read("parts/north.scene");
    assert!(north.contains("# It flickers.\n[entities.lamp]"), "{north}");
    assert!(yard.untouched("south.scene"));
}

#[test]
fn a_file_is_made_by_the_save_and_withdrawn_once_undone() {
    let yard = Yard::new("made");
    let before = yard.names();
    let (mut world, mut editor) = yard.open();
    new_part(&mut world, &mut editor, "west");
    let moves = vec![to_file("yard/well", "west"), to_file("yard/gate", "west")];
    step(&mut world, &mut editor, moves);
    assert_eq!(
        yard.names(),
        before,
        "nothing touches the disk before the save"
    );
    assert_eq!(names(&editor.files(&world), &yard)[3], "west.scene");
    let saved = editor.write(&mut world).expect("written");
    let files = ["yard.scene", "parts/north.scene", "west.scene"];
    assert_eq!(names(&saved.files, &yard), files);
    let west = yard.read("west.scene");
    assert!(west.contains("# Deep.\n[entities.well]"), "{west}");
    assert!(west.contains("[entities.gate] # oak"), "{west}");
    yard.cook().expect("the cooker takes it, its metadata made");
    let (mut again, editor_again) = yard.open();
    assert_eq!(texts(&mut again, &editor_again), texts(&mut world, &editor));
    assert_eq!(world.first_difference(&again), None);

    // Undone, the next save withdraws it, kept aside with its metadata.
    undo(&mut world, &mut editor);
    undo(&mut world, &mut editor);
    editor.write(&mut world).expect("written");
    let kept = ["west.scene.meta.withdrawn", "west.scene.withdrawn"];
    let mut expected = before.clone();
    expected.extend(kept.map(str::to_owned));
    expected.sort();
    assert_eq!(yard.names(), expected);
    assert_eq!(yard.read("west.scene.withdrawn"), west);
    let own = yard.read("yard.scene");
    assert!(
        own.contains("# Deep.\n[entities.well]") && !own.contains("west"),
        "{own}"
    );
    // Done again, it is made again, under the ID that it had.
    let id = yard.read("west.scene.meta.withdrawn");
    redo(&mut world, &mut editor);
    redo(&mut world, &mut editor);
    editor.write(&mut world).expect("written");
    assert_eq!(
        (yard.read("west.scene"), yard.read("west.scene.meta")),
        (west, id)
    );
    yard.cook().expect("the cooker takes it");
}

#[test]
fn a_file_made_that_another_program_changed_is_not_withdrawn() {
    let yard = Yard::new("not-withdrawn");
    let (mut world, mut editor) = yard.open();
    new_part(&mut world, &mut editor, "west");
    editor.write(&mut world).expect("written");
    let theirs = "layout = 2\n\n[entities.theirs]\n";
    fs::write(yard.at("west.scene"), theirs).expect("changed");
    undo(&mut world, &mut editor);
    let saved = editor.write(&mut world).expect("written");
    assert_eq!(names(&saved.apart, &yard), ["west.scene"]);
    assert_eq!(yard.read("west.scene"), theirs);
    assert!(yard.untouched("yard.scene"));
}

#[test]
fn a_level_of_one_file_is_cut_in_parts() {
    let yard = Yard::new("cut");
    let own = "# One.\n\nlayout = 2\n\n[entities.a]\n\n# The second.\n[entities.b]\n";
    fs::write(yard.at("yard.scene"), own).expect("written");
    let (mut world, mut editor) = yard.open();
    assert_eq!(editor.files(&world).len(), 1);
    let part = editor.new_part(&world, "east").expect("a file it can have");
    step(
        &mut world,
        &mut editor,
        vec![part, to_file("yard/b", "east")],
    );
    editor.write(&mut world).expect("written");
    assert!(
        yard.read("yard.scene")
            .starts_with("# One.\n\nlayout = 2\n")
    );
    let east = yard.read("east.scene");
    assert_eq!(east, "layout = 2\n\n# The second.\n[entities.b]\n");
    let (again, _) = yard.open();
    assert_eq!(world.first_difference(&again), None);
    undo(&mut world, &mut editor);
    editor.write(&mut world).expect("written");
    assert_eq!(yard.read("yard.scene"), own);
    // Of one file again, it is written whenever it is asked.
    let saved = editor.write(&mut world).expect("written");
    assert_eq!(names(&saved.files, &yard), ["yard.scene"]);
}

#[test]
fn a_file_that_the_level_cannot_have_is_refused() {
    let yard = Yard::new("refused");
    let (mut world, mut editor) = yard.open();
    fs::write(yard.at("taken.scene"), "").expect("written");
    let taken = editor.new_part(&world, "taken").expect_err("taken");
    assert!(matches!(&taken, EditError::Taken(file) if *file == yard.at("taken.scene")));
    for name in [
        "",
        ".",
        "..",
        "../out",
        "/etc/x",
        "a\\b",
        "c:x",
        "South",
        ".hidden",
        "a/../b",
        // An identity holds no `/`, though a path does.
        "parts/west",
        "west ",
        "west .",
        // Devices, for Windows.
        "aux",
        "Com1",
        "nul.old",
        "lpt\u{b2}",
        // Its metadata file could not be written.
        &"w".repeat(195),
    ] {
        let error = editor.new_part(&world, name).expect_err(name);
        assert!(
            matches!(error, EditError::Refused { .. }),
            "{name}: {error}"
        );
    }
    // What an agent writes by hand is refused as well, and taking a file out is undoing alone.
    for text in [
        "[AddPart]\nlevel = \"yard\"\npart = \"x\"\npath = \"../x.scene\"\n\
         scene = \"00000000-0000-0000-0000-000000000009\"\n",
        "[AddPart]\nlevel = \"yard\"\npart = \"x\"\npath = \"x.toml\"\n\
         scene = \"00000000-0000-0000-0000-000000000009\"\n",
        "[RemovePart]\nlevel = \"yard\"\npart = \"south\"\n",
    ] {
        let by = Signature::person();
        let refused = editor.apply_text(&mut world, by, "By hand", &[text], None);
        assert!(
            matches!(refused, Err(EditError::Refused { index: 0, .. })),
            "{refused:?}"
        );
    }
    assert_eq!(editor.done().count(), 0);
    // As long as a name can be, and like a device's, it is made and withdrawn.
    for name in ["w".repeat(194), "auxiliary".to_owned()] {
        new_part(&mut world, &mut editor, &name);
        editor.write(&mut world).expect("saved");
        assert!(yard.at(&format!("{name}.scene.meta")).exists());
        undo(&mut world, &mut editor);
        assert_eq!(editor.write(&mut world).expect("saved").waiting, []);
        assert!(!yard.at(&format!("{name}.scene")).exists());
    }
}

/// The place of a file to make is looked at as the step is made, then again as it is written.
#[test]
fn a_file_made_by_another_program_since_the_step_stops_the_save() {
    let yard = Yard::new("taken-since");
    let (mut world, mut editor) = yard.open();
    new_part(&mut world, &mut editor, "west");
    fs::write(yard.at("west.scene"), "another's\n").expect("written");
    let error = editor.write(&mut world).expect_err("refused");
    assert!(
        matches!(&error, EditError::Taken(file) if *file == yard.at("west.scene")),
        "{error}"
    );
    assert_eq!(yard.read("west.scene"), "another's\n");
    assert!(yard.untouched("yard.scene") && !yard.at("west.scene.meta").exists());
}

#[test]
fn a_file_added_again_at_another_path_goes_there() {
    let yard = Yard::new("corrected");
    let (mut world, mut editor) = yard.open();
    for path in ["west.scene", "parts/west.scene"] {
        let text = format!(
            "[AddPart]\nlevel = \"yard\"\npart = \"west\"\npath = \"{path}\"\n\
             scene = \"00000000-0000-0000-0000-000000000009\"\n"
        );
        let by = Signature::person();
        editor
            .apply_text(&mut world, by, "Add", &[&text], None)
            .expect("added");
        assert_eq!(names(&editor.files(&world), &yard)[3], path);
        undo(&mut world, &mut editor);
    }
    redo(&mut world, &mut editor);
    editor.write(&mut world).expect("saved");
    assert!(yard.at("parts/west.scene").exists() && !yard.at("west.scene").exists());
    assert!(yard.read("yard.scene").contains("parts/west.scene"));
}

/// The yard's own file without the south.
fn without_the_south() -> String {
    let own = FILES[0]
        .2
        .replace(
            "south = { id = \"00000000-0000-0000-0000-000000000003\", path = \"south.scene\" }\n",
            "",
        )
        .replace("[parts.south]\nscene = \"south\"\n\n", "");
    assert!(!own.contains("south"));
    own
}

/// A merge changes the level's own file alone of those that the editor holds, and gives it another
/// part, moves one or takes one out: a step that waits in another file is saved, before a restart
/// and after it.
#[test]
fn a_merge_of_the_level_s_own_file_does_not_stop_the_save_of_another() {
    type Merge = fn(&Yard);
    let merges: [(&str, Merge, usize); 3] = [
        (
            "adds",
            |yard| {
                let own = FILES[0].2.replace(
                    "[parts.north]",
                    "east = { id = \"00000000-0000-0000-0000-000000000009\", path = \"east.scene\" }\n\n\
                     [parts.east]\nscene = \"east\"\n\n[parts.north]",
                );
                fs::write(yard.at("yard.scene"), own).expect("merged");
                let text = "layout = 2\n\n[entities.tower]\n";
                fs::write(yard.at("east.scene"), text).expect("merged");
                let id = slime_cook::metadata::write(AssetId::from_u128(9));
                fs::write(yard.at("east.scene.meta"), id).expect("merged");
            },
            1,
        ),
        (
            "moves",
            |yard| {
                for name in ["south.scene", "south.scene.meta"] {
                    fs::rename(yard.at(name), yard.at("parts").join(name)).expect("merged");
                }
                let own = FILES[0].2.replace("\"south.scene", "\"parts/south.scene");
                fs::write(yard.at("yard.scene"), own).expect("merged");
            },
            2,
        ),
        (
            "takes-out",
            |yard| {
                fs::write(yard.at("yard.scene"), without_the_south()).expect("merged");
                for name in ["south.scene", "south.scene.meta"] {
                    fs::remove_file(yard.at(name)).expect("merged");
                }
            },
            2,
        ),
    ];
    for (name, merge, apart) in merges {
        for restarted in [false, true] {
            let yard = Yard::new(&format!("merge-{name}-{restarted}"));
            let (mut world, mut editor) = yard.journaled();
            rename(&mut world, &mut editor, "yard/gate", "old gate");
            merge(&yard);
            yard.cook().expect("the merged level is whole");
            if restarted {
                drop(editor);
                (world, editor) = yard.recover().expect("recovered");
            }
            let own = yard.read("yard.scene");
            let saved = editor.write(&mut world).expect(name);
            assert_eq!(names(&saved.files, &yard), ["parts/north.scene"], "{name}");
            assert_eq!(saved.apart.len(), apart, "{name}: {:?}", saved.apart);
            assert_eq!(yard.read("yard.scene"), own, "{name}");
            yard.cook().expect("whole");
            let (world, _) = yard.open();
            let gate = world.find(&id("yard/gate")).expect("alive");
            let said = world.get::<slime_world::Name>(gate).expect("named");
            assert_eq!(said.0, "old gate");
        }
    }
}

/// A merge takes a part out of the level while a step waits that put an entity in it: saved there,
/// it would be in no level.
#[test]
fn a_step_in_a_file_that_a_merge_took_out_of_the_level_is_not_saved_there() {
    let yard = Yard::new("merged-out");
    let (mut world, mut editor) = yard.open();
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "south")]);
    fs::write(yard.at("yard.scene"), without_the_south()).expect("merged");
    let error = editor.write(&mut world).expect_err("refused");
    assert!(
        matches!(&error, EditError::Unnamed { file, .. } if *file == yard.at("south.scene")),
        "{error}"
    );
    assert!(yard.untouched("parts/north.scene") && yard.untouched("south.scene"));
    assert_eq!(editor.unwritten(), 1);
}

/// A merge moves a file that a step changed; the person puts back that file alone, where the level
/// reads it no more.
#[test]
fn a_step_in_a_file_that_a_merge_moved_is_not_saved_in_the_old_one() {
    let yard = Yard::new("merged-moved");
    let (mut world, mut editor) = yard.open();
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "south")]);
    for file in ["south.scene", "south.scene.meta"] {
        fs::copy(yard.at(file), yard.at("parts").join(file)).expect("copied");
    }
    let own = FILES[0]
        .2
        .replace("\"south.scene\"", "\"parts/south.scene\"");
    fs::write(yard.at("yard.scene"), own).expect("merged");
    let error = editor.write(&mut world).expect_err("refused");
    assert!(
        matches!(&error, EditError::Unnamed { file, .. } if *file == yard.at("south.scene")),
        "{error}"
    );
    assert!(yard.untouched("parts/north.scene") && yard.untouched("south.scene"));
    // The level's own file put back too, the step is saved.
    fs::write(yard.at("yard.scene"), FILES[0].2).expect("put back");
    editor.write(&mut world).expect("saved");
    assert!(yard.read("south.scene").contains("lamp"));
}

#[test]
fn a_file_changed_apart_stops_the_save_that_writes_it_alone() {
    let yard = Yard::new("apart");
    let (mut world, mut editor) = yard.open();
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    // The north, which no step changed: the save leaves it, and says so.
    let north = "layout = 2\n\n[entities.gate]\n\n[entities.tower]\n";
    fs::write(yard.at("parts/north.scene"), north).expect("changed");
    let saved = editor.write(&mut world).expect("written");
    assert_eq!(names(&saved.files, &yard), ["south.scene"]);
    assert_eq!(names(&saved.apart, &yard), ["parts/north.scene"]);
    assert_eq!(yard.read("parts/north.scene"), north);
    // Changed so that the level would not read with what is saved: nothing is written.
    let south = yard.read("south.scene");
    fs::write(
        yard.at("parts/north.scene"),
        "layout = 2\n\n[entities.pond]\n",
    )
    .expect("changed");
    rename(&mut world, &mut editor, "yard/pond", "pond again");
    let error = editor.write(&mut world).expect_err("refused");
    assert!(matches!(error, EditError::Disagrees { .. }), "{error}");
    assert_eq!(yard.read("south.scene"), south);
    // A file that a step changed is not written over, nor the others written.
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "south")]);
    let error = editor.write(&mut world).expect_err("refused");
    assert!(
        matches!(&error, EditError::Changed(file) if *file == yard.at("parts/north.scene")),
        "{error}"
    );
    assert_eq!(yard.read("south.scene"), south);
    assert!(editor.unwritten() > 0);
}

/// The record of a save of the yard, as a crash leaves it: `changes`, by the file.
fn record(yard: &Yard, changes: &[(&str, &str)]) {
    let quoted = |text: &str| format!("{text:?}").replace("\\'", "'");
    let files = changes.iter().map(|(file, after)| {
        let before = yard.read(file);
        format!(
            "# file\npath = {file:?}\n# before\ntext = {}\n# after\ntext = {}\n",
            quoted(&before),
            quoted(after)
        )
    });
    let files: String = files.collect();
    let text = format!("version = 1\nfiles = {}\n{files}", changes.len());
    fs::write(yard.at("yard.scene.writing"), text).expect("written");
}

#[test]
fn a_save_cut_is_refused_by_the_cooker_and_ended_as_the_level_opens() {
    let yard = Yard::new("ended");
    yard.cook().expect("whole");
    let north = "layout = 2\n\n[entities.gate]\n";
    let south = "layout = 2\n\n[entities.pond]\n\n[entities.lamp]\n";
    record(
        &yard,
        &[("parts/north.scene", north), ("south.scene", south)],
    );
    fs::write(yard.at("south.scene"), south).expect("the first of the two written");
    let refused = yard.cook().expect_err("an entity in two files");
    assert!(
        refused.contains("yard.scene") && refused.contains("editor"),
        "{refused}"
    );
    let (world, _) = yard.open();
    assert_eq!(
        world
            .find(&id("yard/lamp"))
            .and_then(|lamp| world.file_of(lamp)),
        Some("south")
    );
    assert_eq!(
        (yard.read("parts/north.scene"), yard.read("south.scene")),
        (north.into(), south.into())
    );
    assert!(!yard.at("yard.scene.writing").exists());
    yard.cook().expect("whole again");
}

#[test]
fn a_save_that_cannot_be_ended_stops_the_opening_and_says_why() {
    let yard = Yard::new("not-ended");
    record(&yard, &[("south.scene", "layout = 2\n")]);
    fs::write(yard.at("south.scene"), "layout = 2\n\n[entities.theirs]\n").expect("changed");
    let error = yard.try_open().map(drop).expect_err("refused").to_string();
    assert!(
        error.contains("south.scene") && error.contains("yard.scene.writing"),
        "{error}"
    );
    assert!(yard.at("yard.scene.writing").exists());
}

/// A save cut half-way, then a merge that changes the file that it had not written: given up, the
/// file that it wrote takes back what it held, and the merge stays.
#[test]
fn a_save_that_cannot_be_ended_is_given_up_whole() {
    let yard = Yard::new("given-up");
    let north = "layout = 2\n\n[entities.gate]\n";
    let south = "layout = 2\n\n[entities.pond]\n\n[entities.lamp]\n";
    record(
        &yard,
        &[("parts/north.scene", north), ("south.scene", south)],
    );
    fs::write(yard.at("parts/north.scene"), north).expect("the first of the two written");
    let merged = "layout = 2\n\n[entities.pond]\n\n[entities.bench]\n";
    fs::write(yard.at("south.scene"), merged).expect("merged");
    let error = yard.try_open().map(drop).expect_err("refused").to_string();
    assert!(error.contains("--discard"), "{error}");
    let said = Editor::give_up_saving(&yard.at("yard.scene")).expect("given up");
    let said = said.expect("told");
    let kept = "yard.scene.writing.discarded";
    assert!(
        said.contains("south.scene") && said.contains("in both, or in none") && said.contains(kept),
        "{said}"
    );
    assert!(yard.read(kept).contains("lamp"));
    assert!(yard.untouched("parts/north.scene"));
    assert_eq!(yard.read("south.scene"), merged);
    let (world, _) = yard.open();
    assert!(world.find(&id("yard/lamp")).is_some());
    // One that can be ended is not given up.
    let after = "layout = 2\n\n[entities.gate]\n\n[entities.lamp]\n";
    record(&yard, &[("parts/north.scene", after)]);
    let ended = Editor::give_up_saving(&yard.at("yard.scene")).expect("ended");
    assert_eq!(ended, None);
    assert_eq!(yard.read("parts/north.scene"), after);
}

/// The other way: the merge changes the file that the save had written, which holds the lamp no more.
/// Given up, the level is without it, which is said, and the record keeps it.
#[test]
fn what_a_save_given_up_leaves_in_no_file_is_in_the_record_kept() {
    let yard = Yard::new("given-up-lost");
    let south = "layout = 2\n\n[entities.pond]\n\n[entities.lamp]\n";
    let north = "layout = 2\n\n[entities.gate]\n";
    record(
        &yard,
        &[("parts/north.scene", north), ("south.scene", south)],
    );
    let merged = format!("{north}\n[entities.bench]\n");
    fs::write(yard.at("parts/north.scene"), &merged).expect("written, then merged");
    let error = yard.try_open().map(drop).expect_err("refused").to_string();
    assert!(
        error.contains("in both, or in none") && error.contains("steps not saved"),
        "{error}"
    );
    let said = Editor::give_up_saving(&yard.at("yard.scene")).expect("given up");
    assert!(said.expect("told").contains("north.scene"));
    let (world, _) = yard.open();
    assert!(world.find(&id("yard/lamp")).is_none());
    let kept = yard.read("yard.scene.writing.discarded");
    assert!(kept.contains("It flickers"), "{kept}");
}

/// Folders that this user cannot read, beside the level's: a part is found, and refused alone, all
/// the same.
#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_read_does_not_hide_the_level_s_files() {
    use std::os::unix::fs::PermissionsExt;

    let yard = Yard::new("unreadable");
    let closed = yard.at("a-closed");
    fs::create_dir(&closed).expect("made");
    for name in ["south.scene", "south.scene.meta"] {
        fs::rename(yard.at(name), yard.at("parts").join(name)).expect("moved");
    }
    let set = |mode| fs::set_permissions(&closed, fs::Permissions::from_mode(mode)).expect("set");
    set(0o000);
    let opened = yard.try_open().map(drop);
    let north = yard.at("parts/north.scene");
    let level = Editor::level_of_part(Some(&yard.directory), &north);
    set(0o755);
    opened.expect("the south is found by its ID");
    assert_eq!(level, Some(yard.at("yard.scene")));
}

#[test]
fn a_part_whose_file_moved_is_found_by_its_id_and_one_gone_is_named() {
    let yard = Yard::new("found");
    for name in ["south.scene", "south.scene.meta"] {
        fs::rename(yard.at(name), yard.at("parts").join(name)).expect("moved");
    }
    let (world, editor) = yard.open();
    assert_eq!(names(&editor.files(&world), &yard)[2], "parts/south.scene");
    fs::remove_file(yard.at("parts/south.scene.meta")).expect("removed");
    let error = yard.try_open().map(drop).expect_err("refused");
    assert!(
        matches!(&error, EditError::NoPartFile { part, .. } if part == "south"),
        "{error}"
    );
    assert!(error.to_string().contains("south.scene"), "{error}");
}

#[test]
fn a_part_of_an_earlier_layout_is_refused_by_its_name() {
    let yard = Yard::new("earlier");
    fs::write(yard.at("south.scene"), "[entities]\npond = {}\n").expect("written");
    let error = yard.try_open().map(drop).expect_err("refused");
    assert!(
        matches!(&error, EditError::EarlierLayout(file) if *file == yard.at("south.scene")),
        "{error}"
    );
}

#[test]
fn the_level_of_a_part_is_found_among_the_sources_and_above_it() {
    let yard = Yard::new("whose");
    // Without sources, in a folder above the part's.
    let above = Editor::level_of_part(None, &yard.at("parts/north.scene"));
    assert!(above.is_some_and(|level| level.ends_with("yard.scene")));
    let level = |file: &str| Editor::level_of_part(Some(&yard.directory), &yard.at(file));
    assert_eq!(level("parts/north.scene"), Some(yard.at("yard.scene")));
    assert_eq!(level("yard.scene"), None);
}

#[test]
fn a_journal_plays_again_steps_across_files_and_a_file_made() {
    let yard = Yard::new("journal");
    let (mut world, mut editor) = yard.journaled();
    new_part(&mut world, &mut editor, "west");
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "west")]);
    editor.write(&mut world).expect("written");
    // The file is there: playing the step that added it does not look.
    step(&mut world, &mut editor, vec![to_file("yard/pond", "west")]);
    undo(&mut world, &mut editor);
    rename(&mut world, &mut editor, "yard/gate", "old gate");
    let expected = texts(&mut world, &editor);
    let journal = yard.read("journal");
    drop(editor);
    let (mut again, mut recovered) = yard.recover().expect("recovered");
    assert_eq!(yard.read("journal"), journal);
    assert_eq!(texts(&mut again, &recovered), expected);
    assert_eq!(recovered.unwritten(), 1);
    let saved = recovered.write(&mut again).expect("written");
    assert_eq!(names(&saved.files, &yard), ["parts/north.scene"]);
    for _ in 0..3 {
        undo(&mut again, &mut recovered);
    }
    let texts = texts(&mut again, &recovered);
    assert_eq!((&*texts[0], &*texts[2]), (FILES[0].2, FILES[2].2));
}

#[test]
fn a_save_whose_mark_the_journal_lost_is_known_by_its_files() {
    let yard = Yard::new("mark");
    let (mut world, mut editor) = yard.journaled();
    new_part(&mut world, &mut editor, "west");
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "west")]);
    editor.write(&mut world).expect("written");
    drop(editor);
    let marked = yard.read("journal");
    let unmarked = &marked[..marked.rfind("# written\n").expect("marked")];
    fs::write(yard.at("journal"), unmarked).expect("the mark lost");
    let (_, recovered) = yard.recover().expect("recovered");
    assert_eq!(recovered.unwritten(), 0);
    assert_eq!(yard.read("journal"), marked);
    drop(recovered);
    // A mark that the crash cut in its middle says as much.
    fs::write(yard.at("journal"), &marked[..marked.len() - 20]).expect("cut");
    let mut world = World::new();
    let (file, text) = (yard.at("yard.scene"), yard.read("journal"));
    let recovered = Editor::recover(
        &mut world,
        SceneLibrary::new(),
        &file,
        "yard",
        text.as_bytes(),
    );
    assert_eq!(recovered.expect("recovered").unwritten(), 0);
}

/// A crash between two files of a save, whose steps the journal holds: the recovery ends the save
/// before it compares the files.
#[test]
fn a_recovery_ends_the_save_cut_first() {
    let yard = Yard::new("recovered-cut");
    let (mut world, mut editor) = yard.journaled();
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "south")]);
    let texts = texts(&mut world, &editor);
    drop(editor);
    record(
        &yard,
        &[("parts/north.scene", &texts[1]), ("south.scene", &texts[2])],
    );
    fs::write(yard.at("south.scene"), &texts[2]).expect("the first of the two written");
    let (_, editor) = yard.recover().expect("recovered");
    assert_eq!(editor.unwritten(), 0);
    assert_eq!(yard.read("parts/north.scene"), texts[1]);
}

/// A crash of the system cuts the last mark of the journal: the editor that goes on with it leaves
/// a journal that plays again.
#[test]
fn a_mark_cut_by_a_crash_is_written_again_whole() {
    let yard = Yard::new("mark-cut");
    let (mut world, mut editor) = yard.journaled();
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "south")]);
    editor.write(&mut world).expect("written");
    drop(editor);
    let journal = yard.read("journal");
    let mark = journal.rfind("# written").expect("a mark");
    for cut in [mark + "# written".len(), mark + 20, journal.len() - 20] {
        fs::write(yard.at("journal"), &journal[..cut]).expect("cut");
        let (_, editor) = yard.recover().expect("recovered");
        assert_eq!(editor.unwritten(), 0);
        assert_eq!(yard.read("journal"), journal, "{cut}");
    }
    let (mut world, mut editor) = yard.recover().expect("recovered");
    step(&mut world, &mut editor, vec![to_file("yard/pond", ".")]);
    drop(editor);
    let (_, editor) = yard.recover().expect("recovered again");
    assert_eq!((editor.unwritten(), editor.done().count()), (1, 2));
}

/// Renames the yard's well `count` times, by names long enough for some of them to be more than what a
/// journal keeps of what was saved.
fn many_steps(world: &mut World, editor: &mut Editor, count: usize) {
    for step in 0..count {
        let name = format!("{step}{}", "o".repeat(10_000));
        rename(world, editor, "yard/pond", &name);
    }
}

/// Days of work on a level never quit without something left to save: what was saved leaves the
/// journal, which holds what was not, and what was selected.
#[test]
fn a_journal_does_not_grow_by_what_was_saved_from_one_recovery_to_the_next() {
    let yard = Yard::new("grows");
    let (mut world, mut editor) = yard.journaled();
    let mut lengths = Vec::new();
    for day in 0..4 {
        many_steps(&mut world, &mut editor, 40);
        editor.select(vec![id("yard/lamp")]);
        editor.write(&mut world).expect("written");
        rename(&mut world, &mut editor, "yard/gate", &format!("gate {day}"));
        editor.select(vec![id("yard/gate")]);
        rename(&mut world, &mut editor, "yard/lamp", &format!("lamp {day}"));
        let expected = texts(&mut world, &editor);
        drop(editor);
        (world, editor) = yard.recover().expect("recovered");
        lengths.push(yard.read("journal").len());
        assert_eq!(texts(&mut world, &editor), expected);
        assert_eq!((editor.unwritten(), editor.done().len()), (2, 2));
        assert_eq!(editor.cut(), None);
        // Undone one by one, each selects what was selected before it, the first since the save too.
        undo(&mut world, &mut editor);
        assert_eq!(editor.selection(), [id("yard/gate")]);
        undo(&mut world, &mut editor);
        assert_eq!(editor.selection(), [id("yard/lamp")]);
        assert_eq!(editor.unwritten(), 0);
        redo(&mut world, &mut editor);
        redo(&mut world, &mut editor);
        assert_eq!(texts(&mut world, &editor), expected);
    }
    let (least, most) = (lengths.iter().min(), lengths.iter().max());
    let (least, most) = (*least.expect("some"), *most.expect("some"));
    assert!(most < 32 << 10 && most - least < 1024, "{lengths:?}");
}

/// What a journal may not start anew from: a save that a step made before was undone since; one that
/// the files do not hold any more; and little work, whose steps can still be undone after a crash.
#[test]
fn a_journal_stays_whole_where_its_last_save_is_not_enough() {
    for (name, steps) in [("undone", 40), ("little", 3), ("unmarked", 40)] {
        let yard = Yard::new(&format!("whole-{name}"));
        let (mut world, mut editor) = yard.journaled();
        many_steps(&mut world, &mut editor, steps);
        editor.write(&mut world).expect("written");
        match name {
            "undone" => {
                undo(&mut world, &mut editor);
                undo(&mut world, &mut editor);
                redo(&mut world, &mut editor);
            }
            // The next save is made, and its mark lost.
            "unmarked" => {
                rename(&mut world, &mut editor, "yard/gate", "old gate");
                let journal = yard.read("journal");
                editor.write(&mut world).expect("written");
                drop(editor);
                fs::write(yard.at("journal"), journal).expect("the mark lost");
                let held = HeldFile::hold(yard.at("other")).expect("held");
                (world, editor) = yard.open();
                editor.keep_journal(&world, held).expect("kept");
            }
            _ => rename(&mut world, &mut editor, "yard/gate", "old gate"),
        }
        let expected = texts(&mut world, &editor);
        drop(editor);
        let before = yard.read("journal");
        let (mut world, mut editor) = yard.recover().expect("recovered");
        assert!(yard.read("journal").starts_with(&before), "{name}");
        assert_eq!(texts(&mut world, &editor), expected, "{name}");
        assert!(editor.done().len() >= steps - 1, "{name}");
        undo(&mut world, &mut editor);
        undo(&mut world, &mut editor);
    }
}

#[test]
fn a_recovery_takes_the_text_that_the_last_mark_says_whoever_would_write_it_otherwise() {
    let yard = Yard::new("fingerprint");
    let (mut world, mut editor) = yard.journaled();
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    editor.write(&mut world).expect("written");
    rename(&mut world, &mut editor, "yard/gate", "old gate");
    drop(editor);
    // As an earlier version of the engine would have written the south, and said so.
    let written = yard.read("south.scene");
    let earlier = "layout = 2\n[entities]\npond = { components = { Name = \"deep pond\" } }\n";
    fs::write(yard.at("south.scene"), earlier).expect("written");
    let journal = yard.read("journal").replace(
        &slime_cook::ids::fingerprint(written.as_bytes()),
        &slime_cook::ids::fingerprint(earlier.as_bytes()),
    );
    fs::write(yard.at("journal"), resealed(&journal)).expect("written");
    let (mut world, mut editor) = yard.recover().expect("recovered");
    editor.write(&mut world).expect("written");
    assert_eq!(
        yard.read("south.scene"),
        earlier,
        "no step changed it since"
    );
}

/// Two saves, then a file put back as the first left it: the last mark alone says what the editor
/// wrote.
#[test]
fn a_file_put_back_as_an_earlier_save_left_it_is_changed_apart() {
    let yard = Yard::new("earlier-mark");
    let (mut world, mut editor) = yard.journaled();
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    editor.write(&mut world).expect("written");
    let first = yard.read("south.scene");
    rename(&mut world, &mut editor, "yard/pond", "old pond");
    editor.write(&mut world).expect("written");
    drop(editor);
    fs::write(yard.at("south.scene"), &first).expect("put back");
    let (mut world, mut editor) = yard.recover().expect("recovered");
    rename(&mut world, &mut editor, "yard/pond", "pond again");
    let error = editor.write(&mut world).expect_err("refused");
    assert!(
        matches!(&error, EditError::Changed(file) if *file == yard.at("south.scene")),
        "{error}"
    );
    assert_eq!(yard.read("south.scene"), first);
}

#[test]
fn a_recovery_refuses_a_file_changed_apart_that_a_step_changed_and_leaves_the_others() {
    let yard = Yard::new("recovered-apart");
    let (mut world, mut editor) = yard.journaled();
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    drop(editor);
    let north = "layout = 2\n\n[entities.gate]\n\n[entities.tower]\n";
    fs::write(yard.at("parts/north.scene"), north).expect("changed");
    let (mut world, mut editor) = yard.recover().expect("recovered");
    let saved = editor.write(&mut world).expect("written");
    assert_eq!(names(&saved.apart, &yard), ["parts/north.scene"]);
    assert_eq!(yard.read("parts/north.scene"), north);
    rename(&mut world, &mut editor, "yard/pond", "pond again");
    drop(editor);
    fs::write(yard.at("south.scene"), FILES[2].2).expect("changed");
    let error = yard.recover().map(drop).expect_err("refused");
    assert!(
        matches!(&error, EditError::Changed(file) if *file == yard.at("south.scene")),
        "{error}"
    );
}

/// A file that the system refuses to write waits, the save made; it is written by the next save.
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_written_waits_for_the_next_save() {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    let set = |path: &Path, mode| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("set");
    };
    let yard = Yard::new("waits");
    let (mut world, mut editor) = yard.journaled();
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "south")]);
    // No file beside the north can be made.
    set(&yard.at("parts"), 0o555);
    let saved = editor.write(&mut world);
    let again = editor.write(&mut world);
    // What the system may allow later is not given up.
    let given_up = Editor::give_up_saving(&yard.at("yard.scene"));
    set(&yard.at("parts"), 0o755);
    let saved = saved.expect("made");
    assert_eq!(names(&saved.files, &yard), ["south.scene"]);
    assert_eq!(saved.waiting.len(), 1, "{saved:?}");
    let (file, why) = &saved.waiting[0];
    assert_eq!(*file, yard.at("parts/north.scene"));
    assert!(!why.contains("north.scene"), "who tells it names it: {why}");
    assert!(
        matches!(given_up, Err(EditError::Io { .. })),
        "{given_up:?}"
    );
    assert!(yard.read("south.scene").contains("lamp"));
    assert!(yard.at("yard.scene.writing").exists());
    assert_eq!(editor.unwritten(), 0);
    assert!(yard.untouched("parts/north.scene"));
    assert!(
        matches!(&again, Err(EditError::Io { path, .. }) if *path == yard.at("parts/north.scene"))
    );
    rename(&mut world, &mut editor, "yard/gate", "old gate");
    editor
        .write(&mut world)
        .expect("written, what waited first");
    let north = yard.read("parts/north.scene");
    assert!(
        north.contains("old gate") && !north.contains("lamp"),
        "{north}"
    );
    assert!(!yard.at("yard.scene.writing").exists());
    yard.cook().expect("whole");
}

/// What opening and saving a level costs, in one file and cut in sixteen: `docs/measurements.md`
/// keeps the figures.
#[test]
#[ignore = "a measure by hand, at rest, in a release build"]
fn what_a_level_of_many_files_costs() {
    const FILES: usize = 16;
    let entities = |from: usize, to: usize| -> String {
        let one = |index: usize| {
            format!(
                "[entities.\"post {index}\"]\ncomponents = {{ Name = \"post {index}\", Transform = {{ translation = {{ x = {index}.5, y = 1.0, z = 2.0 }} }} }}\n\n"
            )
        };
        (from..to).map(one).collect()
    };
    for (count, files) in [(1_600, 0), (1_600, FILES), (16_000, 0), (16_000, FILES)] {
        let yard = Yard::new(&format!("cost-{count}-{files}"));
        let mut level = String::from("layout = 2\n\n[assets]\n");
        for file in 0..files {
            let id = AssetId::from_u128(100 + file as u128);
            level += &format!("part{file} = {{ id = \"{id}\", path = \"part{file}.scene\" }}\n");
            let each = count / files;
            let text = format!("layout = 2\n\n{}", entities(file * each, (file + 1) * each));
            fs::write(yard.at(&format!("part{file}.scene")), text).expect("written");
            let metadata = slime_cook::metadata::write(id);
            fs::write(yard.at(&format!("part{file}.scene.meta")), metadata).expect("written");
        }
        for file in 0..files {
            level += &format!("\n[parts.part{file}]\nscene = \"part{file}\"\n");
        }
        level += "\n[entities.well]\n\n";
        if files == 0 {
            level += &entities(0, count);
        }
        fs::write(yard.at("yard.scene"), level).expect("written");
        let mut best = [std::time::Duration::MAX; 5];
        let mut time = |what: usize, work: &mut dyn FnMut()| {
            let started = std::time::Instant::now();
            work();
            best[what] = best[what].min(started.elapsed());
        };
        for run in 0..5 {
            let mut opened = None;
            time(0, &mut || opened = Some(yard.journaled()));
            let (mut world, mut editor) = opened.expect("opened");
            let name = format!("one {run}");
            time(4, &mut || {
                rename(&mut world, &mut editor, "yard/post 1", &name)
            });
            time(1, &mut || drop(editor.write(&mut world).expect("written")));
            let half = |index: usize| format!("yard/post {}", index * count / FILES + 2);
            for index in 0..FILES {
                rename(&mut world, &mut editor, &half(index), &format!("all {run}"));
            }
            time(2, &mut || drop(editor.write(&mut world).expect("written")));
            time(3, &mut || drop(editor.write(&mut world).expect("written")));
        }
        if let Some(each) = count.checked_div(files) {
            let (mut world, mut editor) = yard.open();
            let moved = (0..each).map(|index| to_file(&format!("yard/post {index}"), "part1"));
            let (moved, started) = (moved.collect(), std::time::Instant::now());
            step(&mut world, &mut editor, moved);
            let took = started.elapsed();
            println!("{each} of {count} entities moved to another file: {took:?}");
        }
        println!(
            "{count} entities, {files} parts: opened {:?}, one changed {:?}, sixteen changed {:?}, none {:?}, a step {:?}",
            best[0], best[1], best[2], best[3], best[4]
        );
    }
}

/// What the journal costs a step, on the editor's thread, and what a long one costs as the editor
/// comes back: `docs/measurements.md` keeps the figures. The system's temporary directory says which disk.
#[test]
#[ignore = "a measure by hand, at rest, in a release build"]
fn what_a_journal_costs() {
    use std::time::{Duration, Instant};

    let yard = Yard::new("journal-cost");
    let (mut world, mut editor) = yard.journaled();
    for gap in [1, 8] {
        let mut took: Vec<Duration> = (0..2_000)
            .map(|index| {
                std::thread::sleep(Duration::from_millis(gap));
                let started = Instant::now();
                rename(&mut world, &mut editor, "yard/pond", &format!("{index}"));
                started.elapsed()
            })
            .collect();
        took.sort();
        println!(
            "a step each {gap} ms: usual {:?}, 99th percentile {:?}, worst {:?}",
            took[1_000], took[1_980], took[1_999]
        );
    }
    drop(editor);
    for steps in [1_000, 10_000, 100_000] {
        for saved in [false, true] {
            let yard = Yard::new(&format!("journal-cost-{steps}-{saved}"));
            let (mut world, mut editor) = yard.journaled();
            for index in 0..steps {
                rename(&mut world, &mut editor, "yard/pond", &format!("{index}"));
            }
            if saved {
                editor.write(&mut world).expect("written");
            }
            rename(&mut world, &mut editor, "yard/pond", "the last");
            drop(editor);
            let size = || fs::metadata(yard.at("journal")).expect("there").len() / 1024;
            let before = size();
            let took = || {
                let started = Instant::now();
                drop(yard.recover().expect("recovered"));
                started.elapsed()
            };
            let (first, second) = (took(), took());
            println!(
                "{steps} steps, saved {saved}: {before} KiB opened in {first:?}, then {} KiB in {second:?}",
                size()
            );
        }
    }
}

/// A folder made by someone else holds a level, and the record of a save that reaches out of it.
#[test]
fn a_record_that_reaches_out_of_the_level_s_directory_is_refused_and_touches_nothing() {
    let yard = Yard::new("reached-out");
    let outside = yard.directory.with_extension("outside");
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&outside).expect("a directory beside the level's");
    let theirs = outside.join("theirs.scene");
    let folder = outside.file_name().expect("a name").to_string_lossy();
    let up = format!("../{folder}");
    // Up from inside the level's directory too.
    #[cfg_attr(
        not(unix),
        expect(unused_mut, reason = "Windows links with a privilege alone")
    )]
    let mut ways = vec![up.clone(), format!("parts/../../{folder}")];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, yard.at("linked")).expect("linked");
        ways.push("linked".to_owned());
    }
    for way in ways {
        for (now, before, after) in [
            (None, None, Some("made")),
            (Some("theirs"), Some("theirs"), Some("written over")),
            (Some("theirs"), Some("theirs"), None),
        ] {
            let _ = fs::remove_file(&theirs);
            if let Some(now) = now {
                fs::write(&theirs, now).expect("written");
            }
            let text = |name: &str, text: Option<&str>| {
                text.map_or_else(String::new, |text| format!("# {name}\ntext = {text:?}\n"))
            };
            let record = format!(
                "version = 1\nfiles = 1\n# file\npath = \"{way}/theirs.scene\"\n{}{}",
                text("before", before),
                text("after", after)
            );
            fs::write(yard.at("yard.scene.writing"), &record).expect("written");
            let opened = yard.try_open().map(drop);
            assert_eq!(
                fs::read_to_string(&theirs).ok().as_deref(),
                now,
                "{way}: {after:?}"
            );
            let error = opened.expect_err("refused").to_string();
            assert!(error.contains("theirs.scene"), "{error}");
            Editor::give_up_saving(&yard.at("yard.scene")).expect_err("nor given up");
            assert_eq!(fs::read_to_string(&theirs).ok().as_deref(), now, "{way}");
            assert_eq!(yard.read("yard.scene.writing"), record);
        }
    }
    let _ = fs::remove_dir_all(&outside);
}

/// A part out of the level's directory is not opened, nor looked at: a folder made by someone else
/// would have the editor write there. Moved in, it is found, whatever the level still says.
#[test]
fn a_part_out_of_the_level_s_directory_is_refused_and_opened_once_moved_in() {
    let yard = Yard::new("part-outside");
    let level = yard.at("level");
    fs::create_dir_all(&level).expect("made");
    for name in ["yard.scene", "south.scene"].map(|name| [name.to_owned(), format!("{name}.meta")])
    {
        for name in name {
            fs::rename(yard.at(&name), level.join(&name)).expect("moved");
        }
    }
    let file = level.join("yard.scene");
    let own = fs::read_to_string(&file).expect("read");
    let whole = yard.at("parts/north.scene").display().to_string();
    #[cfg_attr(
        not(unix),
        expect(unused_mut, reason = "Windows links with a privilege alone")
    )]
    let mut paths = vec!["../parts/north.scene".to_owned(), whole.replace('\\', "/")];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(yard.at("parts"), level.join("linked")).expect("linked");
        paths.push("linked/north.scene".to_owned());
        // The file itself.
        let north = yard.at("parts/north.scene");
        std::os::unix::fs::symlink(north, level.join("a-link.scene")).expect("linked");
        let id = yard.at("parts/north.scene.meta");
        fs::copy(id, level.join("a-link.scene.meta")).expect("copied");
        paths.push("a-link.scene".to_owned());
    }
    let open = || {
        let mut world = World::new();
        let opened = Editor::open(&mut world, SceneLibrary::new(), &file, "yard");
        opened.map(|editor| (world, editor))
    };
    for path in &paths {
        fs::write(&file, own.replace("parts/north.scene", path)).expect("written");
        let error = open().map(drop).expect_err("refused");
        assert!(
            matches!(&error, EditError::PartOutside { part, path: said, .. }
                if part == "north" && said == path),
            "{error}"
        );
        assert!(error.to_string().contains(path), "{error}");
    }
    for name in ["north.scene", "north.scene.meta"] {
        fs::rename(yard.at("parts").join(name), level.join(name)).expect("moved in");
    }
    let (mut world, mut editor) = open().expect("opened");
    assert_eq!(editor.files(&world)[1], level.join("north.scene"));
    step(&mut world, &mut editor, vec![to_file("yard/lamp", "south")]);
    assert_eq!(editor.write(&mut world).expect("saved").files.len(), 2);
}

/// A journal, which the editor can be told to take from anywhere, opens no file out of the level's
/// directory either.
#[test]
fn a_journal_that_holds_a_file_out_of_the_level_s_directory_is_refused() {
    let yard = Yard::new("journal-outside");
    let (mut world, mut editor) = yard.journaled();
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    drop(editor);
    let journal = yard.read("journal");
    // Nor is the part in the directory, where it would be found.
    let (metadata, away) = (yard.at("south.scene.meta"), yard.at("away"));
    fs::rename(&metadata, &away).expect("moved away");
    for path in ["../south.scene", "/south.scene"] {
        let reaching = journal.replace("\"south.scene\"", &format!("{path:?}"));
        assert_ne!(reaching, journal);
        fs::write(yard.at("journal"), resealed(&reaching)).expect("written");
        let error = yard.recover().map(drop).expect_err("refused");
        assert!(
            matches!(&error, EditError::Journal(why) if why.contains(path)),
            "{error}"
        );
    }
    fs::write(yard.at("journal"), journal).expect("put back");
    fs::rename(&away, &metadata).expect("put back");
    yard.recover().map(drop).expect("recovered");
}

/// A link that leads nowhere as the record is read, and out once its first file is made.
#[cfg(unix)]
#[test]
fn a_record_whose_own_files_would_make_a_link_lead_out_is_refused() {
    let yard = Yard::new("later-out");
    let outside = yard.directory.with_extension("outside");
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&outside).expect("a directory beside the level's");
    let folder = outside.file_name().expect("a name").to_string_lossy();
    std::os::unix::fs::symlink(format!("made/../../{folder}"), yard.at("door")).expect("linked");
    let record = "version = 1\nfiles = 2\n\
                  # file\npath = \"made/first.scene\"\n# after\ntext = \"first\"\n\
                  # file\npath = \"door/planted.scene\"\n# after\ntext = \"planted\"\n";
    fs::write(yard.at("yard.scene.writing"), record).expect("written");
    yard.try_open().map(drop).expect_err("refused");
    assert_eq!(fs::read_dir(&outside).expect("listed").count(), 0);
    assert!(!yard.at("made").exists(), "nothing is written");
    let _ = fs::remove_dir_all(&outside);
}

/// Nothing out of the level's directory is read through the files that come beside its scenes, whose
/// links a folder made by someone else may point anywhere, at a pipe that never ends too.
#[cfg(unix)]
#[test]
fn a_record_or_a_metadata_file_that_is_a_link_out_is_not_read() {
    let yard = Yard::new("links-beside");
    let outside = yard.directory.with_extension("outside");
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&outside).expect("a directory beside the level's");
    let theirs = outside.join("theirs");
    fs::write(&theirs, "version = 1\nfiles = 0\n").expect("written");
    let record = yard.at("yard.scene.writing");
    std::os::unix::fs::symlink(&theirs, &record).expect("linked");
    let error = yard.try_open().map(drop).expect_err("refused");
    assert!(matches!(error, EditError::Record { .. }), "{error}");
    Editor::give_up_saving(&yard.at("yard.scene")).expect_err("nor given up");
    assert!(record.is_symlink() && theirs.exists());
    fs::remove_file(&record).expect("removed");
    let metadata = yard.at("yard.scene.meta");
    fs::rename(&metadata, &theirs).expect("moved out");
    std::os::unix::fs::symlink(&theirs, &metadata).expect("linked");
    let error = yard.try_open().map(drop).expect_err("refused");
    assert!(
        matches!(&error, EditError::LinkOutside(link) if *link == metadata),
        "{error}"
    );
    let _ = fs::remove_dir_all(&outside);
}

/// A part moved into the level's directory as the editor asks is found by the journal that names
/// where it was: its steps are not lost.
#[test]
fn a_journal_finds_a_part_moved_into_the_directory_since() {
    let yard = Yard::new("journal-moved-in");
    let (mut world, mut editor) = yard.journaled();
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    drop(editor);
    let was = yard.read("journal");
    // The path as an earlier editor kept it, in the level's own text and as the file's.
    let journal = was.replace("south.scene", "../elsewhere/south.scene");
    assert_ne!(journal, was);
    fs::write(yard.at("journal"), resealed(&journal)).expect("written");
    let own = yard.read("yard.scene");
    let own = own.replace("south.scene", "../elsewhere/south.scene");
    fs::write(yard.at("yard.scene"), own).expect("written");
    let (mut world, mut editor) = yard.recover().expect("recovered");
    editor.write(&mut world).expect("saved");
    assert!(yard.read("south.scene").contains("deep pond"));
}

/// A journal's mark of a save is asked of the level's own files: one elsewhere is not read, so that
/// a mark which guesses its content right counts no more than one which guesses it wrong.
#[test]
fn a_journal_s_mark_of_a_file_out_of_the_level_s_directory_is_not_read() {
    let yard = Yard::new("mark-outside");
    let (mut world, mut editor) = yard.journaled();
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    drop(editor);
    let journal = yard.read("journal");
    let outside = yard.directory.with_extension("theirs");
    fs::write(&outside, "theirs").expect("written");
    let name = outside.file_name().expect("a name").to_string_lossy();
    let apart = |fingerprint: &str| {
        let mark =
            format!("# written\nfiles = [\"../{name}\"]\nfingerprints = [\"{fingerprint}\"]\n");
        fs::write(yard.at("journal"), resealed(&format!("{journal}{mark}"))).expect("written");
        let (mut world, mut editor) = yard.recover().expect("recovered");
        editor.write(&mut world).expect("saved").apart
    };
    let (wrong, right) = (apart("00"), apart(&slime_cook::ids::fingerprint(b"theirs")));
    let _ = fs::remove_file(&outside);
    assert_eq!(wrong, right);
}

/// A level that is a link out of its directory is not opened, as a folder made by someone else could
/// so have the person's own levels written: the person is told where it leads. The directory itself
/// may be reached by any link.
#[cfg(unix)]
#[test]
fn a_level_that_is_a_link_is_refused_and_opened_where_it_leads() {
    let yard = Yard::new("own-link");
    let desk = yard.directory.with_extension("desk");
    let _ = fs::remove_dir_all(&desk);
    fs::create_dir_all(&desk).expect("made");
    for name in ["yard.scene", "yard.scene.meta"] {
        std::os::unix::fs::symlink(yard.at(name), desk.join(name)).expect("linked");
    }
    std::os::unix::fs::symlink(&yard.directory, desk.join("folder")).expect("linked");
    let open = |file: PathBuf| {
        let mut world = World::new();
        let opened = Editor::open(&mut world, SceneLibrary::new(), &file, "yard");
        opened.map(|editor| (world, editor))
    };
    let refused = open(desk.join("yard.scene")).map(drop);
    // One that leads nowhere is not said to open anywhere.
    std::os::unix::fs::symlink("gone", desk.join("lost.scene")).expect("linked");
    let lost = open(desk.join("lost.scene")).map(drop);
    assert!(matches!(lost, Err(EditError::Io { .. })));
    Editor::give_up_saving(&desk.join("yard.scene")).expect_err("nor given up");
    let opened = open(desk.join("folder/yard.scene"));
    let saved = opened.and_then(|(mut world, mut editor)| {
        rename(&mut world, &mut editor, "yard/well", "old well");
        rename(&mut world, &mut editor, "yard/pond", "deep pond");
        editor.write(&mut world)
    });
    let _ = fs::remove_dir_all(&desk);
    let error = refused.expect_err("refused");
    let there = fs::canonicalize(yard.at("yard.scene")).expect("there");
    assert!(
        matches!(&error, EditError::LevelLinked { to, .. } if *to == there),
        "{error}"
    );
    assert_eq!(saved.expect("saved").files.len(), 2);
    assert!(yard.read("south.scene").contains("deep pond"));
}

/// The metadata file of a part may be a link to another directory of the level; one that leads out
/// of it is refused by its name.
#[cfg(unix)]
#[test]
fn a_part_s_metadata_file_is_a_link_within_the_level_s_directory_alone() {
    let yard = Yard::new("metadata-link");
    let metadata = yard.at("parts/north.scene.meta");
    fs::rename(&metadata, yard.at("north.id")).expect("moved");
    std::os::unix::fs::symlink("../north.id", &metadata).expect("linked");
    yard.open();
    let outside = yard.directory.with_extension("id");
    fs::rename(yard.at("north.id"), &outside).expect("moved out");
    fs::remove_file(&metadata).expect("removed");
    std::os::unix::fs::symlink(&outside, &metadata).expect("linked");
    let error = yard.try_open().map(drop).expect_err("refused");
    let _ = fs::remove_file(&outside);
    assert!(
        matches!(&error, EditError::LinkOutside(link) if *link == metadata),
        "{error}"
    );
}

/// Where a file added would have its metadata file, a link that the folder came with is not read,
/// though it leads to what the editor would write.
#[cfg(unix)]
#[test]
fn a_file_is_not_made_beside_a_link_that_leads_out() {
    let yard = Yard::new("metadata-place");
    let (mut world, mut editor) = yard.open();
    let part = slime_cook::metadata::write(AssetId::from_u128(9));
    let outside = yard.directory.with_extension("west");
    fs::write(&outside, part).expect("written");
    let link = yard.at("west.scene.meta");
    std::os::unix::fs::symlink(&outside, &link).expect("linked");
    let command = Command::AddPart {
        level: id("yard"),
        part: "west".to_owned(),
        scene: AssetId::from_u128(9),
        path: "west.scene".to_owned(),
    };
    step(&mut world, &mut editor, vec![command]);
    let saved = editor.write(&mut world);
    let _ = fs::remove_file(&outside);
    let error = saved.expect_err("refused");
    assert!(
        matches!(&error, EditError::Taken(file) if *file == link),
        "{error}"
    );
    assert!(!yard.at("west.scene").exists() && yard.untouched("yard.scene"));
}

/// A part moved into the level's directory is where the journal's last mark now looks too, for a
/// text that this engine would write otherwise.
#[test]
fn a_journal_s_mark_finds_a_part_moved_into_the_directory_since() {
    let yard = Yard::new("mark-moved-in");
    let (mut world, mut editor) = yard.journaled();
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    editor.write(&mut world).expect("written");
    rename(&mut world, &mut editor, "yard/pond", "deeper pond");
    drop(editor);
    let mut journal = yard
        .read("journal")
        .replace("south.scene", "../elsewhere/south.scene");
    let own = yard.read("yard.scene");
    let elsewhere = own.replace("south.scene", "../elsewhere/south.scene");
    let earlier = "layout = 2\n[entities]\npond = { components = { Name = \"deep pond\" } }\n";
    for (file, was, now) in [
        ("yard.scene", own, elsewhere.as_str()),
        ("south.scene", yard.read("south.scene"), earlier),
    ] {
        fs::write(yard.at(file), now).expect("written");
        journal = journal.replace(
            &slime_cook::ids::fingerprint(was.as_bytes()),
            &slime_cook::ids::fingerprint(now.as_bytes()),
        );
    }
    fs::write(yard.at("journal"), resealed(&journal)).expect("written");
    let (mut world, mut editor) = yard.recover().expect("recovered");
    editor.write(&mut world).expect("saved");
    assert!(yard.read("south.scene").contains("deeper pond"));
}

/// Links put in the folder once the level is open: no save goes out through one.
#[cfg(unix)]
#[test]
fn a_link_put_there_since_the_level_opened_leads_no_save_out() {
    let yard = Yard::new("links-since");
    let outside = yard.directory.with_extension("outside");
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&outside).expect("a directory beside the level's");
    let (mut world, mut editor) = yard.open();
    std::os::unix::fs::symlink(&outside, yard.at("door")).expect("linked");
    let command = Command::AddPart {
        level: id("yard"),
        part: "west".to_owned(),
        scene: AssetId::from_u128(9),
        path: "door/west.scene".to_owned(),
    };
    let signature = Signature::person();
    let error = editor.apply(&mut world, signature, "A file", vec![command], None);
    let error = error.expect_err("refused").to_string();
    assert!(error.contains("door/west.scene"), "{error}");
    // The record of a save of two files, where nothing is yet.
    let record = yard.at("yard.scene.writing");
    std::os::unix::fs::symlink(outside.join("record"), &record).expect("linked");
    rename(&mut world, &mut editor, "yard/well", "old well");
    rename(&mut world, &mut editor, "yard/pond", "deep pond");
    let error = editor.write(&mut world).expect_err("refused");
    assert!(matches!(error, EditError::Record { .. }), "{error}");
    assert_eq!(fs::read_dir(&outside).expect("listed").count(), 0);
    assert!(yard.untouched("yard.scene") && yard.untouched("south.scene"));
    fs::remove_file(&record).expect("removed");
    // One of its files, which leads to what the editor left there.
    let south = yard.at("south.scene");
    fs::rename(&south, outside.join("south")).expect("moved out");
    std::os::unix::fs::symlink(outside.join("south"), &south).expect("linked");
    let error = editor.write(&mut world).expect_err("refused");
    assert!(
        matches!(&error, EditError::LinkOutside(link) if *link == south),
        "{error}"
    );
    assert!(yard.untouched("yard.scene") && yard.untouched("south.scene"));
    let _ = fs::remove_dir_all(&outside);
}

/// Past what is read of a file, a level would be written and never opened again.
#[test]
fn a_file_that_would_be_too_large_to_open_again_is_not_saved() {
    let yard = Yard::new("too-large");
    let comment = format!("# {}\n", "x".repeat(1022));
    // Its text alone would fit: the journal's, whose line breaks are escaped, would not.
    let room = slime_serialize::MAX_SIZE - 18 * 1024;
    let long = comment.repeat(room / comment.len()) + &yard.read("south.scene");
    fs::write(yard.at("south.scene"), &long).expect("written");
    let (mut world, mut editor) = yard.open();
    let name = "n".repeat(2048);
    rename(&mut world, &mut editor, "yard/pond", &name);
    rename(&mut world, &mut editor, "yard/well", "old well");
    let error = editor.write(&mut world).expect_err("refused");
    assert!(
        matches!(&error, EditError::TooLarge { path, .. } if *path == yard.at("south.scene")),
        "{error}"
    );
    assert!(yard.read("south.scene") == long, "left as it was");
    assert!(yard.untouched("yard.scene"), "the save is whole or none");
    rename(&mut world, &mut editor, "yard/pond", "pool");
    editor.write(&mut world).expect("it fits");
    yard.open();
}
