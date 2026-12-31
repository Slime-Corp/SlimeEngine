//! The level that the editor changes: a scene file, or several, opened into a world and written
//! back with their comments (`docs/adr/0134-the-editors-core.md`,
//! `docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`).

use std::cell::OnceCell;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use slime_assets::AssetId;
use slime_serialize::{Commented, keep_comments_among};
use slime_world::{
    PersistentId, SceneError, SceneLibrary, SceneOutline, SetAside, World, upgrade_scene,
};

use crate::editor::Saved;
use crate::error::EditError;
use crate::journal::{self, JournalFile};
use crate::saving::{self, Change, Guard, text_of};

/// The table of a scene file that holds its entities.
const ENTITIES: &str = "entities";

/// The bytes that a name of a level's files takes at most, `north.scene`: the 255 that file systems
/// allow, less what the longest name made from it adds, that of its metadata file while it is
/// written, `.meta.<process>-<count>.part`.
const MAX_NAME: usize = 200;

/// A level opened: its scene files, its own by the path given and by its whole path, and the key
/// that its scene is spawned under.
pub(crate) struct Level {
    /// The level's asset ID, which its metadata file gives.
    pub(crate) id: AssetId,
    pub(crate) file: PathBuf,
    pub(crate) whole: PathBuf,
    pub(crate) key: String,
    /// The files that hold it on the disk, its own first, as the editor last read or wrote them.
    pub(crate) files: Vec<LevelFile>,
}

/// One of the files of a level, as the editor last read or wrote it.
#[derive(Clone, Debug)]
pub(crate) struct LevelFile {
    /// The asset ID of its scene.
    pub(crate) scene: AssetId,
    pub(crate) file: PathBuf,
    /// Its text, whose comments the editor keeps.
    pub(crate) text: String,
    /// What the world wrote of it then, in a level of several files: while the world writes the
    /// same, nothing that it holds changed, and it is not written, whoever wrote it and however.
    /// None where the world could not write it.
    written: Option<String>,
}

impl LevelFile {
    pub(crate) fn new(scene: AssetId, file: PathBuf, text: String) -> Self {
        Self {
            scene,
            file,
            text,
            written: None,
        }
    }
}

/// A file as writing the level now would leave it.
#[derive(Debug)]
struct Draft {
    file: LevelFile,
    /// Whether that changes it.
    changed: bool,
}

/// The level's files as writing it now would leave them, and what they cannot hold.
#[derive(Debug)]
struct Drafts {
    files: Vec<Draft>,
    left_out: Vec<SetAside>,
}

impl Level {
    /// Opens the scene file `file` into `world`, as [`Level::open_as`] does, and the parts that it
    /// names, with the texts that they hold.
    pub(crate) fn open(
        world: &mut World,
        scenes: &mut SceneLibrary,
        file: &Path,
        key: &str,
    ) -> Result<Self, EditError> {
        let text = read(file)?;
        of_this_layout(file, &text)?;
        let id = id_of(directory_of(file), file)?;
        let mut files = vec![LevelFile::new(id, file.to_owned(), text)];
        for (scene, part) in parts_of(file, &files[0].text)? {
            let text = read(&part)?;
            of_this_layout(&part, &text)?;
            files.push(LevelFile::new(scene, part, text));
        }
        Self::open_as(world, scenes, key, files)
    }

    /// Opens a level into `world` as if `files` held what they say, texts of the layout now, the
    /// level's own first, spawned under `key`, the prefabs that it places resolved through
    /// `scenes`.
    pub(crate) fn open_as(
        world: &mut World,
        scenes: &mut SceneLibrary,
        key: &str,
        files: Vec<LevelFile>,
    ) -> Result<Self, EditError> {
        let own = files.first().expect("a level has a file of its own");
        let (id, file) = (own.scene, own.file.clone());
        hold(scenes, &files);
        let scene = scenes
            .resolve(world.registry(), id)
            .map_err(EditError::Scene)?;
        world
            .spawn_scene(key, &scene)
            .map_err(|error| EditError::Spawn(Box::new(error)))?;
        let mut level = Self {
            id,
            whole: whole(&file),
            file,
            key: key.to_owned(),
            files,
        };
        level.take_what_the_world_writes(world);
        Ok(level)
    }

