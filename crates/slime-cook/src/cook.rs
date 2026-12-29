//! Cooking a directory of source files into a directory of cooked data: its files, named by what
//! made them, and its manifest.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

use slime_assets::{AssetId, MANIFEST_FILE, Manifest};

use crate::gltf_import::ImportError;
use crate::image::{ImageError, ImageKind};
use crate::importer::gltf::GltfFiles;
use crate::importer::images::Images;
use crate::importer::scene_files::SceneFiles;
use crate::importer::{Cooking, Importer, interface, read_output, write};
use crate::scan::{
    self, METADATA_EXTENSION, Mode, Problem, Scan, ScanError, Source, has_extension,
};

/// What a cook did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cooked {
    /// The assets cooked, importer by importer, for each in the order of its source files.
    pub cooked: Vec<AssetId>,
    /// The assets whose cooked file was there already, from an earlier cook of the same source.
    pub reused: Vec<AssetId>,
    /// What the importers warned of ([`Cooking::warn`]), each after its file: what the glTF files
    /// imported now have that their importer leaves out, the paths that the tables of scene files give
    /// their assets where their sources are elsewhere, and what an importer from outside the engine
    /// says.
    pub warnings: Vec<String>,
    /// Metadata files without their source, and files with an ID that no importer reads: reported and
    /// left alone.
    pub problems: Vec<Problem>,
}

/// Why a cook failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CookError {
    /// The directory of sources cannot be scanned.
    #[error(transparent)]
    Scan(#[from] ScanError),
    /// The directory of cooked data is the directory of sources, or lies in it.
    #[error(
        "{}: the cooked data cannot go inside the sources, where the next cook would read it as one",
        .0.display()
    )]
    Inside(PathBuf),
    /// Two metadata files hold one ID: the cooker would cook two assets as one.
    #[error("{0}")]
    SameId(Problem),
    /// A file cannot be read or written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The operating system's error.
        source: io::Error,
    },
    /// An image cannot be imported.
    #[error("{} {source}", path.display())]
    Image {
        /// The image.
        path: PathBuf,
        /// Why.
        source: ImageError,
    },
    /// A glTF file cannot be imported.
    #[error("{}: {source}", path.display())]
    Import {
        /// The glTF file.
        path: PathBuf,
        /// Why.
        source: ImportError,
    },
    /// A source file is refused by its importer ([`Source::refused`]): a scene file that says
    /// something wrong, names an asset that the sources do not make, places what is not a scene, or
    /// places scene files that place it; a document of the interface that is not one of KDL; where, by
    /// its line.
    #[error("{}: {reason}", path.display())]
    Refused {
        /// The source file.
        path: PathBuf,
        /// What is wrong, and where.
        reason: String,
    },
}

/// The cooker: the importers that a cook runs, each the one place where its kinds of asset are made.
/// [`Cooker::new`] holds the engine's; [`Cooker::with`] adds one of a game or of another crate.
///
/// The functions [`cook()`], [`scan()`](crate::scan()) and [`watch`] run the engine's cooker as it
/// is.
pub struct Cooker {
    /// In the order that they cook in.
    importers: Vec<Box<dyn Importer>>,
}

impl Default for Cooker {
    fn default() -> Self {
        Self::new()
    }
}

impl Cooker {
    /// The engine's cooker: glTF files, images, the interface's documents and scene files.
    pub fn new() -> Self {
        // The glTF files before the images, which they ask for in the roles that their materials read.
        let mut importers: Vec<Box<dyn Importer>> = vec![Box::new(GltfFiles)];
        importers.extend(ImageKind::ALL.map(|kind| Box::new(Images(kind)) as Box<dyn Importer>));
        importers.push(Box::new(interface::STYLE_SHEETS));
        importers.push(Box::new(interface::THEMES));
        importers.push(Box::new(interface::SHORTCUTS));
        // Last: a scene file's table may name any asset.
        importers.push(Box::new(SceneFiles));
        Self { importers }
    }

