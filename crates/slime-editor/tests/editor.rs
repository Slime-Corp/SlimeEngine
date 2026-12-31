//! The editor's core on a level of its own: steps made, undone and redone, the level written back
//! with its comments and opened again, a journal played again (`docs/adr/0134-the-editors-core.md`);
//! what is selected copied and pasted (`docs/adr/0162-creating-copying-and-arranging.md`); the texts
//! of what the steps applied, which Play sends the game (`docs/adr/0165-editing-while-playing.md`).

#[path = "common/seals.rs"]
mod seals;

use std::fs;
use std::path::{Path, PathBuf};

use seals::resealed;
use slime_assets::AssetId;
use slime_channel::{Agent, Author, Named};
use slime_editor::{EditError, Editor, HistoryStep, Signature};
use slime_reflect::Reflect;
use slime_world::{Command, Component, Entity, Name, PersistentId, SceneLibrary, World};

/// What an entity looks at.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Aim")]
struct Aim {
    at: Entity,
}
impl Component for Aim {}

const LAMP: AssetId = AssetId::from_u128(2);

/// A lamp on a post.
const LAMP_FILE: &str = r#"layout = 2

[entities.post.components]
Name = "post"

[entities.light]
parent = "post"

[entities.light.components]
Name = "light"
"#;

/// The yard, as people wrote it.
const YARD_FILE: &str = r#"# The yard: two lamps, a well, and a sign that points at it.

layout = 2

[assets]
lamp = { id = "00000000-0000-0000-0000-000000000002", path = "lamp.scene" }

# By the gate.
[entities.gate]
prefab = "lamp"

# The gate's lamp, a step east.
[entities.gate.changed.".".Transform]
translation = { x = 4.0 }

[entities.porch] # to light the door
prefab = "lamp"

[entities.well]
components = { Name = "well" }

[entities.sign.components]
Name = "sign"
"test::Aim" = { at = "well" }
"#;

/// A directory of the test's own, which holds the yard and its metadata file.
struct Yard {
    directory: PathBuf,
}

impl Yard {
    fn new(name: &str) -> Self {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory of the test's own");
        fs::write(directory.join("yard.scene"), YARD_FILE).expect("the yard written");
        fs::write(
            directory.join("yard.scene.meta"),
            "id = \"00000000-0000-0000-0000-000000000001\"\n",
        )
        .expect("its metadata written");
        Self { directory }
    }

    fn file(&self) -> PathBuf {
        self.directory.join("yard.scene")
    }

    fn world() -> World {
        let mut world = World::new();
        world.register::<Aim>();
        world
    }

    fn scenes() -> SceneLibrary {
        let mut scenes = SceneLibrary::new();
        scenes.insert_file(LAMP, "lamp", LAMP_FILE);
        scenes
    }

    /// The yard opened into a new world.
    fn open(&self) -> (World, Editor) {
        let mut world = Self::world();
        let editor =
            Editor::open(&mut world, Self::scenes(), &self.file(), "yard").expect("opened");
        (world, editor)
    }

    /// An editor recovered from `journal` into a new world.
    fn recover(&self, journal: &str) -> Result<(World, Editor), EditError> {
        let mut world = Self::world();
        let file = self.file();
        let editor = Editor::recover(
            &mut world,
            Self::scenes(),
            &file,
            "yard",
            journal.as_bytes(),
        )?;
        Ok((world, editor))
    }

    /// An editor recovered from the journal `journal`, which goes on with it.
    fn keep_on(&self, journal: &Path) -> Result<(World, Editor), EditError> {
        let held = slime_files::HeldFile::hold(journal.to_owned()).expect("held");
        let mut world = Self::world();
        let editor = Editor::resume(&mut world, Self::scenes(), &self.file(), "yard", held)?;
        Ok((world, editor))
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

/// The scene file that the world writes of the level, without writing it.
fn level(world: &mut World, editor: &Editor) -> String {
    let root = editor.root(world).expect("the level's root");
    world.write_scene(root).expect("written").text
}

/// The names of `steps`.
fn labels<'h>(steps: impl Iterator<Item = HistoryStep<'h>>) -> Vec<&'h str> {
    steps.map(|step| step.label).collect()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).expect("readable")
}

/// A torch created in the yard, its name set, and the porch deleted.
fn light_the_well(world: &mut World, editor: &mut Editor) -> PersistentId {
    let torch = editor.new_id(world, "torch");
    editor
        .apply(
            world,
            Signature::person(),
            "Light the well",
            vec![
                Command::Create {
                    entity: torch.clone(),
                    parent: Some(id("yard")),
                    rank: Some(2),
                    file: None,
                    components: vec![("Name".to_owned(), Name("torch".to_owned()).to_value())],
                },
                Command::Delete {
                    entity: id("yard/porch"),
                },
            ],
            Some(vec![torch.clone()]),
        )
        .expect("made");
    torch
}

/// What the sign aims at.
fn aimed(world: &World) -> Entity {
    let sign = world.find(&id("yard/sign")).expect("the sign");
    world.get::<Aim>(sign).expect("its aim").at
}

#[test]
fn a_level_changed_written_and_opened_again_holds_the_changes_and_its_comments() {
    let yard = Yard::new("written");
    let (mut world, mut editor) = yard.open();
    let torch = light_the_well(&mut world, &mut editor);
    let lamp = editor
        .scenes()
        .resolve(world.registry(), LAMP)
        .expect("the lamp");
    let placed = editor.new_id(&world, "lamp");
    editor
        .apply(
            &mut world,
            Signature::person(),
            "Place a lamp",
            vec![Command::Place {
                entity: placed.clone(),
                parent: Some(id("yard")),
                rank: None,
                file: None,
                prefab: lamp,
            }],
            None,
        )
        .expect("made");
    let left_out = editor.write(&mut world).expect("written").left_out;
    assert!(left_out.is_empty(), "{left_out:?}");
    let written = read(&yard.file());
    let (own, placed_own) = (&torch.parts()[1], &placed.parts()[1]);
    assert!(written.contains(&format!("[entities.{own}]")), "{written}");
    assert!(
        written.contains(&format!("[entities.{placed_own}]\nprefab = \"lamp\"\n")),
        "{written}"
    );
    assert!(
        !written.contains("porch") && !written.contains("removed"),
        "{written}"
    );
    for comment in [
        "# The yard: two lamps, a well, and a sign that points at it.",
        "# By the gate.",
        "# The gate's lamp, a step east.",
    ] {
        assert!(written.contains(comment), "{comment}\n{written}");
    }
    assert!(
        !written.contains("# to light the door"),
        "the porch's comment goes with it"
    );
    // Opened again, the level is the one written, and what the editor made has its identities.
    let (mut again, editor_again) = yard.open();
    let found = again.find(&torch).expect("the torch, under its identity");
    assert_eq!(again.get::<Name>(found), Some(&Name("torch".to_owned())));
    let found = again.find(&placed).expect("the lamp, under its identity");
    assert_eq!(again.get::<Name>(found), Some(&Name(placed_own.clone())));
    assert_eq!(level(&mut again, &editor_again), level(&mut world, &editor));
}

/// A step that renames the well `name`.
fn rename_the_well(world: &mut World, editor: &mut Editor, name: &str) {
    let text = format!(
        "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"{name}\"\n"
    );
    editor
        .apply_text(
            world,
            Signature::person(),
            &format!("Name the well {name}"),
            &[&text],
            None,
        )
        .expect("made");
}