    /// The texts are those of `world` as it is: what it writes of each is what they are compared
    /// with from now on.
    pub(crate) fn take_what_the_world_writes(&mut self, world: &mut World) {
        // One file is written whenever it is asked.
        if self.files.len() == 1 {
            return;
        }
        // A world that cannot be written says so when it is saved.
        let written = self.root(world).and_then(|root| {
            let written = world.write_scene(root).map_err(EditError::Write)?;
            Ok(written)
        });
        let Ok(written) = written else {
            return;
        };
        let mut parts = written.parts;
        for (index, file) in self.files.iter_mut().enumerate() {
            file.written = if index == 0 {
                Some(written.text.clone())
            } else {
                let part = parts.iter_mut().find(|part| part.scene == file.scene);
                part.map(|part| std::mem::take(&mut part.text))
            };
        }
    }

    fn root(&self, world: &World) -> Result<slime_world::Entity, EditError> {
        let id = PersistentId::new([self.key.as_str()]);
        world.find(&id).ok_or(EditError::NoLevel(id))
    }

    /// The directory of the level's own file, from which its parts' paths start.
    pub(crate) fn directory(&self) -> &Path {
        self.file.parent().unwrap_or(Path::new(""))
    }

    /// The path of `file`, one of the level's, from the level's directory, with `/`.
    pub(crate) fn path_of(&self, file: &Path) -> String {
        let path = file.strip_prefix(self.directory()).unwrap_or(file);
        let parts = path.components();
        let parts = parts.filter(|part| !matches!(part, Component::CurDir));
        let parts = parts.map(|part| part.as_os_str().to_string_lossy());
        parts.collect::<Vec<_>>().join("/")
    }

    /// The files of the level as `world` has it, its own first, each with its scene and its path:
    /// those of the parts that steps added since it was last written, too.
    fn places(&self, world: &World) -> Vec<(AssetId, PathBuf)> {
        let parts = world.parts(&self.key).map(|part| {
            let known = self.files.iter().find(|file| file.scene == part.scene);
            let file = known.map_or_else(
                || self.directory().join(part.path.unwrap_or(part.id)),
                |known| known.file.clone(),
            );
            (part.scene, file)
        });
        std::iter::once((self.id, self.file.clone()))
            .chain(parts)
            .collect()
    }

    /// The files of the level as `world` has it, for people: those of its last writing, and those
    /// that steps added since.
    pub(crate) fn paths(&self, world: &World) -> Vec<PathBuf> {
        let places = self.places(world).into_iter();
        places.map(|(_, file)| file).collect()
    }

