//! What the editor's readers are tried on, by the tests of damaged files and by the fuzz targets of
//! `fuzz/`, which include it with `#[path]`: for each reader, the valid files that it starts from,
//! and a function that gives it any bytes, checks what it did, and tells whether it accepted them.

#[path = "../../../slime-assets/tests/common/folder.rs"]
mod folder;

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

use folder::Folder;
use slime_assets::AssetId;
use slime_editor::{EditError, Editor, Signature};
use slime_files::HeldFile;
use slime_world::{Command, SceneLibrary, World};

/// The files of a level, and what each holds: its own, and its part's, each with its metadata file.
const YARD: &str = "layout = 2\n\n[assets]\n\
                    north = { id = \"00000000-0000-0000-0000-000000000002\", path = \"parts/north.scene\" }\n\n\
                    [parts.north]\nscene = \"north\"\n\n[entities.well.components]\nName = \"well\"\n";
const NORTH: &str = "layout = 2\n\n[entities.gate.components]\nName = \"gate\"\n";

/// The files of the level, beside a file that is not the level's.
struct Yard {
    folder: Folder,
}

impl Yard {
    fn new() -> Self {
        let folder = Folder::new();
        fs::create_dir_all(folder.0.join("yard/parts")).expect("a directory of the test's own");
        let yard = Self { folder };
        for (id, file, text) in [(1, "yard.scene", YARD), (2, "parts/north.scene", NORTH)] {
            fs::write(yard.at(file), text).expect("written");
            let metadata = slime_cook::metadata::write(AssetId::from_u128(id));
            fs::write(yard.at(&format!("{file}.meta")), metadata).expect("written");
        }
        fs::write(yard.folder.0.join("other.scene"), "another's").expect("written");
        yard
    }

    fn at(&self, file: &str) -> PathBuf {
        self.folder.0.join("yard").join(file)
    }

    /// The level opened, with a journal.
    fn open(&self) -> (World, Editor) {
        let mut world = World::new();
        let level = self.at("yard.scene");
        let mut editor =
            Editor::open(&mut world, SceneLibrary::new(), &level, "yard").expect("opened");
        let journal = HeldFile::hold(self.at("journal")).expect("held");
        editor.keep_journal(&world, journal).expect("kept");
        (world, editor)
    }

    /// Checks that nothing out of the level's directory was made, changed or removed.
    fn left_the_rest(&self) {
        let mut names: Vec<_> = fs::read_dir(&self.folder.0)
            .expect("listed")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        names.sort();
        assert_eq!(names, ["other.scene", "yard"]);
        let other = fs::read_to_string(self.folder.0.join("other.scene"));
        assert_eq!(other.expect("read"), "another's");
    }

    /// Whether the level's files hold what they did; one may be gone.
    fn untouched(&self) -> bool {
        [("yard.scene", YARD), ("parts/north.scene", NORTH)]
            .iter()
            .all(|(file, text)| fs::read_to_string(self.at(file)).is_ok_and(|now| now == *text))
    }

    /// Whether the level's directory holds what it was made with, and nothing more.
    fn as_made(&self) -> bool {
        let metadata = [(1, "yard.scene.meta"), (2, "parts/north.scene.meta")];
        let held = |directory: PathBuf| fs::read_dir(directory).expect("listed").count();
        // The folder of the parts is the third, beside the level and its metadata file.
        (held(self.at("")), held(self.at("parts"))) == (3, 2)
            && self.untouched()
            && metadata.iter().all(|&(id, file)| {
                let made = slime_cook::metadata::write(AssetId::from_u128(id));
                fs::read_to_string(self.at(file)).is_ok_and(|now| now == made)
            })
    }
}

thread_local! {
    /// The yard of the reads that changed nothing in it: making one takes longer than a read.
    static KEPT: RefCell<Option<Yard>> = const { RefCell::new(None) };
}

/// Gives `read` a yard as [`Yard::new`] makes it, whose level it may change.
fn in_a_yard(read: impl FnOnce(&Yard) -> bool) -> bool {
    let yard = KEPT.take().unwrap_or_else(Yard::new);
    let accepted = read(&yard);
    yard.left_the_rest();
    if yard.as_made() {
        KEPT.set(Some(yard));
    }
    accepted
}

/// The journal of steps of every kind, undone, done again, and written; then ones of the versions
/// before, of a level of one file.
pub fn journals() -> Vec<Vec<u8>> {
    let yard = Yard::new();
    let (mut world, mut editor) = yard.open();
    let person = Signature::person;
    for command in [
        "SetProperty = { entity = \"yard/well\", component = \"Name\", path = \"0\", value = \"a\" }\n",
        "Create = { entity = \"yard/bench\", parent = \"yard\", components = { Name = \"bench\" } }\n",
        "Reparent = { entity = \"yard/bench\", parent = \"yard/gate\" }\n",
        "Delete = { entity = \"yard/gate\" }\n",
    ] {
        editor
            .apply_text(&mut world, person(), "A step", &[command], None)
            .expect("made");
    }
    let part: Command = editor.new_part(&world, "east").expect("a part");
    editor
        .apply(&mut world, person(), "A part", vec![part], None)
        .expect("made");
    assert!(editor.undo(&mut world, person()).expect("undone"));
    assert!(editor.undo(&mut world, person()).expect("undone"));
    assert!(editor.redo(&mut world, person()).expect("done again"));
    editor.select(vec!["yard/well".parse().expect("an identity")]);
    assert!(editor.undo(&mut world, person()).expect("undone"));
    vec![fs::read(yard.at("journal")).expect("the journal")]
}

/// A journal, played again on the level that it is of, then the texts that saving it would write.
pub fn journal(bytes: &[u8]) -> bool {
    in_a_yard(|yard| {
        let mut world = World::new();
        let (scenes, level) = (SceneLibrary::new(), yard.at("yard.scene"));
        let text = String::from_utf8_lossy(bytes);
        let editor = Editor::recover(&mut world, scenes, &level, "yard", &text, None);
        let recovered = editor.is_ok();
        if let Ok(editor) = editor {
            let _ = editor.texts(&mut world);
        }
        assert!(yard.untouched(), "playing a journal changed the level");
        recovered
    })
}

/// The record of a save cut before it wrote its first file, and of one that withdraws a file.
pub fn save_records() -> Vec<Vec<u8>> {
    let entry = |name: &str, key: &str, text: &str| format!("# {name}\n{key} = {text:?}\n");
    let both = [
        "version = 2\nfiles = 2\n".to_owned(),
        entry("file", "path", "yard.scene"),
        entry("before", "text", YARD),
        entry("after", "text", "layout = 2\n"),
        entry("file", "path", "parts/north.scene"),
        entry("before", "text", NORTH),
    ];
    vec![both.concat().into_bytes()]
}

/// The record of a save, which is ended, or given up where it cannot be.
pub fn save_record(bytes: &[u8]) -> bool {
    in_a_yard(|yard| {
        let level = yard.at("yard.scene");
        let record = slime_cook::scan::saving_path(&level);
        fs::write(&record, bytes).expect("written");
        let ended = Editor::finish_saving(&level);
        if let Err(EditError::Record { .. }) = &ended {
            assert!(yard.untouched(), "a record refused changed the level");
            let _ = Editor::give_up_saving(&level);
            let _ = fs::remove_file(&record);
        }
        ended.is_ok()
    })
}
