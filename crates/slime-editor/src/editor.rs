//! The editor's core: a level changed through commands, grouped into steps, undone and done again,
//! and journaled (`docs/adr/0134-the-editors-core.md`).

use std::io;
use std::path::{Path, PathBuf};

use slime_assets::AssetId;
use slime_files::HeldFile;
use slime_serialize::ReadError;
use slime_world::{
    Command, CommandTextError, DocumentError, Entity, PersistentId, Renaming, SceneError,
    SceneLibrary, SetAside, World, WorldError, upgrade_scene,
};

use crate::arrange;
use crate::history::{Held, History, HistoryStep, Step};
use crate::journal::{self, Entry, Journal, JournalFile};
use crate::level::{self, Level, LevelFile};
use crate::proposal::Trial;
use crate::saving::{self, Guard};
use crate::signature::Signature;

/// The editor's core, without its interface: a level, a scene file opened into a world, changed
/// through [`Command`]s grouped into steps, each done whole or not at all, undone and done again,
/// and journaled; what is selected; and the level written back to its file
/// (`docs/adr/0109-stable-references-and-undo.md`, `docs/adr/0134-the-editors-core.md`).
///
/// The editor holds no world: it changes the one that it is given, which holds the level, and
/// which nothing else changes meanwhile, so that what it undoes is what it did. It holds the
/// library of the scenes that the level places, which reading a command that places one needs.
/// Its history holds commands by the persistent identities of their entities, which hold where
/// handles do not: undoing a deletion creates the entities again, under new handles.
///
/// A step's commands are applied in their order, each as the world is when it comes, so that a
/// command may name what a command before it created; when one is refused, those before it are
/// undone and the step is not made. Undoing a step applies, in the opposite order, the commands
/// that applying its own gave back; doing it again, those that undoing gave back. A command changes
/// only what is under the level's root: one that names an entity of another level, the root
/// itself to delete or move, or no parent, is refused.
pub struct Editor {
    level: Level,
    scenes: SceneLibrary,
    history: History,
    selection: Vec<PersistentId>,
    journal: Option<Journal>,
    /// The selection as the journal last says it, so that one made apart from a step is journaled
    /// before the next entry.
    journaled: Vec<PersistentId>,
    /// How many entries of a journal [`Editor::recover`] played.
    recovered: usize,
    /// Where the level stands against its file.
    written: Written,
    /// The gesture under way, its open step, if one is.
    gesture: Option<Gesture>,
    /// The texts of the commands that each step made, undone or done again applied since they
    /// were last taken, while they are recorded ([`Editor::record_applied`]); none for a
    /// restoration, which no text holds.
    applied: Option<Vec<Vec<Option<String>>>>,
}

/// A gesture's open step (`docs/adr/0155-the-editors-design.md`, D3): the commands that it applied
/// last, live, and the inverses that undo them, the last first.
#[derive(Debug, Default)]
struct Gesture {
    commands: Vec<Command>,
    undo: Vec<Command>,
}

/// What writing a level did ([`Editor::write`]).
#[derive(Debug, Default)]
pub struct Saved {
    /// What the files could not hold as the world holds it
    /// ([`Written::left_out`](slime_world::Written::left_out)).
    pub left_out: Vec<SetAside>,
    /// The files that changed: written, made or withdrawn.
    pub files: Vec<PathBuf>,
    /// Those of them that the system refused to write, in use by another program or without room,
    /// and why: the save is made all the same, and the next one, or the next start of the editor,
    /// writes them. No other program reads the level whole meanwhile.
    pub waiting: Vec<(PathBuf, String)>,
    /// The files of the level that another program changed since the editor read or wrote them, and
    /// that no step changed: they stay as they are, and the editor shows them as they were until
    /// the level is opened again.
    pub apart: Vec<PathBuf>,
}

/// Where a level stands against its file, in steps of the history: how far the level is from the
/// level as last written, or as opened before any writing.
#[derive(Clone, Copy, Debug, Default)]
struct Written {
    /// The steps done since the level was opened, less those undone.
    position: i64,
    /// `position` when the level was last written.
    at: i64,
    /// The lowest position at which a step was made below `at` since the level was written, which
    /// left the level as written out of the history's reach: from there, the steps to undo to the
    /// fork and those to undo from it back to `at` both differ from the file.
    fork: Option<i64>,
}

impl Written {
    fn made(&mut self) {
        if self.position < self.at {
            self.fork = Some(
                self.fork
                    .map_or(self.position, |fork| fork.min(self.position)),
            );
        }
        self.position += 1;
    }

    fn written(&mut self) {
        self.at = self.position;
        self.fork = None;
    }

    fn unwritten(self) -> usize {
        let steps = match self.fork {
            Some(fork) => (self.at - fork) + (self.position - fork).abs(),
            None => (self.position - self.at).abs(),
        };
        usize::try_from(steps).unwrap_or(usize::MAX)
    }
}

impl Editor {
    /// The version of the journal's format that this editor writes, and the last that it reads
    /// ([`Editor::keep_journal`]): a journal of a later version is refused
    /// ([`EditError::LaterJournal`]).
    pub const JOURNAL_VERSION: u64 = 3;

    /// Opens the level of the scene file `file` into `world`, its scene spawned under `key`, as the
    /// game that plays it spawns it, so that the identities that the editor gives are the game's.
    /// The file's asset ID is read from its metadata file, `<file>.meta`, as the cooker reads it,
    /// and the prefabs that the level places are resolved through `scenes`, as cooked. The parts of
    /// a level of several files (`docs/adr/0362-levels-of-several-files.md`) are opened with it,
    /// from their sources: each where the level's table of assets says, or, if it moved, where the
    /// level's directory holds the file of its ID, and never out of that directory, where a folder
    /// made by someone else could have the editor write. A save that a crash cut is ended first
    /// ([`Editor::finish_saving`]).
    ///
    /// The caller opens a level, not one of its parts, whose references to the others the editor
    /// would not find ([`Editor::level_of_part`]).
    ///
    /// # Errors
    ///
    /// [`EditError::NoPartFile`] for a part whose file is not found, [`EditError::PartOutside`] for
    /// one out of the level's directory, and [`EditError::LinkOutside`] for a metadata file that is a
    /// link out of it; the errors of [`Editor::finish_saving`]; [`EditError::Io`] if the file or its
    /// metadata file cannot be read; [`EditError::Metadata`] if the metadata file is not one;
    /// [`EditError::Scene`] if the scene cannot be resolved, as [`SceneLibrary::resolve`] says;
    /// [`EditError::Spawn`] if it cannot be spawned under `key`, as [`World::spawn_scene`] says.
    pub fn open(
        world: &mut World,
        mut scenes: SceneLibrary,
        file: &Path,
        key: &str,
    ) -> Result<Self, EditError> {
        Self::finish_saving(file)?;
        let level = Level::open(world, &mut scenes, file, key)?;
        Ok(Self::of(level, scenes))
    }

    /// Ends the save of the level `file` that a crash, or a file that the system refused to write,
    /// left under way, if there is one: its record, `<file>.writing`, holds what is left to write
    /// ([`Editor::write`]). A program that cooks the level's directory does it before, as the
    /// cooker refuses a level whose files may not be of one save.
    ///
    /// # Errors
    ///
    /// [`EditError::LevelLinked`] for a level that is a link out of its directory;
    /// [`EditError::Record`] for a record that cannot be followed, a file changed since or out of the
    /// level's directory among the reasons, nothing touched; [`EditError::Io`] for a file that
    /// cannot be read, or still not be written.
    pub fn finish_saving(file: &Path) -> Result<(), EditError> {
        level::not_led_out(file)?;
        let finished = saving::finish(file, &mut saving::free)?;
        none_waits(finished.waiting)?;
        if !finished.changed.is_empty() {
            tracing::info!(
                level = %file.display(),
                files = finished.changed.len(),
                "the editor ended a save of the level that was cut"
            );
        }
        Ok(())
    }