    /// Whether the level can have a file at `path`, relative to its own and written with `/`,
    /// beside those that it has: a scene file within the level's directory, whose name no other
    /// has, on a system that tells no capital from a small letter too. It does not look at the
    /// disk, so that a step that added the file is played again once the file is there.
    pub(crate) fn takes_file(&self, world: &World, path: &str) -> Result<(), String> {
        let name = path.strip_suffix(".scene").unwrap_or_default();
        let plain = |part: &str| {
            !part.is_empty()
                && !part.starts_with(['.', ' '])
                && !part.ends_with(['.', ' '])
                && part
                    .chars()
                    .all(|c| !c.is_control() && !r#"\:*?"<>|"#.contains(c))
                && !is_a_device(part)
        };
        if !name.split('/').all(plain) {
            return Err(format!(
                "`{path}` is not the path of a scene file within the level's directory: \
                 `north.scene`, `parts/north.scene`"
            ));
        }
        if let Some(long) = path.split('/').find(|part| part.len() > MAX_NAME) {
            return Err(format!(
                "`{long}` is a name of {} bytes, past the {MAX_NAME} that a level's file takes",
                long.len()
            ));
        }
        let taken = |file: &Path| self.path_of(file).to_lowercase() == path.to_lowercase();
        if self.paths(world).iter().any(|file| taken(file)) {
            return Err(format!("the level has the file `{path}` already"));
        }
        Ok(())
    }

    /// The level's files as writing it from `world` would leave them, without writing it.
    fn drafts(&self, world: &mut World) -> Result<Drafts, EditError> {
        let root = self.root(world)?;
        let places = self.places(world);
        let several = places.len() > 1 || self.files.len() > 1;
        let written = world.write_scene(root).map_err(EditError::Write)?;
        let mut texts = vec![written.text];
        texts.extend(written.parts.into_iter().map(|part| part.text));
        // The comments of each file, read once however many files they may go to.
        let commented: Vec<OnceCell<Commented<'_>>> =
            self.files.iter().map(|_| OnceCell::new()).collect();
        let none = Commented::of("", ENTITIES);
        let comments_of = |index: usize| {
            commented[index].get_or_init(|| Commented::of(&self.files[index].text, ENTITIES))
        };
        let files = places.into_iter().zip(texts).map(|((scene, file), text)| {
            let known = self.files.iter().position(|known| known.scene == scene);
            // One file is written as asked, whatever changed.
            if several
                && let Some(known) = known.map(|known| &self.files[known])
                && known.written.as_ref() == Some(&text)
            {
                return Draft {
                    file: known.clone(),
                    changed: false,
                };
            }
            let before = known.map_or(&none, comments_of);
            let others = (0..self.files.len()).filter(|&other| Some(other) != known);
            Draft {
                file: LevelFile {
                    scene,
                    file,
                    text: keep_comments_among(before, others.map(comments_of), &text),
                    written: several.then_some(text),
                },
                changed: true,
            }
        });
        Ok(Drafts {
            files: files.collect(),
            left_out: written.left_out,
        })
    }

    /// The files of the level as writing it from `world` would leave them, each with its scene and
    /// its text, its comments kept, without writing them.
    pub(crate) fn texts(&self, world: &mut World) -> Result<Vec<(AssetId, String)>, EditError> {
        let drafts = self.drafts(world)?.files.into_iter();
        Ok(drafts
            .map(|draft| (draft.file.scene, draft.file.text))
            .collect())
    }

    /// Takes the level as written from `world`, without writing it: what playing a journal again
    /// does where the editor wrote it. Gives how many things of the level its files cannot hold.
    pub(crate) fn take_as_written(&mut self, world: &mut World) -> Result<usize, EditError> {
        let drafts = self.drafts(world)?;
        let left_out = drafts.left_out.len();
        self.files = files_of(drafts);
        Ok(left_out)
    }

    /// The path of each file of the level, as [`Level::path_of`] gives it, and the fingerprint of its
    /// text.
    pub(crate) fn fingerprints(&self) -> impl Iterator<Item = (String, String)> {
        self.files.iter().map(|file| {
            let fingerprint = slime_cook::ids::fingerprint(file.text.as_bytes());
            (self.path_of(&file.file), fingerprint)
        })
    }

    /// Takes the text that each file holds on the disk as the one that the editor wrote there last.
    pub(crate) fn read_again(&mut self) -> Result<(), EditError> {
        for file in &mut self.files {
            file.text = read(&file.file)?;
        }
        Ok(())
    }

    /// Writes the level back to its files from `world`, all of them or none ([`saving::save`]):
    /// those that changed. `ready` is called once nothing refuses it, before anything is written.
    pub(crate) fn write(
        &mut self,
        world: &mut World,
        scenes: &mut SceneLibrary,
        ready: impl FnOnce() -> Result<(), EditError>,
        guard: Guard<'_>,
    ) -> Result<Saved, EditError> {
        // What the last save left to do, first: it may be of the files that this one changes.
        let before = saving::finish(&self.file, guard)?;
        if let Some((path, why)) = before.waiting.into_iter().next() {
            return Err(EditError::Io {
                path,
                error: io::Error::other(why),
            });
        }
        let drafts = self.drafts(world)?;
        for Draft { file, changed } in &drafts.files {
            if !changed {
                continue;
            }
            // The comments kept are not in what the world counted as it wrote; and the next journal
            // starts with the file's text, which it escapes.
            let read =
                slime_serialize::within_limits(&file.text).map_err(|error| error.to_string());
            let kept = JournalFile {
                scene: Some(file.scene),
                path: self.path_of(&file.file),
                text: file.text.clone(),
            };
            let kept = || journal::file_entry(world, &kept).map_err(|error| error.to_string());
            if let Err(why) = read.and_then(|()| kept()) {
                let path = file.file.clone();
                return Err(EditError::TooLarge { path, why });
            }
        }
        let mut saved = Saved::default();
        let changes = self.changes(&drafts, &mut saved)?;
        if !saved.apart.is_empty() {
            self.still_reads(world, scenes, &drafts, &saved.apart)?;
        }
        if !changes.is_empty() {
            ready()?;
        }
        let finished = saving::save(&self.file, &changes, guard)?;
        saved.waiting = finished.waiting;
        saved.files = finished
            .changed
            .into_iter()
            .filter(|file| file.extension().is_none_or(|extension| extension != "meta"))
            .collect();
        saved.left_out.clone_from(&drafts.left_out);
        self.files = files_of(drafts);
        Ok(saved)
    }

    /// What writing `drafts` changes on the disk, each file as it is there now, with its metadata
    /// file for one made or withdrawn; `saved` takes the files that another program changed and
    /// that it leaves as they are.
    ///
    /// # Errors
    ///
    /// [`EditError::Changed`] for a file to change that is not what the editor last read or wrote,
    /// and [`EditError::Taken`] for a file to make whose place another has.
    fn changes(&self, drafts: &Drafts, saved: &mut Saved) -> Result<Vec<Change>, EditError> {
        let mut changes = Vec::new();
        for Draft {
            file: draft,
            changed,
        } in &drafts.files
        {
            let after = Some(draft.text.clone());
            let known = self.files.iter().find(|known| known.scene == draft.scene);
            // A link put there since may lead to a pipe, whose reading never ends.
            if known.is_some() && !holds(directory_of(&self.file), &draft.file) {
                return Err(EditError::LinkOutside(draft.file.clone()));
            }
            match known {
                Some(known) => {
                    let now = text_of(&draft.file)?;
                    let as_left = now.as_ref() == Some(&known.text);
                    match (changed, as_left) {
                        (true, false) => return Err(EditError::Changed(draft.file.clone())),
                        (false, false) => saved.apart.push(draft.file.clone()),
                        (true, true) if now != after => changes.push(Change {
                            file: draft.file.clone(),
                            before: now,
                            after,
                        }),
                        // One file is written as asked, though it holds the same.
                        (true, true) if self.files.len() == 1 && drafts.files.len() == 1 => {
                            changes.push(Change {
                                file: draft.file.clone(),
                                before: now,
                                after,
                            });
                        }
                        _ => {}
                    }
                }
                None => {
                    let metadata = slime_cook::scan::metadata_path(&draft.file);
                    let id = slime_cook::metadata::write(draft.scene);
                    for (file, after) in [(metadata, id), (draft.file.clone(), draft.text.clone())]
                    {
                        // A link put there may lead to a pipe, whose reading never ends.
                        if !holds(directory_of(&self.file), &file) {
                            return Err(EditError::Taken(file));
                        }
                        match text_of(&file)? {
                            Some(now) if now == after => {}
                            Some(_) => return Err(EditError::Taken(file)),
                            None => changes.push(Change {
                                file,
                                before: None,
                                after: Some(after),
                            }),
                        }
                    }
                }
            }
        }
        // The files of the parts that undoing took out of the level, which a step made: withdrawn
        // while they hold what the editor wrote there, and left to who changed them otherwise.
        let stays = |file: &&LevelFile| {
            let mut drafts = drafts.files.iter();
            drafts.any(|draft| draft.file.scene == file.scene)
        };
        for gone in self.files.iter().filter(|file| !stays(file)) {
            if text_of(&gone.file)?.as_ref() != Some(&gone.text) {
                saved.apart.push(gone.file.clone());
                continue;
            }
            let metadata = slime_cook::scan::metadata_path(&gone.file);
            for file in [gone.file.clone(), metadata] {
                if let Some(before) = text_of(&file)? {
                    changes.push(Change {
                        file,
                        before: Some(before),
                        after: None,
                    });
                }
            }
        }
        Ok(changes)
    }

    /// Refuses `drafts` when the level would not be whole with what the files `apart`, which
    /// another program changed and which are not written, hold now: the level is read as opening it
    /// again would, its parts those that its own file names on the disk, as a merge may add, move or
    /// take out some.
    ///
    /// # Errors
    ///
    /// [`EditError::Disagrees`] when it would not read; [`EditError::Unnamed`] for a file to write
    /// that it would not name, whose entities would be in no level; and those of a file that cannot
    /// be found or read.
    fn still_reads(
        &self,
        world: &World,
        scenes: &mut SceneLibrary,
        drafts: &Drafts,
        apart: &[PathBuf],
    ) -> Result<(), EditError> {
        let disagrees = |error: SceneError| EditError::Disagrees {
            file: apart[0].clone(),
            error: Box::new(error),
        };
        let (own, parts) = drafts.files.split_first().expect("a level's own file");
        let mut own = own.file.clone();
        if apart.contains(&own.file) {
            own.text = read(&own.file)?;
        }
        let outline =
            slime_world::outline(&own.file.display().to_string(), &own.text).map_err(disagrees)?;
        let mut files = vec![own];
        let theirs = apart.contains(&files[0].file);
        for part in &outline.parts {
            let draft = parts.iter().find(|draft| draft.file.scene == part.scene);
            // Another program's own file may give the part another path, while a file of its ID stays
            // where it was: what is written there, the level would not read.
            if let Some(draft) = draft.filter(|draft| theirs && draft.changed)
                && part_file(&self.file, &outline, &part.id, part.scene)? != draft.file.file
            {
                return Err(EditError::Unnamed {
                    level: self.file.clone(),
                    file: draft.file.file.clone(),
                });
            }
            files.push(match draft {
                Some(draft) if !apart.contains(&draft.file.file) => draft.file.clone(),
                _ => {
                    let file = part_file(&self.file, &outline, &part.id, part.scene)?;
                    let text = read(&file)?;
                    LevelFile::new(part.scene, file, text)
                }
            });
        }
        let named = |draft: &&Draft| files.iter().any(|file| file.scene == draft.file.scene);
        if let Some(draft) = parts.iter().find(|draft| draft.changed && !named(draft)) {
            return Err(EditError::Unnamed {
                level: self.file.clone(),
                file: draft.file.file.clone(),
            });
        }
        hold(scenes, &files);
        let read = scenes.resolve(world.registry(), self.id);
        let editors: Vec<LevelFile> = drafts.files.iter().map(|each| each.file.clone()).collect();
        hold(scenes, &editors);
        read.map(drop).map_err(disagrees)
    }

    /// Compares the files of the disk with the level played again from a journal, which `world`
    /// holds: as the editor left them, or as writing the level now would, where a crash came
    /// between the two and the journal's mark, which it takes then. Gives, if it did, how many things
    /// of the level the files could not hold.
    ///
    /// # Errors
    ///
    /// [`EditError::Changed`] for a file that holds neither, and that the steps changed since the
    /// level was written.
    pub(crate) fn meet_the_disk(&mut self, world: &mut World) -> Result<Option<usize>, EditError> {
        let mut as_left = true;
        for file in &self.files {
            as_left &= text_of(&file.file)?.as_ref() == Some(&file.text);
        }
        if as_left {
            return Ok(None);
        }
        let own = || EditError::Changed(self.file.clone());
        // What cannot be written was not.
        let drafts = self.drafts(world).map_err(|_| own())?;
        let (mut left, mut written) = (None, None);
        for Draft { file, .. } in drafts.files.iter().filter(|draft| draft.changed) {
            let now = text_of(&file.file)?;
            let known = self.files.iter().find(|known| known.scene == file.scene);
            if now.as_ref() != known.map(|known| &known.text) {
                left.get_or_insert_with(|| file.file.clone());
            }
            if now.as_ref() != Some(&file.text) {
                written.get_or_insert_with(|| file.file.clone());
            }
        }
        match (left, written) {
            // Nothing of the steps is at stake: another program changed the other files, which the
            // next save looks at.
            (None, _) => {
                tracing::warn!(
                    level = %self.file.display(),
                    "a file of the level changed apart from the editor, which shows it as its journal \
                     holds it: write the level, and open it again"
                );
                Ok(None)
            }
            (Some(_), None) => {
                let left_out = drafts.left_out.len();
                self.files = files_of(drafts);
                Ok(Some(left_out))
            }
            (Some(file), Some(_)) => Err(EditError::Changed(file)),
        }
    }
}

/// The files that writing `drafts` leaves.
fn files_of(drafts: Drafts) -> Vec<LevelFile> {
    drafts.files.into_iter().map(|draft| draft.file).collect()
}

/// Holds `files` in `scenes`, each under its asset ID and by its name.
fn hold(scenes: &mut SceneLibrary, files: &[LevelFile]) {
    for file in files {
        let name = file.file.file_name().map_or_else(
            || file.file.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        scenes.insert_file(file.scene, name, file.text.clone());
    }
}

/// Refuses the level's own file `file` if it is a link that leads out of its directory: a folder made
/// by someone else could so have a level elsewhere written. A person's own link is told where it
/// leads, and the level opens there.
pub(crate) fn not_led_out(file: &Path) -> Result<(), EditError> {
    if !file.is_symlink() || holds(directory_of(file), file) {
        return Ok(());
    }
    let (path, level) = (file.to_owned(), file.to_owned());
    match fs::canonicalize(file) {
        Ok(to) => Err(EditError::LevelLinked { level, to }),
        // It leads nowhere, among others.
        Err(error) => Err(EditError::Io { path, error }),
    }
}

/// The asset ID of the scene file `file` of the level of the directory `level_s`, which its metadata
/// file gives.
pub(crate) fn id_of(level_s: &Path, file: &Path) -> Result<AssetId, EditError> {
    let metadata = slime_cook::scan::metadata_path(file);
    if !holds(level_s, &metadata) {
        return Err(EditError::LinkOutside(metadata));
    }
    slime_cook::metadata::read(&read(&metadata)?).map_err(|error| EditError::Metadata {
        path: metadata,
        error,
    })
}

/// The files of the parts that the level `file` names, `text` its own, in their order, each with
/// its scene: at the path that the level's table of assets gives, within the level's directory,
/// where the metadata file there has the part's ID, else the scene file of the level's directory
/// that has it, as one moved since does.
fn parts_of(file: &Path, text: &str) -> Result<Vec<(AssetId, PathBuf)>, EditError> {
    // Read a second time for its parts, which few levels have.
    if !text.contains("parts") {
        return Ok(Vec::new());
    }
    let outline =
        slime_world::outline(&file.display().to_string(), text).map_err(EditError::Scene)?;
    let parts = outline.parts.iter();
    parts
        .map(|part| Ok((part.scene, part_file(file, &outline, &part.id, part.scene)?)))
        .collect()
}

/// The file of the part `part` of the level `level`, whose scene is `scene`, as [`parts_of`] finds
/// it, `outline` the level's.
fn part_file(
    level: &Path,
    outline: &SceneOutline,
    part: &str,
    scene: AssetId,
) -> Result<PathBuf, EditError> {
    let beside = level.parent().unwrap_or(Path::new(""));
    let mut assets = outline.assets.iter();
    let path = assets.find_map(|asset| asset.path.as_ref().filter(|_| asset.id == scene));
    let directory = directory_of(level);
    // A level comes with a folder, which anyone may have made: outside it, nothing is even read.
    let outside = path.is_some_and(|path| !within(directory, path));
    let there = path.filter(|_| !outside).map(|path| beside.join(path));
    let id = there.as_ref().map(|there| id_of(directory, there));
    if let (Some(there), Some(Ok(id))) = (there, &id)
        && *id == scene
    {
        return Ok(there);
    }
    found_within(level, scene).ok_or_else(|| {
        if let Some(Err(link @ EditError::LinkOutside(_))) = id {
            return link;
        }
        let (level, part) = (level.to_owned(), part.to_owned());
        match path.cloned() {
            Some(path) if outside => EditError::PartOutside { level, part, path },
            path => EditError::NoPartFile { level, part, path },
        }
    })
}

/// The scene file of the directory of the level `level`, or of one inside it, whose metadata file
/// gives the ID `scene`.
pub(crate) fn found_within(level: &Path, scene: AssetId) -> Option<PathBuf> {
    let directory = directory_of(level);
    let mut files = scenes_within(directory).into_iter();
    let found = files.find(|file| id_of(directory, file).is_ok_and(|id| id == scene))?;
    Some(match found.strip_prefix(".") {
        // The level's path names no directory: nor do its parts'.
        Ok(within)
            if level
                .parent()
                .is_none_or(|parent| parent.as_os_str().is_empty()) =>
        {
            within.to_owned()
        }
        _ => found,
    })
}

/// Whether the file at `path`, written with `/`, from the directory `directory`, is in it or in one
/// inside it: `path` neither starts elsewhere nor goes up, and no link on its way, the file itself
/// included, leads out. The file, and directories on its way, may not be there yet; a link that
/// leads nowhere may lead out later, and is refused.
pub(crate) fn within(directory: &Path, path: impl AsRef<Path>) -> bool {
    let mut file = directory.to_owned();
    for part in path.as_ref().components() {
        match part {
            Component::CurDir => continue,
            // Reading a device may never end.
            Component::Normal(name) if !(cfg!(windows) && is_a_device(&name.to_string_lossy())) => {
                file.push(name);
            }
            _ => return false,
        }
        match fs::symlink_metadata(&file) {
            // Asked where a link is alone: a few of Windows' volumes give no whole path.
            Ok(there) if there.is_symlink() => {
                let (whole, led) = (fs::canonicalize(directory), fs::canonicalize(&file));
                if !matches!((whole, led), (Ok(whole), Ok(led)) if led.starts_with(&whole)) {
                    return false;
                }
            }
            Ok(_) => {}
            // Nor is anything below it.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return false,
        }
    }
    true
}

/// Whether `file`, whose path starts with that of the directory `directory`, but where that is `.`,
/// is in it, as [`within`] says.
pub(crate) fn holds(directory: &Path, file: &Path) -> bool {
    within(directory, file.strip_prefix(directory).unwrap_or(file))
}

/// The scene files of the directory `directory` and of those inside it, but what cannot be read.
fn scenes_within(directory: &Path) -> Vec<PathBuf> {
    let (files, unread) = slime_cook::scan::readable_scene_files(directory);
    for error in unread {
        tracing::warn!("{error}: passed over in the search of the level's files");
    }
    files
}

/// The directory of the file `file`, as the system takes it: `.` for a name alone.
pub(crate) fn directory_of(file: &Path) -> &Path {
    match file.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// Whether Windows takes the name `name`, whatever follows its first dot, for a device, `nul`: a
/// file of that name is there no file.
fn is_a_device(name: &str) -> bool {
    let name = name.split('.').next().unwrap_or(name).trim_end();
    let name = name.to_ascii_lowercase();
    // Windows takes a superscript digit for the digit.
    let numbered = |of: &str| {
        let mut number = name.strip_prefix(of).unwrap_or_default().chars();
        matches!(
            (number.next(), number.next()),
            (Some('1'..='9' | '¹' | '²' | '³'), None)
        )
    };
    ["con", "prn", "aux", "nul"].contains(&name.as_str()) || numbered("com") || numbered("lpt")
}

/// The level that the scene file `file` is a part of, if one names it: among the scene files of
/// `sources` and of the directories inside it, of `file`'s own directory and of those inside it, and
/// of each directory above, without the others inside that one.
pub(crate) fn level_of_part(sources: Option<&Path>, file: &Path) -> Option<PathBuf> {
    let id = id_of(directory_of(file), file).ok()?;
    let written = id.to_string();
    let names_it = |level: &PathBuf| {
        // A file that does not hold the ID, which most do not, is not read further.
        slime_files::read_text(level, MAX_FILE).is_ok_and(|text| {
            text.contains(&written)
                && slime_world::outline("", &text)
                    .is_ok_and(|outline| outline.parts.iter().any(|part| part.scene == id))
        })
    };
    let within = sources.into_iter().chain([directory_of(file)]);
    let found = within.flat_map(scenes_within).find(names_it);
    let whole = whole(file);
    let above = || {
        let mut above = whole.ancestors().skip(2);
        above.find_map(|directory| {
            let entries = fs::read_dir(directory).ok()?.flatten();
            let mut scenes = entries.map(|entry| entry.path()).filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "scene")
                    && path.is_file()
            });
            scenes.find(names_it)
        })
    };
    found.or_else(above)
}

