//! The game's saves: one file, `open-world/save.toml` in the user's data directory unless the
//! program is given another. It holds what the run changed of a new run, and the version of the
//! game that wrote it. It says nothing of the place it was made in: a run goes on in the place as an
//! update left it, and a person whom a new wall stands on is pushed out of it at the next step, if there is room beside
//! it.
//!
//! A save that cannot be resumed is set aside, never written over
//! (`docs/rules/engine/save-files.md`).

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use slime_files::HeldFile;
use slime_serialize::MAX_SIZE;
use slime_sim::error_chain;
use slime_world::{DocumentError, Loaded, SceneLibrary, World};

use crate::place;

/// The key under which a save says the version of the game that wrote it, and that version here.
const VERSION: &str = "version";
const THIS_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The save's file when the program is given none, if the environment gives a data directory.
pub fn default_file() -> Option<PathBuf> {
    slime_files::data_directory().map(|directory| directory.join("open-world").join("save.toml"))
}

/// Why a save is not resumed.
#[derive(Debug, thiserror::Error)]
pub enum NotResumed {
    /// It is no save, or one of a later layout.
    #[error("{}", error_chain(.0))]
    Unreadable(DocumentError),
    /// It is of a layout that the engine no longer reads.
    #[error("{}", error_chain(.0))]
    Earlier(DocumentError),
    /// A later version of the game wrote it: that version.
    #[error("version {0} of the game wrote it, a later one than this one, {THIS_VERSION}")]
    Later(String),
    /// It holds what this version of the game does not know, which saving would lose.
    #[error("it holds what this version of the game does not know: {}", .0.join("; "))]
    Unknown(Vec<String>),
    /// Its run cannot be played.
    #[error("its run cannot be played: {0}")]
    Unplayable(String),
}

impl NotResumed {
    /// The end of the name that the save is set aside under.
    fn aside(&self) -> &'static str {
        match self {
            Self::Unreadable(_) => "unreadable",
            Self::Earlier(_) => "earlier-version",
            Self::Later(_) => "later-version",
            Self::Unknown(_) => "unknown-content",
            Self::Unplayable(_) => "unplayable",
        }
    }
}

/// The text of a save of the run in `world`.
pub(crate) fn text(world: &World) -> Result<String, DocumentError> {
    world.save(&BTreeMap::from([(
        VERSION.to_owned(),
        THIS_VERSION.to_owned(),
    )]))
}

/// The run that the save `text` holds, in `new`, a new run in the place of `scenes`; and what loading
/// it said.
///
/// # Errors
///
/// When the save cannot be resumed.
pub fn resume(
    text: &str,
    mut new: World,
    scenes: &mut SceneLibrary,
) -> Result<(World, Loaded), NotResumed> {
    let about = World::about(text).map_err(|error| match error {
        DocumentError::Layout { found, read } if found < read => NotResumed::Earlier(error),
        error => NotResumed::Unreadable(error),
    })?;
    if let Some(version) = about.get(VERSION).filter(|version| later(version)) {
        return Err(NotResumed::Later(version.clone()));
    }
    let loaded = new
        .load(text, scenes, &mut |_, _| {})
        .map_err(NotResumed::Unreadable)?;
    if !loaded.warnings.is_empty() {
        let unknown = loaded.warnings.iter().map(ToString::to_string).collect();
        return Err(NotResumed::Unknown(unknown));
    }
    place::check(&new).map_err(NotResumed::Unplayable)?;
    Ok((new, loaded))
}

/// Whether `version`, numbers separated by dots, comes after this one. A version that is not
/// numbers, which no version of the game writes, does.
fn later(version: &str) -> bool {
    let numbers = |version: &str| -> Option<Vec<u64>> {
        version.split('.').map(|part| part.parse().ok()).collect()
    };
    match (numbers(version), numbers(THIS_VERSION)) {
        (Some(save), Some(this)) => save > this,
        _ => version != THIS_VERSION,
    }
}

/// What a save's file gives a run.
pub(crate) enum Resume {
    /// The run of the save.
    Run(Box<World>),
    /// No run: there is no save, or it was set aside, for the reason given.
    None(Option<String>),
    /// No run, and what stands in the file's place must stay: the run is not to be saved there.
    Keep(String),
}

/// The run of the save in `file`, resumed in a new run in the place of `scenes`. A save that cannot
/// be resumed is set aside under a name that says why; what is no file is left alone.
pub(crate) fn resume_from(file: &Path, scenes: &mut SceneLibrary) -> Resume {
    let shown = file.display();
    match std::fs::metadata(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Resume::None(None),
        Ok(metadata) if !metadata.is_file() => {
            return Resume::Keep(format!("{shown} is not a file"));
        }
        _ => {}
    }
    let new = match place::start(scenes) {
        Ok(new) => new,
        Err(why) => return Resume::Keep(format!("the place cannot be played: {why}")),
    };
    // Not further than the largest save: a larger file is refused before it is read.
    let (why, aside) = match slime_files::read_text(file, MAX_SIZE as u64) {
        Err(error) => (error.to_string(), "unreadable"),
        Ok(text) => match resume(&text, new, scenes) {
            Ok((world, loaded)) => {
                log_loaded(&loaded);
                tracing::info!("the run resumes from {shown}");
                return Resume::Run(Box::new(world));
            }
            Err(why) => (why.to_string(), why.aside()),
        },
    };
    match slime_files::set_aside(file, aside) {
        Ok(aside) => Resume::None(Some(format!(
            "the save is not resumed: {why}; it is kept as {}",
            aside.display()
        ))),
        Err(error) => Resume::Keep(format!(
            "the save in {shown} is not resumed: {why}; nor can it be set aside: {error}"
        )),
    }
}

/// Logs what loading a save set aside, and the scenes that changed since.
pub(crate) fn log_loaded(loaded: &Loaded) {
    for scene in &loaded.scenes_changed {
        tracing::info!("the scene `{scene}` changed since the save");
    }
    for aside in &loaded.set_aside {
        tracing::warn!(
            entity = aside.entity,
            component = aside.component,
            "set aside from the save: {}",
            aside.reason
        );
    }
}

/// Holds the file that a run is saved to: `named`, or the default one.
///
/// # Errors
///
/// When there is none, or another copy of the game holds it: the run is played, not saved.
pub fn hold(named: Option<PathBuf>) -> Result<HeldFile, String> {
    let file = named
        .or_else(default_file)
        .ok_or("the environment gives no data directory")?;
    HeldFile::hold(file).map_err(|error| error_chain(&error))
}

/// Saves the run in `world` to `file`, whole or not at all.
///
/// # Errors
///
/// When the world cannot be saved, or the file cannot be written.
pub fn write(world: &World, file: &Path) -> Result<(), String> {
    let text = text(world).map_err(|error| error_chain(&error))?;
    match slime_files::write(file, text.as_bytes()) {
        // Written, but its directory cannot be synced: a power cut may bring back the save before.
        Err(error) if error.is_written() => tracing::warn!("{error}"),
        written => written.map_err(|error| error_chain(&error))?,
    }
    tracing::info!("the run is saved to {}", file.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_version_is_one_whose_numbers_come_after() {
        for not in [THIS_VERSION, "0.0.1", "0"] {
            assert!(!later(not), "{not}");
        }
        for after in [
            "99.0.0",
            &format!("{THIS_VERSION}.1"),
            &format!("{THIS_VERSION}-dev"),
            "banana",
            "",
        ] {
            assert!(later(after), "{after}");
        }
    }
}