#[test]
fn the_steps_that_the_file_does_not_hold_are_counted_from_its_last_writing() {
    let yard = Yard::new("unwritten");
    let (mut world, mut editor) = yard.open();
    assert_eq!(editor.unwritten(), 0);
    for name in ["a", "b", "c"] {
        rename_the_well(&mut world, &mut editor, name);
    }
    assert_eq!(editor.unwritten(), 3);
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    assert_eq!(editor.unwritten(), 2);
    editor
        .redo(&mut world, Signature::person())
        .expect("redone");
    assert_eq!(editor.unwritten(), 3, "undone and done again");
    editor.write(&mut world).expect("written");
    assert_eq!(editor.unwritten(), 0);
    // Undone below what is written: the file holds steps that the level does not.
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    assert_eq!(editor.unwritten(), 2);
    // A step made there forks from it: the two undone, which the file holds, and the new one.
    rename_the_well(&mut world, &mut editor, "d");
    assert_eq!(editor.unwritten(), 3);
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    assert_eq!(
        editor.unwritten(),
        3,
        "two below the fork, and the fork's own"
    );
    // A recovered editor counts as the one that crashed did.
    let journal = yard.directory.join("unwritten.journal");
    let (mut world, mut editor) = yard.open();
    editor
        .keep_journal(
            &world,
            slime_files::HeldFile::hold(journal.clone()).expect("held"),
        )
        .expect("kept");
    for name in ["e", "f"] {
        rename_the_well(&mut world, &mut editor, name);
    }
    editor.write(&mut world).expect("written");
    rename_the_well(&mut world, &mut editor, "g");
    drop(editor);
    let (_, recovered) = yard
        .recover(&read(&journal))
        .expect("recovered from its journal");
    assert_eq!(recovered.unwritten(), 1);
}

#[test]
fn steps_undo_and_redo_whole_and_select_again_what_they_selected() {
    let yard = Yard::new("undo");
    let (mut world, mut editor) = yard.open();
    let before = level(&mut world, &editor);
    editor.select(vec![id("yard/well")]);
    let torch = light_the_well(&mut world, &mut editor);
    let after = level(&mut world, &editor);
    assert_eq!(editor.selection(), std::slice::from_ref(&torch));
    assert_eq!(labels(editor.done()), ["Light the well"]);

    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    assert_eq!(level(&mut world, &editor), before);
    assert_eq!(editor.selection(), [id("yard/well")]);
    assert_eq!(labels(editor.undone()), ["Light the well"]);
    assert!(
        !editor
            .undo(&mut world, Signature::person())
            .expect("nothing to undo")
    );

    assert!(
        editor
            .redo(&mut world, Signature::person())
            .expect("redone")
    );
    assert_eq!(level(&mut world, &editor), after);
    assert_eq!(editor.selection(), [torch]);
    assert!(
        !editor
            .redo(&mut world, Signature::person())
            .expect("nothing to redo")
    );

    // A new step forgets the steps undone.
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    editor
        .apply_text(
            &mut world,
Signature::person(),
            "Rename the well",
            &["[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n"],
            None,
        )
        .expect("made");
    assert_eq!(editor.undone().count(), 0);
    assert_eq!(labels(editor.done()), ["Rename the well"]);
}

#[test]
fn a_step_refused_half_way_leaves_the_level_as_it_was() {
    let yard = Yard::new("refused");
    let (mut world, mut editor) = yard.open();
    let before = level(&mut world, &editor);
    // The well deleted, then restored as the step is refused: the sign aims at it again.
    let refused = editor.apply_text(
        &mut world,
        Signature::person(),
        "Half",
        &[
            "[Delete]\nentity = \"yard/well\"\n",
            "[Reparent]\nentity = \"yard/sign\"\nparent = \"yard/gate\"\n",
            "[Delete]\nentity = \"yard/porch/nowhere\"\n",
        ],
        Some(vec![id("yard/gate")]),
    );
    assert!(
        matches!(refused, Err(EditError::Refused { index: 2, .. })),
        "{refused:?}"
    );
    assert_eq!(level(&mut world, &editor), before);
    assert_eq!(Some(aimed(&world)), world.find(&id("yard/well")));
    assert_eq!(editor.done().count(), 0);
    assert!(editor.selection().is_empty());
    let unreadable = editor.apply_text(
        &mut world,
        Signature::person(),
        "Typo",
        &["[Delet]\nentity = \"yard/porch\"\n"],
        None,
    );
    assert!(
        matches!(unreadable, Err(EditError::Text { index: 0, .. })),
        "{unreadable:?}"
    );
    // An entity that the world does not have is a refusal, whether the command's text needs it.
    let missing = editor.apply_text(
        &mut world,
        Signature::person(),
        "Missing",
        &["[SetProperty]\nentity = \"yard/nowhere\"\ncomponent = \"Name\"\nvalue = \"x\"\n"],
        None,
    );
    assert!(
        matches!(missing, Err(EditError::Refused { index: 0, .. })),
        "{missing:?}"
    );
    assert!(matches!(
        editor.apply(
            &mut world,
            Signature::person(),
            "Nothing",
            Vec::new(),
            Some(vec![id("yard/well")])
        ),
        Err(EditError::Empty)
    ));
    assert_eq!((editor.done().count(), editor.selection().len()), (0, 0));
}

/// A scene file holds a placement as its prefab: it could not say that one of its entities went
/// elsewhere, and what is put under it later would be in no file.
#[test]
fn an_entity_that_a_placement_holds_is_not_moved_out_of_it() {
    let yard = Yard::new("held");
    let (mut world, mut editor) = yard.open();
    let before = level(&mut world, &editor);
    let refused = editor.apply_text(
        &mut world,
        Signature::person(),
        "Out",
        &["[Reparent]\nentity = \"yard/gate/light\"\nparent = \"yard/well\"\n"],
        None,
    );
    assert!(
        matches!(&refused, Err(EditError::Held { index: 0, entity }) if *entity == id("yard/gate/light")),
        "{refused:?}"
    );
    assert_eq!(level(&mut world, &editor), before);
    assert_eq!(editor.done().count(), 0);
}

/// An earlier version of the editor made such moves: what was never saved after one is not lost.
#[test]
fn a_journal_that_moves_an_entity_out_of_a_placement_is_played_again() {
    let yard = Yard::new("held-before");
    let (mut world, mut editor) = yard.open();
    let journal = yard.directory.join("journal");
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    editor.keep_journal(&world, held).expect("kept");
    let out = "[Reparent]\nentity = \"yard/sign\"\nparent = \"yard/well\"\n";
    let rename = "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n";
    for (label, command) in [("Out", out), ("Rename", rename)] {
        let by = Signature::person();
        editor
            .apply_text(&mut world, by, label, &[command], None)
            .expect("made");
    }
    let before = resealed(&read(&journal).replace("yard/sign", "yard/gate/light"));
    let (mut world, mut editor) = yard.recover(&before).expect("played again");
    assert_eq!(editor.done().count(), 2);
    let light = world.find(&id("yard/gate/light")).expect("there");
    assert_eq!(world.parent(light), world.find(&id("yard/well")));
    let out = out.replace("yard/sign", "yard/porch/light");
    let again = editor.apply_text(&mut world, Signature::person(), "Out", &[&out], None);
    assert!(
        matches!(again, Err(EditError::Held { .. })),
        "refused still, made now: {again:?}"
    );
    let saved = editor.write(&mut world).expect("saved");
    assert_eq!(saved.left_out.len(), 1, "told: {:?}", saved.left_out);
}

#[test]
fn a_command_that_would_change_what_is_not_under_the_level_s_root_is_refused() {
    let yard = Yard::new("outside");
    let (mut world, mut editor) = yard.open();
    let before = level(&mut world, &editor);
    let refused = [
        (
            id("yard/torch-0rdx"),
            Command::Create {
                entity: id("yard/torch-0rdx"),
                parent: None,
                rank: None,
                file: None,
                components: Vec::new(),
            },
        ),
        (
            id("cellar/torch-0rdx"),
            Command::Create {
                entity: id("cellar/torch-0rdx"),
                parent: Some(id("yard")),
                rank: None,
                file: None,
                components: Vec::new(),
            },
        ),
        (
            id("yard/well"),
            Command::Reparent {
                entity: id("yard/well"),
                parent: None,
                rank: None,
                file: None,
            },
        ),
        (id("yard"), Command::Delete { entity: id("yard") }),
        (
            id("yard"),
            Command::Reparent {
                entity: id("yard"),
                parent: Some(id("yard/well")),
                rank: None,
                file: None,
            },
        ),
    ];
    for (entity, command) in refused {
        let result = editor.apply(&mut world, Signature::person(), "Out", vec![command], None);
        assert!(
            matches!(&result, Err(EditError::OutOfLevel { index: 0, entity: out }) if *out == entity),
            "{result:?}"
        );
    }
    assert_eq!(level(&mut world, &editor), before);
    assert_eq!(editor.done().count(), 0);
}