    /// Gives up the save of the level `file` that was left under way, if there is one and it cannot
    /// be ended ([`Editor::finish_saving`]), as when another program changed one of its files since:
    /// each file that the save wrote takes back what it held before, one that it made is set aside,
    /// `<file>.withdrawn`, and one that another program changed stays as it is. An entity that moved
    /// between that one and another may so be in both, or in none. The record is kept, as
    /// `<file>.writing.discarded`, with the text of each file before and after the save, and what to
    /// tell the person is given; nothing when no save was given up.
    ///
    /// # Errors
    ///
    /// [`EditError::Record`] for a record that does not read, or of a later version, nothing
    /// touched; [`EditError::Io`] for a file that cannot be read, or not be written, which another
    /// call does once it can.
    pub fn give_up_saving(file: &Path) -> Result<Option<String>, EditError> {
        match Self::finish_saving(file) {
            Err(EditError::Record { .. }) => {}
            // Ended, or what waits may still be written: nothing is given up.
            ended => return ended.map(|()| None),
        }
        let given_up = saving::give_up(file, &mut saving::free)?;
        none_waits(given_up.finished.waiting)?;
        let Some(record) = given_up.record else {
            return Ok(None);
        };
        let others = given_up
            .others
            .iter()
            .map(|file| file.display().to_string());
        let said = format!(
            "A save of the level that was cut is given up: its files hold what they did before it, but \
             {}, which another program changed. What moved between them may be in both, or in none: \
             {} keeps what each file held",
            others.collect::<Vec<_>>().join(", "),
            record.display()
        );
        tracing::warn!("{said}");
        Ok(Some(said))
    }

    /// The level that the scene file `file` is a part of, if a scene file names it so: one of
    /// `sources` or of the directories inside it, one of `file`'s own directory or of those inside
    /// it, or one of the directories above, looked at without those inside them. A level elsewhere
    /// is not found.
    pub fn level_of_part(sources: Option<&Path>, file: &Path) -> Option<PathBuf> {
        level::level_of_part(sources, file)
    }

    /// An editor of `level`, without a step.
    fn of(level: Level, scenes: SceneLibrary) -> Self {
        Self {
            level,
            scenes,
            history: History::default(),
            selection: Vec::new(),
            journal: None,
            journaled: Vec::new(),
            recovered: 0,
            written: Written::default(),
            gesture: None,
            applied: None,
        }
    }

    /// The key that the level's scene is spawned under, the first part of every identity that the
    /// editor gives.
    pub fn key(&self) -> &str {
        &self.level.key
    }

    /// The level's scene file, its own in a level of several.
    pub fn file(&self) -> &Path {
        &self.level.file
    }

    /// The files of the level as `world` has it, its own first, then its parts' in their order
    /// ([`World::parts`]), with those that steps added and that the next writing makes.
    pub fn files(&self, world: &World) -> Vec<PathBuf> {
        self.level.paths(world)
    }

    /// The step that adds to the level a file of its own for the part `part`, `north`, beside the
    /// level's: a [`Command::AddPart`] of a new scene, whose file the next writing makes.
    ///
    /// # Errors
    ///
    /// [`EditError::Taken`] when the disk holds a file there already; [`EditError::Refused`] as
    /// [`Editor::apply`] refuses the command.
    pub fn new_part(&self, world: &World, part: &str) -> Result<Command, EditError> {
        if part.contains('/') {
            return Err(refused_part(
                0,
                part,
                "the name of a file made beside the level holds no `/`: `north`".to_owned(),
            ));
        }
        let path = format!("{part}.scene");
        self.takes_part(world, 0, part, &path)?;
        let file = self.level.directory().join(&path);
        for file in [slime_cook::scan::metadata_path(&file), file] {
            if std::fs::symlink_metadata(&file).is_ok() {
                return Err(EditError::Taken(file));
            }
        }
        Ok(Command::AddPart {
            level: PersistentId::new([self.key()]),
            part: part.to_owned(),
            scene: slime_cook::ids::new_asset_id(),
            path,
        })
    }

    /// Refuses the command `index` of a step that adds the part `part` at `path` if the level
    /// cannot have a file there.
    fn takes_part(
        &self,
        world: &World,
        index: usize,
        part: &str,
        path: &str,
    ) -> Result<(), EditError> {
        let taken = self.level.takes_file(world, path).and_then(|()| {
            let directory = level::directory_of(&self.level.file);
            level::within(directory, path).then_some(()).ok_or_else(|| {
                format!(
                    "`{path}` goes through a link that leads out of the level's directory, or \
                     nowhere: take that link away"
                )
            })
        });
        taken.map_err(|reason| refused_part(index, part, reason))
    }

    /// Records the texts of the commands that the editor applies to the level from now on, while
    /// `on`, those of each step made, undone or done again, as they were applied, which
    /// [`Editor::take_applied`] takes: what Play sends the game that it runs
    /// (`docs/adr/0165-editing-while-playing.md`). Off, it records nothing, and forgets what it
    /// recorded.
    pub fn record_applied(&mut self, on: bool) {
        self.applied = on.then(Vec::new);
    }

