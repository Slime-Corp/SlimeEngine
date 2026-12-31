//! What the editor's readers are tried on, by the tests of damaged files and by the fuzz targets of
//! `fuzz/`, which include it with `#[path]`: for each reader, the valid files that it starts from,
//! and a function that gives it any bytes, checks what it did, and tells whether it accepted them.

#[path = "../../../slime-assets/tests/common/folder.rs"]
mod folder;
#[path = "seals.rs"]
mod seals;

use std::cell::RefCell;
use std::collections::HashMap;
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

/// A level of one file, as the journals of versions 1 and 2 are of, whose mark of a writing says no
/// text: as the editor writes it, or the level is taken as changed since.
const ALONE: &str = "layout = 2\n\n[entities.well]\ncomponents = { Name = \"well\" }\n";

/// The files of a level, its own first: the ID of each, its path and its text.
type Files = &'static [(u128, &'static str, &'static str)];

const OF_TWO: Files = &[(1, "yard.scene", YARD), (2, "parts/north.scene", NORTH)];
const OF_ONE: Files = &[(1, "yard.scene", ALONE)];

/// A level's files, beside a file that is not the level's.
struct Yard {
    files: Files,
    folder: Folder,
}

impl Yard {
    fn new(files: Files) -> Self {
        let folder = Folder::new();
        fs::create_dir_all(folder.0.join("yard/parts")).expect("a directory of the test's own");
        let yard = Self { files, folder };
        for &(id, file, text) in files {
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

    /// Whether the level's files hold what they did.
    fn untouched(&self) -> bool {
        let held = |file| fs::read_to_string(self.at(file));
        let mut files = self.files.iter();
        files.all(|&(_, file, text)| held(file).is_ok_and(|now| now == text))
    }

    /// Whether the level's directory holds what it was made with, and nothing more.
    fn as_made(&self) -> bool {
        let held = |directory: PathBuf| fs::read_dir(directory).expect("listed").count();
        // Each file has its metadata file, and the folder of the parts is there, empty or not.
        held(self.at("")) + held(self.at("parts")) == 2 * self.files.len() + 1
            && self.untouched()
            && self.files.iter().all(|&(id, file, _)| {
                let made = slime_cook::metadata::write(AssetId::from_u128(id));
                let now = fs::read_to_string(self.at(&format!("{file}.meta")));
                now.is_ok_and(|now| now == made)
            })
    }
}

thread_local! {
    /// The yards of the reads that changed nothing in them: making one takes longer than a read.
    static KEPT: RefCell<Vec<Yard>> = const { RefCell::new(Vec::new()) };
}

/// Gives `read` a yard of `files` as [`Yard::new`] makes it, whose level it may change: what it gives,
/// and whether the level's directory is still as it was made.
fn in_a_yard(files: Files, read: impl FnOnce(&Yard) -> bool) -> (bool, bool) {
    let kept = KEPT.with_borrow_mut(|kept| {
        let at = kept.iter().position(|yard| yard.files == files)?;
        Some(kept.swap_remove(at))
    });
    let yard = kept.unwrap_or_else(|| Yard::new(files));
    let accepted = read(&yard);
    yard.left_the_rest();
    let as_made = yard.as_made();
    if as_made {
        KEPT.with_borrow_mut(|kept| kept.push(yard));
    }
    (accepted, as_made)
}

/// The journals of steps of every kind, undone and done again. Two, for all of a journal is played for
/// each of its bytes changed, within a time that one of all the steps nearly took on Windows in CI.
pub fn sealed_journals() -> Vec<Vec<u8>> {
    let person = Signature::person;
    let steps = Yard::new(OF_TWO);
    let (mut world, mut editor) = steps.open();
    for command in [
        "SetProperty = { entity = \"yard/well\", component = \"Name\", path = \"0\", value = \"a\" }\n",
        "Create = { entity = \"yard/bench\", parent = \"yard\", components = { Name = \"bench\" } }\n",
        "Reparent = { entity = \"yard/bench\", parent = \"yard/gate\" }\n",
    ] {
        editor
            .apply_text(&mut world, person(), "A step", &[command], None)
            .expect("made");
    }
    editor.select(vec!["yard/well".parse().expect("an identity")]);
    assert!(editor.undo(&mut world, person()).expect("undone"));

    let part = Yard::new(OF_TWO);
    let (mut world, mut editor) = part.open();
    let command = "Delete = { entity = \"yard/gate\" }\n";
    editor
        .apply_text(&mut world, person(), "A step", &[command], None)
        .expect("made");
    let command: Command = editor.new_part(&world, "east").expect("a part");
    editor
        .apply(&mut world, person(), "A part", vec![command], None)
        .expect("made");
    assert!(editor.undo(&mut world, person()).expect("undone"));
    assert!(editor.undo(&mut world, person()).expect("undone"));
    assert!(editor.redo(&mut world, person()).expect("done again"));

    [steps, part]
        .map(|yard| fs::read(yard.at("journal")).expect("the journal"))
        .into()
}

/// The journals of this version, then ones of the versions before, the first two of a level of one
/// file.
pub fn journals() -> Vec<Vec<u8>> {
    let mut all = sealed_journals();
    // Of a level's file that is no longer there, which a journal may be of.
    let level =
        format!("# level\nkey = \"yard\"\nfile = \"/nowhere/yard.scene\"\ntext = {ALONE:?}\n");
    let command = "# command\nSetProperty = { entity = \"yard/well\", component = \"Name\", path = \"0\", value = \"a\" }\n";
    let first = format!("{level}# written\n# do\nlabel = \"A step\"\n{command}# undo\n# redo\n");
    let second = format!(
        "# journal 2\n{level}# do\nlabel = \"A step\"\nat = 1798761600000\nsession = 3\n\
         agent = \"an-agent\"\nauthor = \"agent\"\n{command}\
         # undo\nat = 1798761601000\nauthor = \"person\"\n\
         # select\nselection = [\"yard/well\"]\n"
    );
    let third = |journal: &Vec<u8>| third(str::from_utf8(journal).expect("text")).into_bytes();
    let thirds: Vec<_> = all.iter().map(third).collect();
    all.extend([first.into_bytes(), second.into_bytes()]);
    all.extend(thirds);
    all
}

/// `journal` as version 3 wrote it: no seal, and nothing in a mark but the files.
fn third(journal: &str) -> String {
    let lines = journal.split_inclusive('\n');
    let lines = lines.filter(|line| !line.starts_with("# end ") && !line.starts_with("left_out"));
    lines
        .collect::<String>()
        .replace("# journal 4\n", "# journal 3\n")
}

/// A journal whose seals are made again, without which nothing changed in it is read
/// ([`journal`]).
pub fn journal_resealed(bytes: &[u8]) -> bool {
    let sealed = str::from_utf8(bytes).map(seals::resealed);
    journal(sealed.as_ref().map_or(bytes, String::as_bytes))
}

/// What a journal gives back: the texts that saving it would write, and the line where it was cut.
type Recovered = (Option<Vec<(AssetId, String)>>, Option<usize>);

thread_local! {
    /// What each journal that was whole before a cut gives, as many copies are cut at the same place.
    static WHOLE: RefCell<HashMap<Vec<u8>, Recovered>> = RefCell::new(HashMap::new());
}

/// A journal, played again on the level that it is of, then the texts that saving it would write. One
/// that gives an editor back was read up to where a crash cut it: what is before the cut, alone, gives
/// the same level, and is not cut.
pub fn journal(bytes: &[u8]) -> bool {
    // Its first line names its version, unless it is of the first.
    let of_two = [&b"# journal 3\n"[..], b"# journal 4\n"];
    let files = match of_two.iter().any(|version| bytes.starts_with(version)) {
        true => OF_TWO,
        false => OF_ONE,
    };
    let (accepted, as_made) = in_a_yard(files, |yard| {
        let recover = |bytes: &[u8]| {
            let mut world = World::new();
            let (scenes, level) = (SceneLibrary::new(), yard.at("yard.scene"));
            let editor = Editor::recover(&mut world, scenes, &level, "yard", bytes);
            editor.map(|editor| -> Recovered {
                let texts = editor.texts(&mut world).ok();
                (texts, editor.cut().map(|cut| cut.line))
            })
        };
        let recovered = recover(bytes);
        if let Ok((texts, Some(line))) = &recovered {
            let before = bytes.split_inclusive(|&byte| byte == b'\n').take(line - 1);
            let before = before.collect::<Vec<_>>().concat();
            WHOLE.with_borrow_mut(|whole| {
                let read = || recover(&before).expect("whole before its cut");
                // The fuzzer runs for long, on journals ever new.
                if whole.len() > 1000 {
                    whole.clear();
                }
                let before = whole.entry(before.clone()).or_insert_with(read);
                assert_eq!(before, &(texts.clone(), None), "cut at line {line}");
            });
        }
        recovered.is_ok()
    });
    assert!(as_made, "playing a journal changed the level");
    accepted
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
    let (ended, _) = in_a_yard(OF_TWO, |yard| {
        let level = yard.at("yard.scene");
        let record = slime_cook::scan::saving_path(&level);
        fs::write(&record, bytes).expect("written");
        let ended = Editor::finish_saving(&level);
        if let Err(EditError::Record { .. }) = &ended {
            assert!(yard.untouched(), "a record refused changed the level");
            let _ = Editor::give_up_saving(&level);
        }
        // One that could not be read is still there, alone to differ: without it, the next read takes the
        // same yard.
        let _ = fs::remove_file(&record);
        ended.is_ok()
    });
    ended
}