    /// The cooker with `importer` too, which cooks before those that it holds already, so that a
    /// scene file may name what it makes.
    ///
    /// # Panics
    ///
    /// If an importer that the cooker holds has one of its extensions, or if one is `meta`, the
    /// metadata files', or is empty or starts with a dot, which no file's name would end with as
    /// meant.
    pub fn with(mut self, importer: impl Importer + 'static) -> Self {
        for new in importer.extensions() {
            assert!(
                !new.is_empty() && !new.starts_with('.'),
                "the extension `{new}` is written without its first dot"
            );
            let taken = self
                .importers
                .iter()
                .flat_map(|importer| importer.extensions())
                .chain(&[METADATA_EXTENSION])
                .any(|extension| extension.eq_ignore_ascii_case(new));
            assert!(
                !taken,
                "files `.{new}` have an importer already, or hold metadata"
            );
        }
        self.importers.insert(0, Box::new(importer));
        self
    }

    /// The extension of `path` among those of the importers' source files, as its importer writes
    /// it, the longest that its name ends with: `theme.kdl` for `dark.theme.kdl`; none for a file
    /// that is no source.
    pub(crate) fn source_extension(&self, path: &Path) -> Option<&'static str> {
        self.importer_of(path).map(|(_, extension)| extension)
    }

    /// The index of the importer of the source file `path`, and its extension.
    fn importer_of(&self, path: &Path) -> Option<(usize, &'static str)> {
        self.importers
            .iter()
            .enumerate()
            .flat_map(|(index, importer)| {
                let extensions = importer.extensions().iter();
                extensions.map(move |&extension| (index, extension))
            })
            .filter(|(_, extension)| has_extension(path, extension))
            .max_by_key(|(_, extension)| extension.len())
    }

    /// Scans the directory `root` for the source files of the cooker's importers, as
    /// [`scan()`](crate::scan()) does for the engine's.
    ///
    /// # Errors
    ///
    /// As [`scan()`](crate::scan()).
    pub fn scan(&self, root: &Path, mode: Mode) -> Result<Scan, ScanError> {
        scan::scan_for(root, mode, &|path| self.source_extension(path).is_some())
    }

    /// Cooks the source files of `sources` into `output`, which it creates if need be, and writes
    /// its manifest there, [`MANIFEST_FILE`].
    ///
    /// It scans `sources` first ([`Cooker::scan`]), giving an ID to each source file without one,
    /// then gives each importer its source files, in the order of their paths. The engine's importers
    /// cook:
    ///
    /// - each glTF file ([`crate::gltf_import`]) into its meshes, materials and scenes, by the IDs of
    ///   sub-assets, the default scene by the file's own ID; and into the textures that its materials
    ///   read, each in its role: the images embedded in the file with it, the image files beside it
    ///   with the images;
    /// - each image file into a texture for each role the materials read it in, or a texture of
    ///   colors ([`TextureRole::Color`](crate::texture::TextureRole::Color)) if none reads it, whose
    ///   ID is the image's: a game loads it by that ID. The texture of an image in another role has an
    ///   ID derived from the image's ([`crate::ids::texture_id`]);
    /// - each style sheet, theme and table of shortcuts of the interface into its text, its syntax
    ///   checked, its types left to `uwui`, which reads it (`docs/adr/0141-style-sheets-and-themes.md`,
    ///   `docs/adr/0142-input-and-focus.md`,
    ///   `docs/adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md`);
    /// - each scene file into its document in the engine's binary encoding
    ///   (`slime_serialize::encode`), under its own ID, which needs the assets of its table
    ///   (`docs/adr/0095-cooked-scene-files.md`). It is read first without the types of its values
    ///   ([`slime_world::outline`]), and refused if it says something wrong there, if its table names
    ///   an asset that the sources do not make, if it places an asset that is not a scene, or if scene
    ///   files place each other; the path that its table gives an asset whose source is elsewhere is a
    ///   warning.
    ///
    /// Each cooked file is named by a BLAKE3 hash of all that made it: the kind's name, the version of
    /// what its importer makes, its settings, a texture's role, the source's ID and what was read of
    /// it ([`Cooking::add`]); for what a glTF file gives, the importer's versions, the file's ID and
    /// bytes, the bytes of its buffers and the IDs of the image files it names, then the asset's ID. A
    /// record of each glTF file's import, named by the same hash, holds what it gave. What is in
    /// `output` already under its name, and is whole, is not cooked again; so a second cook of
    /// unchanged sources cooks nothing, and a source moved with its metadata neither. Whole, a cooked
    /// file is a file that its kind's reader reads, of the size that the record of its import says for
    /// what a glTF file gave, and a scene file's or a document of the interface's encoding byte for
    /// byte: a cooked file deleted, emptied or cut short is cooked again. Every cooked file reused is
    /// read: a cook of *Hunna Wood*'s zone that changes nothing reads its 248 MB, in a fraction of a
    /// second in a release build (`docs/measurements.md`, "M7.1, an asset kind in one place").
    /// Damage that leaves a file readable, texels changed, is not found. The same sources cooked into
    /// two empty directories give the same bytes, on one platform.
    ///
    /// Files are written under a temporary name of each write's own, forced to the disk, then
    /// renamed, so that a cook stopped half-way, or a power cut, leaves no damaged file under a cooked
    /// name, and two cooks of the same sources at once, which write the same bytes under the same
    /// names, leave the cooked data whole. The manifest is written last, and only when what it lists
    /// changed: a game that loads its data again when its manifest changes
    /// ([`slime_assets::ManifestWatch`]) loads nothing again after a cook that changed nothing. Files
    /// that no source makes any more stay in `output`.
    ///
    /// # Errors
    ///
    /// [`CookError::Inside`] if `output` is `sources` or lies in it, whose next cook would take what
    /// this one makes for sources; [`CookError::Scan`] if `sources` cannot be scanned,
    /// [`CookError::SameId`] if two metadata files hold one ID, [`CookError::Import`] if a glTF file cannot be imported,
    /// [`CookError::Image`] if an image cannot be, [`CookError::Refused`] if an importer refuses
    /// another source, or if an asset needs another that the sources do not make, and
    /// [`CookError::Io`] if a file cannot be read or written. Files cooked before the error stay, and
    /// so does the manifest of the cook before.
    pub fn cook(&self, sources: &Path, output: &Path) -> Result<Cooked, CookError> {
        if let (Ok(inside), Ok(outside)) = (whole(output), whole(sources))
            && inside.starts_with(outside)
        {
            return Err(CookError::Inside(output.to_owned()));
        }
        let scan = self.scan(sources, Mode::GiveIds)?;
        let mut result = Cooked::default();
        for problem in scan.problems {
            match problem {
                Problem::SameId { .. } => return Err(CookError::SameId(problem)),
                _ => result.problems.push(problem),
            }
        }
        fs::create_dir_all(output).map_err(|source| CookError::Io {
            path: output.to_owned(),
            source,
        })?;
        let mut theirs: Vec<Vec<&Source>> = vec![Vec::new(); self.importers.len()];
        for source in &scan.sources {
            // Always one: the scan gives the files that an importer reads.
            if let Some((importer, _)) = self.importer_of(&source.path) {
                theirs[importer].push(source);
            }
        }
        let mut cooking = Cooking {
            cooker: self,
            root: sources,
            output,
            sources: &scan.sources,
            manifest: Manifest::new(),
            files: HashSet::new(),
            requests: HashMap::new(),
            result,
        };
        for (importer, sources) in self.importers.iter().zip(&theirs) {
            if !sources.is_empty() {
                importer.cook(sources, &mut cooking)?;
            }
        }
        cooking.refuse_missing_needs()?;
        let path = output.join(MANIFEST_FILE);
        let bytes = cooking.manifest.to_bytes();
        if read_output(&path, None).as_deref() != Some(bytes.as_slice()) {
            write(&path, &bytes)?;
        }
        Ok(cooking.result)
    }

    /// Cooks `sources` into `output` as [`Cooker::cook`] does, then again each time a file inside
    /// `sources` changes, appears or goes, which it looks for every [`WATCH_INTERVAL`] by the size and
    /// the time of change of every file: a source, a metadata file, or a file that a source reads,
    /// such as a glTF file's buffers. It cooks once the files have stayed as they are for one
    /// interval, so that an export that writes several files, a glTF file and its buffers, is cooked
    /// whole. It gives `report` the result of each cook, and returns once `report` returns
    /// [`ControlFlow::Break`]. A cook that fails does not end the watch: an image read while an editor
    /// was still saving it fails to decode, and the end of the save, a change, cooks it again.
    ///
    /// It reads no file between cooks, only the sizes and times of the files, and uses the operating
    /// system's clock rather than its notifications: a change is cooked between one and two intervals
    /// after it is made.
    ///
    /// # Errors
    ///
    /// [`ScanError::Io`] if `sources` itself cannot be read while it looks for changes, as when it is
    /// removed; a directory inside it that goes while it is read is a change.
    pub fn watch(
        &self,
        sources: &Path,
        output: &Path,
        mut report: impl FnMut(Result<Cooked, CookError>) -> ControlFlow<()>,
    ) -> Result<(), ScanError> {
        loop {
            // The IDs first, so that the metadata files the cook would write are not taken for a
            // change; what goes wrong is reported by the cook, which scans again.
            let _ = self.scan(sources, Mode::GiveIds);
            // Taken before the cook, so that a change made while it runs is cooked after it.
            let before = files(sources)?;
            if report(self.cook(sources, output)).is_break() {
                return Ok(());
            }
            // Cooked again once the files differ from before the cook, and stayed so for an interval.
            let mut last = files(sources)?;
            loop {
                thread::sleep(WATCH_INTERVAL);
                let now = files(sources)?;
                if to_cook_again(&before, &last, &now) {
                    break;
                }
                last = now;
            }
        }
    }
}