    /// The texts of the commands applied to the level since the last call, while they are
    /// recorded ([`Editor::record_applied`]): for each step made, undone or done again, in their
    /// order, those of its commands, in their order; none for a restoration, which an undone
    /// deletion applies, and which no text holds.
    pub fn take_applied(&mut self) -> Vec<Vec<Option<String>>> {
        self.applied
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// Adds `sent`, the texts of what a step applied, if there are any, to what is recorded.
    fn record(&mut self, sent: Option<Vec<Option<String>>>) {
        if let (Some(applied), Some(sent)) = (&mut self.applied, sent) {
            applied.push(sent);
        }
    }

    /// The text of each of the level's scene files as writing it now would give, its comments kept,
    /// without writing them, the level's own first, each with its asset ID: what Play hands the
    /// game in place of the files (`docs/adr/0164-play.md`).
    ///
    /// # Errors
    ///
    /// [`EditError::NoLevel`] when the level's root is not alive; [`EditError::Write`] when the
    /// world cannot be written as a scene file.
    pub fn texts(&self, world: &mut World) -> Result<Vec<(AssetId, String)>, EditError> {
        self.level.texts(world)
    }

    /// The level's asset ID, which its metadata file gives: the scene that a placement of the
    /// level in itself would place, which the editor does not offer
    /// (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
    pub fn asset(&self) -> AssetId {
        self.level.id
    }

    /// The root of the level in `world`, if it is alive.
    pub fn root(&self, world: &World) -> Option<Entity> {
        world.find(&PersistentId::new([self.key()]))
    }

    /// An identity that no entity of `world` has, for an entity that the editor creates in the
    /// level, named after `name`, as [`World::new_id`] gives it: `zone/torch-0rdx`.
    pub fn new_id(&self, world: &World, name: &str) -> PersistentId {
        world.new_id(self.key(), name)
    }

    /// The library of the scenes that the level places, through which a command that places a
    /// prefab finds it ([`SceneLibrary::resolve`]).
    pub fn scenes(&mut self) -> &mut SceneLibrary {
        &mut self.scenes
    }

    /// Keeps a journal of the editor's steps in `file`, a file that this program holds
    /// ([`HeldFile`]), which starts anew: what [`Editor::recover`] plays again, to recover an editor
    /// that crashed, or a session of tests or of an agent. It starts from the level as it is, before
    /// any step, as the editor opened it or last wrote it; each entry is handed to the system as it
    /// is made, so that a crash of the editor loses none.
    ///
    /// A journal is text: its first line names its format's version, `# journal 3`
    /// ([`Editor::JOURNAL_VERSION`]); then entries, each a line that names it, then a document of
    /// the engine's notation, empty for some. The engine's writer writes no comment, so that each
    /// line that starts with `#` starts an entry. The version is a whole number from 1, alone on
    /// its line; one later than this editor's is refused whatever else the line holds, so that a
    /// later format may write more there ([`EditError::LaterJournal`]). A journal without the
    /// version's line is of version 1, as journals were written before they named it; a change of
    /// the entries comes with a new version.
    ///
    /// - `# level`, the first entry: the level's `key` and its `file`, by its whole path; then its
    ///   files, its own first, each a line `# file` and its `scene`, its asset ID, its `path` from
    ///   the level's directory and its `text`;
    /// - `# do`: a step, its `label`, its *signature*, and the `selection` after it, if it chose
    ///   one; then each of its commands, a line `# command` and the command's text
    ///   ([`Command::write`]);
    /// - `# undo` and `# redo`: the last step done undone, and the last step undone done again,
    ///   each with its signature;
    /// - `# select`: a `selection` made apart from a step ([`Editor::select`]);
    /// - `# written`: the level written back to its files ([`Editor::write`]), the paths of them
    ///   all in `files`, and the fingerprint of each text in `fingerprints`, in the same order.
    ///
    /// A signature ([`Signature`]) is who made the step, undid it or did it again, and when: `at`,
    /// in milliseconds since 1970-01-01, UTC, unless it is not known; for an agent, `session`, the
    /// number of its session in the run of the editor that wrote the entry, `agent` and
    /// `agent_version`, `client` and `client_version`, as they name themselves, and `executable`,
    /// where the system names it; then `author`, `"person"`, `"agent"` or `"unknown"`. The author
    /// is last, so that a signature that a crash cut, a number shortened, holds none: it is then
    /// read as unknown whole. Version 1 had no signature: its entries, read, are of unknown
    /// authors, and stay so in the journal that recovers it; a step that holds any key of a
    /// signature is refused there, as that version wrote none. Versions 1 and 2 are of levels of
    /// one file: the `# level` entry held its `text`, and `# written` nothing.
    ///
    /// # Errors
    ///
    /// [`EditError::Journal`] if the editor made a step since it opened the level, which a journal
    /// that starts from the level could not undo; [`EditError::JournalFile`] if the file cannot be
    /// written.
    pub fn keep_journal(&mut self, world: &World, file: HeldFile) -> Result<(), EditError> {
        if !self.history.is_empty() {
            return Err(EditError::Journal(
                "a journal starts from the level before any step, which it may undo".to_owned(),
            ));
        }
        self.journal = Some(Journal::open(file, &journal::start(world, &self.level)?)?);
        self.journaled = Vec::new();
        Ok(())
    }

    /// Applies `commands` to `world` as one step named `label`, made as `by` says, and selects
    /// `selection` after it, if it is given: the step is done whole, or not at all ([`Editor`]). A
    /// new step forgets the steps undone.
    ///
    /// # Errors
    ///
    /// [`EditError::Empty`] for a step without commands; [`EditError::OutOfLevel`] for a command
    /// that would change what is not under the level's root, [`EditError::Refused`] for one that
    /// the world refuses, or that names an entity that it does not have, and
    /// [`EditError::Restore`] for a restoration, which only undoing applies: the world is as it was
    /// then, and the step is not made; [`EditError::Text`] for a command that cannot be written as
    /// text, which the journal and the history hold, likewise; [`EditError::Io`] and
    /// [`EditError::Journal`] if the journal cannot be written, once the step is made.
    ///
    /// # Panics
    ///
    /// If a command's inverse no longer applies to undo a refused step, which only a world changed
    /// apart from the editor brings.
    pub fn apply(
        &mut self,
        world: &mut World,
        by: Signature,
        label: &str,
        commands: Vec<Command>,
        selection: Option<Vec<PersistentId>>,
    ) -> Result<(), EditError> {
        let mut commands = commands.into_iter();
        self.make(world, by, label, selection, |_, _, _| {
            commands.next().map(Ok)
        })
    }

    /// Applies the commands that `texts` write ([`Command::write`]) as [`Editor::apply`] does, each
    /// read as the world is when it comes, so that it may name what a command before it created:
    /// what a tool sends, and what a journal holds.
    ///
    /// # Errors
    ///
    /// As [`Editor::apply`], and [`EditError::Text`] for a text that is not a command, as
    /// [`Command::read`] says.
    ///
    /// # Panics
    ///
    /// As [`Editor::apply`].
    pub fn apply_text(
        &mut self,
        world: &mut World,
        by: Signature,
        label: &str,
        texts: &[&str],
        selection: Option<Vec<PersistentId>>,
    ) -> Result<(), EditError> {
        self.make(world, by, label, selection, |world, scenes, index| {
            let text = texts.get(index)?;
            Some(Command::read(text, world, scenes).map_err(|error| text_error(index, error)))
        })
    }

    /// The text that copies `roots`, entities of the level by their persistent identities, the
    /// outermost of them with what is below them: the commands that create them again, as
    /// [`World::creating_commands`] gives them, written as a step of the journal writes them, after
    /// a line `# do` that names the step `Copy` and selects `roots`, each command after a line
    /// `# command` (`docs/adr/0162-creating-copying-and-arranging.md`). Its first line names the
    /// journal's version, as a journal's does, so that an editor of another version tells a copy
    /// it cannot read. It names no author: a paste is who pastes'. [`Editor::paste`] reads it.
    ///
    /// # Errors
    ///
    /// [`EditError::Copy`] for nothing to copy, an entity of `roots` that is not alive below the
    /// level's root, or one below it without a persistent identity; [`EditError::Text`] for a
    /// command that cannot be written, as [`Command::write`] says.
    pub fn copy(&self, world: &World, roots: &[PersistentId]) -> Result<String, EditError> {
        if roots.is_empty() {
            return Err(EditError::Copy("nothing is selected".to_owned()));
        }
        let entities = roots
            .iter()
            .map(|id| match world.find(id) {
                Some(entity) if id.parts()[0] == self.level.key && id.parts().len() > 1 => {
                    Ok(entity)
                }
                _ => Err(EditError::Copy(format!(
                    "`{id}` is not an entity alive below the level's root"
                ))),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let commands = world
            .creating_commands(&entities)
            .map_err(|error| EditError::Copy(error.to_string()))?;
        let texts = commands
            .iter()
            .enumerate()
            .map(|(index, command)| {
                command
                    .write(world)
                    .map_err(|error| text_error(index, error))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(journal::version_line() + &journal::step(world, None, "Copy", Some(roots), &texts)?)
    }

    /// Pastes `text`, as [`Editor::copy`] writes it, as one step labelled `label`, made as `by`
    /// says: each entity that its commands create is created under a new identity of the level,
    /// through a [`Renaming`], so that the references inside the copy point at the copy, a parent
    /// that the level does not hold is the level's root, and what the copy selected is selected,
    /// renamed. Gives what is selected after it.
    ///
    /// # Errors
    ///
    /// [`EditError::Paste`] for text that is not one step as [`Editor::copy`] writes it, with or
    /// without its version's line, a copy of a later version among them, or whose
    /// commands change what they do not create ([`Renaming::of_commands`]); as
    /// [`Editor::apply_text`] otherwise, the level left as it was.
    ///
    /// # Panics
    ///
    /// As [`Editor::apply`].
    pub fn paste(
        &mut self,
        world: &mut World,
        by: Signature,
        label: &str,
        text: &str,
    ) -> Result<Vec<PersistentId>, EditError> {
        let not_a_copy =
            || EditError::Paste("the text is not commands that the editor copied".into());
        let entries = journal::entries(world, text).map_err(|_| not_a_copy())?;
        let [
            (
                _,
                Entry::Do {
                    selection,
                    commands,
                    ..
                },
            ),
        ] = entries.as_slice()
        else {
            return Err(not_a_copy());
        };
        let renaming = Renaming::of_commands(world, &self.level.key, commands)
            .map_err(|error| EditError::Paste(error.to_string()))?;
        let selection: Vec<PersistentId> = selection
            .iter()
            .flatten()
            .map(|id| renaming.renamed(id))
            .collect();
        self.make(
            world,
            by,
            label,
            Some(selection.clone()),
            |world, scenes, index| {
                let text = commands.get(index)?;
                Some(
                    Command::read_renamed(text, world, scenes, &renaming)
                        .map_err(|error| text_error(index, error)),
                )
            },
        )?;
        Ok(selection)
    }

    /// Applies `commands` live, as the gesture under way gives them at a frame, in place of those
    /// that it applied before, which are undone first (`docs/adr/0155-the-editors-design.md`, D3):
    /// the level shows them at once, but they are neither journaled nor in the history, until
    /// [`Editor::end_gesture`] makes them one step, or [`Editor::cancel_gesture`] undoes them.
    /// A gesture opens with its first call. While one is open, nothing else changes the level:
    /// [`Editor::apply`], [`Editor::undo`], [`Editor::redo`] and [`Editor::write`] refuse, with
    /// [`EditError::Gesture`], so that an agent's requests wait for it to end.
    ///
    /// # Errors
    ///
    /// As [`Editor::apply`] refuses a command, which leaves the level as the gesture's commands
    /// before had it.
    ///
    /// # Panics
    ///
    /// If a command's inverse no longer applies to undo what the gesture applied, which only a
    /// world changed apart from the editor brings.
    pub fn gesture(&mut self, world: &mut World, commands: Vec<Command>) -> Result<(), EditError> {
        // What the gesture applied before, undone, and what applies it again.
        let before = self.undo_gesture(world);
        match self.apply_live(world, &commands) {
            Ok(undo) => {
                self.gesture = Some(Gesture { commands, undo });
                Ok(())
            }
            Err(error) => {
                let undo = self
                    .apply_live(world, &before)
                    .expect("what a gesture applied applies again");
                self.gesture = Some(Gesture {
                    commands: before,
                    undo,
                });
                Err(error)
            }
        }
    }

    /// Whether a gesture is under way ([`Editor::gesture`]).
    pub fn in_gesture(&self) -> bool {
        self.gesture.is_some()
    }

    /// Ends the gesture under way: what it applied last becomes one step labelled `label`, made by
    /// `by` as [`Editor::apply`] makes it, journaled, what is selected kept. A gesture that applied
    /// nothing makes no step; without a gesture, nothing is done.
    ///
    /// # Errors
    ///
    /// As [`Editor::apply`]: a command refused leaves the level as it was before the gesture; a
    /// journal that cannot be written, once the step is made.
    ///
    /// # Panics
    ///
    /// As [`Editor::gesture`].
    pub fn end_gesture(
        &mut self,
        world: &mut World,
        by: Signature,
        label: &str,
    ) -> Result<(), EditError> {
        if self.gesture.is_none() {
            return Ok(());
        }
        let commands = self.undo_gesture(world);
        if commands.is_empty() {
            return Ok(());
        }
        self.apply(world, by, label, commands, None)
    }

    /// Cancels the gesture under way, as Escape does: what it applied is undone, and no step made.
    ///
    /// # Panics
    ///
    /// As [`Editor::gesture`].
    pub fn cancel_gesture(&mut self, world: &mut World) {
        self.undo_gesture(world);
    }

    /// Undoes what the gesture under way applied, which closes it, and gives its commands.
    fn undo_gesture(&mut self, world: &mut World) -> Vec<Command> {
        let Some(gesture) = self.gesture.take() else {
            return Vec::new();
        };
        for inverse in gesture.undo {
            world
                .apply(&inverse)
                .expect("what a gesture applied undoes");
        }
        gesture.commands
    }

    /// Applies `commands` as a step's are checked and applied, and gives their inverses, the last
    /// first; when one is refused, those before it are undone.
    fn apply_live(
        &mut self,
        world: &mut World,
        commands: &[Command],
    ) -> Result<Vec<Command>, EditError> {
        let mut undo = Vec::with_capacity(commands.len());
        for (index, command) in commands.iter().enumerate() {
            let applied = self.check(world, index, command).and_then(|()| {
                world.apply(command).map_err(|error| EditError::Refused {
                    index,
                    error: Box::new(error),
                })
            });
            match applied {
                Ok(inverse) => undo.push(inverse),
                Err(error) => {
                    for inverse in undo.into_iter().rev() {
                        world
                            .apply(&inverse)
                            .expect("a command's inverse applies right after it");
                    }
                    return Err(error);
                }
            }
        }
        undo.reverse();
        Ok(undo)
    }

    /// Refuses with [`EditError::Gesture`] while a gesture is under way.
    fn no_gesture(&self) -> Result<(), EditError> {
        if self.gesture.is_some() {
            return Err(EditError::Gesture);
        }
        Ok(())
    }

    /// Makes a step, signed `by`, of the commands that `next` gives, one at a time, by their
    /// indices, until it gives none.
    fn make(
        &mut self,
        world: &mut World,
        by: Signature,
        label: &str,
        selection: Option<Vec<PersistentId>>,
        mut next: impl FnMut(&World, &mut SceneLibrary, usize) -> Option<Next>,
    ) -> Result<(), EditError> {
        self.no_gesture()?;
        let mut texts = Vec::new();
        let mut undo: Vec<Held> = Vec::new();
        for index in 0.. {
            let Some(command) = next(world, &mut self.scenes, index) else {
                break;
            };
            match command.and_then(|command| self.apply_one(world, index, &command)) {
                Ok((text, inverse)) => {
                    texts.push(text);
                    undo.push(inverse);
                }
                Err(error) => {
                    undo.reverse();
                    self.run(world, undo)
                        .expect("a step's commands undo in the opposite order");
                    return Err(error);
                }
            }
        }
        if texts.is_empty() {
            return Err(EditError::Empty);
        }
        let sent = self
            .applied
            .is_some()
            .then(|| texts.iter().cloned().map(Some).collect());
        self.record(sent);
        undo.reverse();
        let before = self.selection.clone();
        if let Some(selection) = &selection {
            self.selection.clone_from(selection);
        }
        let signature = self.journal.is_some().then(|| by.clone());
        self.history.push_done(
            Step {
                label: label.to_owned(),
                made: by,
                moved: None,
                commands: undo,
                before: before.clone(),
                after: self.selection.clone(),
                recovered: false,
            },
            true,
        );
        self.written.made();
        self.journal(world, &before, || {
            journal::step(
                world,
                signature.as_ref(),
                label,
                selection.as_deref(),
                &texts,
            )
        })
    }

    /// Applies `command`, the step's `index`, to `world` once it is checked, and gives its text and
    /// what undoes it, as the history holds them; `world` is as it was when it is refused.
    fn apply_one(
        &self,
        world: &mut World,
        index: usize,
        command: &Command,
    ) -> Result<(String, Held), EditError> {
        self.check(world, index, command)?;
        let text = command
            .write(world)
            .map_err(|error| text_error(index, error))?;
        let inverse = world.apply(command).map_err(|error| EditError::Refused {
            index,
            error: Box::new(error),
        })?;
        match held(world, inverse) {
            Ok(inverse) => Ok((text, inverse)),
            Err(failed) => {
                let (inverse, error) = *failed;
                world
                    .apply(&inverse)
                    .expect("a command's inverse applies right after it");
                Err(EditError::Text {
                    index,
                    error: Box::new(error),
                })
            }
        }
    }

    /// Applies to `draft`, a copy of the level's world ([`World::copy`]), the commands that `texts`
    /// write, each checked and applied as a step's are ([`Editor::apply_text`]), and gives what
    /// they change of it: the level, the history and the journal stay as they are. When a command
    /// is refused, or passes what a proposal may change, `draft` holds those before it, and is to
    /// be dropped. `time_up` says whether the time that it may take has passed, asked before each
    /// command.
    ///
    /// # Errors
    ///
    /// As [`Editor::apply_text`] refuses a step, and [`EditError::Proposal`] past a bound.
    pub(crate) fn try_on(
        &mut self,
        draft: &mut World,
        texts: &[String],
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Trial, EditError> {
        if texts.is_empty() {
            return Err(EditError::Empty);
        }
        let mut trial = Trial::default();
        for (index, text) in texts.iter().enumerate() {
            if time_up() {
                return Err(EditError::Proposal(format!(
                    "it takes too long to check, past command {index}: propose it in parts"
                )));
            }
            let command = Command::read(text, draft, &mut self.scenes)
                .map_err(|error| text_error(index, error))?;
            let expected = trial.expects(draft, &command)?;
            let (_, inverse) = self.apply_one(draft, index, &command)?;
            trial.applied(draft, &command, &inverse, expected);
        }
        trial.ends(draft);
        Ok(trial)
    }

    /// Refuses `command`, the step's `index`, if it would change what is not under the level's
    /// root: an entity of another level, the root itself deleted or moved, or an entity put at the
    /// world's root; an entity that a placement holds, moved; and a file that the level cannot have
    /// beside its own, or one taken out of it, which undoing alone does.
    fn check(&self, world: &World, index: usize, command: &Command) -> Result<(), EditError> {
        let inside = |id: &PersistentId| id.parts()[0] == self.level.key;
        let below = |id: &PersistentId| inside(id) && id.parts().len() > 1;
        let out = |entity: &PersistentId| {
            Err(EditError::OutOfLevel {
                index,
                entity: entity.clone(),
            })
        };
        match command {
            Command::Create { entity, parent, .. }
            | Command::Place { entity, parent, .. }
            | Command::Reparent { entity, parent, .. } => {
                if !below(entity) || !parent.as_ref().is_some_and(inside) {
                    return out(entity);
                }
                // Where a scene file cannot say that it went, and would leave it out.
                if matches!(command, Command::Reparent { .. })
                    && world
                        .find(entity)
                        .is_some_and(|moved| arrange::held(world, moved))
                {
                    return Err(EditError::Held {
                        index,
                        entity: entity.clone(),
                    });
                }
            }
            Command::Delete { entity } => {
                if !below(entity) {
                    return out(entity);
                }
            }
            Command::SetProperty { entity, .. }
            | Command::Insert { entity, .. }
            | Command::Remove { entity, .. } => {
                if !inside(entity) {
                    return out(entity);
                }
            }
            Command::AddPart {
                level, part, path, ..
            } => {
                if level.parts() != [self.level.key.as_str()] {
                    return out(level);
                }
                self.takes_part(world, index, part, path)?;
            }
            // What undoing one that adds a file gives back.
            Command::RemovePart { part, .. } => {
                return Err(EditError::Refused {
                    index,
                    error: Box::new(WorldError::Part {
                        part: part.clone(),
                        reason: "undoing the step that added it takes it out of the level"
                            .to_owned(),
                    }),
                });
            }
            Command::Restore(_) => return Err(EditError::Restore { index }),
        }
        Ok(())
    }

    /// Undoes the last step done, as `by` says, and selects what was selected before it; `false` if
    /// no step is done. The step keeps who made it, and `by` as who undid it.
    ///
    /// # Errors
    ///
    /// [`EditError::Refused`] or [`EditError::Text`] for a command that the world refuses, or that
    /// cannot be read or written, which only a change of the world made apart from the editor
    /// brings: the world is as it was then, and the step stays done. [`EditError::Io`] and
    /// [`EditError::Journal`] if the journal cannot be written, once the step is undone.
    ///
    /// # Panics
    ///
    /// If a command's inverse no longer applies to put the world back after a refusal, which only
    /// a world changed apart from the editor brings.
    pub fn undo(&mut self, world: &mut World, by: Signature) -> Result<bool, EditError> {
        self.no_gesture()?;
        let Some(step) = self.history.pop_done() else {
            return Ok(false);
        };
        let Step {
            label,
            made,
            moved,
            commands,
            before,
            after,
            recovered,
        } = step;
        let sent = self.applied.is_some().then(|| texts_of(&commands));
        match self.run(world, commands) {
            Ok(redo) => {
                self.record(sent);
                let current = std::mem::replace(&mut self.selection, before.clone());
                self.history.push_undone(Step {
                    label,
                    made,
                    moved: Some(by.clone()),
                    commands: redo,
                    before,
                    after,
                    recovered,
                });
                self.written.position -= 1;
                self.journal(world, &current, || journal::moved(world, "undo", &by))?;
                Ok(true)
            }
            Err(failed) => {
                let (commands, error) = *failed;
                self.history.push_done(
                    Step {
                        label,
                        made,
                        moved,
                        commands,
                        before,
                        after,
                        recovered,
                    },
                    false,
                );
                Err(error)
            }
        }
    }

    /// Does again the last step undone, as `by` says, and selects what was selected after it;
    /// `false` if no step is undone. The step keeps who made it, and `by` as who did it again.
    ///
    /// # Errors
    ///
    /// As [`Editor::undo`], the step staying undone.
    ///
    /// # Panics
    ///
    /// As [`Editor::undo`].
    pub fn redo(&mut self, world: &mut World, by: Signature) -> Result<bool, EditError> {
        self.no_gesture()?;
        let Some(step) = self.history.pop_undone() else {
            return Ok(false);
        };
        let Step {
            label,
            made,
            moved,
            commands,
            before,
            after,
            recovered,
        } = step;
        let sent = self.applied.is_some().then(|| texts_of(&commands));
        match self.run(world, commands) {
            Ok(undo) => {
                self.record(sent);
                let current = std::mem::replace(&mut self.selection, after.clone());
                self.history.push_done(
                    Step {
                        label,
                        made,
                        moved: Some(by.clone()),
                        commands: undo,
                        before,
                        after,
                        recovered,
                    },
                    false,
                );
                self.written.position += 1;
                self.journal(world, &current, || journal::moved(world, "redo", &by))?;
                Ok(true)
            }
            Err(failed) => {
                let (commands, error) = *failed;
                self.history.push_undone(Step {
                    label,
                    made,
                    moved,
                    commands,
                    before,
                    after,
                    recovered,
                });
                Err(error)
            }
        }
    }

    /// Applies `commands` in their order, and returns the commands that undo them, in the order in
    /// which they apply; when one is refused, undoes those applied, and returns `commands` and why.
    fn run(
        &mut self,
        world: &mut World,
        commands: Vec<Held>,
    ) -> Result<Vec<Held>, Box<(Vec<Held>, EditError)>> {
        let mut undo: Vec<Held> = Vec::with_capacity(commands.len());
        let mut failure = None;
        for (index, held_command) in commands.iter().enumerate() {
            let command = match self.command(world, held_command) {
                Ok(command) => command,
                Err(error) => {
                    failure = Some(text_error(index, error));
                    break;
                }
            };
            let inverse = match world.apply(&command) {
                Ok(inverse) => inverse,
                Err(error) => {
                    failure = Some(EditError::Refused {
                        index,
                        error: Box::new(error),
                    });
                    break;
                }
            };
            // Written as the world is right after its command: the identities that it names alive.
            match held(world, inverse) {
                Ok(inverse) => undo.push(inverse),
                Err(failed) => {
                    let (inverse, error) = *failed;
                    world
                        .apply(&inverse)
                        .expect("a command's inverse applies right after it");
                    failure = Some(EditError::Text {
                        index,
                        error: Box::new(error),
                    });
                    break;
                }
            }
        }
        let Some(error) = failure else {
            undo.reverse();
            return Ok(undo);
        };
        for inverse in undo.iter().rev() {
            let inverse = self
                .command(world, inverse)
                .expect("an inverse written as the world was reads back");
            world
                .apply(&inverse)
                .expect("a command's inverse applies in the opposite order");
        }
        Err(Box::new((commands, error)))
    }

    /// The command that `held` holds, read as `world` is now.
    fn command(&mut self, world: &World, held: &Held) -> Result<Command, CommandTextError> {
        match held {
            Held::Text(text) => Command::read(text, world, &mut self.scenes),
            Held::Restore(deleted) => Ok(Command::Restore(deleted.clone())),
        }
    }

    /// Adds the entries that `entries` makes to the journal, if the editor keeps one, after the
    /// selection `before` the entries, if the journal does not say it yet.
    fn journal(
        &mut self,
        world: &World,
        before: &[PersistentId],
        entries: impl FnOnce() -> Result<String, EditError>,
    ) -> Result<(), EditError> {
        let Some(kept) = &mut self.journal else {
            return Ok(());
        };
        let mut text = String::new();
        if before != self.journaled {
            text = journal::select(world, before)?;
        }
        text.push_str(&entries()?);
        kept.add(&text)?;
        self.journaled.clone_from(&self.selection);
        Ok(())
    }

    /// Selects `selection`, the entities by their persistent identities: not a step, but what a
    /// step undone or done again selects again ([`Editor::undo`], [`Editor::redo`]). The journal
    /// says it before its next entry.
    pub fn select(&mut self, selection: Vec<PersistentId>) {
        self.selection = selection;
    }

    /// What is selected, by persistent identity, in the order given.
    pub fn selection(&self) -> &[PersistentId] {
        &self.selection
    }

    /// How many steps the level's file does not hold: those done since it was last written, or
    /// opened, and those undone below it; once a step is made after undoing below it, both those
    /// undone to the fork and those done since. A step undone and done again counts none.
    pub fn unwritten(&self) -> usize {
        self.written.unwritten()
    }

    /// The journal that the editor keeps, if it keeps one ([`Editor::keep_journal`]).
    pub(crate) fn kept_journal(&self) -> Option<&Journal> {
        self.journal.as_ref()
    }

    /// How many entries of a journal the editor played again as it was recovered
    /// ([`Editor::recover`]); 0 for an editor opened from its level's file.
    pub fn recovered(&self) -> usize {
        self.recovered
    }

    /// The steps done, the oldest first, each with who made it: what [`Editor::undo`] undoes, from
    /// the last.
    pub fn done(&self) -> impl ExactSizeIterator<Item = HistoryStep<'_>> {
        self.history.done()
    }

    /// The steps undone, the next that [`Editor::redo`] does again first, each with who made it and
    /// who undid it.
    pub fn undone(&self) -> impl ExactSizeIterator<Item = HistoryStep<'_>> {
        self.history.undone()
    }

    /// Sets the bytes of memory that the history takes at most,
    /// [`HISTORY_BUDGET`](crate::HISTORY_BUDGET) unless set, and forgets the steps that go past it,
    /// as `HISTORY_BUDGET` says.
    pub fn set_history_budget(&mut self, bytes: usize) {
        self.history.set_budget(bytes);
    }

    /// Writes the level back to its scene files from `world`, as [`World::write_scene`] writes
    /// them, with the comments of each as the editor opened or last wrote it, which go back before
    /// what they preceded, an entity's with it to the file where it went
    /// ([`slime_serialize::keep_comments_among`]). In a level of several files, those alone are
    /// written whose entities changed. The history stays: a step undone after the level is written
    /// changes the level since.
    ///
    /// The journal is forced to the disk first, so that no file holds a step that it lost. The
    /// files are written all or none, whenever the program or the machine stops: one alone
    /// through a file beside it that is renamed ([`slime_files::write_if`]); several through a record
    /// of the save beside the level, `<level>.writing`, written so and removed once each file is
    /// (`docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`). A file
    /// that cannot be written once the record is there waits ([`Saved::waiting`]), and
    /// the next writing, or opening the level again ([`Editor::finish_saving`]), writes it first. A
    /// part that a step added is made with its metadata file; one taken out by undoing that step is
    /// set aside, `<file>.withdrawn`, with it, never deleted.
    ///
    /// # Errors
    ///
    /// [`EditError::NoLevel`] if the level's root is not alive in `world`; [`EditError::Write`] if
    /// the scene cannot be written; [`EditError::TooLarge`] if a file would pass what is read of one;
    /// [`EditError::Changed`] if a file to write is not the text that
    /// the editor read or last wrote, which another program changed since: the editor does not
    /// write over it; [`EditError::Disagrees`] if another file changed so that the level would not
    /// read with it; [`EditError::Unnamed`] if the level's own file changed so that it names one to
    /// write no more; [`EditError::Taken`] if another file is where one is to be made; the errors of
    /// [`Editor::finish_saving`], for a save before that waits; [`EditError::Io`] if a file, or the
    /// record, cannot be read or written; [`EditError::JournalFile`] if the journal cannot be
    /// forced to the disk before the save, or lacks a step that it could not take: with any of
    /// these, no file of this save is written.
    /// [`EditError::Journal`] if the journal cannot be written, once the level is.
    pub fn write(&mut self, world: &mut World) -> Result<Saved, EditError> {
        self.write_guarded(world, &mut saving::free)
    }

    /// [`Editor::write`], each of its operations on the disk let happen by `guard`.
    pub(crate) fn write_guarded(
        &mut self,
        world: &mut World,
        guard: Guard<'_>,
    ) -> Result<Saved, EditError> {
        self.no_gesture()?;
        let journal = self.journal.as_ref();
        let ready = || journal.map_or(Ok(()), Journal::sync);
        let saved = self.level.write(world, &mut self.scenes, ready, guard)?;
        self.mark_written(world)?;
        Ok(saved)
    }

    /// Takes the level as written, its files as the level says them, and journals it.
    fn mark_written(&mut self, world: &World) -> Result<(), EditError> {
        self.written.written();
        let selection = self.selection.clone();
        let mark = match &self.journal {
            Some(_) => journal::written(world, &self.level)?,
            None => String::new(),
        };
        self.journal(world, &selection, || Ok(mark))
    }

    /// An editor of the level of the scene file `file`, spawned under `key`, recovered from
    /// `journal`, a journal that an editor kept of that file ([`Editor::keep_journal`]): the level
    /// opened into `world` from the text that the journal's first entry holds, then each step made,
    /// undone and done again, each selection and each writing of the level played again in their
    /// order, without writing the file. What an editor that crashed had done since it started its
    /// journal comes back so, with its history, and a session of tests or of an agent is played
    /// again. With `keep`, a file that this program holds, the editor goes on with the journal
    /// there once every entry is played: `journal` is written there whole first, unless the file
    /// holds it already, as the journal's own file does, ended by a line's end if a crash cut it.
    ///
    /// A level's file that holds, byte for byte, what writing the level played again gives is the
    /// level written, whose journal lost its `# written` entry: an editor that crashed between the
    /// two left it so. The level is taken as written, and the entry is added to the journal that
    /// the editor goes on with, written whole with it.
    ///
    /// Each step keeps the signature that its entry gives, of an unknown author in a journal of
    /// version 1. A level of an earlier layout as the journal starts, converted since by
    /// `slime-cook upgrade`, is converted the same way before its steps are played; one that the
    /// earlier editor wrote after the journal's start reads as changed apart from the editor.
    ///
    /// The journal that the editor goes on with is of this editor's version: one of
    /// version 1 is written there whole under its new version's line, its entries as they were, or
    /// left as it was when that cannot be done. One whose level's file is no longer there is taken as
    /// that of `file`, moved or renamed since, whose texts are compared all the same, and names it
    /// from then on.
    ///
    /// # Errors
    ///
    /// [`EditError::LaterJournal`] if `journal` is of a later version than this editor reads;
    /// [`EditError::Journal`] if `journal` is not a journal, does not start with the level's entry,
    /// or is the journal of another key or of another file, which is there; [`EditError::JournalFile`] if `keep`
    /// cannot be written, every entry played;
    /// [`EditError::Changed`] if the level's file is neither the text that the journal last wrote,
    /// or opened if it wrote none, nor what writing the level played again gives: the file changed
    /// apart from the editor; [`EditError::EarlierLayout`] if it is of an earlier layout;
    /// [`EditError::Replay`] for an entry that cannot be played, a step
    /// that the world refuses, an undo or a redo of a step that the history does not hold; and the
    /// errors of [`Editor::open`]. The world holds what was played then, and a program that
    /// recovers starts again from a new world; `keep` is not written to then, nor when it cannot
    /// be written whole.
    ///
    /// # Panics
    ///
    /// As [`Editor::apply`].
    pub fn recover(
        world: &mut World,
        mut scenes: SceneLibrary,
        file: &Path,
        key: &str,
        journal: &str,
        keep: Option<HeldFile>,
    ) -> Result<Self, EditError> {
        Self::finish_saving(file)?;
        let mut entries = journal::entries(world, journal)?.into_iter();
        let Some((
            _,
            Entry::Level {
                key: kept,
                file: kept_file,
                files,
            },
        )) = entries.next()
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
        if !journal::may_be_of(&kept_file, &whole) {
            return Err(EditError::Journal(format!(
                "it is the journal of {kept_file}, not of {}",
                whole.display()
            )));
        }
        let on_disk = level::read(file)?;
        level::of_this_layout(file, &on_disk)?;
        let directory = file.parent().unwrap_or(Path::new(""));
        let mut opened = Vec::with_capacity(files.len());
        // Where each file is now, by the path that the journal gives it.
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
        if opened.is_empty() {
            return Err(EditError::Journal(
                "it holds no file of the level, `# file`".to_owned(),
            ));
        }
        let level = Level::open_as(world, &mut scenes, key, opened)?;
        let mut editor = Self::of(level, scenes);
        let entries: Vec<_> = entries.collect();
        // The last writing whose files the disk still holds: their own texts are taken there,
        // whatever this version of the engine would write.
        let last = entries.iter().rposition(|(_, entry)| {
            matches!(entry, Entry::Written(files) if !files.is_empty() && as_marked(file, &places, files))
        });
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
            editor
                .play(world, entry, read_there)
                .map_err(|error| EditError::Replay {
                    line,
                    error: Box::new(error),
                })?;
            editor.recovered += 1;
        }
        editor.history.recovered();
        let mark_lost = editor.level.meet_the_disk(world)?;
        if mark_lost {
            editor.written.written();
            tracing::info!(
                level = %file.display(),
                "the level's file holds what its journal's steps give: written before a crash lost \
                 the journal's `# written` entry"
            );
        }
        if let Some(keep) = keep {
            // Written whole: the journal, ended by a line's end that a crash of the system may
            // have cut, then the mark lost, so that what follows starts on a line of its own.
            let mut kept = journal::of_this_version(world, journal, editor.level.id, &whole)?;
            if !kept.is_empty() && !kept.ends_with('\n') {
                kept.push('\n');
            }
            let mark_cut = journal::without_a_mark_cut(world, &kept)?;
            if let Some(whole) = mark_cut {
                kept.truncate(whole);
            }
            if mark_lost || mark_cut.is_some() {
                kept.push_str(&journal::written(world, &editor.level)?);
            }
            editor.journal = Some(Journal::open(keep, &kept)?);
            editor.journaled.clone_from(&editor.selection);
        }
        Ok(editor)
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
            } => self.apply_text(world, by, &label, &commands, selection),
            Entry::Undo(by) => held(self.undo(world, by)?, "undoes"),
            Entry::Redo(by) => held(self.redo(world, by)?, "does again"),
            Entry::Select(selection) => {
                self.select(selection);
                Ok(())
            }
            Entry::Written(_) => {
                self.level.take_as_written(world)?;
                if read_there {
                    self.level.read_again()?;
                }
                self.mark_written(world)
            }
        }
    }
}

/// The error of a file of a save that waits, if one does.
fn none_waits(waiting: Vec<(PathBuf, String)>) -> Result<(), EditError> {
    match waiting.into_iter().next() {
        Some((path, why)) => Err(EditError::Io {
            path,
            error: io::Error::other(why),
        }),
        None => Ok(()),
    }
}

/// The error of the command `index` of a step, which adds the part `part` that the level cannot
/// have, `reason`.
fn refused_part(index: usize, part: &str, reason: String) -> EditError {
    EditError::Refused {
        index,
        error: Box::new(WorldError::Part {
            part: part.to_owned(),
            reason,
        }),
    }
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
            .and_then(|place| std::fs::read(place).ok())
            .is_some_and(|bytes| slime_cook::ids::fingerprint(&bytes) == *fingerprint)
    })
}

