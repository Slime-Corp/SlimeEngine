//! An editor brought back from its journal.

use std::fs;
use std::path::{Path, PathBuf};

use slime_files::HeldFile;
use slime_world::{CommandTextError, SceneLibrary, World, upgrade_scene};

use super::Editor;
use crate::error::EditError;
use crate::journal::{self, Entry, Journal, JournalFile, LastSave, Whole};
use crate::level::{self, Level, LevelFile};

/// Where a journal was cut, as a crash of the system may leave it: what follows could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalCut {
    /// The line of the journal where what could not be read starts.
    pub line: usize,
    /// The file that keeps the journal as it was, once the editor goes on with what could be read
    /// ([`Editor::resume`]).
    pub kept: Option<PathBuf>,
}

/// An editor brought back, and the journal that goes on from there.
struct Played {
    editor: Editor,
    /// The journal that was played, of whichever version, up to where it could be.
    text: String,
    /// How many things of the level its files could not hold at its last save, when the journal lacks
    /// the mark of that save.
    unmarked: Option<usize>,
}

impl Editor {
    /// An editor of the level of the scene file `file`, spawned under `key`, recovered from
    /// `journal`, a journal that an editor kept of that file ([`Editor::keep_journal`]): the level
    /// opened into `world` from the texts that the journal starts with, then each step made,
    /// undone and done again, each selection and each writing of the level played again in their
    /// order, without writing the file. What an editor that crashed had done since it started its
    /// journal comes back so, with its history, and a session of tests or of an agent is played
    /// again. It keeps no journal: [`Editor::resume`] goes on with one.
    ///
    /// A journal cut, as a crash of the system may leave it, is played up to its last entry that is
    /// whole, a step with all its commands, and [`Editor::cut`] says where. One of version 3 or
    /// before, which does not say where an entry ends, is so too, but for a last step that lost whole
    /// lines of its end: it may read as one that never had them.
    ///
    /// A level's file that holds, byte for byte, what writing the level played again gives is the
    /// level written, whose journal lost its `# written` entry: an editor that crashed between the
    /// two left it so. The level is taken as written.
    ///
    /// Each step keeps the signature that its entry gives, of an unknown author in a journal of
    /// version 1. A level of an earlier layout as the journal starts, converted since by
    /// `slime-cook upgrade`, is converted the same way before its steps are played; one that the
    /// earlier editor wrote after the journal's start reads as changed apart from the editor.
    ///
    /// # Errors
    ///
    /// [`EditError::LaterJournal`] if `journal` is of a later version than this editor reads;
    /// [`EditError::Journal`] if `journal` is not a journal, does not start with the level's entry
    /// whole, or is the journal of another key or of another file, which is there;
    /// [`EditError::Changed`] if the level's file is neither the text that the journal last wrote,
    /// or opened if it wrote none, nor what writing the level played again gives: the file changed
    /// apart from the editor; [`EditError::EarlierLayout`] if it is of an earlier layout;
    /// [`EditError::Replay`] for a whole entry that cannot be played, a step
    /// that the world refuses, an undo or a redo of a step that the history does not hold; and the
    /// errors of [`Editor::open`]. The world holds what was played then, and a program that
    /// recovers starts again from a new world.
    ///
    /// # Panics
    ///
    /// As [`Editor::apply`].
    pub fn recover(
        world: &mut World,
        scenes: SceneLibrary,
        file: &Path,
        key: &str,
        journal: &[u8],
    ) -> Result<Self, EditError> {
        Self::finish_saving(file)?;
        let journal = journal::whole(world, journal)?;
        Ok(Self::replay(world, scenes, file, key, journal)?.editor)
    }

    /// An editor recovered as [`Editor::recover`] does from the journal in `journal`, a file that
    /// this program holds, with which it goes on.
    ///
    /// Once every entry is played, the journal is written whole, or left as it was, where what it is
    /// to hold differs: of this editor's version; ended where it was cut, a copy of what it was
    /// kept beside it first, as `<journal>.cut`, or `.cut.2` and on ([`slime_files::copy_aside`]),
    /// which [`Editor::cut`] names; with the `# written` entry that a crash lost. One of an earlier
    /// version is kept beside it too, as `<journal>.version-3`. One whose level's
    /// file is no longer there is taken as that of `file`, moved or renamed since, whose texts are
    /// compared all the same, and names it from then on.
    ///
    /// What was saved does not make the journal grow from one recovery to the next: past 256 KiB of
    /// entries before the level's last save, some thousand steps, it starts anew from that save, and
    /// those steps can no longer be undone. It stays whole while a step made before the save was
    /// undone or done again since, or when the files could not hold all that the level held, or are
    /// no longer as the save left them.
    ///
    /// # Errors
    ///
    /// As [`Editor::recover`], and [`EditError::JournalFile`] if the journal cannot be read, or not
    /// be written: it is then as it was.
    ///
    /// # Panics
    ///
    /// As [`Editor::apply`].
    pub fn resume(
        world: &mut World,
        scenes: SceneLibrary,
        file: &Path,
        key: &str,
        journal: HeldFile,
    ) -> Result<Self, EditError> {
        let bytes = fs::read(journal.path()).map_err(|error| EditError::JournalFile {
            path: journal.path().to_owned(),
            error,
        })?;
        let whole = journal::whole(world, &bytes)?;
        Self::go_on(world, scenes, file, key, journal, (&bytes, whole))
    }