/// `directory` by its whole path, links and `..` followed, though its end may not exist yet.
fn whole(directory: &Path) -> io::Result<PathBuf> {
    let directory = std::path::absolute(directory)?;
    match (
        fs::canonicalize(&directory),
        directory.parent(),
        directory.file_name(),
    ) {
        (Err(error), Some(above), name) if error.kind() == io::ErrorKind::NotFound => {
            let mut above = whole(above)?;
            match name {
                Some(name) => above.push(name),
                // `..`, after what does not exist, which is no link.
                None => _ = above.pop(),
            }
            Ok(above)
        }
        (found, ..) => found,
    }
}

/// Whether the files, `now`, are to be cooked again: they differ from those cooked, `before`, and
/// nobody writes them anymore, since they are as an interval ago, `last`.
fn to_cook_again<T: PartialEq>(before: &T, last: &T, now: &T) -> bool {
    now != before && now == last
}

/// Cooks `sources` into `output` with the engine's cooker: [`Cooker::cook`].
///
/// # Errors
///
/// As [`Cooker::cook`].
pub fn cook(sources: &Path, output: &Path) -> Result<Cooked, CookError> {
    Cooker::new().cook(sources, output)
}

/// Cooks `sources` into `output` again at each change, with the engine's cooker: [`Cooker::watch`].
///
/// # Errors
///
/// As [`Cooker::watch`].
pub fn watch(
    sources: &Path,
    output: &Path,
    report: impl FnMut(Result<Cooked, CookError>) -> ControlFlow<()>,
) -> Result<(), ScanError> {
    Cooker::new().watch(sources, output, report)
}

