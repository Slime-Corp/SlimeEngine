//! How a level opens: its journal found, its cooked data made when it is missing, its editor
//! recovered from the journal. And the level open, as the window shows it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use slime_app::AppError;
use slime_assets::{AssetId, CookedAssets};
use slime_files::HeldFile;
use slime_world::{PersistentId, SceneLibrary, World};

use super::journals::{journal_in, left, whose};
use crate::editor::{Editor, JournalCut};
use crate::error::EditError;
use crate::eyes::Eyes;
use crate::journal::{BroughtBack, Whole};
use crate::program::{Options, Program};
use crate::shared::Shared;
use crate::{journal, level};

/// Why the program has no journal when the environment gives no data directory.
const NO_DATA_DIRECTORY: &str =
    "the environment gives no data directory: give the journal's file with --journal";

/// The level open, as the window shows it: the core alone changes it.
#[derive(Debug, Default)]
pub(crate) struct ShownLevel {
    /// Its scene file, once it is open.
    file: Option<PathBuf>,
    /// The cooked data whose meshes it places, which the viewport loads.
    assets: Option<CookedAssets>,
    /// The prefabs that it can place, each by its asset ID and its name ([`prefabs`]).
    prefabs: Vec<(AssetId, String)>,
    /// How many levels were opened in place of the first, each in a world of its own.
    opened: u64,
    selection: Vec<PersistentId>,
    /// What the user hid and locked in it, forgotten when another opens
    /// (`docs/adr/0169-the-eye-and-the-lock.md`).
    eyes: Eyes,
}

impl ShownLevel {
    /// The level's scene file, once it is open.
    pub(crate) fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    /// The cooked data whose meshes the level places, once a level is open.
    pub(crate) fn assets(&self) -> Option<&CookedAssets> {
        self.assets.as_ref()
    }

    /// The prefabs that the level can place, the cooked data's scenes but the level, each by its
    /// asset ID and its name, the source file that it was cooked from, in their order, listed as
    /// the level opens (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
    pub(crate) fn prefabs(&self) -> &[(AssetId, String)] {
        &self.prefabs
    }

    /// How many levels were opened in place of the first, each in a world of its own, which the
    /// window's world panel follows.
    pub(crate) fn opened(&self) -> u64 {
        self.opened
    }

    /// What is selected.
    pub(crate) fn selection(&self) -> &[PersistentId] {
        &self.selection
    }

    /// What the user hid and locked in the level.
    pub(crate) fn eyes(&self) -> &Eyes {
        &self.eyes
    }

    /// Lets the core hide and lock.
    pub(super) fn eyes_mut(&mut self) -> &mut Eyes {
        &mut self.eyes
    }

    /// Another level took the place of the one open.
    pub(super) fn replaced(&mut self) {
        self.opened += 1;
        self.eyes = Eyes::default();
    }

    /// Lists the prefabs that the level of `editor`, just opened into `world`, can place.
    pub(super) fn list_prefabs(&mut self, editor: &mut Editor, world: &World) {
        let Some(assets) = &self.assets else {
            return;
        };
        // The level, and its parts, which nothing places.
        let mut level = vec![editor.asset()];
        level.extend(world.parts(editor.key()).map(|part| part.scene));
        self.prefabs = prefabs(assets, &level, editor.scenes(), world.registry());
    }

    /// Follows `editor`: the file of its level and what is selected there.
    pub(super) fn follow(&mut self, editor: &Editor) {
        self.file = Some(editor.file().to_owned());
        self.selection = editor.selection().to_vec();
    }

    /// Lists `prefabs`, as if the cooked data held them: for the tests, the window's too, which cook
    /// nothing.
    #[cfg(test)]
    pub(crate) fn hold_prefabs(&mut self, prefabs: Vec<(AssetId, String)>) {
        self.prefabs = prefabs;
    }
}