#[test]
fn a_recovered_editor_holds_the_level_the_history_and_the_selection_of_the_one_that_crashed() {
    let yard = Yard::new("journal");
    let journal = yard.directory.join("journal");
    let (mut world, mut editor) = yard.open();
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    editor.keep_journal(&world, held).expect("kept");
    editor.select(vec![id("yard/gate")]);
    let torch = light_the_well(&mut world, &mut editor);
    // A step whose second command names what its first created, by the identity it was given.
    let sign = editor.new_id(&world, "sign");
    editor
        .apply_text(
            &mut world,
Signature::person(),
            "Put up a sign",
            &[
                &format!("[Create]\nentity = \"{sign}\"\nparent = \"yard\"\n"),
                &format!(
                    "[Insert]\nentity = \"{sign}\"\ncomponent = \"test::Aim\"\nvalue = {{ at = \"{torch}\" }}\n"
                ),
            ],
            None,
        )
        .expect("made");
    // The level written, then the steps made before the writing undone and done again, and one
    // made after.
    editor.write(&mut world).expect("written");
    let written = read(&yard.file());
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    assert!(
        editor
            .redo(&mut world, Signature::person())
            .expect("redone")
    );
    assert!(
        editor
            .redo(&mut world, Signature::person())
            .expect("redone")
    );
    editor.select(vec![id("yard/well")]);
    editor
        .apply(
            &mut world,
            Signature::person(),
            "Move the well",
            vec![Command::Reparent {
                entity: id("yard/well"),
                parent: Some(id("yard/gate")),
                rank: Some(0),
                file: None,
            }],
            None,
        )
        .expect("made");
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    let expected = level(&mut world, &editor);
    let text = read(&journal);
    assert!(text.starts_with("# journal 4\n# level\n"), "{text}");

    // The editor crashed: the file holds what it last wrote, the journal what it did since.
    let (mut again, mut recovered) = yard.recover(&text).expect("recovered");
    assert_eq!(level(&mut again, &recovered), expected);
    assert_eq!(
        labels(recovered.done()),
        ["Light the well", "Put up a sign"]
    );
    assert_eq!(labels(recovered.undone()), ["Move the well"]);
    assert_eq!(recovered.selection(), editor.selection());
    // Both go on alike.
    for (world, editor) in [(&mut world, &mut editor), (&mut again, &mut recovered)] {
        assert!(editor.redo(world, Signature::person()).expect("redone"));
        assert!(editor.undo(world, Signature::person()).expect("undone"));
        assert!(editor.undo(world, Signature::person()).expect("undone"));
        assert!(editor.redo(world, Signature::person()).expect("redone"));
    }
    assert_eq!(level(&mut again, &recovered), level(&mut world, &editor));
    assert_eq!(recovered.selection(), editor.selection());
    let (sign_entity, torch_entity) = (again.find(&sign), again.find(&torch));
    assert_eq!(
        again
            .get::<Aim>(sign_entity.expect("the sign"))
            .map(|aim| aim.at),
        torch_entity
    );

    // A journal started after a step is refused, and so is a journal whose level's file changed
    // apart from the editor, or that undoes a step that it did not make.
    assert!(matches!(
        editor.keep_journal(
            &world,
            slime_files::HeldFile::hold(yard.directory.join("late")).expect("held")
        ),
        Err(EditError::Journal(_))
    ));
    fs::write(yard.file(), YARD_FILE).expect("the file changed by hand");
    assert!(matches!(yard.recover(&text), Err(EditError::Changed(_))));
    fs::write(yard.file(), &written).expect("written back");
    let wrong = resealed(&format!("{text}# undo\n# undo\n# undo\n"));
    assert!(
        matches!(
            yard.recover(&wrong),
            Err(EditError::Replay { error, .. }) if matches!(*error, EditError::Journal(_))
        ),
        "an undo of no step"
    );
}

/// A journal of the yard, of two steps, the level written after the first: its text.
fn two_steps_written_after_the_first(yard: &Yard, name: &str) -> String {
    let journal = yard.directory.join(name);
    let (mut world, mut editor) = yard.open();
    editor
        .keep_journal(
            &world,
            slime_files::HeldFile::hold(journal.clone()).expect("held"),
        )
        .expect("kept");
    rename_the_well(&mut world, &mut editor, "a");
    editor.write(&mut world).expect("written");
    rename_the_well(&mut world, &mut editor, "b");
    read(&journal)
}

#[test]
fn a_journal_names_its_version_first_and_one_without_it_reads_as_version_1() {
    let yard = Yard::new("versions");
    let journal = two_steps_written_after_the_first(&yard, "journal");
    let (version, entries) = journal.split_once('\n').expect("its first line");
    assert_eq!(version, format!("# journal {}", Editor::JOURNAL_VERSION));
    assert_eq!(Editor::JOURNAL_VERSION, 4);
    let crlf = resealed(&format!("{version}\r\n{entries}"));
    // As versions 1 and 2 wrote them: the level's text in its entry, no fingerprint, and, in
    // version 1, no signature.
    let before = |text: &str| -> String {
        let kept = |line: &&str| {
            ![
                "scene = ",
                "path = \"yard",
                "files = ",
                "fingerprints = ",
                "# file",
                "selection = ",
                "left_out = ",
                "# end ",
            ]
            .iter()
            .any(|start| line.starts_with(start))
        };
        text.split_inclusive('\n').filter(kept).collect()
    };
    let second = format!("# journal 2\n{}", before(entries));
    let unsigned: String = before(entries)
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("at = ") && !line.starts_with("author = "))
        .collect();
    for text in [journal.as_str(), &second, &unsigned, &crlf] {
        let (_, recovered) = yard.recover(text).expect("read");
        assert_eq!(
            labels(recovered.done()),
            ["Name the well a", "Name the well b"],
            "{text}"
        );
        assert_eq!(recovered.unwritten(), 1);
    }

    // A later version is refused whatever its line holds after it, and nothing more is read.
    for (later, expected) in [
        ("# journal 5\n", 5),
        ("# journal 5 more\n", 5),
        ("# journal 6\nnot a journal\n", 6),
    ] {
        let refused = yard.recover(&format!("{later}{entries}"));
        assert!(
            matches!(refused, Err(EditError::LaterJournal { version }) if version == expected),
            "{later:?}: {refused:?}",
            refused = refused.as_ref().err()
        );
    }
    let message = yard
        .recover(&format!("# journal 5\n{entries}"))
        .err()
        .expect("refused")
        .to_string();
    assert!(message.contains("version 5, later than 4"), "{message}");

    // A version written wrongly, or a version's line past the first, is no journal.
    for wrong in [
        "# journal\n",
        "# journal 0\n",
        "# journal one\n",
        "# journal -1\n",
        "# journal 1 more\n",
        "# journal 99999999999999999999999\n",
    ] {
        let refused = yard.recover(&format!("{wrong}{entries}"));
        assert!(
            matches!(&refused, Err(EditError::Journal(why)) if why.starts_with("line 1:")),
            "{wrong:?}: {:?}",
            refused.as_ref().err()
        );
    }
    let twice = resealed(&format!("{journal}# journal 1\n"));
    let line = twice.lines().count() - 1;
    let refused = yard.recover(&twice);
    assert!(
        matches!(&refused, Err(EditError::Journal(why)) if why.starts_with(&format!("line {line}:"))),
        "{:?}",
        refused.as_ref().err()
    );
}

/// A journal of version 1 as the editor wrote it before journals named their version, its level's
/// whole path left to fill: two steps, neither written.
const VERSION_1_UNNAMED: &str = include_str!("reference/journals/version-1-unnamed.journal");

/// The same as the editor wrote it once they named it, the second step undone, done again and
/// undone.
const VERSION_1: &str = include_str!("reference/journals/version-1.journal");

/// The same steps in a journal of version 2: the first an agent's, the second the person's, undone
/// by the agent, done again by the person and undone by someone not known.
const VERSION_2: &str = include_str!("reference/journals/version-2.journal");