/// The next command of a step, or why it cannot be had.
type Next = Result<Command, EditError>;

/// `inverse` as the history holds it: as text, written as the world is now, or, for a restoration,
/// as it is. The inverse is given back with the error when it cannot be written.
fn held(world: &World, inverse: Command) -> Result<Held, Box<(Command, CommandTextError)>> {
    match inverse {
        Command::Restore(deleted) => Ok(Held::Restore(deleted)),
        inverse => match inverse.write(world) {
            Ok(text) => Ok(Held::Text(text)),
            Err(error) => Err(Box::new((inverse, error))),
        },
    }
}

/// The texts of `commands`, a step's as the history holds them: none for a restoration.
fn texts_of(commands: &[Held]) -> Vec<Option<String>> {
    commands
        .iter()
        .map(|held| match held {
            Held::Text(text) => Some(text.clone()),
            Held::Restore(_) => None,
        })
        .collect()
}

/// The error of the command `index` of a step whose text cannot be read or written: a refusal, for
/// an entity or a component that the world does not have, as applying the command would say.
fn text_error(index: usize, error: CommandTextError) -> EditError {
    match error {
        CommandTextError::World(error) => EditError::Refused {
            index,
            error: Box::new(error),
        },
        error => EditError::Text {
            index,
            error: Box::new(error),
        },
    }
}

