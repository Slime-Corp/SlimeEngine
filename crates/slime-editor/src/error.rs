//! Why the editor cannot do what it is asked.

use std::io;
use std::path::PathBuf;

use slime_serialize::ReadError;
use slime_world::{CommandTextError, DocumentError, PersistentId, SceneError, WorldError};

use crate::Editor;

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
        "{} would not be opened again, and is left as it was: {why}. Take entities or comments \
         out of it, or move entities to another file of the level",
        path.display()
    )]
    TooLarge {
        /// The file.
        path: PathBuf,
        /// The limit that it passes, alone or in the journal that the editor would start with it.
        why: String,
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