/// The same in a journal of version 3, the level's text in an entry of its own.
const VERSION_3: &str = include_str!("reference/journals/version-3.journal");

/// `journal`, one of the reference journals, of the level of `yard`.
fn of_yard(journal: &str, yard: &Yard) -> String {
    // The whole path as the engine's notation writes a text.
    let whole = fs::canonicalize(yard.file()).expect("the yard's whole path");
    let quoted = whole
        .display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    journal.replace("{yard}", &quoted)
}

/// `journal`, of an earlier version and of the yard, as the editor writes it in this one: its level's
/// text in an entry of its own, its steps as they were, each sealed.
fn of_version_4(journal: &str) -> String {
    let (version, entries) = match journal.split_once('\n') {
        Some((version, entries)) if version.starts_with("# journal ") => (version, entries),
        _ => ("", journal),
    };
    let mut entries = entries.to_owned();
    if version != "# journal 3" {
        entries = entries.replacen("\ntext = ", "\n# file\nscene = \"00000000-0000-0000-0000-000000000001\"\npath = \"yard.scene\"\ntext = ", 1);
    }
    // A seal after the level's files, then after each entry, a step's commands with it.
    let start = entries.find("# do\n").expect("a step");
    let steps = &entries[start..];
    let mut sealed = format!("# journal 4\n{}", &entries[..start]);
    for (at, _) in steps.match_indices("# ") {
        let first_of_line = at == 0 || steps.as_bytes()[at - 1] == b'\n';
        if first_of_line && !steps[at..].starts_with("# command") {
            let end = steps[at + 1..]
                .match_indices("\n# ")
                .find(|(next, _)| !steps[at + 1 + next + 1..].starts_with("# command"))
                .map_or(steps.len(), |(next, _)| at + next + 2);
            sealed.push_str("# end \n");
            sealed.push_str(&steps[at..end]);
        }
    }
    resealed(&sealed)
}

/// The agent that names itself `name`, in the session numbered `session`.
fn agent(name: &str, session: u64) -> Agent {
    Agent {
        agent: Named::new(name, "2.1"),
        client: Named::new("slime-mcp", "0.6.0"),
        executable: Some("/usr/bin/claude".to_owned()),
        session,
    }
}

/// Of `author`, `at` milliseconds since 1970.
fn signed(author: Author, at: u64) -> Signature {
    Signature {
        author: Some(author),
        at: Some(at),
    }
}

/// The steps of `editor`, done then undone, each with who made it and who last undid it or did it
/// again.
fn signatures(editor: &Editor) -> Vec<(String, Signature, Option<Signature>)> {
    editor
        .done()
        .chain(editor.undone())
        .map(|step| {
            (
                step.label.to_owned(),
                step.made.clone(),
                step.moved.cloned(),
            )
        })
        .collect()
}

/// The journal of version 1 is read, each step of an unknown author, and goes on as version 3, its
/// steps as they were; what is done then is signed, and recovered with it.
#[test]
fn a_journal_of_version_1_is_recovered_of_unknown_authors_and_goes_on_as_version_4() {
    for (name, before, done, undone) in [
        (
            "unnamed",
            VERSION_1_UNNAMED,
            vec!["Name the well a", "Name the well b"],
            vec![],
        ),
        (
            "named",
            VERSION_1,
            vec!["Name the well a"],
            vec!["Name the well b"],
        ),
    ] {
        let yard = Yard::new(&format!("version-1-{name}"));
        let before = of_yard(before, &yard);
        let journal = yard.directory.join("journal");
        fs::write(&journal, &before).expect("a journal of version 1");
        // A rewrite that a crash interrupted left the file beside the journal, which nothing reads.
        fs::write(yard.directory.join("journal.1-0.part"), "# journal 2\n# le")
            .expect("a rewrite interrupted");
        let (mut world, mut recovered) = yard.keep_on(&journal).expect("recovered");
        assert_eq!(labels(recovered.done()), done);
        assert_eq!(labels(recovered.undone()), undone);
        for (label, made, moved) in signatures(&recovered) {
            assert_eq!(made, Signature::UNKNOWN, "{label}");
            let was_undone = undone.contains(&label.as_str());
            assert_eq!(moved, was_undone.then_some(Signature::UNKNOWN), "{label}");
        }
        assert_eq!(recovered.unwritten(), done.len());
        assert_eq!(read(&journal), of_version_4(&before));

        // Signed from now on, and recovered again, the unknown still unknown.
        let by = signed(Author::Agent(agent("claude-code", 7)), 1_798_761_600_000);
        recovered
            .apply(
                &mut world,
                by.clone(),
                "Name the well c",
                vec![name_the_well("c")],
                None,
            )
            .expect("made");
        let kept = signatures(&recovered);
        assert_eq!(kept.last().map(|(_, made, _)| made), Some(&by));
        drop(recovered);
        let (world, again) = yard.keep_on(&journal).expect("recovered again");
        assert_eq!(signatures(&again), kept);
        assert_eq!(well_s_name(&world), "c");
    }
}

#[test]
fn a_journal_of_version_2_is_recovered_with_its_authors_and_goes_on_as_version_4() {
    let yard = Yard::new("version-2");
    let before = of_yard(VERSION_2, &yard);
    let journal = yard.directory.join("journal");
    fs::write(&journal, &before).expect("a journal of version 2");
    let (_, recovered) = yard.keep_on(&journal).expect("recovered");
    assert_eq!(
        signatures(&recovered),
        [
            (
                "Name the well a".to_owned(),
                signed(Author::Agent(agent("claude-code", 3)), 1_798_761_600_000),
                None
            ),
            (
                "Name the well b".to_owned(),
                signed(Author::Person, 1_798_761_601_000),
                Some(Signature {
                    author: None,
                    at: Some(1_798_761_604_000)
                })
            )
        ]
    );
    assert_eq!(read(&journal), of_version_4(&before));
}

/// Who made, undid and did again each step comes back from the journal, whatever an agent calls
/// itself.
#[test]
fn a_recovered_editor_holds_the_author_and_the_time_of_each_step_undone_and_done_again() {
    let yard = Yard::new("authors");
    let journal = yard.directory.join("journal");
    let (mut world, mut editor) = yard.open();
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    editor.keep_journal(&world, held).expect("kept");
    let awkward = Agent {
        agent: Named::new("\"quoted\"\n# undo\n\\ é \u{202e}", ""),
        client: Named::new("", "\t"),
        executable: None,
        session: u64::MAX,
    };
    let authors = [
        signed(Author::Person, 0),
        signed(Author::Agent(agent("claude-code", 1)), 1_798_761_600_000),
        signed(Author::Agent(awkward), u64::MAX),
        Signature {
            author: None,
            at: Some(5),
        },
        Signature::UNKNOWN,
    ];
    for (name, by) in ["a", "b", "c", "d", "e"].into_iter().zip(&authors) {
        editor
            .apply(
                &mut world,
                by.clone(),
                name,
                vec![name_the_well(name)],
                None,
            )
            .expect("made");
    }
    // Each undone by the author of the one before it, and three of them done again by another.
    for by in &authors[1..] {
        assert!(editor.undo(&mut world, by.clone()).expect("undone"));
    }
    for by in &authors[..3] {
        assert!(editor.redo(&mut world, by.clone()).expect("redone"));
    }
    let kept = signatures(&editor);
    let expected: Vec<_> = [
        ("a", &authors[0], None),
        ("b", &authors[1], Some(&authors[0])),
        ("c", &authors[2], Some(&authors[1])),
        ("d", &authors[3], Some(&authors[2])),
        ("e", &authors[4], Some(&authors[1])),
    ]
    .into_iter()
    .map(|(label, made, moved)| (label.to_owned(), made.clone(), moved.cloned()))
    .collect();
    assert_eq!(kept, expected);
    drop(editor);
    let before = read(&journal);
    let (_, recovered) = yard.keep_on(&journal).expect("recovered");
    assert_eq!(signatures(&recovered), expected);
    assert_eq!(read(&journal), before);
}