    /// As [`Editor::resume`], from `bytes`, what the file `held` holds, and what was read of them.
    pub(crate) fn go_on(
        world: &mut World,
        scenes: SceneLibrary,
        file: &Path,
        key: &str,
        held: HeldFile,
        (bytes, journal): (&[u8], Whole<'_>),
    ) -> Result<Self, EditError> {
        Self::finish_saving(file)?;
        let version = journal.version;
        let played = match Self::since_the_last_save(world, scenes, file, key, &journal) {
            Ok(played) => played,
            Err(scenes) => Self::replay(world, *scenes, file, key, journal)?,
        };
        let Played {
            mut editor,
            text,
            unmarked,
        } = played;
        let level = &editor.level;
        let mut text = journal::of_this_version(world, &text, level.id, &level.whole)?;
        if unmarked.is_some() {
            let mark = journal::written(world, level, unmarked, &editor.selection)?;
            text.push_str(&journal::sealed(mark));
        }
        let keep = |why: &str| {
            let kept = slime_files::copy_aside(held.path(), why, bytes);
            kept.map_err(|error| EditError::JournalFile {
                path: held.path().to_owned(),
                error,
            })
        };
        if let Some(cut) = &mut editor.cut {
            cut.kept = Some(keep("cut")?);
        } else if version < Self::JOURNAL_VERSION {
            // What its last step may lack cannot be told: it is not written over.
            let kept = keep(&format!("version-{version}"))?;
            tracing::info!(
                kept = %kept.display(),
                "the journal, of an earlier version, is kept as it was"
            );
        }
        let there = text.as_bytes() == bytes;
        editor.journal = Some(Journal::open(held, &text, there)?);
        editor.journaled.clone_from(&editor.selection);
        Ok(editor)
    }

    /// Where the journal that the editor was recovered from was cut, if it was
    /// ([`Editor::recover`]).
    pub fn cut(&self) -> Option<&JournalCut> {
        self.cut.as_ref()
    }

    /// Has the journal go on in a pipe, which takes what is written but cannot be forced to a disk: its
    /// reader, to be kept open.
    #[cfg(all(test, unix))]
    pub(crate) fn journal_into_a_pipe(&mut self) -> std::io::PipeReader {
        let journal = self.journal.take().expect("a journal kept");
        let (journal, reader) = journal.into_a_pipe();
        self.journal = Some(journal);
        reader
    }

    /// Plays `journal` again from its start.
    fn replay(
        world: &mut World,
        mut scenes: SceneLibrary,
        file: &Path,
        key: &str,
        journal: Whole<'_>,
    ) -> Result<Played, EditError> {
        let mut entries = journal.entries.into_iter();
        let files = files_of(entries.next().map(|(_, entry)| entry), key, file)?;
        let on_disk = level::read(file)?;
        level::of_this_layout(file, &on_disk)?;
        let (opened, places) = opened(key, file, files)?;
        let level = Level::open_as(world, &mut scenes, key, opened)?;
        let mut editor = Self::of(level, scenes);
        let entries: Vec<_> = entries.collect();
        // The last writing whose files the disk still holds: their own texts are taken there,
        // whatever this version of the engine would write.
        let last = entries.iter().rposition(|(_, entry)| {
            matches!(entry, Entry::Written(mark)
                if !mark.files.is_empty() && as_marked(file, &places, &mark.files))
        });
        let (mut end, mut cut) = (journal.text.len(), journal.cut);
        let count = entries.len();
        for (index, (line, entry)) in entries.into_iter().enumerate() {
            let read_there = match (&entry, last) {
                (Entry::Written(_), Some(last)) if index < last => {
                    // Written over since: nothing asks what the files held.
                    editor.written.written();
                    editor.recovered += 1;
                    continue;
                }
                (Entry::Written(_), Some(last)) => index == last,
                _ => false,
            };
            // Before entries were sealed, one cut between two lines of its last command told it by
            // that command alone.
            let may_be_cut = journal.version < Self::JOURNAL_VERSION
                && index + 1 == count
                && matches!(entry, Entry::Do { .. });
            match editor.play(world, entry, read_there) {
                Ok(()) => editor.recovered += 1,
                Err(error) if may_be_cut && is_of_a_cut(&error) => {
                    end = journal::start_of_line(journal.text, line);
                    cut = Some(line);
                }
                Err(error) => {
                    return Err(EditError::Replay {
                        line,
                        error: Box::new(error),
                    });
                }
            }
        }
        editor.history.recovered();
        editor.cut = cut.map(|line| JournalCut { line, kept: None });
        let mut unmarked = None;
        if journal.mark_cut {
            unmarked = Some(editor.level.take_as_written(world)?);
        }
        if let Some(left_out) = editor.level.meet_the_disk(world)? {
            unmarked = Some(left_out);
            tracing::info!(
                level = %file.display(),
                "the level's file holds what its journal's steps give: written before a crash lost \
                 the journal's `# written` entry"
            );
        }
        if unmarked.is_some() {
            editor.written.written();
        }
        Ok(Played {
            editor,
            text: journal.text[..end].to_owned(),
            unmarked,
        })
    }

    /// Plays what `journal` holds since the level's last save on the files that it left, when it can
    /// go on from there ([`journal::last_save`]); else gives `scenes` back, and `world` is as it was.
    fn since_the_last_save(
        world: &mut World,
        mut scenes: SceneLibrary,
        file: &Path,
        key: &str,
        journal: &Whole<'_>,
    ) -> Result<Played, Box<SceneLibrary>> {
        let level = journal.entries.first().map(|(_, entry)| entry);
        let save = level
            .filter(|level| is_of(level, key, file).is_ok())
            .and_then(|_| journal::last_save(journal));
        let Some(save) = save else {
            return Err(Box::new(scenes));
        };
        let mut fresh = world.copy();
        let Ok(level) = Level::open(&mut fresh, &mut scenes, file, key) else {
            return Err(Box::new(scenes));
        };
        let mut editor = Self::of(level, scenes);
        match editor.play_since(&mut fresh, journal, &save) {
            Ok(Some(text)) => {
                *world = fresh;
                editor.history.recovered();
                editor.cut = journal.cut.map(|line| JournalCut { line, kept: None });
                Ok(Played {
                    editor,
                    text,
                    unmarked: None,
                })
            }
            Ok(None) => Err(Box::new(editor.scenes)),
            Err(error) => {
                tracing::warn!(
                    level = %file.display(),
                    %error,
                    "what the journal holds since the last save does not play on its files: it is \
                     played from its start"
                );
                Err(Box::new(editor.scenes))
            }
        }
    }

    /// Plays what `journal` holds since `save` on the level as its files hold it, just opened, and
    /// gives the journal that starts there; nothing when the files are not as the save left them.
    fn play_since(
        &mut self,
        world: &mut World,
        journal: &Whole<'_>,
        save: &LastSave<'_>,
    ) -> Result<Option<String>, EditError> {
        let mut now: Vec<_> = self.level.fingerprints().collect();
        let mut then = save.files.to_vec();
        now.sort_unstable();
        then.sort_unstable();
        if now != then {
            return Ok(None);
        }
        let mut text = journal::start(world, &self.level)?;
        if !save.selection.is_empty() {
            text.push_str(&journal::sealed(journal::select(world, save.selection)?));
        }
        text.push_str(&journal.text[save.since..]);
        self.selection = save.selection.to_vec();
        for (_, entry) in &journal.entries[save.index + 1..] {
            self.play(world, entry.clone(), false)?;
            self.recovered += 1;
        }
        Ok(Some(text))
    }

    /// Plays `entry` of a journal again, as [`Editor::recover`] says; with `read_there`, a writing
    /// of the level after which its files hold what it wrote, whose texts are taken there.
    fn play(
        &mut self,
        world: &mut World,
        entry: Entry<'_>,
        read_there: bool,
    ) -> Result<(), EditError> {
        let held = |done: bool, what: &str| {
            done.then_some(()).ok_or_else(|| {
                EditError::Journal(format!("it {what} a step that the history does not hold"))
            })
        };
        match entry {
            Entry::Level { .. } => Err(EditError::Journal(
                "a journal holds one entry of the level, its first".to_owned(),
            )),
            Entry::Do {
                label,
                by,
                selection,
                commands,
            } => {
                self.replays = true;
                let made = self.apply_text(world, by, &label, &commands, selection);
                self.replays = false;
                made
            }
            Entry::Undo(by) => held(self.undo(world, by)?, "undoes"),
            Entry::Redo(by) => held(self.redo(world, by)?, "does again"),
            Entry::Select(selection) => {
                self.select(selection);
                Ok(())
            }
            Entry::Written(_) => {
                let left_out = self.level.take_as_written(world)?;
                if read_there {
                    self.level.read_again()?;
                }
                self.mark_written(world, left_out)
            }
        }
    }
}

/// Refuses `level`, the entry that a journal starts with, when the journal is not that of the level's
/// file `file`, spawned under `key`.
fn is_of(level: &Entry<'_>, key: &str, file: &Path) -> Result<(), EditError> {
    let Entry::Level {
        key: kept,
        file: kept_file,
        ..
    } = level
    else {
        return Err(EditError::Journal(
            "it does not start with the level's entry, `# level`".to_owned(),
        ));
    };
    if kept != key {
        return Err(EditError::Journal(format!(
            "it is the journal of the level `{kept}`, not `{key}`"
        )));
    }
    let whole = level::whole(file);
    if !journal::may_be_of(kept_file, &whole) {
        return Err(EditError::Journal(format!(
            "it is the journal of {kept_file}, not of {}",
            whole.display()
        )));
    }
    Ok(())
}

/// The files of the level that `first`, a journal's first entry, holds, once it is of `file`
/// ([`is_of`]).
fn files_of(
    first: Option<Entry<'_>>,
    key: &str,
    file: &Path,
) -> Result<Vec<JournalFile>, EditError> {
    let first = first.ok_or_else(|| EditError::Journal("it holds nothing".to_owned()))?;
    is_of(&first, key, file)?;
    match first {
        Entry::Level { files, .. } if !files.is_empty() => Ok(files),
        _ => Err(EditError::Journal(
            "it holds no file of the level, `# file`".to_owned(),
        )),
    }
}

/// Whether `error`, of a last step that no seal ends, is one that a command cut between two lines gives:
/// it does not read, or makes a step that none was ever. What is around a whole one, as a prefab gone,
/// gives the others.
fn is_of_a_cut(error: &EditError) -> bool {
    match error {
        EditError::Text { error, .. } => !matches!(**error, CommandTextError::Prefab(_)),
        EditError::Empty | EditError::OutOfLevel { .. } => true,
        _ => false,
    }
}

/// Where each file of a level is now, by the path that its journal gives it.
type Places = Vec<(String, PathBuf)>;

/// `files`, as a journal starts with them, of the level of the file `file`, spawned under `key`, each
/// where it is now; and where that is, by the path that the journal gives it.
fn opened(
    key: &str,
    file: &Path,
    files: Vec<JournalFile>,
) -> Result<(Vec<LevelFile>, Places), EditError> {
    let directory = file.parent().unwrap_or(Path::new(""));
    let mut opened = Vec::with_capacity(files.len());
    let mut places = Vec::with_capacity(files.len());
    for JournalFile {
        scene,
        path: kept_at,
        text,
    } in files
    {
        // The level was converted since the journal started: what the journal says of it is
        // converted the same way, and its steps, which name entities, are played on it.
        let text = upgrade_scene(key, &text)
            .map_err(EditError::Scene)?
            .unwrap_or(text);
        let (scene, path) = match scene {
            Some(scene) if !opened.is_empty() => {
                let there = level::within(level::directory_of(file), &kept_at);
                let there = there.then(|| directory.join(&kept_at));
                // Moved in since, as the editor asks, it is found there.
                let there = there.or_else(|| level::found_within(file, scene));
                let there = there.ok_or_else(|| {
                    EditError::Journal(format!(
                        "it holds a file of the level at {kept_at}, out of the level's directory, \
                         where the editor writes nothing: move that file, with its metadata \
                         file, into the directory"
                    ))
                })?;
                (scene, there)
            }
            _ => (
                level::id_of(level::directory_of(file), file)?,
                file.to_owned(),
            ),
        };
        places.push((kept_at, path.clone()));
        opened.push(LevelFile::new(scene, path, text));
    }
    Ok((opened, places))
}

/// Whether the files of a mark `# written`, their paths from the directory of the level `level`,
/// hold still what it says: each where `places` says that its path leads now, else in that
/// directory, out of which none is read.
fn as_marked(level: &Path, places: &[(String, PathBuf)], files: &[(String, String)]) -> bool {
    let directory = level::directory_of(level);
    files.iter().all(|(path, fingerprint)| {
        let place = places.iter().find(|(kept_at, _)| kept_at == path);
        let place = place.map(|(_, place)| place.clone());
        let place = place.or_else(|| level::within(directory, path).then(|| directory.join(path)));
        place
            .and_then(|place| slime_files::read(&place, level::MAX_FILE).ok())
            .is_some_and(|bytes| slime_cook::ids::fingerprint(&bytes) == *fingerprint)
    })
}