/// What opens the levels of a program: what it is, how it was run, and where the journals are.
pub(super) struct Opener {
    program: Program,
    options: Options,
    /// The directory of the levels' journals, in the user's data directory; none when the
    /// environment gives none, where `--journal` names the first level's alone.
    journals: Option<PathBuf>,
}

impl Opener {
    pub(super) fn new(program: Program, options: Options, journals: Option<PathBuf>) -> Self {
        Self {
            program,
            options,
            journals,
        }
    }

    /// The level that the program opens first.
    pub(super) fn first_level(&self) -> &Path {
        &self.options.level
    }

    /// Opens the first level into `world`, empty, as the program was run: its editor and its
    /// journal's file. What the user is told of it goes to `shared`.
    pub(super) fn open_first(
        &self,
        shared: &Shared,
        world: &mut World,
    ) -> Result<(Editor, PathBuf), AppError> {
        let Options {
            level,
            journal,
            discard,
            ..
        } = &self.options;
        self.open(shared, world, level, journal.as_deref(), *discard)
    }

    /// Opens the level `level`, whose whole path is `whole`, into a world of its own, given with its
    /// editor and its journal's file. The level that the program opened first keeps the journal that
    /// `--journal` names; another has its own.
    pub(super) fn open_other(
        &self,
        shared: &Shared,
        level: &Path,
        whole: &Path,
    ) -> Result<(World, Editor, PathBuf), AppError> {
        let journal = (whole == level::whole(&self.options.level))
            .then_some(self.options.journal.as_deref())
            .flatten();
        let mut fresh = World::new();
        (self.program.register)(&mut fresh);
        let (editor, journal) = self.open(shared, &mut fresh, level, journal, false)?;
        Ok((fresh, editor, journal))
    }

    /// Registers the program's types in `world`.
    pub(super) fn register(&self, world: &mut World) {
        (self.program.register)(world);
    }

    /// The journal's file of the level `level`, whose whole path is `whole`: `journal` when it is
    /// given, else one of the program's directory of journals ([`journal_in`]).
    /// What the user is told of the journals beside it goes to `shared`.
    fn journal_file(
        &self,
        shared: &Shared,
        world: &World,
        level: &Path,
        whole: &Path,
        journal: Option<&Path>,
    ) -> Result<PathBuf, AppError> {
        if let Some(journal) = journal {
            return Ok(journal.to_owned());
        }
        let id = level::id_of(level::directory_of(level), level)?;
        let directory = self.journals.as_deref().ok_or(NO_DATA_DIRECTORY)?;
        let found = journal_in(directory, &id.to_string(), whole, |file| whose(world, file));
        for (of, journal) in found.others {
            shared.tell(true, left(&of, whole, &journal));
        }
        Ok(found.journal)
    }

    /// Cooks the program's sources, if it names some and the cooked data is missing.
    fn cook_if_missing(&self) -> Result<(), AppError> {
        let Some(sources) = &self.program.sources else {
            return Ok(());
        };
        if self.options.assets.exists() {
            return Ok(());
        }
        tracing::info!(
            sources = %sources.display(),
            cooked = %self.options.assets.display(),
            "the cooked data is missing: the editor cooks it first"
        );
        slime_cook::cook(sources, &self.options.assets).map_err(|error| {
            format!(
                "{} cannot be cooked into {}: {error}",
                sources.display(),
                self.options.assets.display()
            )
        })?;
        Ok(())
    }