/// Refuses `text`, which the level's file `file` holds, if it is of an earlier layout: writing the
/// level would convert it, which the user did not ask for.
pub(crate) fn of_this_layout(file: &Path, text: &str) -> Result<(), EditError> {
    match upgrade_scene(&file.display().to_string(), text) {
        Ok(None) => Ok(()),
        Ok(Some(_)) => Err(EditError::EarlierLayout(file.to_owned())),
        Err(error) => Err(EditError::Scene(error)),
    }
}

/// Writes `bytes` to `file` whole or not at all ([`slime_files::write`]), as the editor writes every
/// file it keeps: a level, a journal's start, a layout, the keys, the speeds, the recent levels. A
/// file written whose directory cannot be synced is written, and the log says that a power cut may
/// bring back what it held before: an editor that took it as not written would refuse the level that
/// it wrote as changed by another program.
///
/// # Errors
///
/// When the file is not written, the file system's error, which does not name it: the caller does.
pub(crate) fn write_whole(file: &Path, bytes: &[u8]) -> io::Result<()> {
    if_unwritten(slime_files::write(file, bytes))
}

/// As [`write_whole`], in place of the text `before` alone, none for a file that is not there:
/// looked at once `after` is on the disk beside it, just before it takes its place, since forcing
/// it there may take seconds. Another text is another program's, which stays, with an error.
pub(crate) fn write_over(file: &Path, before: Option<&str>, after: &str) -> io::Result<()> {
    let still = || {
        let now = text_of(file).map_err(io::Error::other)?;
        if now.as_deref() == before || now.as_deref() == Some(after) {
            return Ok(());
        }
        Err(io::Error::other(saving::CHANGED_MEANWHILE))
    };
    if_unwritten(slime_files::write_if(file, after.as_bytes(), still))
}