/// Why the editor cannot open or write its level, make, undo or do again a step, or keep or play
/// its journal.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EditError {
    /// A file cannot be read or written.
    #[error("{}: {error}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        error: io::Error,
    },
    /// The level's metadata file is not one.
    #[error("{}: {error}", path.display())]
    Metadata {
        /// The metadata file.
        path: PathBuf,
        /// What is wrong in it.
        #[source]
        error: ReadError,
    },
    /// The level's scene cannot be resolved.
    #[error("the level cannot be resolved: {0}")]
    Scene(#[source] SceneError),
    /// The level's scene cannot be spawned.
    #[error("the level cannot be spawned: {0}")]
    Spawn(#[source] Box<WorldError>),
    /// The level cannot be written as a scene file.
    #[error("the level cannot be written: {0}")]
    Write(#[source] DocumentError),
    /// A file of the level would be larger than what is read of one, its comments included: written,
    /// it could not be opened again.
    #[error(
        "{} would not be opened again, and is left as it was: {error}. Take entities or comments \
         out of it, or move entities to another file of the level",
        path.display()
    )]
    TooLarge {
        /// The file.
        path: PathBuf,
        /// The limit that it passes.
        #[source]
        error: ReadError,
    },
    /// The level's file is not the text that the editor read or last wrote: another program
    /// changed it since, and the editor does not write over it.
    #[error(
        "{} changed apart from the editor since it read or wrote it: it is not written over",
        .0.display()
    )]
    Changed(PathBuf),
    /// The level's file is of an earlier layout, which writing the level would convert.
    #[error(
        "{} is a level of an earlier version of the engine, and is left as it is: `slime-cook upgrade \
         <directory>` converts it, and keeps a copy of it beside it; then open it again",
        .0.display()
    )]
    EarlierLayout(PathBuf),
    /// The scene file is a part of a level, which is opened whole.
    #[error(
        "{} is a part of the level {}: open the level, whose files the editor opens together",
        part.display(),
        level.display()
    )]
    PartAlone {
        /// The file.
        part: PathBuf,
        /// The level's own file.
        level: PathBuf,
    },
    /// The file of a part of the level is not found.
    #[error(
        "{} has the part `{part}`, whose file is not at {}, nor anywhere in the level's directory: \
         put it back with its metadata file, or take the part out of the level's file",
        level.display(),
        path.as_deref().unwrap_or("a path that the level says")
    )]
    NoPartFile {
        /// The level's own file.
        level: PathBuf,
        /// The part's ID.
        part: String,
        /// Its path from the level's directory, if the level's table of assets says it.
        path: Option<String>,
    },
    /// The file of a part of the level is out of the level's directory.
    #[error(
        "{} has the part `{part}`, whose file it says is at {path}: a level's files are in its \
         directory, or in one inside it, and no link leads out to one, as the editor writes nowhere \
         else. Move the file itself there with its metadata file",
        level.display()
    )]
    PartOutside {
        /// The level's own file.
        level: PathBuf,
        /// The part's ID.
        part: String,
        /// Its path from the level's directory, as the level's table of assets says it.
        path: String,
    },
    /// The level's own file is a link that leads out of its directory.
    #[error(
        "{} is a link to {}, out of its directory: open the level there",
        level.display(),
        to.display()
    )]
    LevelLinked {
        /// The path given.
        level: PathBuf,
        /// Where the link leads.
        to: PathBuf,
    },
    /// A metadata file of the level, or one of its files once it is open, is a link that leads out of
    /// the level's directory, or nowhere: it is not read.
    #[error(
        "{} is a link that leads out of the level's directory, or nowhere, where the editor reads \
         nothing: put the file itself there",
        .0.display()
    )]
    LinkOutside(PathBuf),
    /// A file is where the editor would make one of the level's.
    #[error("{} is there already: the editor makes no file over another", .0.display())]
    Taken(PathBuf),
    /// Another program changed a file of the level, which no longer reads with what the editor
    /// would write of the others.
    #[error(
        "{} changed apart from the editor, and the level would not read with it: {error}; nothing is \
         written",
        file.display()
    )]
    Disagrees {
        /// The file.
        file: PathBuf,
        /// Why the level would not read.
        #[source]
        error: Box<SceneError>,
    },
    /// Another program changed the level's own file, which names a file to write no more: its entities
    /// would be in no level.
    #[error(
        "{} changed apart from the editor, and names {} no more, which the steps since changed: \
         nothing is written",
        level.display(),
        file.display()
    )]
    Unnamed {
        /// The level's own file.
        level: PathBuf,
        /// The file to write.
        file: PathBuf,
    },
    /// The record of a save of the level under way cannot be followed.
    #[error("a save of the level was cut, and {} cannot end it: {reason}", record.display())]
    Record {
        /// The record.
        record: PathBuf,
        /// Why.
        reason: String,
    },
    /// The level's root is not alive in the world.
    #[error("the level's root `{0}` is not alive")]
    NoLevel(PersistentId),
    /// A step without commands.
    #[error("a step holds one command at least")]
    Empty,
    /// A gesture is under way, an open step that changes the level live: nothing else changes it
    /// until the gesture ends or is cancelled ([`Editor::gesture`]).
    #[error("a gesture is under way: it ends or is cancelled first")]
    Gesture,
    /// What an agent proposes cannot be shown to the person: why.
    #[error("the proposal is refused: {0}")]
    Proposal(String),
    /// What is to be copied cannot be ([`Editor::copy`]): why.
    #[error("it cannot be copied: {0}")]
    Copy(String),
    /// What is to be pasted is not a copy ([`Editor::paste`]): why.
    #[error("it cannot be pasted: {0}")]
    Paste(String),
    /// A command of a step would change what is not under the level's root: an entity of another
    /// level, the root itself deleted or moved, or an entity put at the world's root.
    #[error(
        "command {index}: `{entity}` is not under the level's root, or would leave it: the editor \
         changes what is under it"
    )]
    OutOfLevel {
        /// The command's index in the step, from 0.
        index: usize,
        /// The entity that the command names.
        entity: PersistentId,
    },
    /// A command of a step would move an entity that a placement holds, other than its root: a scene
    /// file holds a placement as its prefab, and cannot say that one of its entities went elsewhere.
    #[error("command {index}: `{entity}` belongs to a placement, out of which it cannot be moved")]
    Held {
        /// The command's index in the step, from 0.
        index: usize,
        /// The entity that the command names.
        entity: PersistentId,
    },
    /// A command of a step cannot be read from its text, or written as text.
    #[error("command {index}: {error}")]
    Text {
        /// The command's index in the step, from 0.
        index: usize,
        /// Why.
        #[source]
        error: Box<CommandTextError>,
    },
    /// The world refuses a command of a step, or does not have an entity or a component that it
    /// names.
    #[error("command {index}: {error}")]
    Refused {
        /// The command's index in the step, from 0.
        index: usize,
        /// Why.
        #[source]
        error: Box<WorldError>,
    },
    /// A step holds a restoration, which only undoing a deletion applies.
    #[error("command {index}: a restoration is applied by undoing the deletion that made it")]
    Restore {
        /// The command's index in the step, from 0.
        index: usize,
    },
    /// The journal cannot be read as a journal of the level, or a step cannot be added to it.
    #[error("the journal: {0}")]
    Journal(String),
    /// The file that would keep the journal cannot be written as the journal starts or goes on:
    /// nothing that it held is lost.
    #[error("the journal {} cannot be written: {error}", path.display())]
    JournalFile {
        /// The journal's file.
        path: PathBuf,
        /// Why.
        #[source]
        error: io::Error,
    },
    /// The journal is of a later version of its format than [`Editor::JOURNAL_VERSION`], the last
    /// that this editor reads: a later editor wrote it, and this one reads nothing more of it.
    #[error(
        "the journal is of its format's version {version}, later than {}, the last that this \
         editor reads",
        Editor::JOURNAL_VERSION
    )]
    LaterJournal {
        /// The journal's version.
        version: u64,
    },
    /// An entry of a journal cannot be played again ([`Editor::recover`]).
    #[error("the journal's entry at line {line}: {error}")]
    Replay {
        /// The line that names the entry, from 1.
        line: usize,
        /// Why.
        #[source]
        error: Box<EditError>,
    },
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// Of each file, whether it holds `now` what it did before a save, what the save gives it, or
    /// neither.
    fn held(now: &[String], before: &[String], after: &[String]) -> String {
        let states = now.iter().zip(before.iter().zip(after));
        let states = states.map(|(now, (before, after))| match now {
            now if now == before => "before",
            now if now == after => "after",
            _ => "neither",
        });
        states.collect::<Vec<_>>().join(" ")
    }

    /// The cooker's scan, which gives an ID to a scene file without its metadata, at each operation
    /// of a save that makes a file, then of one that withdraws it, refused alone or the save cut
    /// there: the scene keeps the ID that its level names.
    #[test]
    fn a_scan_at_any_moment_of_a_save_gives_the_scene_no_other_id() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-scanned-{}", std::process::id()));
        let level = directory.join("yard.scene");
        for (withdrawn, alone, at) in (0..32).map(|case| (case < 16, case % 16 < 8, case % 8)) {
            let case = format!("withdrawn {withdrawn}, alone {alone}, at {at}");
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(&directory).expect("a directory");
            fs::write(&level, "layout = 2\n\n[entities.well]\n").expect("written");
            let id = slime_cook::metadata::write(slime_assets::AssetId::from_u128(1));
            fs::write(directory.join("yard.scene.meta"), id).expect("written");
            let mut world = World::new();
            let mut editor =
                Editor::open(&mut world, SceneLibrary::new(), &level, "yard").expect("opened");
            let part = editor.new_part(&world, "west").expect("a file");
            let to_west = Command::Reparent {
                entity: PersistentId::new(["yard", "well"]),
                parent: Some(PersistentId::new(["yard"])),
                rank: None,
                file: Some("west".to_owned()),
            };
            let commands = vec![part, to_west];
            editor
                .apply(&mut world, Signature::UNKNOWN, "Cut", commands, None)
                .expect("cut");
            if withdrawn {
                editor.write(&mut world).expect("saved");
                editor.undo(&mut world, Signature::UNKNOWN).expect("undone");
            }
            let mut count = 0;
            let _ = editor.write_guarded(&mut world, &mut |_| {
                count += 1;
                match count == at + 1 || !alone && count > at {
                    true => Err(io::Error::other("refused")),
                    false => Ok(()),
                }
            });
            let scanned = slime_cook::scan(&directory, slime_cook::Mode::GiveIds).expect("read");
            assert!(scanned.created.is_empty(), "{case}: {:?}", scanned.created);
            Editor::finish_saving(&level).expect("ended");
            let scanned = slime_cook::scan(&directory, slime_cook::Mode::Check).expect("read");
            assert!(
                scanned.problems.is_empty(),
                "{case}: {:?}",
                scanned.problems
            );
        }
        let _ = fs::remove_dir_all(&directory);
    }

    /// A save across files refused by the disk at each of its operations in turn: every file is as
    /// it was and the save says so, or the save is made and names the files that wait; the next
    /// one, once the disk writes again, leaves every file as the level is.
    #[test]
    fn a_save_refused_between_two_files_leaves_them_or_names_those_that_wait() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-refused-{}", std::process::id()));
        let files = ["yard.scene", "north.scene", "south.scene"];
        let id = |number: u128| slime_assets::AssetId::from_u128(number);
        let mut outcomes = Vec::new();
        for refused in 0..6 {
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(&directory).expect("a directory");
            let named = |part: &str, number| {
                format!(
                    "{part} = {{ id = \"{}\", path = \"{part}.scene\" }}\n",
                    id(number)
                )
            };
            let texts = [
                format!(
                    "layout = 2\n\n[assets]\n{}{}\n[parts.north]\nscene = \"north\"\n\n\
                     [parts.south]\nscene = \"south\"\n\n[entities.well]\n",
                    named("north", 2),
                    named("south", 3)
                ),
                "layout = 2\n\n[entities.gate]\n\n[entities.lamp]\n".to_owned(),
                "layout = 2\n\n[entities.pond]\n".to_owned(),
            ];
            for (number, (file, text)) in (1..).zip(files.iter().zip(&texts)) {
                fs::write(directory.join(file), text).expect("written");
                let metadata = slime_cook::metadata::write(id(number));
                fs::write(directory.join(format!("{file}.meta")), metadata).expect("written");
            }
            let mut world = World::new();
            let level = directory.join("yard.scene");
            let mut editor =
                Editor::open(&mut world, SceneLibrary::new(), &level, "yard").expect("opened");
            let to_south = Command::Reparent {
                entity: PersistentId::new(["yard", "lamp"]),
                parent: Some(PersistentId::new(["yard"])),
                rank: None,
                file: Some("south".to_owned()),
            };
            editor
                .apply(&mut world, Signature::UNKNOWN, "Move", vec![to_south], None)
                .expect("moved");
            let read = || files.map(|file| fs::read_to_string(directory.join(file)).expect("read"));
            let before = read();
            let mut count = 0;
            let saved = editor.write_guarded(&mut world, &mut |_| {
                count += 1;
                match count == refused + 1 {
                    true => Err(io::Error::other("the disk refuses")),
                    false => Ok(()),
                }
            });
            let then = read();
            let unwritten = editor.unwritten();
            editor.write(&mut world).expect("the disk writes again");
            let after = read();
            assert!(!slime_cook::scan::saving_path(&level).exists());
            assert!(after[2].contains("lamp") && !after[1].contains("lamp"));
            let waiting = match &saved {
                Ok(saved) => {
                    let names = saved.waiting.iter().map(|(file, _)| {
                        file.file_name()
                            .expect("a name")
                            .to_string_lossy()
                            .into_owned()
                    });
                    names.collect::<Vec<_>>().join(" ")
                }
                Err(_) => "refused".to_owned(),
            };
            outcomes.push((held(&then, &before, &after), waiting, unwritten));
        }
        let _ = fs::remove_dir_all(&directory);
        let expected = [
            // The record is not written.
            ("before before before", "refused", 1),
            ("before before after", "north.scene", 0),
            ("before after before", "south.scene", 0),
            // Each is written: the record alone stays, which the next save removes.
            ("before after after", "yard.scene.writing", 0),
            ("before after after", "", 0),
            ("before after after", "", 0),
        ];
        let outcomes: Vec<(&str, &str, _)> = outcomes
            .iter()
            .map(|(state, waiting, unwritten)| (state.as_str(), waiting.as_str(), *unwritten))
            .collect();
        assert_eq!(outcomes, expected);
    }
}