/// A journal that the editor writes in `journal`: steps of two agents and of the person, the last
/// undone by an agent, which the person undid and did again before.
fn written_by_the_editor(yard: &Yard, journal: &Path) -> String {
    let (mut world, mut editor) = yard.open();
    let held = slime_files::HeldFile::hold(journal.to_owned()).expect("held");
    editor.keep_journal(&world, held).expect("kept");
    let person = signed(Author::Person, 1_798_761_603_000);
    let agent = signed(Author::Agent(agent("claude-code", 3)), 1_798_761_602_000);
    for (name, by) in [("a", &agent), ("b", &person)] {
        let name = vec![name_the_well(name)];
        editor
            .apply(&mut world, by.clone(), "Name the well", name, None)
            .expect("made");
    }
    assert!(editor.undo(&mut world, person.clone()).expect("undone"));
    assert!(editor.redo(&mut world, person).expect("done again"));
    assert!(editor.undo(&mut world, agent).expect("undone"));
    drop(editor);
    read(journal)
}

/// A crash of the system cuts a journal anywhere after its start: it opens all the same, with every
/// whole step, signed as it was, and none that lacks a part; what is left out is kept, and said.
#[test]
fn a_journal_cut_anywhere_opens_with_every_whole_step_and_keeps_the_rest_aside() {
    for (name, whole) in [
        ("1", Some(VERSION_1)),
        ("2", Some(VERSION_2)),
        ("3", Some(VERSION_3)),
        ("written", None),
    ] {
        let yard = Yard::new(&format!("cut-{name}"));
        let journal = yard.directory.join("journal");
        let whole = match whole {
            Some(whole) => of_yard(whole, &yard),
            None => written_by_the_editor(&yard, &journal),
        };
        let sealed = name == "written";
        // Where each step, undo or redo ends, whole.
        let ends: Vec<usize> = if sealed {
            let seals = whole.match_indices("# end ");
            seals
                .map(|(at, _)| at + whole[at..].find('\n').expect("a line"))
                .collect()
        } else {
            let entries = whole.match_indices("\n# ").map(|(at, _)| at + 1);
            let next = entries.filter(|&at| !whole[at..].starts_with("# command"));
            next.skip_while(|&at| {
                whole[at..].starts_with("# level") || whole[at..].starts_with("# file")
            })
            .chain([whole.len()])
            .collect()
        };
        // What the editor holds after each of them.
        let expected: Vec<_> = ends
            .iter()
            .map(|&end| {
                let (_, editor) = yard.recover(&whole[..end]).expect("whole");
                assert_eq!(editor.cut(), None, "{name}: whole up to {end}");
                signatures(&editor)
            })
            .collect();
        let first = ends[0];
        for at in first..=whole.len() {
            let cut = &whole[..at];
            // From its text at each byte; from its file, which goes on, around the ends and at some
            // others: forcing files to the disk takes long.
            let from_file = at % 97 == 0 || ends.iter().any(|&end| at.abs_diff(end) < 2);
            let (_, editor) = if from_file {
                fs::write(&journal, cut).expect("cut");
                yard.keep_on(&journal).expect("opened")
            } else {
                yard.recover(cut).expect("read")
            };
            let passed = ends.iter().rposition(|&end| end <= at).expect("the start");
            let steps = signatures(&editor);
            // An undo or a redo without a seal counts once its line is there, as long as what it
            // says so far reads: by someone unknown, unless it says by whom.
            let moved = &expected[(passed + 1).min(expected.len() - 1)];
            let line = whole[ends[passed]..].lines().next().unwrap_or_default();
            let begun = !sealed && line != "# do" && at >= ends[passed] + line.len();
            if begun && editor.cut().is_none() && at > ends[passed] {
                assert_eq!(steps.len(), moved.len(), "{name}, {at}");
                for (step, whole) in steps.iter().zip(moved) {
                    let by = [&whole.2, &Some(Signature::UNKNOWN)];
                    assert_eq!((&step.0, &step.1), (&whole.0, &whole.1), "{name}, {at}");
                    assert!(by.contains(&&step.2), "{name}, {at}: {step:?}");
                }
            } else {
                assert_eq!(steps, expected[passed], "{name}, {at}");
                // Its last line's end apart, nothing after it.
                let left = at > ends[passed] + usize::from(sealed);
                assert_eq!(editor.cut().is_some(), left, "{name}, {at}");
                let kept = editor.cut().and_then(|cut| cut.kept.clone());
                assert_eq!(kept.is_some(), left && from_file, "{name}, {at}");
                if let Some(kept) = kept {
                    assert_eq!(read(&kept), cut, "kept as it was");
                    fs::remove_file(kept).expect("removed");
                }
            }
            // The journal that goes on is whole, and gives the same.
            drop(editor);
            if !from_file {
                continue;
            }
            let (_, again) = yard.recover(&read(&journal)).expect("opened again");
            assert_eq!(
                (again.cut(), signatures(&again)),
                (None, steps),
                "{name}, {at}"
            );
        }
    }
}

/// The system may lengthen a file before it writes what it holds, which reads as zeros: at its end,
/// or before entries that it wrote.
#[test]
fn a_journal_left_with_zeros_by_a_crash_opens_with_every_step_before_them() {
    let yard = Yard::new("zeros");
    let journal = yard.directory.join("journal");
    let whole = written_by_the_editor(&yard, &journal).into_bytes();
    let text = String::from_utf8(whole.clone()).expect("text");
    let second = text.rfind("# do\n").expect("the second step");
    let last = text.rfind("# undo\n").expect("the last entry");
    for (from, to, done, line) in [
        (last, whole.len(), 2, text[..last].lines().count() + 1),
        (second + 20, last, 1, text[..second].lines().count() + 1),
    ] {
        let mut zeros = whole.clone();
        zeros[from..to].fill(0);
        fs::write(&journal, &zeros).expect("written");
        let (_, editor) = yard.keep_on(&journal).expect("opened");
        assert_eq!(editor.done().len(), done);
        let cut = editor.cut().expect("cut").clone();
        assert_eq!(cut.line, line);
        assert_eq!(fs::read(cut.kept.expect("kept")).expect("read"), zeros);
        assert!(!read(&journal).contains('\0'));
    }
}

/// Before entries were sealed, a journal cut between two lines of a command told it by the command
/// alone, which does not read.
#[test]
fn a_journal_of_version_3_cut_between_two_lines_of_a_command_opens_without_its_step() {
    let yard = Yard::new("lines");
    let journal = yard.directory.join("journal");
    let step = "# do\nlabel = \"Light\"\nauthor = \"person\"\n# command\n[Create]\nentity = \"yard/torch\"\n";
    let before = of_yard(VERSION_3, &yard);
    fs::write(&journal, format!("{before}{step}")).expect("written");
    let (_, editor) = yard.keep_on(&journal).expect("opened");
    assert_eq!(labels(editor.done()), ["Name the well a"]);
    assert_eq!(
        editor.cut().map(|cut| cut.line),
        Some(before.lines().count() + 1)
    );
    assert_eq!(read(&journal), of_version_4(&before));
}