/// The error of a file that is not written; one whose directory alone cannot be synced is.
fn if_unwritten(written: Result<(), slime_files::WriteError>) -> io::Result<()> {
    match written {
        Err(error) if error.is_written() => {
            tracing::warn!("{error}");
            Ok(())
        }
        Err(slime_files::WriteError::NotWritten { source, .. }) => Err(source),
        written => written.map_err(io::Error::from),
    }
}

/// The whole path of the file `file`, without a link or a `..`, as a journal names its level; `file`
/// itself if it cannot be found.
pub(crate) fn whole(file: &Path) -> PathBuf {
    fs::canonicalize(file).unwrap_or_else(|_| file.to_owned())
}

/// The most bytes that the editor reads of a level's file, or of a metadata file: what a document
/// holds.
pub(crate) const MAX_FILE: u64 = slime_serialize::MAX_SIZE as u64;

/// `path` on a line of a list that the user's state directory keeps; none for one that a line cannot
/// hold, which would be read back as others.
pub(crate) fn as_line(path: &Path) -> Option<&str> {
    path.to_str().filter(|path| !path.contains(['\n', '\r']))
}

/// The text of the file `path`, of a level or a metadata file, a file and [`MAX_FILE`] at most: a
/// level's folder may come from someone else.
pub(crate) fn read(path: &Path) -> Result<String, EditError> {
    slime_files::read_text(path, MAX_FILE).map_err(|error| EditError::Io {
        path: path.to_owned(),
        error,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_within_a_directory_that_it_does_not_leave() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-within-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        let (level, outside) = (directory.join("level"), directory.join("outside"));
        for made in [&level.join("parts"), &outside] {
            fs::create_dir_all(made).expect("a directory of the test's own");
        }
        let mut paths = vec![
            ("yard.scene", true),
            ("./yard.scene", true),
            ("parts/north.scene", true),
            // Not there yet.
            ("more/of/them/north.scene", true),
            ("..yard.scene", true),
            ("../yard.scene", false),
            ("../level/yard.scene", false),
            ("parts/../../outside/yard.scene", false),
            ("/yard.scene", false),
        ];
        #[cfg(windows)]
        paths.extend([
            (r"parts\north.scene", true),
            (r"..\yard.scene", false),
            (r"parts\..\..\outside\yard.scene", false),
            (r"C:\yard.scene", false),
            // From the directory that the drive is at.
            ("C:yard.scene", false),
            (r"\yard.scene", false),
            (r"\\server\share\yard.scene", false),
            (r"\\?\C:\yard.scene", false),
            ("con.scene", false),
        ]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(&outside, level.join("out")).expect("linked");
            symlink("parts", level.join("in")).expect("linked");
            symlink(outside.join("none"), level.join("parts/none")).expect("linked");
            fs::write(outside.join("theirs.scene"), "").expect("written");
            fs::write(level.join("parts/ours.scene"), "").expect("written");
            symlink("../outside/theirs.scene", level.join("theirs.scene")).expect("linked");
            symlink("parts/ours.scene", level.join("ours.scene")).expect("linked");
            symlink("made/../../outside", level.join("later")).expect("linked");
            paths.extend([
                ("theirs.scene", false),
                ("in/ours.scene", true),
                ("ours.scene", true),
                // Below a file.
                ("parts/ours.scene/north.scene", false),
                // Leads nowhere, until `made` is there.
                ("later/north.scene", false),
                ("parts/none/north.scene", false),
                ("in/north.scene", true),
                ("out/north.scene", false),
                ("out/more/north.scene", false),
            ]);
        }
        for (path, is_within) in paths {
            assert_eq!(within(&level, path), is_within, "{path}");
        }
        // A link to a directory that is not there: no directory is made through it.
        #[cfg(unix)]
        {
            write_whole(&level.join("parts/none/north.scene"), b"").expect_err("not followed");
            assert!(!outside.join("none").exists());
        }
        // A level opened by its name alone.
        assert!(within(Path::new("."), "yard.scene") && !within(Path::new("."), "../yard.scene"));
        let _ = fs::remove_dir_all(&directory);
    }

    /// The journal is forced to the disk before anything is written, in a level of one file and in
    /// one of several of which one file changes: refused there, the save leaves everything.
    #[test]
    fn nothing_is_written_before_the_journal_is_on_the_disk() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-level-{}", std::process::id()));
        let north = "\n[assets]\n\
                     north = { id = \"00000000-0000-0000-0000-000000000002\", path = \"north.scene\" }\n\n\
                     [parts.north]\nscene = \"north\"\n";
        for parts in ["", north] {
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(&directory).expect("a directory of the test's own");
            let own = format!("layout = 2\n{parts}\n[entities.well]\n");
            for (id, name, text) in [(1, "yard", own.as_str()), (2, "north", "layout = 2\n")] {
                let id = slime_cook::metadata::write(AssetId::from_u128(id));
                fs::write(directory.join(format!("{name}.scene.meta")), id).expect("written");
                fs::write(directory.join(format!("{name}.scene")), text).expect("written");
            }
            let (mut world, mut scenes) = (World::new(), SceneLibrary::new());
            let file = directory.join("yard.scene");
            let mut level = Level::open(&mut world, &mut scenes, &file, "yard").expect("opened");
            let well = PersistentId::new(["yard", "well"]);
            let delete = slime_world::Command::Delete { entity: well };
            world.apply(&delete).expect("applied");
            let refused = || Err(EditError::Empty);
            let mut guard = |_: saving::Operation<'_>| -> io::Result<()> {
                panic!("the disk is touched before the journal is forced to it")
            };
            level
                .write(&mut world, &mut scenes, refused, &mut guard)
                .expect_err("refused");
            assert_eq!(read(&file).expect("read"), own);
            let ready = || Ok(());
            let saved = level.write(&mut world, &mut scenes, ready, &mut saving::free);
            assert_eq!(saved.expect("saved").files, [file]);
        }
        let _ = fs::remove_dir_all(&directory);
    }
}