    /// Opens the level `level` into `world`, which holds the program's types and nothing else, with
    /// the journal `journal`, or the level's own in the user's data directory, set aside first with
    /// `discard`: its editor, recovered from the journal when it holds steps that the level's file
    /// does not, and its journal's file. `world` holds what was opened when it fails. What the user is told of it goes to
    /// `shared`.
    fn open(
        &self,
        shared: &Shared,
        world: &mut World,
        level: &Path,
        journal: Option<&Path>,
        discard: bool,
    ) -> Result<(Editor, PathBuf), AppError> {
        level::not_led_out(level)?;
        let whole = level::whole(level);
        // A part alone would lose what it names of the other files.
        if let Some(of) = Editor::level_of_part(self.program.sources.as_deref(), level) {
            return Err(EditError::PartAlone {
                part: level.to_owned(),
                level: of,
            }
            .into());
        }
        // A level never cooked has no metadata file yet, which its journal's name needs, nor a save
        // that was cut.
        if !slime_cook::scan::metadata_path(level).exists() {
            self.cook_if_missing()?;
        }
        let journal = self.journal_file(shared, world, level, &whole, journal)?;
        let held = HeldFile::hold(journal.clone())?;
        // Ended once no other editor has the level, whose save it may be, and before the cooker,
        // which refuses a level whose save was cut, and anything else reads it.
        if discard {
            // Said until the person closes it: the level may lack something, or not open.
            if let Some(said) = Editor::give_up_saving(level)? {
                shared.tell(true, said);
            }
        } else {
            Editor::finish_saving(level)?;
        }
        self.cook_if_missing()?;
        let assets = CookedAssets::open(&self.options.assets).map_err(|error| {
            format!(
                "the cooked data in {}: {error}",
                self.options.assets.display()
            )
        })?;
        // The viewport loads the meshes that the level places from the same data.
        shared.borrow_mut().level.assets = Some(assets.clone());
        let scenes = SceneLibrary::of(assets);
        let kept = self.kept(world, &journal, &whole, discard)?;
        let read = match &kept {
            Some(bytes) => read(world, (&journal, &whole), bytes)?,
            None => Read::Anew(Vec::new()),
        };
        let editor = match read {
            Read::GoOn(read) => {
                let kept = (kept.as_deref().unwrap_or_default(), read);
                let editor = self.recover(world, scenes, level, kept, held)?;
                if let Some(JournalCut {
                    line,
                    kept: Some(kept),
                }) = editor.cut()
                {
                    warn(shared, cut(*line, kept));
                }
                editor
            }
            Read::Anew(asides) => {
                let mut editor = Editor::open(world, scenes, level, self.program.key)?;
                // Once the level is open, so that one that does not open leaves no copy at each start.
                for aside in asides {
                    aside.keep(shared, &journal)?;
                }
                editor.keep_journal(world, held)?;
                editor
            }
        };
        tracing::info!(
            level = %level.display(),
            journal = %journal.display(),
            "the editor opened its level"
        );
        Ok((editor, journal))
    }