/// What a journal of version 3, whose entries say no end, is taken to hold as a crash leaves its last
/// lines; as it was, it is always kept.
#[test]
fn the_end_of_a_journal_of_version_3_is_read_as_far_as_it_says() {
    let command = |name: &str| {
        format!(
            "# command\n[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"{name}\"\n"
        )
    };
    let two = format!(
        "# do\nlabel = \"Two\"\nauthor = \"person\"\n{}",
        command("b")
    );
    let refused = "# do\nlabel = \"Light\"\nauthor = \"person\"\n# command\n[Create]\nentity = \"yard/torch\"\nparent = \"yard/nothing\"\n";
    let gone = refused.replace("[Create]", "[Place]").replace(
        "yard/nothing\"\n",
        "yard\"\nrank = 0\nprefab = \"00000000-0000-0000-0000-000000000077\"\n",
    );
    for (index, (end, steps, cut, why)) in [
        (two.clone(), Some(2), false, "version-3"),
        // The line that names its second command, cut: the step lacks it.
        (format!("{two}# c"), Some(1), true, "cut"),
        (format!("{two}# comman"), Some(1), true, "cut"),
        (format!("{two}# c\0\0"), Some(1), true, "cut"),
        // The first byte of a line alone, which names nothing yet.
        (format!("{two}#\0\0"), Some(2), true, "cut"),
        // Zeros after a whole step.
        (format!("{two}{}", "\0".repeat(300)), Some(2), true, "cut"),
        // Zeros from the end of its last line on.
        (format!("{}\0\0", two.trim_end()), Some(1), true, "cut"),
        // An undo whose line has no end: it is left out, and the step stays.
        (format!("{two}# undo\0\0"), Some(2), true, "cut"),
        // Its lines ended by another program's own way.
        (two.replace('\n', "\r\n"), Some(2), false, "version-3"),
        // Whole, and refused by the world: no crash explains it.
        (refused.to_owned(), None, false, ""),
        (gone, None, false, ""),
    ]
    .into_iter()
    .enumerate()
    {
        let yard = Yard::new(&format!("end-{index}"));
        let journal = yard.directory.join("journal");
        let whole = format!("{}{end}", of_yard(VERSION_3, &yard));
        fs::write(&journal, &whole).expect("written");
        let opened = yard.keep_on(&journal);
        let Some(steps) = steps else {
            let error = opened.map(drop).expect_err("refused");
            assert!(matches!(error, EditError::Replay { .. }), "{error}");
            assert_eq!(read(&journal), whole);
            continue;
        };
        let (_, editor) = opened.expect("opened");
        assert_eq!(editor.done().len(), steps, "{end:?}");
        assert_eq!(editor.cut().is_some(), cut, "{end:?}");
        let kept = yard.directory.join(format!("journal.{why}"));
        assert_eq!(read(&kept), whole, "kept as it was");
    }
}

/// A save whose mark a crash cut, anywhere, is a save all the same, which the level's file says:
/// nothing is told of it.
#[test]
fn a_mark_of_a_save_cut_anywhere_is_no_damage() {
    let yard = Yard::new("mark-cut");
    let journal = yard.directory.join("journal");
    let (mut world, mut editor) = yard.open();
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    editor.keep_journal(&world, held).expect("kept");
    let name = vec![name_the_well("a")];
    editor
        .apply(&mut world, Signature::person(), "Name", name, None)
        .expect("made");
    let before = read(&journal).len();
    editor.write(&mut world).expect("written");
    drop(editor);
    let whole = read(&journal);
    for at in before + 3..whole.len() {
        let (_, editor) = yard.recover(&whole[..at]).expect("read");
        assert_eq!((editor.cut(), editor.unwritten()), (None, 0), "{at}");
    }
}

/// So is one of version 3, whose mark zeros follow.
#[test]
fn a_mark_of_a_save_of_version_3_cut_before_zeros_is_no_damage() {
    let yard = Yard::new("mark-cut-3");
    let (mut world, mut editor) = yard.open();
    let name = vec![name_the_well("a")];
    editor
        .apply(&mut world, Signature::person(), "Name", name, None)
        .expect("made");
    editor.write(&mut world).expect("written");
    drop(editor);
    let journal = yard.directory.join("journal");
    let steps = of_yard(VERSION_3, &yard);
    for mark in ["# written", "# written\n", "# written\0\0"] {
        fs::write(&journal, format!("{steps}{mark}")).expect("written");
        let (_, editor) = yard.keep_on(&journal).expect(mark);
        assert_eq!((editor.cut(), editor.unwritten()), (None, 0), "{mark:?}");
        assert_eq!(labels(editor.done()), ["Name the well a"], "{mark:?}");
    }
}

/// A journal of version 1 that cannot be written again, as on a full disk, stays byte for byte.
#[cfg(unix)]
#[test]
fn a_journal_of_version_1_that_cannot_be_written_again_stays_as_it_was() {
    use std::os::unix::fs::PermissionsExt;
    let yard = Yard::new("unwritable");
    let before = of_yard(VERSION_1, &yard);
    let directory = yard.directory.join("journals");
    let journal = directory.join("journal");
    fs::create_dir_all(&directory).expect("a directory");
    fs::write(&journal, &before).expect("a journal of version 1");
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    // No file beside the journal can be made.
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o555)).expect("set");
    let mut world = Yard::world();
    let refused = Editor::resume(&mut world, Yard::scenes(), &yard.file(), "yard", held);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("given back");
    assert!(
        matches!(&refused, Err(EditError::JournalFile { path, .. }) if *path == journal),
        "the rewrite failed"
    );
    assert_eq!(read(&journal), before);
    assert_eq!(
        fs::read_dir(&directory)
            .expect("listed")
            .filter(|file| {
                let name = file.as_ref().expect("a file").file_name();
                name.to_string_lossy().ends_with(".part")
            })
            .count(),
        0,
        "no part of it beside"
    );
    // Once it can be, it is.
    yard.keep_on(&journal).expect("recovered");
    assert!(read(&journal).starts_with("# journal 4\n# level\n"));
}

/// A step of version 1 that holds part of a signature, written there by hand, is refused: the
/// journal of this version that would recover it would hold it as true, or not be read again.
#[test]
fn a_journal_of_version_1_that_is_signed_is_refused_as_it_was() {
    let yard = Yard::new("by hand");
    let label = "label = \"Name the well a\"\n";
    for signed in [
        "author = \"person\"",
        "at = \"noon\"",
        "at = 5",
        "session = 9",
    ] {
        let before = of_yard(VERSION_1, &yard).replace(label, &format!("{label}{signed}\n"));
        let journal = yard.directory.join("journal");
        fs::write(&journal, &before).expect("written by hand");
        let refused = yard.keep_on(&journal).map(|_| ());
        assert!(
            matches!(&refused, Err(EditError::Journal(why)) if why.contains("in version 1")),
            "{signed}: {refused:?}"
        );
        assert_eq!(read(&journal), before);
    }
}

#[test]
fn a_signature_that_does_not_read_is_refused() {
    let yard = Yard::new("signatures");
    let journal = of_yard(VERSION_2, &yard);
    for (from, to, why) in [
        ("author = \"person\"", "author = \"robot\"", "`robot`"),
        ("agent = \"claude-code\"\n", "", "no `agent`"),
        ("session = 3", "session = -3", "line "),
        ("at = 1798761601000", "at = \"noon\"", "line "),
    ] {
        assert!(journal.contains(from), "{from}");
        let refused = yard.recover(&journal.replace(from, to));
        assert!(
            matches!(&refused, Err(EditError::Journal(message)) if message.contains(why)),
            "{to:?}: {:?}",
            refused.as_ref().err()
        );
    }
}

#[test]
fn a_level_written_whose_journal_lost_its_mark_is_recovered_as_written() {
    let yard = Yard::new("mark");
    let journal = yard.directory.join("journal");
    let (mut world, mut editor) = yard.open();
    editor
        .keep_journal(
            &world,
            slime_files::HeldFile::hold(journal.clone()).expect("held"),
        )
        .expect("kept");
    rename_the_well(&mut world, &mut editor, "a");
    rename_the_well(&mut world, &mut editor, "b");
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    editor.write(&mut world).expect("written");
    let expected = level(&mut world, &editor);
    drop(editor);
    // A crash once the level's file was renamed, before the journal's mark.
    let marked = read(&journal);
    let (unmarked, _) = marked.split_at(marked.rfind("# written\n").expect("the mark last"));
    let (mut again, recovered) = yard.recover(unmarked).expect("recovered");
    assert_eq!(recovered.unwritten(), 0);
    assert_eq!(labels(recovered.done()), ["Name the well a"]);
    assert_eq!(labels(recovered.undone()), ["Name the well b"]);
    assert_eq!(level(&mut again, &recovered), expected);
    // Going on with its journal, the editor adds the mark lost.
    fs::write(&journal, unmarked).expect("the mark lost");
    let mut world = Yard::world();
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    let mut recovered =
        Editor::resume(&mut world, Yard::scenes(), &yard.file(), "yard", held).expect("recovered");
    assert_eq!(read(&journal), marked);
    // It writes on as the one that crashed would: the file is what it last wrote.
    recovered
        .redo(&mut world, Signature::person())
        .expect("redone");
    recovered.write(&mut world).expect("written again");
    // A journal that a crash of the system cut at its last line's end goes on from a line of its
    // own.
    drop(recovered);
    let whole = read(&journal);
    let cut = whole.strip_suffix('\n').expect("a line's end");
    fs::write(&journal, cut).expect("cut");
    let mut world = Yard::world();
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    let mut recovered =
        Editor::resume(&mut world, Yard::scenes(), &yard.file(), "yard", held).expect("recovered");
    assert_eq!(read(&journal), whole);
    rename_the_well(&mut world, &mut recovered, "c");
    drop(recovered);
    let (_, again) = yard.recover(&read(&journal)).expect("recovered again");
    assert_eq!(again.unwritten(), 1);
    // A file that holds neither what the journal last wrote nor what it would write is another
    // program's.
    fs::write(yard.file(), YARD_FILE.replace("well\" }", "pond\" }")).expect("changed by hand");
    assert!(matches!(yard.recover(unmarked), Err(EditError::Changed(_))));
}

