//! Scanning a directory of source files: which files the pipeline imports, the ID each has, and
//! what is wrong with their metadata files.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use slime_assets::AssetId;

use crate::cook::Cooker;
use crate::ids::new_asset_id;
use crate::metadata;

/// The extension of metadata files, which follows the source file's whole name: `rock.png.meta`.
pub const METADATA_EXTENSION: &str = "meta";

/// What [`scan`] does about a source file without metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// It gives the file a new ID and writes its metadata file beside it.
    GiveIds,
    /// It writes nothing, and reports the file as a [`Problem::NoMetadata`], as the checks do.
    Check,
}

/// A source file and its ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The source file's path: the directory scanned, joined with the file's path inside it.
    pub path: PathBuf,
    /// Its ID, from its metadata file.
    pub id: AssetId,
}

/// What is wrong with the metadata of a directory of source files.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// A source file without a metadata file, in a scan that writes none.
    NoMetadata {
        /// The source file.
        source: PathBuf,
    },
    /// A metadata file whose source file is not beside it: the source was moved or renamed without
    /// it, or deleted.
    NoSource {
        /// The metadata file.
        metadata: PathBuf,
    },
    /// A file with a metadata file that no importer of the cooker reads: a source of a kind that
    /// another version of the cooker, or a game's own, imports. It is left out of the cook.
    NoImporter {
        /// The file.
        source: PathBuf,
        /// Its ID.
        id: AssetId,
    },
    /// Two metadata files that hold one ID, as a file copied with its metadata has: one of them
    /// must be deleted, and the scan gives its source a new ID.
    SameId {
        /// The ID they hold.
        id: AssetId,
        /// The metadata file met first, in the order of their paths.
        first: PathBuf,
        /// The other.
        second: PathBuf,
    },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoMetadata { source } => write!(
                f,
                "{} has no metadata file: `slime-cook scan` gives it an ID",
                source.display()
            ),
            Self::NoSource { metadata } => write!(
                f,
                "{} has no source file beside it: move it with its source, or delete it",
                metadata.display()
            ),
            Self::NoImporter { source, .. } => write!(
                f,
                "{} has an ID, and this cooker has no importer for it: cook it with the version of the \
                 cooker, or the game's own, that has one",
                source.display()
            ),
            Self::SameId { id, first, second } => write!(
                f,
                "{} and {} hold the same ID, {id}: delete the metadata file of the copy, and the next \
                 scan by a cooker that imports it gives it a new ID",
                first.display(),
                second.display()
            ),
        }
    }
}

/// What a scan found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    /// Every source file that has an ID, in the order of their paths.
    pub sources: Vec<Source>,
    /// The metadata files this scan wrote, in the order of their paths.
    pub created: Vec<PathBuf>,
    /// What is wrong, if anything.
    pub problems: Vec<Problem>,
}

/// Why a scan failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ScanError {
    /// A directory or a file could not be read, or a metadata file written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The directory or file.
        path: PathBuf,
        /// The operating system's error.
        source: io::Error,
    },
    /// A metadata file is not one: not a document of a `Metadata` value.
    #[error("{}: {source}", path.display())]
    Metadata {
        /// The metadata file.
        path: PathBuf,
        /// What is wrong in it.
        source: slime_serialize::ReadError,
    },
}

/// Scans the directory `root` and every directory inside it for source files, whose extension is
/// one of those of the engine's importers ([`Cooker::scan`] scans for another cooker's), and for
/// metadata files, and reads the ID of each source file from its metadata file. A source file without
/// one gets a new random ID, written into a new metadata file, whole or not at all, through a file
/// beside it that is renamed, in [`Mode::GiveIds`]; in [`Mode::Check`], nothing is written. Every
/// other file is left alone, and symbolic links are not followed. Two scans at once give one ID: that
/// of the metadata file written first.
///
/// A second scan in [`Mode::GiveIds`] writes nothing more and finds the same IDs. A source file
/// moved or renamed with its metadata file keeps its ID. The scan reports, as [`Problem`]s, a
/// metadata file without its source, one of a file that no importer reads, and two metadata files
/// that hold one ID.
///
/// # Errors
///
/// [`ScanError::Io`] if a directory or a file cannot be read, or a metadata file cannot be written, as
/// where a link has its place;
/// [`ScanError::Metadata`] if a metadata file is not one, as [`crate::metadata::read`] says.
pub fn scan(root: &Path, mode: Mode) -> Result<Scan, ScanError> {
    Cooker::new().scan(root, mode)
}