    /// What the journal `journal` of the level whose whole path is `whole` holds, set aside first
    /// with `discard`; none when there is none.
    ///
    /// # Errors
    ///
    /// For a journal that cannot be read or set aside, one of a later version, or of another level.
    fn kept(
        &self,
        world: &World,
        journal: &Path,
        whole: &Path,
        discard: bool,
    ) -> Result<Option<Vec<u8>>, AppError> {
        let shown = journal.display();
        if discard && fs::symlink_metadata(journal).is_ok() {
            let aside = slime_files::set_aside(journal, "discarded")
                .map_err(|error| format!("{shown} cannot be set aside: {error}"))?;
            tracing::info!(
                journal = %aside.display(),
                "the journal is set aside, for the level to be opened from its file"
            );
        }
        let bytes = match fs::read(journal) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(
                    format!("{shown} cannot be read: {error}; {}", discard_it(journal)).into(),
                );
            }
        };
        // Its version and its level read first, from its text up to a byte that is not UTF-8, so
        // that a later journal is told as later, whatever it holds after its first line.
        match journal::level_of(world, journal::readable(&bytes)) {
            // Refused before anything writes it: a journal whose steps are all written is started
            // anew once it is read.
            Err(later) => {
                return Err(format!(
                    "{shown}: {later}; a later editor wrote it, and it is left as it is: open \
                     the level with that editor, give another journal with --journal, or {}",
                    discard_it(journal)
                )
                .into());
            }
            Ok(Some((key, file)))
                if key != self.program.key || !journal::may_be_of(&file, whole) =>
            {
                return Err(format!(
                    "the journal {shown} is the journal of {file}, not of {}: give the journal \
                     of this level with --journal",
                    whole.display()
                )
                .into());
            }
            Ok(_) => {}
        }
        Ok(Some(bytes))
    }

    /// The editor of the level `level`, recovered into `world` from its journal, `held`, which holds
    /// `bytes`, of which `read` was read, steps that the level's file does not hold among them.
    fn recover(
        &self,
        world: &mut World,
        scenes: SceneLibrary,
        level: &Path,
        (bytes, read): (&[u8], Whole<'_>),
        held: HeldFile,
    ) -> Result<Editor, AppError> {
        let journal = &held.path().to_owned();
        let shown = journal.display();
        let editor = Editor::go_on(world, scenes, level, self.program.key, held, (bytes, read))
            // A journal of another level, or one that cannot be read, is refused above.
            .map_err(|error| match error {
                EditError::Replay { .. } | EditError::Changed(_) | EditError::Journal(_) => {
                    format!(
                        "the journal {shown} holds what the level's file does not, and cannot \
                         be played again: {error}; {}",
                        discard_it(journal)
                    )
                }
                // A disk without room, or a folder that cannot be written: nothing is wrong
                // with the journal, which is not to be set aside.
                EditError::JournalFile { error, .. } => format!(
                    "the journal {shown} holds what the level's file does not, and cannot be \
                     written to go on from it: {error}; it is as it was, and nothing is lost: \
                     start again once it can be written"
                ),
                // Of the level's file, before the journal is read.
                error @ EditError::EarlierLayout(_) => error.to_string(),
                error => format!("the journal {shown} cannot be played again: {error}"),
            })?;
        tracing::info!(
            entries = editor.recovered(),
            done = editor.done().len(),
            unwritten = editor.unwritten(),
            "the editor recovered its journal, which held steps unwritten or unmarked"
        );
        Ok(editor)
    }
}

/// What is made of a journal, as its level opens.
enum Read<'t> {
    /// It holds steps that the level's files do not, with which the editor goes on.
    GoOn(Whole<'t>),
    /// It starts anew from the level's files, once this is kept of it.
    Anew(Vec<Aside>),
}

/// What the person is told of a file kept, given where it is.
type Told = Box<dyn Fn(&Path) -> String>;

/// What is kept of a journal, beside it, before it starts anew.
struct Aside {
    /// What its name says, after the journal's.
    why: String,
    bytes: Vec<u8>,
    /// What the person is told, with the file that keeps it; nothing where it is only a precaution.
    told: Option<Told>,
}

impl Aside {
    fn keep(self, shared: &Shared, journal: &Path) -> Result<(), AppError> {
        let kept = slime_files::copy_aside(journal, &self.why, &self.bytes)
            .map_err(|error| format!("{} cannot be kept aside: {error}", journal.display()))?;
        match self.told {
            Some(told) => warn(shared, told(&kept)),
            None => tracing::info!(kept = %kept.display(), "the journal is kept as it was"),
        }
        Ok(())
    }
}