/// The yard of layout 1, which the reference journals start from.
const YARD_BEFORE: &str = r#"# The yard: two lamps, a well, and a sign that points at it.

[assets]
lamp = { id = "00000000-0000-0000-0000-000000000002", path = "lamp.scene" }

[entities]
# By the gate.
gate = { prefab = "lamp" }
porch = { prefab = "lamp" } # to light the door
well = { components = { Name = "well" } }
sign = { components = { Name = "sign", "test::Aim" = { at = "well" } } }

# The gate's lamp, a step east.
[changed.gate.Transform]
translation = { x = 4.0 }
"#;

#[test]
fn a_level_of_an_earlier_layout_is_left_as_it_is_then_recovered_once_converted() {
    let yard = Yard::new("earlier");
    let journal = of_yard(VERSION_1, &yard);
    fs::write(yard.file(), YARD_BEFORE).expect("written");
    let opened = Editor::open(&mut Yard::world(), Yard::scenes(), &yard.file(), "yard");
    let recovered = yard.recover(&journal);
    for error in [opened.err(), recovered.err()] {
        let error = error.expect("refused");
        assert!(matches!(error, EditError::EarlierLayout(_)), "{error}");
        assert!(error.to_string().contains("slime-cook upgrade"), "{error}");
    }
    assert_eq!(read(&yard.file()), YARD_BEFORE);
    slime_cook::upgrade(&yard.directory).expect("converted");
    assert_eq!(read(&yard.file()), YARD_FILE);
    let (mut world, mut editor) = yard.recover(&journal).expect("recovered");
    assert!(editor.unwritten() > 0);
    editor.write(&mut world).expect("written");
}

/// A level whose directory cannot be synced is written, and written again: the file holds what
/// the editor wrote, which it does not take for another program's change.
#[cfg(unix)]
#[test]
fn a_level_whose_directory_cannot_be_synced_is_written_twice() {
    use std::os::unix::fs::PermissionsExt;
    let yard = Yard::new("unsynced");
    let (mut world, mut editor) = yard.open();
    /// The directory's mode while the test runs, given back after it, even when it fails, so that
    /// the yard can be removed.
    struct Mode<'d>(&'d Path);
    impl Drop for Mode<'_> {
        fn drop(&mut self) {
            let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o755));
        }
    }
    // Names made and renamed, but the directory not opened, which its sync needs on Linux.
    fs::set_permissions(&yard.directory, fs::Permissions::from_mode(0o300)).expect("set");
    let _mode = Mode(&yard.directory);
    assert!(
        fs::File::open(&yard.directory).is_err(),
        "the tests run as a user whose rights a directory's mode bounds"
    );
    for name in ["a", "b"] {
        rename_the_well(&mut world, &mut editor, name);
        editor
            .write(&mut world)
            .expect("written, its directory not synced");
        assert_eq!(editor.unwritten(), 0);
    }
    let written = read(&yard.file());
    assert!(written.contains("Name = \"b\""), "{written}");
}

/// What an agent says of itself counts in the memory that the history takes.
#[test]
fn an_agent_s_names_count_in_the_history_s_budget() {
    let yard = Yard::new("budget of names");
    for (name, kept) in [("a".to_owned(), 3), ("a".repeat(100_000), 1)] {
        let (mut world, mut editor) = yard.open();
        editor.set_history_budget(100_000);
        for well in ["a", "b", "c"] {
            let by = signed(Author::Agent(agent(&name, 1)), 0);
            editor
                .apply(&mut world, by, "Name", vec![name_the_well(well)], None)
                .expect("made");
        }
        assert_eq!(editor.done().count(), kept);
    }
}

#[test]
fn the_history_forgets_the_steps_undone_then_the_oldest_done_past_its_budget_but_the_last() {
    let yard = Yard::new("budget");
    let (mut world, mut editor) = yard.open();
    for step in 0..5 {
        let value = Name(format!("well {step}")).to_value();
        editor
            .apply(
                &mut world,
                Signature::person(),
                &format!("Step {step}"),
                vec![Command::Insert {
                    entity: id("yard/well"),
                    component: "Name".to_owned(),
                    value,
                }],
                None,
            )
            .expect("made");
    }
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    assert_eq!((editor.done().count(), editor.undone().count()), (3, 2));
    editor.set_history_budget(1);
    assert_eq!(editor.undone().count(), 0, "the steps undone first");
    assert_eq!(labels(editor.done()), ["Step 2"]);
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    let well = world.find(&id("yard/well")).expect("the well");
    assert_eq!(world.get::<Name>(well), Some(&Name("well 1".to_owned())));
}

/// What sets the well's name to `name`, as a gesture gives it at each frame.
fn name_the_well(name: &str) -> Command {
    Command::SetProperty {
        entity: id("yard/well"),
        component: "Name".to_owned(),
        path: "0".parse().expect("a path"),
        value: slime_reflect::Value::Text(name.to_owned()),
    }
}

/// The well's name in `world`.
fn well_s_name(world: &World) -> String {
    let well = world.find(&id("yard/well")).expect("the well");
    world.get::<Name>(well).expect("named").0.clone()
}

/// An open step (`docs/adr/0155-the-editors-design.md`, D3): a gesture's commands applied live,
/// each in place of the last, neither journaled nor in the history; cancelled, the level as it was;
/// ended, one step, journaled, which undoes whole.
#[test]
fn an_open_step_applies_live_is_cancelled_and_ends_as_one_journaled_step() {
    let yard = Yard::new("open");
    let journal = yard.directory.join("journal");
    let (mut world, mut editor) = yard.open();
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    editor.keep_journal(&world, held).expect("kept");
    let named = well_s_name(&world);
    let before = read(&journal);
    for name in ["a", "ab", "abc"] {
        editor
            .gesture(&mut world, vec![name_the_well(name)])
            .expect("applied live");
        assert_eq!(well_s_name(&world), name);
    }
    assert!(editor.in_gesture());
    assert_eq!(editor.done().len(), 0, "not in the history");
    assert_eq!(read(&journal), before, "not journaled");
    assert_eq!(editor.unwritten(), 0);
    // Cancelled, as Escape cancels it.
    editor.cancel_gesture(&mut world);
    assert!(!editor.in_gesture());
    assert_eq!(well_s_name(&world), named);
    // Again, then ended: one step, of its last commands alone.
    for name in ["x", "xy"] {
        editor
            .gesture(&mut world, vec![name_the_well(name)])
            .expect("applied live");
    }
    editor
        .end_gesture(&mut world, Signature::person(), "Name the well")
        .expect("made");
    assert!(!editor.in_gesture());
    assert_eq!(well_s_name(&world), "xy");
    assert_eq!(labels(editor.done()), ["Name the well"]);
    assert_eq!(editor.unwritten(), 1);
    let text = read(&journal);
    assert_eq!(text.matches("SetProperty").count(), 1, "{text}");
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    assert_eq!(well_s_name(&world), named);
    // A gesture's command that the world refuses leaves the level as the gesture had it.
    editor
        .gesture(&mut world, vec![name_the_well("kept")])
        .expect("applied live");
    let refused = Command::SetProperty {
        entity: id("yard/nothing"),
        component: "Name".to_owned(),
        path: "0".parse().expect("a path"),
        value: slime_reflect::Value::Text("no".to_owned()),
    };
    assert!(editor.gesture(&mut world, vec![refused]).is_err());
    assert_eq!(well_s_name(&world), "kept");
    editor.cancel_gesture(&mut world);
    assert_eq!(well_s_name(&world), named);
}

