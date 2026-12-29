//! A level's files saved as one: all of them, or none
//! (`docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`).
//!
//! No system changes several files at once. A save of more than one writes a *record* beside the
//! level first, `zone.scene.writing`: what each file held and what it is to hold. Before the record
//! is there, every file is as it was; from then on every file becomes what the record says, in this
//! save, or at the next one or the next start if a crash or a refusal of the system cut it.
//! [`finish`] does it for all three, and does nothing twice. A person may give up a save cut that
//! cannot be ended: [`give_up`] puts back what each file held.
//!
//! The record is text: the version of its format and how many files it holds, then for each file an
//! entry, `# file`, that names it, and those of its texts, `# before` and `# after`, a long one in
//! several entries that follow each other. Each entry is a document of its own, since one that held
//! every text would pass a document's limits, which each file is within.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use slime_reflect::Reflect;
use slime_serialize::Mode;

use crate::error::EditError;
use crate::level::{MAX_FILE, directory_of, holds, within, write_over};

/// The version of the record's format, its first key.
///
/// Version 1 gave each text in one entry, which a file near the most that a document holds passed,
/// its quotes and its line breaks escaped: version 2 cuts it in [`PIECE`]s, an entry each, read one
/// after the other.
const VERSION: u64 = 2;

/// The most bytes of a text in an entry: far within a document's limits, were each of them escaped,
/// or counted as a value.
const PIECE: usize = slime_serialize::MAX_VALUES / 2;

/// Why a file that another program writes while a save is made is not written over.
pub(crate) const CHANGED_MEANWHILE: &str = "another program changed it during the save";

/// The word that ends the name of a file withdrawn from a level, `north.scene.withdrawn`.
const WITHDRAWN: &str = "withdrawn";

/// A file that a save changes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Change {
    pub(crate) file: PathBuf,
    /// What it holds before; none for a file that is made.
    pub(crate) before: Option<String>,
    /// What it is to hold; none for a file that is withdrawn, which is set aside.
    pub(crate) after: Option<String>,
}