/// How often [`Cooker::watch`] looks for changes in the directory of sources: as often as a game reads
/// its manifest ([`slime_assets::ManifestWatch`]).
pub const WATCH_INTERVAL: Duration = slime_assets::ManifestWatch::INTERVAL;

/// A file's size and time of change, if it can be read.
type FileState = Option<(u64, SystemTime)>;

/// Every file inside `directory`, with its state, in the order of the paths.
fn files(directory: &Path) -> Result<Vec<(PathBuf, FileState)>, ScanError> {
    let mut paths = Vec::new();
    if let Err(error) = scan::walk(directory, &mut paths) {
        match error {
            // A directory inside that went while the walk read it stands in the list without a
            // state: a change, which the next look settles.
            ScanError::Io { path, .. } if path != directory => paths.push(path),
            error => return Err(error),
        }
    }
    paths.sort();
    Ok(paths
        .into_iter()
        .map(|path| {
            // A file removed since the walk read its directory is a change too.
            let state = fs::metadata(&path)
                .ok()
                .and_then(|metadata| Some((metadata.len(), metadata.modified().ok()?)));
            (path, state)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::to_cook_again;

    #[test]
    fn an_export_still_written_is_cooked_once_it_ends() {
        // The bytes of one file, as each interval finds them: an export writes it in three times.
        let (before, found) = (1, [1, 3, 5, 9, 9]);
        let cooked: Vec<bool> = found
            .windows(2)
            .map(|pair| to_cook_again(&before, &pair[0], &pair[1]))
            .collect();
        assert_eq!(cooked, [false, false, false, true]);
        assert!(!to_cook_again(&before, &before, &before), "at rest");
    }
}