/// A crash during a drag loses the drag alone: the journal holds the steps made before it.
#[test]
fn a_crash_during_a_gesture_loses_the_gesture_alone() {
    let yard = Yard::new("crash");
    let journal = yard.directory.join("journal");
    let (mut world, mut editor) = yard.open();
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    editor.keep_journal(&world, held).expect("kept");
    rename_the_well(&mut world, &mut editor, "made");
    editor
        .gesture(&mut world, vec![name_the_well("dragged")])
        .expect("applied live");
    let text = read(&journal);
    let (again, recovered) = yard.recover(&text).expect("recovered");
    assert_eq!(well_s_name(&again), "made");
    assert_eq!(labels(recovered.done()), ["Name the well made"]);
}

/// While a gesture is open, what would change the level otherwise is refused, so that the caller
/// waits for it to end: a step, an undo, a redo, a writing.
#[test]
fn nothing_else_changes_the_level_while_a_gesture_is_open() {
    let yard = Yard::new("busy");
    let (mut world, mut editor) = yard.open();
    rename_the_well(&mut world, &mut editor, "first");
    editor
        .gesture(&mut world, vec![name_the_well("dragged")])
        .expect("applied live");
    let busy = |result: Result<(), EditError>| matches!(result, Err(EditError::Gesture));
    assert!(busy(editor.apply(
        &mut world,
        Signature::person(),
        "Name it",
        vec![name_the_well("other")],
        None
    )));
    assert!(busy(
        editor.undo(&mut world, Signature::person()).map(|_| ())
    ));
    assert!(busy(
        editor.redo(&mut world, Signature::person()).map(|_| ())
    ));
    assert!(busy(editor.write(&mut world).map(|_| ())));
    assert_eq!(well_s_name(&world), "dragged");
}

/// The gate and the sign copied, then pasted twice: each paste is one step, which creates them
/// again under new identities, selects them, and writes into the journal the commands as applied;
/// one undo takes a paste back; the level written holds the copies beside what they copy. Text that
/// is not a copy, a copy of nothing, or a step that changes what is there, is refused.
#[test]
fn what_is_copied_is_pasted_as_one_step_under_new_identities_each_time() {
    let yard = Yard::new("paste");
    let (mut world, mut editor) = yard.open();
    let journal = yard.directory.join("journal");
    let held = slime_files::HeldFile::hold(journal.clone()).expect("held");
    editor.keep_journal(&world, held).expect("kept");
    let copied = editor
        .copy(&world, &[id("yard/gate"), id("yard/sign")])
        .expect("copied");
    assert!(copied.starts_with("# journal 4\n# do\n"), "{copied}");
    assert!(copied.contains("# command\n"), "{copied}");
    // A copy without its version's line is of version 1, as a journal is; a later one is refused.
    let unnamed = copied.split_once('\n').expect("its first line").1;
    let named = editor
        .paste(&mut world, Signature::person(), "Paste", unnamed)
        .expect("pasted without its version");
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    assert!(world.find(&named[0]).is_none());
    assert!(matches!(
        editor.paste(
            &mut world,
            Signature::person(),
            "Paste",
            &format!("# journal 5\n{unnamed}")
        ),
        Err(EditError::Paste(_))
    ));
    let first = editor
        .paste(&mut world, Signature::person(), "Paste", &copied)
        .expect("pasted");
    let second = editor
        .paste(&mut world, Signature::person(), "Paste", &copied)
        .expect("pasted again");
    assert_eq!(first.len(), 2);
    assert_ne!(first, second, "each paste its own identities");
    assert_eq!(editor.selection(), second.as_slice());
    let gate = world.find(&first[0]).expect("the gate's copy");
    assert_eq!(
        world
            .get::<slime_world::Transform>(gate)
            .expect("placed")
            .translation
            .x,
        4.0
    );
    // The sign's copy aims at the well, which was not copied.
    let sign = world.find(&first[1]).expect("the sign's copy");
    assert_eq!(
        world.get::<Aim>(sign).map(|aim| aim.at),
        world.find(&id("yard/well"))
    );
    assert_eq!(labels(editor.done()), ["Paste", "Paste"]);
    let text = level(&mut world, &editor);
    assert!(
        text.contains(&format!(
            "[entities.{}]\nprefab = \"lamp\"",
            first[0].parts()[1]
        )),
        "{text}"
    );
    // The journal holds the commands as they were applied, under the new identities.
    let written = read(&journal);
    assert!(written.contains(&second[0].to_string()), "{written}");
    assert!(
        editor
            .undo(&mut world, Signature::person())
            .expect("undone")
    );
    assert!(world.find(&second[0]).is_none());
    assert!(world.find(&first[0]).is_some());
    // A step of a journal that changes what is there, pasted, changes nothing.
    let foreign = "# do\nlabel = \"Rename\"\n# command\n[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"pit\"\n";
    for refused in ["not a copy", "", foreign] {
        assert!(matches!(
            editor.paste(&mut world, Signature::person(), "Paste", refused),
            Err(EditError::Paste(_))
        ));
    }
    assert!(matches!(editor.copy(&world, &[]), Err(EditError::Copy(_))));
    assert!(matches!(
        editor.copy(&world, &[id("yard")]),
        Err(EditError::Copy(_))
    ));
}

/// While recorded, the texts of what each step applied, a gesture's once it ends, an undo's
/// inverses and a redo's commands again, in their order; none for a restoration; nothing once no
/// longer recorded (`docs/adr/0165-editing-while-playing.md`).
#[test]
fn the_texts_of_what_the_steps_applied_are_recorded_while_asked() {
    let yard = Yard::new("applied");
    let (mut world, mut editor) = yard.open();
    let named = well_s_name(&world);
    rename_the_well(&mut world, &mut editor, "unseen");
    editor.record_applied(true);
    assert!(editor.take_applied().is_empty(), "nothing before");
    // Whether `text` is a command of `kind`, written as a table or inline, that gives `value`.
    let is = |text: &Option<String>, kind: &str, value: Option<&str>| {
        text.as_deref().is_some_and(|text| {
            text.trim_start_matches('[').starts_with(kind)
                && value.is_none_or(|value| text.contains(&format!("value = \"{value}\"")))
        })
    };
    for name in ["a", "ab"] {
        editor
            .gesture(&mut world, vec![name_the_well(name)])
            .expect("applied live");
    }
    assert!(
        editor.take_applied().is_empty(),
        "not while the gesture is open"
    );
    editor
        .end_gesture(&mut world, Signature::person(), "Name the well")
        .expect("made");
    // Each step's texts as a slice, which a pattern matches.
    fn slices(applied: &[Vec<Option<String>>]) -> Vec<&[Option<String>]> {
        applied.iter().map(Vec::as_slice).collect()
    }
    let ended = editor.take_applied();
    assert!(
        matches!(slices(&ended)[..], [[text]] if is(text, "SetProperty", Some("ab"))),
        "{ended:?}"
    );
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    editor
        .redo(&mut world, Signature::person())
        .expect("done again");
    let again = editor.take_applied();
    assert!(
        matches!(slices(&again)[..], [[undone], [redone]]
            if is(undone, "SetProperty", Some("unseen")) && is(redone, "SetProperty", Some("ab"))),
        "{again:?}"
    );
    // A deletion undone: its restoration has no text.
    light_the_well(&mut world, &mut editor);
    let made = editor.take_applied();
    assert!(
        matches!(slices(&made)[..], [[created, deleted]]
            if is(created, "Create", None) && is(deleted, "Delete", None)),
        "{made:?}"
    );
    editor
        .undo(&mut world, Signature::person())
        .expect("undone");
    let undone = editor.take_applied();
    assert!(
        matches!(slices(&undone)[..], [[None, deleted]] if is(deleted, "Delete", None)),
        "{undone:?}"
    );
    editor.record_applied(false);
    rename_the_well(&mut world, &mut editor, named.as_str());
    assert!(editor.take_applied().is_empty(), "no longer recorded");
}