/// What a save is about to do to the disk, which a test refuses to see it cut there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Operation<'f> {
    /// Writing the record, whole or not at all.
    Record(&'f Path),
    /// Writing a file, whole or not at all.
    Write(&'f Path),
    /// Setting a file aside.
    Withdraw(&'f Path),
    /// Removing the record.
    Forget(&'f Path),
}

/// Lets each operation of a save happen, or gives the error that it meets instead.
pub(crate) type Guard<'g> = &'g mut dyn FnMut(Operation<'_>) -> io::Result<()>;

/// The guard of every save but a test's.
pub(crate) fn free(_: Operation<'_>) -> io::Result<()> {
    Ok(())
}

/// How far [`finish`] went.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Finished {
    /// The files that wait, and why: the system refused to write them, or to remove the record,
    /// which stays.
    pub(crate) waiting: Vec<(PathBuf, String)>,
    /// The files that it wrote or withdrew.
    pub(crate) changed: Vec<PathBuf>,
}

/// What [`give_up`] did.
#[derive(Debug, Default)]
pub(crate) struct GivenUp {
    pub(crate) finished: Finished,
    /// The files that another program changed, left as they are.
    pub(crate) others: Vec<PathBuf>,
    /// Where the record is kept.
    pub(crate) record: Option<PathBuf>,
}

/// The longest record written, and read, in bytes: 512 MiB, what sixteen files as long as the longest
/// ([`MAX_FILE`]) hold before and after a save.
const MAX_RECORD: u64 = 32 * MAX_FILE;

/// The first entry of a record, whose first key any version keeps.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "Saving")]
struct Start {
    version: u64,
    /// How many files follow.
    files: u64,
}

/// The version alone of a record of any version.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "SavingVersion")]
struct Version {
    version: u64,
}

/// The entry of a file, `# file`.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "SavingFile")]
struct File {
    /// Its path from the record's directory, with `/`.
    path: String,
}

/// The entry of a text of the file before it: what it held, `# before`, or what it is to hold,
/// `# after`; none where the file is not there.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "SavingText")]
struct Text {
    text: String,
}

/// Writes `changes`, the files of the level `level`, all or none: with an error, every file is as
/// it was; without one, each is written, or waits for the next save or the next start, as
/// [`Finished::waiting`] says. The caller finished a record that waited, and checked that each file
/// holds what `changes` says before.
///
/// # Errors
///
/// [`EditError::Io`] for the record, or the only file, that cannot be written, or a file whose path
/// a record cannot hold; [`EditError::Changed`] for the only file that another program changed
/// since the caller looked at it.
pub(crate) fn save(
    level: &Path,
    changes: &[Change],
    guard: Guard<'_>,
) -> Result<Finished, EditError> {
    // One file is written whole or not at all by itself.
    if let [
        Change {
            file,
            before,
            after: Some(after),
        },
    ] = changes
    {
        guard(Operation::Write(file))
            .and_then(|()| write_over(file, before.as_deref(), after))
            .map_err(|error| match text_of(file) {
                Ok(now) if now != *before => EditError::Changed(file.clone()),
                _ => EditError::Io {
                    path: file.clone(),
                    error,
                },
            })?;
        return Ok(Finished {
            waiting: Vec::new(),
            changed: vec![file.clone()],
        });
    }
    if changes.is_empty() {
        return Ok(Finished::default());
    }
    let record = slime_cook::scan::saving_path(level);
    let failed = |error: io::Error| EditError::Io {
        path: record.clone(),
        error,
    };
    let text = record_of(&record, changes, MAX_RECORD).map_err(failed)?;
    guard(Operation::Record(&record))
        .and_then(|()| write_over(&record, None, &text))
        .map_err(failed)?;
    // From here on the save is made: what stops its end, a file that cannot be read or that another
    // program changed this instant, makes it wait.
    Ok(finish(level, guard).unwrap_or_else(|error| Finished {
        waiting: vec![(record, error.to_string())],
        changed: Vec::new(),
    }))
}

/// Ends the save of the level `level` that its record says is under way, if there is one: each file
/// that still holds what it held before takes what it is to hold, and the record is removed once
/// each does. A file that the system refuses to write waits, the others written, and the record
/// stays. A scene file and its metadata file go together: none is without the other but between two
/// operations, the metadata file first when they are made and last when they are withdrawn, so that
/// a cook meanwhile gives no other ID to the scene.
///
/// # Errors
///
/// [`EditError::Record`], nothing touched, for a record that does not read, or of a later version,
/// and for a file that holds neither what it held before the save nor what it was to hold after:
/// another program changed it since. [`EditError::Io`] when the record or a file cannot be read.
pub(crate) fn finish(level: &Path, guard: Guard<'_>) -> Result<Finished, EditError> {
    let record = slime_cook::scan::saving_path(level);
    let Some(text) = text_of_record(&record)? else {
        return Ok(Finished::default());
    };
    let wrong = |reason: String| EditError::Record {
        record: record.clone(),
        reason,
    };
    let changes = changes_of(&record, &text).map_err(wrong)?;
    let (left, others) = left_of(changes)?;
    // One withdrawn that another program changed since is not in question: it stays.
    if let Some(other) = others.iter().find(|other| other.after.is_some()) {
        return Err(wrong(format!(
            "{} changed since, and holds neither what it held before that save nor what it was to \
             hold. Put it back as it was; or start with --discard, which gives up that save, and the \
             steps not saved with it: the other files take back what they held, this one stays as it \
             is, and what moved between them may then be in both, or in none; the record is kept \
             beside the level, with what each file held",
            other.file.display()
        )));
    }
    Ok(carry_out(&record, left, guard, &mut slime_files::remove))
}

/// Gives up the save of the level `level` that its record says is under way, if there is one: each
/// file that holds what the save gave it takes back what it held before, one that the save made is
/// set aside, and the record is set aside once each is done. One that another program changed since
/// stays as it is: it may hold no more, or hold too, what moved between it and the others, whose
/// texts the record keeps.
///
/// # Errors
///
/// As [`finish`], but for a file that another program changed.
pub(crate) fn give_up(level: &Path, guard: Guard<'_>) -> Result<GivenUp, EditError> {
    let record = slime_cook::scan::saving_path(level);
    let Some(text) = text_of_record(&record)? else {
        return Ok(GivenUp::default());
    };
    let changes = changes_of(&record, &text).map_err(|reason| EditError::Record {
        record: record.clone(),
        reason,
    })?;
    // From the last to the first, for a scene file and its metadata file to go together.
    let back = changes.into_iter().rev().map(|change| Change {
        file: change.file,
        before: change.after,
        after: change.before,
    });
    let (left, others) = left_of(back.collect())?;
    let mut kept = None;
    let finished = carry_out(&record, left, guard, &mut |record| {
        kept = Some(slime_files::set_aside(record, "discarded")?);
        Ok(())
    });
    Ok(GivenUp {
        finished,
        others: others.into_iter().map(|other| other.file).collect(),
        record: kept,
    })
}

/// Of `changes`, those left to make, whose files hold what they held before, and those whose files
/// hold neither that nor what they are to hold: another program changed them. A file to withdraw
/// stays with its scene file, or its metadata file, that another program changed.
fn left_of(changes: Vec<Change>) -> Result<(Vec<Change>, Vec<Change>), EditError> {
    let (mut left, mut others) = (Vec::new(), Vec::new());
    for change in changes {
        let now = text_of(&change.file)?;
        if now == change.before {
            left.push(change);
        } else if now != change.after {
            others.push(change);
        }
    }
    left.retain(|change| {
        let mut others = others.iter();
        change.after.is_some() || !others.any(|other| are_a_pair(&other.file, &change.file))
    });
    Ok((left, others))
}

/// Whether one of the files is the metadata file of the other.
fn are_a_pair(one: &Path, other: &Path) -> bool {
    let metadata = slime_cook::scan::metadata_path;
    metadata(one) == other || metadata(other) == one
}

/// Makes the changes `left`, whose files hold what they held before, then has `forget` take the
/// record `record` out of the way if none waits.
fn carry_out(
    record: &Path,
    left: Vec<Change>,
    guard: Guard<'_>,
    forget: &mut dyn FnMut(&Path) -> io::Result<()>,
) -> Finished {
    let mut finished = Finished::default();
    for Change {
        file,
        before,
        after,
    } in left
    {
        // The second of a pair waits with the first.
        let mut waiting = finished.waiting.iter();
        if let Some((_, why)) = waiting.find(|(first, _)| are_a_pair(first, &file)) {
            let why = why.clone();
            finished.waiting.push((file, why));
            continue;
        }
        // Looked at again: writing the files before it took a while.
        let done = match text_of(&file) {
            Ok(now) if now == after => Ok(()),
            Ok(now) if now == before => match &after {
                Some(after) => guard(Operation::Write(&file))
                    .and_then(|()| write_over(&file, before.as_deref(), after)),
                None => guard(Operation::Withdraw(&file))
                    .and_then(|()| slime_files::set_aside(&file, WITHDRAWN).map(drop)),
            },
            Ok(_) => Err(io::Error::other(CHANGED_MEANWHILE)),
            Err(EditError::Io { error, .. }) => Err(error),
            Err(error) => Err(io::Error::other(error)),
        };
        match done {
            Ok(()) => finished.changed.push(file),
            // Another editor of the level ended the save meanwhile.
            Err(_) if text_of(&file).is_ok_and(|now| now == after) => finished.changed.push(file),
            Err(error) => finished.waiting.push((file, error.to_string())),
        }
    }
    if finished.waiting.is_empty() {
        let forgotten = guard(Operation::Forget(record)).and_then(|()| forget(record));
        if let Err(error) = forgotten
            && fs::symlink_metadata(record).is_ok()
        {
            finished
                .waiting
                .push((record.to_owned(), error.to_string()));
        }
    }
    finished
}

/// The text of the record `record` of the save of `changes`, `most` bytes at most.
fn record_of(record: &Path, changes: &[Change], most: u64) -> io::Result<String> {
    fn entry(name: &str, value: &impl Reflect) -> io::Result<String> {
        let text = slime_serialize::write_as(value);
        let text = text.map_err(|error| io::Error::other(error.to_string()))?;
        Ok(format!("# {name}\n{text}"))
    }
    let mut written = slime_serialize::write_as(&Start {
        version: VERSION,
        files: changes.len() as u64,
    })
    .map_err(|error| io::Error::other(error.to_string()))?;
    for change in changes {
        let path = from_beside(record, &change.file)?;
        // Refused now rather than once the record is there, which could then not be followed.
        file_of_level(record, &path).map_err(io::Error::other)?;
        written += &entry("file", &File { path })?;
        // As above: a record too long to be read again could not be followed.
        let texts = [&change.before, &change.after];
        let held = texts.into_iter().flatten().map(String::len).sum();
        if written.len().saturating_add(held) as u64 > most {
            return Err(too_long(most));
        }
        for (name, text) in [("before", &change.before), ("after", &change.after)] {
            let mut left = text.as_deref();
            while let Some(text) = left {
                let (piece, rest) = text.split_at(text.floor_char_boundary(PIECE));
                let text = piece.to_owned();
                written += &entry(name, &Text { text })?;
                left = Some(rest).filter(|rest| !rest.is_empty());
            }
        }
    }
    if written.len() as u64 > most {
        return Err(too_long(most));
    }
    Ok(written)
}

/// Why a save whose record would be longer than `most` is refused.
fn too_long(most: u64) -> io::Error {
    io::Error::other(format!(
        "the files that this save changes hold more than {most} bytes, before and after it, the \
         most that one save writes"
    ))
}

/// What the record `text`, in the file `record`, says is to change, or why it cannot be followed.
fn changes_of(record: &Path, text: &str) -> Result<Vec<Change>, String> {
    let unread = |error: &dyn std::fmt::Display| {
        format!(
            "it does not read: {error}. Once it is moved away the level opens from its files as they \
             are, some of which that save may have written and others not"
        )
    };
    // No text of an entry starts a line with `# `: a string is written on one line.
    let mut starts = vec![0];
    starts.extend(text.match_indices("\n# ").map(|(at, _)| at + 1));
    let ends = starts.iter().skip(1).copied().chain([text.len()]);
    let mut entries = starts
        .iter()
        .zip(ends)
        .map(|(&start, end)| &text[start..end]);
    let start = entries.next().unwrap_or_default();
    let (Version { version }, _) =
        slime_serialize::read_as(start, Mode::Lenient).map_err(|error| unread(&error))?;
    if version > VERSION {
        return Err(format!(
            "it is of version {version}, later than {VERSION}, the last that this editor reads: open \
             the level with the editor that wrote it"
        ));
    }
    if version == 0 {
        return Err(unread(&format_args!("it is of version {version}")));
    }
    let (Start { files, .. }, _) =
        slime_serialize::read_as(start, Mode::Strict).map_err(|error| unread(&error))?;
    let mut changes: Vec<Change> = Vec::new();
    for entry in entries {
        let (name, body) = entry.split_once('\n').unwrap_or((entry, ""));
        let name = name.trim_end().strip_prefix("# ").unwrap_or_default();
        if name == "file" {
            let (File { path }, _) =
                slime_serialize::read_as(body, Mode::Strict).map_err(|error| unread(&error))?;
            changes.push(Change {
                file: file_of_level(record, &path).map_err(|reason| {
                    format!(
                        "{reason}. The level opens as its files are once the record is moved away"
                    )
                })?,
                before: None,
                after: None,
            });
            continue;
        }
        let change = changes.last_mut();
        let place = match (name, change) {
            ("before", Some(change)) => &mut change.before,
            ("after", Some(change)) => &mut change.after,
            _ => return Err(unread(&format_args!("`# {name}` is not an entry there"))),
        };
        let (Text { text }, _) =
            slime_serialize::read_as(body, Mode::Strict).map_err(|error| unread(&error))?;
        place.get_or_insert_default().push_str(&text);
    }
    if changes.len() as u64 != files {
        return Err(unread(&format_args!(
            "it holds {} files of {files}",
            changes.len()
        )));
    }
    Ok(changes)
}

/// The file at `path` in the record `record`, or why there is none: a record comes with a folder,
/// which anyone may have made, so it writes a level's files, scene files and metadata files of one,
/// within the record's directory, and no other.
fn file_of_level(record: &Path, path: &str) -> Result<PathBuf, String> {
    let level_s = path.ends_with(".scene") || path.ends_with(".scene.meta");
    if level_s && within(directory_of(record), path) {
        return Ok(record.parent().unwrap_or(Path::new("")).join(path));
    }
    Err(format!(
        "`{path}` is not a file of a level, within its directory"
    ))
}

/// The text of the record `record`, none if it is not there. It comes with the level's folder: one
/// that is a link out of it is not read.
fn text_of_record(record: &Path) -> Result<Option<String>, EditError> {
    if holds(directory_of(record), record) {
        return match text_within(record, MAX_RECORD) {
            Err(EditError::Io { error, .. }) if error.kind() == io::ErrorKind::FileTooLarge => {
                Err(EditError::Record {
                    record: record.to_owned(),
                    reason: format!(
                        "{error}. The level opens as its files are once the record is moved away"
                    ),
                })
            }
            read => read,
        };
    }
    Err(EditError::Record {
        record: record.to_owned(),
        reason:
            "it is a link that leads out of the level's directory. The level opens as its files \
                 are once the record is moved away"
                .to_owned(),
    })
}

/// The path of `file` from the directory of `beside`, with `/`.
fn from_beside(beside: &Path, file: &Path) -> io::Result<String> {
    let directory = beside.parent().unwrap_or(Path::new(""));
    let path = file.strip_prefix(directory).map_err(io::Error::other)?;
    let parts = path.components();
    let parts = parts.filter(|part| !matches!(part, Component::CurDir));
    let parts = parts.map(|part| part.as_os_str().to_str());
    let parts: Option<Vec<&str>> = parts.collect();
    let parts = parts.ok_or_else(|| {
        io::Error::other(format!("the name of {} is not Unicode", file.display()))
    })?;
    Ok(parts.join("/"))
}

/// The text of the file `path`, of a level; none if it is not there.
pub(crate) fn text_of(path: &Path) -> Result<Option<String>, EditError> {
    text_within(path, MAX_FILE)
}

/// The text of the file `path`, `most` bytes at most; none if it is not there.
fn text_within(path: &Path, most: u64) -> Result<Option<String>, EditError> {
    match slime_files::read_text(path, most) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(EditError::Io {
            path: path.to_owned(),
            error,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level whose lamp goes from its own file to the north's while a gate comes back, which no
    /// order of writes does safely, whose east is made and whose west is withdrawn, each with its
    /// metadata; its texts have what a notation must escape.
    struct Level {
        directory: PathBuf,
        changes: Vec<Change>,
    }

    impl Level {
        fn new(test: &str) -> Self {
            let directory =
                std::env::temp_dir().join(format!("slime-saving-{test}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(directory.join("parts")).expect("a directory of the test's own");
            let text = |text: &str| Some(text.to_owned());
            let changes = [
                (
                    "yard.scene",
                    text("# é \"yard\"\nlamp\r\n"),
                    text("gate\n\\\n"),
                ),
                ("parts/north.scene", text("gate\n"), text("lamp\n")),
                ("east.scene.meta", None, text("id\n")),
                ("east.scene", None, text("")),
                ("west.scene", text("bench\n"), None),
                ("west.scene.meta", text("id\n"), None),
            ];
            let changes = changes.map(|(name, before, after)| Change {
                file: directory.join(name),
                before,
                after,
            });
            let level = Self {
                directory,
                changes: changes.to_vec(),
            };
            for Change { file, before, .. } in &level.changes {
                if let Some(before) = before {
                    fs::write(file, before).expect("written");
                }
            }
            level
        }

        fn file(&self) -> PathBuf {
            self.directory.join("yard.scene")
        }

        fn record(&self) -> PathBuf {
            self.directory.join("yard.scene.writing")
        }

        /// Whether the files hold every text from before the save, and every one from after it.
        fn held(&self) -> (bool, bool) {
            let hold = |text: fn(&Change) -> &Option<String>| {
                let mut changes = self.changes.iter();
                changes.all(|each| text_of(&each.file).expect("readable") == *text(each))
            };
            (hold(|each| &each.before), hold(|each| &each.after))
        }
    }

    impl Drop for Level {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.directory);
        }
    }

    /// A guard that lets `count` operations happen and refuses every one after them, as a program
    /// stopped does nothing more.
    fn stopped_after(mut count: usize) -> impl FnMut(Operation<'_>) -> io::Result<()> {
        move |_| match count {
            0 => Err(io::Error::other("stopped")),
            _ => {
                count -= 1;
                Ok(())
            }
        }
    }

    #[test]
    fn a_save_stopped_at_any_operation_is_none_or_whole_at_the_next_start() {
        let (mut old, mut new) = (0, 0);
        // The record, six files, and the record again.
        for stop in 0..=8 {
            let level = Level::new("stopped");
            let saved = save(&level.file(), &level.changes, &mut stopped_after(stop));
            assert_eq!(level.record().exists(), (1..8).contains(&stop), "{stop}");
            match &saved {
                Err(EditError::Io { path, .. }) => assert_eq!(*path, level.record(), "{stop}"),
                saved => {
                    let waiting = saved.as_ref().expect("saved").waiting.len();
                    // The files left, or the record alone.
                    let left = if stop == 7 {
                        1
                    } else {
                        7usize.saturating_sub(stop)
                    };
                    assert_eq!(waiting, left, "{stop}");
                }
            }
            // The next start, itself stopped at each of its operations before one ends.
            for again in 0..8 {
                let _ = finish(&level.file(), &mut stopped_after(again));
            }
            let ended = finish(&level.file(), &mut free).expect("finished");
            assert_eq!(ended, Finished::default(), "nothing left to do");
            match level.held() {
                (true, false) => old += 1,
                (false, true) => new += 1,
                other => panic!("stopped after {stop} operations, a mix: {other:?}"),
            }
            assert!(!level.record().exists());
        }
        assert_eq!((old, new), (1, 8), "the record's writing alone decides");
    }

    #[test]
    fn a_file_refused_alone_waits_and_the_others_are_written() {
        for refused in 0..6 {
            let level = Level::new("refused");
            let kept = level.changes[refused].file.clone();
            let mut guard = |operation: Operation<'_>| match operation {
                Operation::Write(file) | Operation::Withdraw(file) if file == kept => {
                    Err(io::Error::other("in use"))
                }
                _ => Ok(()),
            };
            let saved = save(&level.file(), &level.changes, &mut guard).expect("saved");
            // The first of a scene file and its metadata file keeps the second waiting.
            let waiting: Vec<PathBuf> = match refused {
                2 | 4 => vec![kept, level.changes[refused + 1].file.clone()],
                _ => vec![kept],
            };
            let said = waiting.iter().map(|file| (file.clone(), "in use".into()));
            assert_eq!(saved.waiting, said.collect::<Vec<_>>());
            assert_eq!(saved.changed.len(), 6 - waiting.len());
            let ended = finish(&level.file(), &mut free).expect("finished");
            assert_eq!(ended.changed, waiting);
            assert_eq!(level.held(), (false, true));
        }
    }

    #[test]
    fn any_of_the_changes_that_a_power_cut_kept_are_finished() {
        for kept in 0_u32..1 << 6 {
            let level = Level::new("cut");
            save(&level.file(), &level.changes, &mut stopped_after(1)).expect("the record alone");
            for (index, Change { file, after, .. }) in level.changes.iter().enumerate() {
                match after {
                    _ if kept & 1 << index == 0 => {}
                    Some(after) => fs::write(file, after).expect("written"),
                    None => fs::remove_file(file).expect("removed"),
                }
            }
            finish(&level.file(), &mut free).expect("finished");
            assert_eq!(level.held(), (false, true), "{kept:06b}");
        }
    }

    #[test]
    fn a_file_withdrawn_is_kept_aside_and_one_changed_since_stays() {
        let level = Level::new("withdrawn");
        save(&level.file(), &level.changes, &mut free).expect("saved");
        let aside = level.directory.join("west.scene.withdrawn");
        assert_eq!(fs::read_to_string(aside).expect("kept"), "bench\n");

        let level = Level::new("changed-since");
        save(&level.file(), &level.changes, &mut stopped_after(1)).expect("the record alone");
        let west = level.directory.join("west.scene");
        fs::write(&west, "another's\n").expect("written");
        finish(&level.file(), &mut free).expect("finished");
        assert_eq!(fs::read_to_string(west).expect("kept"), "another's\n");
        let metadata = level.directory.join("west.scene.meta");
        assert_eq!(fs::read_to_string(metadata).expect("with it"), "id\n");
        assert!(!level.record().exists());
    }

    #[test]
    fn a_folder_moved_is_finished_and_a_file_changed_since_stops_it_untouched() {
        let level = Level::new("moved");
        save(&level.file(), &level.changes, &mut stopped_after(2)).expect("the record and a file");
        let moved = level.directory.with_extension("elsewhere");
        let _ = fs::remove_dir_all(&moved);
        fs::rename(&level.directory, &moved).expect("moved");
        let there = Level {
            changes: level
                .changes
                .iter()
                .map(|each| Change {
                    file: moved.join(each.file.strip_prefix(&level.directory).expect("within")),
                    ..each.clone()
                })
                .collect(),
            directory: moved,
        };
        let north = there.directory.join("parts/north.scene");
        fs::write(&north, "another's\n").expect("changed since");
        let error = finish(&there.file(), &mut free).expect_err("refused");
        let said = error.to_string();
        assert!(
            said.contains("north.scene") && said.contains("yard.scene.writing"),
            "{said}"
        );
        assert!(there.record().exists());
        assert!(
            !there.directory.join("east.scene").exists(),
            "nothing touched"
        );
        fs::write(&north, "gate\n").expect("put back");
        finish(&there.file(), &mut free).expect("finished");
        assert_eq!(there.held(), (false, true));
    }

    #[test]
    fn a_record_that_cannot_be_followed_is_refused_and_left() {
        let level = Level::new("wrong");
        let file = |path: &str| {
            format!("version = 1\nfiles = 1\n# file\npath = {path:?}\n# after\ntext = \"text\"\n")
        };
        for (text, why) in [
            (String::new(), "does not read"),
            ("not a record".to_owned(), "does not read"),
            (
                "version = 3\nmore = []\n".to_owned(),
                "version 3, later than 2",
            ),
            ("version = 0\nfiles = 0\n".to_owned(), "does not read"),
            ("version = 1\nmore = []\n".to_owned(), "does not read"),
            ("version = 1\nfiles = 1\n".to_owned(), "0 files of 1"),
            (
                "version = 1\nfiles = 0\n# after\ntext = \"\"\n".to_owned(),
                "`# after` is not an entry there",
            ),
            (file("/etc/yard.scene"), "not a file of a level"),
            (file("../.profile"), "not a file of a level"),
            (file("yard.toml"), "not a file of a level"),
            (file("../yard.scene"), "not a file of a level"),
            (file("parts/../../yard.scene"), "not a file of a level"),
        ] {
            fs::write(level.record(), &text).expect("written");
            let error = finish(&level.file(), &mut free).expect_err("refused");
            assert!(error.to_string().contains(why), "{text}: {error}");
            assert_eq!(fs::read_to_string(level.record()).expect("left"), text);
        }
        assert_eq!(level.held(), (true, false));
    }

    /// A text of nothing but quotes and line breaks, each escaped in the record, as long as a file of a
    /// level may be, and one with letters of several bytes where it is cut.
    #[test]
    fn a_save_of_the_longest_files_is_made() {
        let level = Level::new("longest");
        let longest = "\"\n".repeat(slime_serialize::MAX_SIZE / 2);
        let letters = format!("a{}", "é".repeat(PIECE));
        let changes: Vec<Change> = [("yard.scene", longest), ("parts/north.scene", letters)]
            .map(|(file, after)| {
                let file = level.directory.join(file);
                let before = fs::read_to_string(&file).expect("there");
                Change {
                    file,
                    before: Some(before),
                    after: Some(after),
                }
            })
            .to_vec();
        save(&level.file(), &changes, &mut stopped_after(1)).expect("the record alone");
        let ended = finish(&level.file(), &mut free).expect("finished");
        assert_eq!((ended.changed.len(), ended.waiting.len()), (2, 0));
        for Change { file, after, .. } in &changes {
            assert!(text_of(file).expect("read") == *after, "{}", file.display());
        }
    }

    /// What the editor wrote before texts were cut.
    #[test]
    fn a_record_of_version_1_is_finished() {
        let level = Level::new("version-1");
        let yard = fs::read_to_string(level.file()).expect("there");
        let record = format!(
            "version = 1\nfiles = 2\n# file\npath = \"yard.scene\"\n# before\ntext = {yard:?}\n\
             # after\ntext = \"after\\n\"\n# file\npath = \"new.scene\"\n# after\ntext = \"\"\n"
        );
        fs::write(level.record(), record).expect("written");
        finish(&level.file(), &mut free).expect("finished");
        assert_eq!(fs::read_to_string(level.file()).expect("there"), "after\n");
        let new = level.directory.join("new.scene");
        assert_eq!(fs::read_to_string(new).expect("made"), "");
        assert!(!level.record().exists());
    }

    /// The files of a level that each pass half of what a document holds: one record of one document
    /// would refuse them.
    #[test]
    fn a_save_of_large_files_is_made() {
        let level = Level::new("large");
        let entities = |name: &str| -> String {
            let one = |index: usize| format!("[entities.\"{name} {index}\"]\nx = {{ y = 1 }}\n");
            (0..60_000).map(one).collect()
        };
        let changes: Vec<Change> = ["yard.scene", "parts/north.scene"]
            .map(|file| {
                let file = level.directory.join(file);
                let before = entities("before");
                fs::write(&file, &before).expect("written");
                Change {
                    file,
                    before: Some(before),
                    after: Some(entities("after")),
                }
            })
            .to_vec();
        save(&level.file(), &changes, &mut stopped_after(1)).expect("the record alone");
        let ended = finish(&level.file(), &mut free).expect("finished");
        assert_eq!((ended.changed.len(), ended.waiting.len()), (2, 0));
        assert_eq!(text_of(&changes[1].file).expect("read"), changes[1].after);
    }

    /// Once the record is there, the save is made: another program that changes a file just then, or
    /// a file that cannot be read, makes it wait.
    #[test]
    fn a_save_whose_end_is_stopped_after_its_record_is_made_and_waits() {
        for unreadable in [false, true] {
            let level = Level::new("after-the-record");
            let north = level.directory.join("parts/north.scene");
            let mut guard = |operation: Operation<'_>| {
                if let Operation::Record(_) = operation {
                    let bytes: &[u8] = if unreadable { &[0xff] } else { b"another's\n" };
                    fs::write(&north, bytes).expect("written");
                }
                Ok(())
            };
            let saved = save(&level.file(), &level.changes, &mut guard).expect("made");
            assert_eq!(saved.changed, [] as [PathBuf; 0]);
            assert_eq!(saved.waiting.len(), 1);
            assert!(saved.waiting[0].1.contains("north.scene"), "{saved:?}");
            fs::write(&north, "gate\n").expect("put back");
            finish(&level.file(), &mut free).expect("finished");
            assert_eq!(level.held(), (false, true));
        }
    }

    /// Another program writes a file while the save writes the one before it.
    #[test]
    fn a_file_changed_during_the_save_is_not_written_over() {
        let level = Level::new("meanwhile");
        let north = level.directory.join("parts/north.scene");
        let mut guard = |operation: Operation<'_>| {
            if operation == Operation::Write(&level.file()) {
                fs::write(&north, "another's\n").expect("written");
            }
            Ok(())
        };
        let saved = save(&level.file(), &level.changes, &mut guard).expect("made");
        assert_eq!(saved.waiting.len(), 1, "{saved:?}");
        assert_eq!(saved.waiting[0].0, north);
        assert_eq!(fs::read_to_string(&north).expect("read"), "another's\n");
    }

    /// Another program writes the only file of a save once the caller looked at it, as while the
    /// journal is forced to the disk.
    #[test]
    fn the_only_file_of_a_save_changed_meanwhile_is_not_written_over() {
        let level = Level::new("alone-meanwhile");
        let own = level.file();
        let mut guard = |_: Operation<'_>| fs::write(&own, "another's\n");
        let error = save(&own, &level.changes[..1], &mut guard).expect_err("refused");
        assert!(
            matches!(&error, EditError::Changed(file) if *file == own),
            "{error}"
        );
        assert_eq!(fs::read_to_string(&own).expect("read"), "another's\n");
    }

    /// Another editor of the level, with a journal of its own, ends the save while it is made.
    #[test]
    fn a_save_ended_by_another_editor_meanwhile_has_nothing_that_waits() {
        for at in 0..6 {
            let level = Level::new("two-ends");
            let mut seen = 0;
            let mut guard = |operation: Operation<'_>| {
                if !matches!(operation, Operation::Record(_)) {
                    seen += 1;
                    if seen == at + 1 {
                        finish(&level.file(), &mut free).expect("ended by the other");
                    }
                }
                Ok(())
            };
            let saved = save(&level.file(), &level.changes, &mut guard).expect("made");
            assert_eq!(saved.waiting, [], "{at}");
            assert_eq!(level.held(), (false, true), "{at}");
        }
    }

    #[test]
    fn a_file_that_a_record_cannot_name_is_refused_before_it_is_written() {
        let level = Level::new("unnamed");
        let mut changes = level.changes.clone();
        for file in [
            level.directory.join("yard.toml"),
            level.directory.join("../elsewhere.scene"),
            "/elsewhere.scene".into(),
        ] {
            changes[1].file = file;
            save(&level.file(), &changes, &mut free).expect_err("refused");
            assert!(!level.record().exists());
            assert_eq!(level.held(), (true, false));
        }
        // A level opened by its name alone, whose files are found from the directory that is open.
        let record = Path::new("yard.scene.writing");
        for file in ["parts/north.scene", "./parts/north.scene"] {
            let path = from_beside(record, Path::new(file)).expect("within");
            assert_eq!(path, "parts/north.scene");
        }
    }

    /// Given up wherever it was cut, and stopped at each of its own operations before one ends, a
    /// save leaves every file as it was; one that another program changed stays as it is.
    #[test]
    fn a_save_given_up_leaves_what_was_there_before() {
        for stop in 1..=7 {
            let level = Level::new("given-up");
            save(&level.file(), &level.changes, &mut stopped_after(stop)).expect("made");
            for again in 0..8 {
                let _ = give_up(&level.file(), &mut stopped_after(again));
            }
            give_up(&level.file(), &mut free).expect("given up");
            assert_eq!(level.held(), (true, false), "{stop}");
            assert!(!level.record().exists());
        }
        let level = Level::new("given-up-beside");
        // The level's own file and the north are written, the east made.
        save(&level.file(), &level.changes, &mut stopped_after(5)).expect("made");
        let changed = ["parts/north.scene", "east.scene"].map(|file| level.directory.join(file));
        for file in &changed {
            fs::write(file, "another's\n").expect("written");
        }
        let given_up = give_up(&level.file(), &mut free).expect("given up");
        assert_eq!(given_up.others, [changed[1].clone(), changed[0].clone()]);
        // What moved between the files is in the record, kept aside.
        let record = fs::read_to_string(given_up.record.expect("kept")).expect("read");
        assert!(record.contains("gate"), "{record}");
        for file in &changed {
            assert_eq!(fs::read_to_string(file).expect("read"), "another's\n");
        }
        assert_eq!(
            text_of(&level.file()).expect("read"),
            level.changes[0].before
        );
        // The metadata file of the one that stays stays with it.
        assert!(level.directory.join("east.scene.meta").exists());
        assert!(!level.record().exists());
    }

    /// A record comes with a folder that anyone may have made; and one that could not be read again
    /// is not written.
    #[test]
    fn a_record_too_long_is_neither_read_nor_written() {
        let level = Level::new("long");
        let record = level.record();
        let whole = record_of(&record, &level.changes, MAX_RECORD).expect("short");
        let long = whole.len() as u64;
        assert!(record_of(&record, &level.changes, long).is_ok());
        for most in [long - 1, 8] {
            let error = record_of(&record, &level.changes, most).expect_err("too long");
            assert!(error.to_string().contains("this save changes"), "{error}");
        }
        // It takes no room on the disk.
        let file = fs::File::create(&record).expect("made");
        file.set_len(MAX_RECORD + 1).expect("a size");
        let error = finish(&level.file(), &mut free).expect_err("refused");
        assert!(error.to_string().contains("holds more than"), "{error}");
        assert_eq!(level.held(), (true, false));
    }

    #[test]
    fn a_save_of_one_file_or_none_makes_no_record() {
        let level = Level::new("one");
        let mut seen = Vec::new();
        let mut guard = |operation: Operation<'_>| {
            seen.push(format!("{operation:?}"));
            Ok(())
        };
        save(&level.file(), &level.changes[..1], &mut guard).expect("saved");
        save(&level.file(), &[], &mut guard).expect("nothing to save");
        assert_eq!(seen.len(), 1, "{seen:?}");
        assert!(seen[0].starts_with("Write("), "{seen:?}");
        assert_eq!(
            fs::read_to_string(level.file()).expect("read"),
            "gate\n\\\n"
        );
    }
}