/// What is made of the journal `journal`, which holds `bytes`, of the level `level`. When all its steps
/// were saved, it starts anew; so it does, its steps kept, when the files hold what they did before
/// its last save: it does not play on them, and nothing says whether that was wanted.
///
/// # Errors
///
/// For a journal that cannot be read and may hold steps never saved.
fn read<'t>(
    world: &World,
    (journal, level): (&Path, &Path),
    bytes: &'t [u8],
) -> Result<Read<'t>, AppError> {
    let mut asides = Vec::new();
    let damaged = |line| Aside {
        why: "cut".to_owned(),
        bytes: bytes.to_owned(),
        told: Some(Box::new(move |kept| cut(line, kept))),
    };
    let read = match journal::whole(world, bytes) {
        Ok(read) => read,
        Err(error) => {
            let text = journal::readable(bytes);
            if text.len() < bytes.len() || journal::unwritten(text) {
                return Err(format!(
                    "the journal {} cannot be read: {error}; {}",
                    journal.display(),
                    discard_it(journal)
                )
                .into());
            }
            return Ok(Read::Anew(vec![damaged(1)]));
        }
    };
    let directory = level::directory_of(level);
    let brought_back = journal::brought_back(&read, |path| {
        let file = level::within(directory, path).then(|| directory.join(path))?;
        let bytes = slime_files::read(&file, level::MAX_FILE).ok()?;
        Some(slime_cook::ids::fingerprint(&bytes))
    });
    // Of files that hold what several saves left, the one that the steps changed may be as it was left:
    // they are played, or refused.
    if read.unwritten() && !matches!(brought_back, Some(BroughtBack::Steps(_))) {
        return Ok(Read::GoOn(read));
    }
    if let Some(line) = read.cut {
        asides.push(damaged(line));
    } else if read.version < Editor::JOURNAL_VERSION && read.entries.len() > 1 {
        asides.push(Aside {
            why: format!("version-{}", read.version),
            bytes: bytes.to_owned(),
            told: None,
        });
    }
    if let Some(brought_back) = brought_back {
        let (bytes, how) = match brought_back {
            BroughtBack::Steps(journal) => (
                journal.into_bytes(),
                "open the level with it, by --journal, to bring them back",
            ),
            BroughtBack::Apart => (
                bytes.to_owned(),
                "the files no longer fit together for it to be played",
            ),
        };
        asides.push(Aside {
            why: "unsaved".to_owned(),
            bytes,
            told: Some(Box::new(move |kept| {
                format!(
                    "This level's files hold what they did before the editor last saved them, as a \
                     crash of the system or another program may bring back. {} keeps the steps that \
                     they lack: {how}",
                    kept.display()
                )
            })),
        });
    }
    Ok(Read::Anew(asides))
}

/// Tells the person `text`, until they close it, and the log, for who runs the editor without a window.
fn warn(shared: &Shared, text: String) {
    tracing::warn!("{text}");
    shared.tell(true, text);
}

/// What the person is told of a journal that could not be read from its line `line` on, kept as `kept`.
fn cut(line: usize, kept: &Path) -> String {
    format!(
        "This level's journal is damaged, as a crash of the system may leave it: every step before \
         its line {line} is kept, and what follows could not be read. {} keeps the journal as it was",
        kept.display()
    )
}

/// What the user is told to do about the journal `journal` to open its level without it.
fn discard_it(journal: &Path) -> String {
    format!(
        "start with --discard to open the level from its file, {} set aside",
        journal.display()
    )
}

/// The prefabs of `assets` that a level of the files `level` can place: the scenes and the scene
/// files but those, each named by its source file, in their order; a file of several scenes,
/// as a glTF file may be, names each by the file and the scene's name, `props.glb: tree`, which
/// `scenes` resolves, or its asset ID where it cannot.
pub(super) fn prefabs(
    assets: &CookedAssets,
    level: &[AssetId],
    scenes: &mut SceneLibrary,
    registry: &slime_reflect::Registry,
) -> Vec<(AssetId, String)> {
    let mut prefabs: Vec<(AssetId, String)> = assets
        .manifest()
        .iter()
        .filter(|(id, entry)| !level.contains(id) && entry.kind.is_scene())
        .map(|(id, entry)| (id, entry.source.clone()))
        .collect();
    prefabs.sort_by(|a, b| a.1.cmp(&b.1));
    let shared: Vec<bool> = prefabs
        .iter()
        .map(|(_, source)| prefabs.iter().filter(|(_, other)| other == source).count() > 1)
        .collect();
    for ((id, name), shared) in prefabs.iter_mut().zip(shared) {
        if shared {
            let scene = scenes
                .resolve(registry, *id)
                .map_or_else(|_| id.to_string(), |scene| scene.name().to_owned());
            *name = format!("{name}: {scene}");
        }
    }
    prefabs
}