/// Scans `root` for the source files that `is_source` accepts, as [`scan`] says.
pub(crate) fn scan_for(
    root: &Path,
    mode: Mode,
    is_source: &dyn Fn(&Path) -> bool,
) -> Result<Scan, ScanError> {
    let mut files = Vec::new();
    walk(root, &mut files)?;
    files.sort();
    let (metadata_files, sources): (Vec<PathBuf>, Vec<PathBuf>) = files
        .into_iter()
        .filter(|path| is_source(path) || is_metadata(path))
        .partition(|path| is_metadata(path));

    let mut result = Scan::default();
    let mut ids: HashMap<PathBuf, AssetId> = HashMap::new();
    let mut holders: HashMap<AssetId, PathBuf> = HashMap::new();
    for path in metadata_files {
        let id = id_in(&path)?;
        if let Some(first) = holders.get(&id) {
            result.problems.push(Problem::SameId {
                id,
                first: first.clone(),
                second: path.clone(),
            });
        } else {
            holders.insert(id, path.clone());
        }
        let source = path.with_extension("");
        // A metadata file is no source either: `rock.png.meta.meta` is one too many.
        if !source.is_file() || is_metadata(&source) {
            result.problems.push(Problem::NoSource { metadata: path });
            continue;
        }
        if !is_source(&source) {
            result.problems.push(Problem::NoImporter { source, id });
            continue;
        }
        ids.insert(source, id);
    }

    for path in sources {
        let id = match ids.get(&path) {
            Some(&id) => id,
            None => {
                let (metadata, id) = (metadata_path(&path), new_asset_id());
                if mode == Mode::Check {
                    // It may be there under a name that differs by case, where the system ignores it.
                    if metadata.is_file() && !metadata.is_symlink() {
                        let id = id_in(&metadata)?;
                        result.sources.push(Source { path, id });
                    } else {
                        result.problems.push(Problem::NoMetadata { source: path });
                    }
                    continue;
                }
                match slime_files::write_new(&metadata, metadata::write(id).as_bytes()) {
                    Ok(()) => {
                        result.created.push(metadata);
                        id
                    }
                    // Another scan gave the source its ID meanwhile.
                    Err(error)
                        if error.io_error().kind() == io::ErrorKind::AlreadyExists
                            && !metadata.is_symlink() =>
                    {
                        id_in(&metadata)?
                    }
                    // Refused whole, as the cooker's own files are (`cook::write`).
                    Err(error) => {
                        return Err(ScanError::Io {
                            path: metadata,
                            source: error.into(),
                        });
                    }
                }
            }
        };
        result.sources.push(Source { path, id });
    }
    Ok(result)
}

/// The ID that the metadata file `metadata` holds.
fn id_in(metadata: &Path) -> Result<AssetId, ScanError> {
    let text = slime_files::read_text(metadata, slime_serialize::MAX_SIZE as u64);
    let text = text.map_err(|source| ScanError::Io {
        path: metadata.to_owned(),
        source,
    })?;
    metadata::read(&text).map_err(|source| ScanError::Metadata {
        path: metadata.to_owned(),
        source,
    })
}

/// The path of the metadata file of the source file `source`: its name followed by `.meta`.
pub fn metadata_path(source: &Path) -> PathBuf {
    let mut path = OsString::from(source.as_os_str());
    path.push(".");
    path.push(METADATA_EXTENSION);
    PathBuf::from(path)
}

/// The path of the record of a save under way of the level `scene`, which an editor writes beside
/// it before it writes the level's files, and removes once each is written
/// (`docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`): while it
/// is there, the files may not be of one save, and the cooker refuses them.
pub fn saving_path(scene: &Path) -> PathBuf {
    let mut path = OsString::from(scene.as_os_str());
    path.push(".writing");
    PathBuf::from(path)
}

/// The paths of the scene files inside the directory `root`, and inside the directories inside
/// it, in their order.
///
/// # Errors
///
/// [`ScanError::Io`] if a directory cannot be read.
pub fn scene_files(root: &Path) -> Result<Vec<PathBuf>, ScanError> {
    let mut files = Vec::new();
    walk(root, &mut files)?;
    files.retain(|path| has_extension(path, "scene"));
    files.sort();
    Ok(files)
}

/// As [`scene_files`], for a program that looks for a scene among folders of which some may not be
/// its user's: what cannot be read is passed over, and given beside the files found.
pub fn readable_scene_files(root: &Path) -> (Vec<PathBuf>, Vec<ScanError>) {
    let (mut files, mut unread) = (Vec::new(), Vec::new());
    let pass_over = &mut |error| {
        unread.push(error);
        Ok(())
    };
    let ended = walk_or(root, &mut files, pass_over);
    unread.extend(ended.err());
    files.retain(|path| has_extension(path, "scene"));
    files.sort();
    (files, unread)
}

/// Whether `path`'s name ends, without regard to case, with a dot and `extension`, which may hold
/// dots itself, after something else. The name's bytes are compared as the platform encodes them,
/// so that a name that is not UTF-8 is a source as any other.
pub(crate) fn has_extension(path: &Path, extension: &str) -> bool {
    let Some(name) = path.file_name().map(|name| name.as_encoded_bytes()) else {
        return false;
    };
    let extension = extension.as_bytes();
    name.len() > extension.len() + 1
        && name[name.len() - extension.len()..].eq_ignore_ascii_case(extension)
        && name[name.len() - extension.len() - 1] == b'.'
}

fn is_metadata(path: &Path) -> bool {
    has_extension(path, METADATA_EXTENSION)
}

/// Adds the paths of the files inside `directory`, and inside the directories inside it, to
/// `files`.
pub(crate) fn walk(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), ScanError> {
    walk_or(directory, files, &mut Err)
}

/// As [`walk`], what cannot be read given to `unread`, which passes over it or ends the walk.
fn walk_or(
    directory: &Path,
    files: &mut Vec<PathBuf>,
    unread: &mut dyn FnMut(ScanError) -> Result<(), ScanError>,
) -> Result<(), ScanError> {
    let io = |source| ScanError::Io {
        path: directory.to_owned(),
        source,
    };
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => return unread(io(error)),
    };
    for entry in entries {
        let (entry, kind) = match entry.and_then(|entry| Ok((entry.file_type()?, entry))) {
            Ok((kind, entry)) => (entry, kind),
            Err(error) => {
                unread(io(error))?;
                continue;
            }
        };
        if kind.is_dir() {
            walk_or(&entry.path(), files, unread)?;
        } else if kind.is_file() {
            files.push(entry.path());
        }
    }
    Ok(())
}
