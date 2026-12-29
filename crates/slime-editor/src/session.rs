//! The editor's core as the simulation of its program: the editor of the level that is open, its
//! journal, and the one handler of what the window and the development channel ask but a page
//! of the journal, which changes nothing (`docs/adr/0135-the-editors-program.md`,
//! `docs/adr/0156-the-editors-window-and-its-operations.md`,
//! `docs/adr/0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md`).

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use slime_app::{AppError, Editing, GameCommand, Simulation, SimulationContext, Waker};
use slime_assets::{AssetId, CookedAssets};
use slime_channel::page::Page;
use slime_channel::{
    AgentLimit, Author, Edit, EditorFile, EditorHistory, Named, Reply, StepAgent, StepAuthor,
    StepAuthors, actions, written_in_words,
};
use slime_files::HeldFile;
use slime_reflect::Reflect;
use slime_render::glam::DVec3;
use slime_world::{
    Command, Entity, GlobalTransform, Name, PersistentId, SceneLibrary, Transform, World,
};
use slime_world_render::Picker;
use uwui::action::Origin;
use uwui::agents::actions::Offer;
use uwui::declaration::Call;

use crate::arrange::Way;
use crate::editor::{EditError, Editor, Saved};
use crate::eyes::Eyes;
use crate::history::HistoryStep;
use crate::operation::{self, Changes, Operation};
use crate::play::{Control, Event, Game, Player};
use crate::program::{Options, Program};
use crate::proposal::{Outcome, Proposals, Side, paragraph};
use crate::seen::{Agents, Moment};
use crate::shared::{
    Asked, BuildMark, CONSOLE_LINES, Notice, Playing, Request, Shared, ShownLook, ShownProposal,
    ShownStep, State, named_agent, origin_of,
};
use crate::signature::Signature;
use crate::{arrange, handles};
use crate::{journal, level, panels, recent};

/// Why the editor answers nothing of its level yet.
const NOT_OPENED: &str = "the editor has not opened its level";

/// Why the program has no journal when the environment gives no data directory.
const NO_DATA_DIRECTORY: &str =
    "the environment gives no data directory: give the journal's file with --journal";

/// The directory of the user's data and state directories where the editor keeps its journals and
/// its lists of recent levels.
pub(crate) const DIRECTORY: &str = "slime-editor";

/// Of how many people and agents the editor keeps the last operation that made a step, which
/// `edit.repeat` runs again: past it, the agent that made a step the longest ago has none. The
/// person always keeps theirs.
const REPEATERS: usize = 16;

/// What the first run of a program tells the user, once: the palette's chord, as the platform
/// writes it.
fn hint() -> String {
    let chord = uwui::shortcuts::shown("Primary+Shift+P", uwui::shortcuts::Platform::BUILT)
        .expect("a chord");
    format!("{chord} finds every operation of the editor by its name.")
}

/// The editor's program as a simulation: the editor's core, once a level is opened.
pub(crate) struct Session {
    program: Program,
    options: Options,
    editor: Option<Editor>,
    journal: PathBuf,
    /// Why the journal cannot be written, once it could not: the program stops at the next frame,
    /// so as not to go on with what a crash would lose.
    broken: Option<String>,
    /// What the core shares with the window.
    shared: Shared,
    /// Whether an operation asked the program to quit, which the next update does.
    quit: bool,
    /// The file of the levels opened last, in the user's state directory; none to keep no list.
    recent: Option<PathBuf>,
    /// The directory of the levels' journals, in the user's data directory; none when the
    /// environment gives none, where `--journal` names the first level's alone.
    journals: Option<PathBuf>,
    /// What casts the rays that drop what is selected, made at the first drop
    /// (`edit.drop`).
    picker: Option<Picker>,
    /// The last operation that made a step for each of those who asked for one, the latest last, at
    /// most [`REPEATERS`]: `edit.repeat` runs again that of who asks it, never another's.
    last: Vec<(Option<Author>, Call)>,
    /// The game that Play runs, while it runs, and how many times Play started, which names its
    /// directories (`docs/adr/0164-play.md`).
    player: Option<Player>,
    plays: u32,
    /// What Play told and the editor has not followed yet, the oldest first.
    told: Vec<Event>,
    /// What wakes the program's loop from Play's thread, as the program starts.
    waker: Option<Waker>,
    /// Where the game that Play runs listens, and its token, once it runs.
    played: Option<(String, String)>,
    /// What the agents propose, and the person's look at it.
    proposals: Proposals,
    /// What each agent saw last of the history and the selection, and what it copied.
    agents: Agents,
}

impl Session {
    /// Lets the check of a proposal take `most`, and the next one wait `resting` times as long: a
    /// test's answer is no matter of how busy its machine is.
    #[cfg(test)]
    pub(crate) fn check_proposals_within(&mut self, most: std::time::Duration, resting: u32) {
        self.proposals.most = most;
        self.proposals.resting = resting;
    }

    /// The files of the level open, as Play writes them.
    #[cfg(test)]
    pub(crate) fn texts(&mut self, world: &mut World) -> Vec<(AssetId, String)> {
        let editor = self.editor().expect("a level open");
        editor.texts(world).expect("written")
    }

    /// The session of `program`, run with `options`, sharing `shared` with its window, keeping
    /// the levels opened last in `recent` and the levels' journals in `journals`, but the one that
    /// `--journal` names.
    pub(crate) fn new(
        program: &Program,
        options: Options,
        shared: Shared,
        recent: Option<PathBuf>,
        journals: Option<PathBuf>,
    ) -> Self {
        shared.borrow_mut().program = program.name;
        shared.borrow_mut().lighting = Some(program.lighting);
        shared.borrow_mut().default_layout = program.layout;
        Self {
            program: program.clone(),
            options,
            editor: None,
            journal: PathBuf::new(),
            broken: None,
            shared,
            quit: false,
            recent,
            journals,
            picker: None,
            last: Vec::new(),
            player: None,
            told: Vec::new(),
            plays: 0,
            waker: None,
            played: None,
            proposals: Proposals::default(),
            agents: Agents::default(),
        }
    }

    fn editor(&mut self) -> Result<&mut Editor, AppError> {
        self.editor.as_mut().ok_or_else(|| NOT_OPENED.into())
    }

    /// The journal's file of the level `level`, whose whole path is `whole`: `journal` when it is
    /// given, else one of the session's directory of journals ([`journal_in`]).
    fn journal_file(
        &self,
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
        let found = journal_in(directory, &id.to_string(), whole, |file| {
            // Read up to a byte that is not UTF-8, which a crash of the system may leave past the
            // first entry: the journal is still found, and opening it refuses it.
            let Ok(bytes) = fs::read(file) else {
                return Whose::Unreadable;
            };
            match journal::level_of(world, journal::readable(&bytes)) {
                Ok(Some((_, file))) => Whose::Level(file),
                Ok(None) => Whose::Unknown,
                Err(_) => Whose::Unreadable,
            }
        });
        for (of, journal) in found.of_moved {
            if fs::read(&journal).is_ok_and(|bytes| journal::unwritten(journal::readable(&bytes))) {
                self.tell(true, moved(&of, &journal));
            }
        }
        Ok(found.journal)
    }

    /// Notes that the journal cannot be written, `why`, after a change was made: the program stops.
    fn broke(&mut self, why: String) -> AppError {
        let error = format!("the editor's journal cannot be written, and the editor stops: {why}");
        self.broken = Some(why);
        error.into()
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
    /// does not, and its journal's file. `world` holds what was opened when it fails.
    fn open(
        &self,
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
        let journal = self.journal_file(world, level, &whole, journal)?;
        let held = HeldFile::hold(journal.clone())?;
        // Ended once no other editor has the level, whose save it may be, and before the cooker,
        // which refuses a level whose save was cut, and anything else reads it.
        if discard {
            // Said until the person closes it: the level may lack something, or not open.
            if let Some(said) = Editor::give_up_saving(level)? {
                self.tell(true, said);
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
        self.shared.borrow_mut().assets = Some(assets.clone());
        let scenes = SceneLibrary::of(assets);
        let shown = journal.display().to_string();
        let discard_it =
            || format!("start with --discard to open the level from its file, {shown} set aside");
        if discard && fs::symlink_metadata(&journal).is_ok() {
            let aside = slime_files::set_aside(&journal, "discarded")
                .map_err(|error| format!("{shown} cannot be set aside: {error}"))?;
            tracing::info!(
                journal = %aside.display(),
                "the journal is set aside, for the level to be opened from its file"
            );
        }
        let bytes = match fs::read(&journal) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(format!("{shown} cannot be read: {error}; {}", discard_it()).into());
            }
        };
        // Its version and its level read first, from its text up to a byte that is not UTF-8, so
        // that a later journal is told as later, whatever it holds after its first line.
        if let Some(bytes) = &bytes {
            match journal::level_of(world, journal::readable(bytes)) {
                // Refused before anything writes it: a journal whose steps are all written is
                // started anew below.
                Err(later) => {
                    return Err(format!(
                        "{shown}: {later}; a later editor wrote it, and it is left as it is: open \
                         the level with that editor, give another journal with --journal, or {}",
                        discard_it()
                    )
                    .into());
                }
                Ok(Some((key, file)))
                    if key != self.program.key || !journal::may_be_of(&file, &whole) =>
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
        }
        let kept = bytes
            .map(|bytes| {
                String::from_utf8(bytes).map_err(|_| {
                    format!(
                        "the journal {shown} is not text, which a crash may leave; {}",
                        discard_it()
                    )
                })
            })
            .transpose()?;
        let editor = match kept.filter(|text| journal::unwritten(text)) {
            Some(text) => {
                let editor = Editor::recover(
                    world,
                    scenes,
                    level,
                    self.program.key,
                    &text,
                    Some(held),
                )
                // A journal of another level is refused above: a journal that cannot be read here is
                // one that a crash tore.
                .map_err(|error| match error {
                    EditError::Replay { .. } | EditError::Changed(_) | EditError::Journal(_) => {
                        format!(
                            "the journal {shown} holds what the level's file does not, and cannot \
                             be played again: {error}; {}",
                            discard_it()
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
                editor
            }
            None => {
                let mut editor = Editor::open(world, scenes, level, self.program.key)?;
                editor.keep_journal(world, held)?;
                editor
            }
        };
        tracing::info!(
            level = %level.display(),
            journal = %shown,
            "the editor opened its level"
        );
        Ok((editor, journal))
    }

    /// Opens the level `level` in place of the one open, as [`Session::open`] does, into a new
    /// world that replaces `world`: the level open stays as it is when the new one cannot be
    /// opened, and its journal keeps what its file does not hold, which opening it again
    /// recovers. The level that the program opened first keeps the journal that `--journal`
    /// names; another has its own. Opening the level that is open does nothing; opening another
    /// while Play runs the game is refused (`docs/adr/0165-editing-while-playing.md`).
    fn open_other(&mut self, world: &mut World, level: &Path) -> Result<(), AppError> {
        let whole = level::whole(level);
        if self
            .editor
            .as_ref()
            .is_some_and(|editor| level::whole(editor.file()) == whole)
        {
            return Ok(());
        }
        // The game plays the level open, which the steps made from now on would no longer reach.
        if self.player.is_some() {
            return Err("a game plays the level open: Stop it first".into());
        }
        let journal = (whole == level::whole(&self.options.level))
            .then(|| self.options.journal.clone())
            .flatten();
        let mut fresh = World::new();
        (self.program.register)(&mut fresh);
        let (editor, journal) = self.open(&mut fresh, level, journal.as_deref(), false)?;
        *world = fresh;
        self.editor = Some(editor);
        self.journal = journal;
        self.proposals.level_opened();
        // The picker reads the cooked data opened again with the level; what the user hid and
        // locked was the other level's.
        self.picker = None;
        let mut shared = self.shared.borrow_mut();
        shared.opened += 1;
        shared.eyes = Eyes::default();
        drop(shared);
        self.opened(&whole);
        self.list_prefabs(world);
        Ok(())
    }

    /// Puts `whole`, a level just opened, first among the recent levels, and writes the list.
    fn opened(&mut self, whole: &Path) {
        let mut shared = self.shared.borrow_mut();
        shared.recent = recent::opened(&shared.recent, whole);
        if let Some(file) = &self.recent
            && let Err(error) = recent::write(file, &shared.recent)
        {
            tracing::warn!(file = %file.display(), %error, "the recent levels cannot be written");
        }
    }

    /// Writes into the shared value what the window shows of the core.
    fn publish(&self) {
        let mut shared = self.shared.borrow_mut();
        if let Some(editor) = &self.editor {
            shared.level = Some(editor.file().to_owned());
            let done = ShownStep::follow(&mut shared.done, editor.done());
            let undone = ShownStep::follow(&mut shared.undone, editor.undone());
            if done || undone {
                shared.history += 1;
            }
            shared.unwritten = editor.unwritten();
            shared.selection = editor.selection().to_vec();
        }
        self.show_proposal(&mut shared);
        shared.revision += 1;
    }

    /// Writes into `shared` the proposal that the person answers first, the one looked at or the
    /// oldest that waits, and what the viewports show of it.
    fn show_proposal(&self, shared: &mut State) {
        let look = self.proposals.look();
        let waiting = self.proposals.waiting();
        let first = look
            .and_then(|look| waiting.iter().find(|each| each.id == look.id))
            .or(waiting.first());
        shared.proposal = first.map(|proposal| ShownProposal {
            id: proposal.id,
            session: proposal.agent.session,
            by: named_agent(&proposal.agent),
            after: waiting.len() - 1,
            effects: proposal.effects.said(),
            first: proposal.effects.first.clone(),
            more: proposal.effects.more,
            title: paragraph(&proposal.title),
            words: paragraph(&proposal.words),
            moved: proposal.effects.moved.clone(),
            look: look.map(|look| ShownLook {
                side: look.side,
                refused: look.tried.as_ref().err().cloned(),
                answer: look.answer,
                seen: look.seen,
            }),
        });
        shared.draft = look.and_then(|look| {
            let draft = look.tried.as_ref().ok()?;
            Some((self.side_shown(look.side), Rc::clone(draft)))
        });
    }

    /// The side that the viewports show where the person chose `side`: the level during a gesture.
    fn side_shown(&self, side: Side) -> Side {
        if self.editor.as_ref().is_some_and(Editor::in_gesture) {
            Side::Now
        } else {
            side
        }
    }

    /// Answers `request`, made by `by`, whether the window or the development channel made it, and
    /// signs so the steps that it makes, undoes or does again: the one handler of the core
    /// (`docs/adr/0156-the-editors-window-and-its-operations.md`), but for a page of the journal,
    /// which [`Editing::edit`] reads apart, as it changes nothing. A journal that cannot be
    /// written once the change is made stops the program, as [`Session::broke`] says.
    ///
    /// # Errors
    ///
    /// Why the request cannot be answered: a step refused, nothing to undo, an operation that
    /// does not exist or given other arguments, a window's operation without a window; and for an
    /// agent, what moves through a history or changes a selection that is no longer the one that it
    /// saw last ([`Agents`]).
    pub(crate) fn handle(
        &mut self,
        world: &mut World,
        request: Request,
        by: Option<Author>,
    ) -> Result<Reply, AppError> {
        let origin = origin_of(by.as_ref());
        let before = self.moment();
        self.known(origin, &request, by.as_ref())?;
        let reads = matches!(request, Request::History);
        let answered = self.answer(world, request, &Signature::now(by));
        self.forget_scenes();
        self.send_applied();
        self.publish();
        let now = self.moment();
        if reads && answered.is_ok() {
            self.agents.read_the_history(origin, now);
        } else if now.opened == before.opened || self.is_fresh() {
            self.agents.moved_the_history(origin, before, now);
        }
        answered
    }

    /// Where the history stands, as last published.
    fn moment(&self) -> Moment {
        let shared = self.shared.borrow();
        Moment {
            opened: shared.opened,
            history: shared.history,
        }
    }

    /// Whether the level open has no step, done or undone, as one opened whose journal held none.
    fn is_fresh(&self) -> bool {
        self.editor
            .as_ref()
            .is_none_or(|editor| editor.done().len() == 0 && editor.undone().len() == 0)
    }

    /// Refuses `origin`, `by`, if it is an agent, what `request` does to a history or a selection
    /// that it does not know, as [`Agents`] says: `edit.repeat`, what it repeats; and what changes
    /// the level or what is selected while the person types in a field that it fills or may take
    /// away ([`State::typing`]).
    fn known(
        &mut self,
        origin: Origin,
        request: &Request,
        by: Option<&Author>,
    ) -> Result<(), AppError> {
        let operation = match request {
            Request::Undo => Some(Operation::EditUndo),
            Request::Redo => Some(Operation::EditRedo),
            Request::Run(call) => Operation::of(call),
            _ => None,
        };
        let operation = match operation {
            Some(Operation::EditRepeat) => self
                .last
                .iter()
                .find(|(author, _)| author.as_ref() == by)
                .and_then(|(_, last)| Operation::of(last)),
            operation => operation,
        };
        let changes = match request {
            Request::Step { .. }
            | Request::Apply { .. }
            | Request::Paste { .. }
            | Request::Select(_) => true,
            _ => operation.is_some_and(|operation| {
                let changed = operation.changes();
                operation == Operation::FileOpen
                    || matches!(
                        changed,
                        Changes::History | Changes::Selection | Changes::Level
                    )
            }),
        };
        if changes && origin.is_agent() && self.shared.borrow().typing {
            return Err(
                "the person is typing in a field that shows the level: no agent changes it, nor \
                 what is selected, until the field is done with"
                    .into(),
            );
        }
        let Some(operation) = operation else {
            return Ok(());
        };
        if operation.changes() == Changes::History {
            let now = self.moment();
            self.agents.knows_the_history(origin, now)?;
        }
        if operation.is_on_the_selection() {
            self.knows_the_selection(origin)?;
        }
        Ok(())
    }

    /// Refuses `origin`, if it is an agent, unless what is selected now is what it saw last.
    fn knows_the_selection(&mut self, origin: Origin) -> Result<(), AppError> {
        let opened = self.moment().opened;
        let Some(editor) = &self.editor else {
            return Ok(());
        };
        self.agents
            .knows_the_selection(origin, opened, editor.selection())
    }

    fn answer(
        &mut self,
        world: &mut World,
        request: Request,
        by: &Signature,
    ) -> Result<Reply, AppError> {
        let journal = self.journal.clone();
        // Who asks knows what is selected then: what it chose, or read.
        let selects = matches!(
            request,
            Request::Select(_)
                | Request::Paste { .. }
                | Request::History
                | Request::Step {
                    selection: Some(_),
                    ..
                }
                | Request::Apply {
                    selection: Some(_),
                    ..
                }
        );
        let reply = match request {
            Request::Step {
                label,
                commands,
                selection,
            } => {
                let texts: Vec<&str> = commands.iter().map(String::as_str).collect();
                self.editor()?
                    .apply_text(world, by.clone(), &label, &texts, selection)
                    .map(|()| Reply::Done)
            }
            Request::Gesture(commands) => self
                .editor()?
                .gesture(world, commands)
                .map(|()| Reply::Done),
            Request::EndGesture(label) => self
                .editor()?
                .end_gesture(world, by.clone(), &label)
                .map(|()| Reply::Done),
            Request::CancelGesture => {
                self.editor()?.cancel_gesture(world);
                Ok(Reply::Done)
            }
            Request::Apply {
                label,
                commands,
                selection,
            } => self
                .editor()?
                .apply(world, by.clone(), &label, commands, selection)
                .map(|()| Reply::Done),
            Request::Paste { label, text } => self
                .editor()?
                .paste(world, by.clone(), &label, &text)
                .map(|_| Reply::Done),
            Request::Undo => match self.editor()?.undo(world, by.clone()) {
                Ok(false) => return Err("no step is done".into()),
                undone => undone.map(|_| Reply::Done),
            },
            Request::Redo => match self.editor()?.redo(world, by.clone()) {
                Ok(false) => return Err("no step is undone".into()),
                redone => redone.map(|_| Reply::Done),
            },
            Request::Played => {
                let (address, token) = self
                    .played
                    .clone()
                    .ok_or("no game plays: Play starts one, which answers once it runs")?;
                Ok(Reply::Played { address, token })
            }
            Request::History => {
                let editor = self.editor()?;
                let mut agents = Vec::new();
                let done_by = editor
                    .done()
                    .map(|step| authors(step, &mut agents))
                    .collect();
                let undone_by = editor
                    .undone()
                    .map(|step| authors(step, &mut agents))
                    .collect();
                Ok(Reply::History {
                    history: EditorHistory {
                        level: editor.file().display().to_string(),
                        files: files_of(editor, world),
                        done: editor.done().map(|step| step.label.to_owned()).collect(),
                        undone: editor.undone().map(|step| step.label.to_owned()).collect(),
                        done_by,
                        undone_by,
                        agents,
                        selection: editor.selection().iter().map(ToString::to_string).collect(),
                        recovered: editor.recovered() as u64,
                        journal: journal.display().to_string(),
                        unwritten: editor.unwritten() as u64,
                    },
                })
            }
            Request::Select(selection) => {
                self.editor()?.select(selection);
                Ok(Reply::Done)
            }
            Request::Hide { entity, hidden } => {
                self.shared.borrow_mut().eyes.set_hidden(entity, hidden);
                Ok(Reply::Done)
            }
            Request::Lock { entity, locked } => {
                self.shared.borrow_mut().eyes.set_locked(entity, locked);
                Ok(Reply::Done)
            }
            Request::Write => match self.editor()?.write(world) {
                Ok(saved) => Ok(self.written(saved)),
                Err(error) => Err(error),
            },
            Request::Run(call) => return self.run_operation(world, call, by),
            Request::Propose {
                title,
                words,
                commands,
            } => {
                let Some(agent) = by.agent().cloned() else {
                    return Err("an agent alone proposes a step: the person makes it".into());
                };
                // Nobody could answer it.
                if !self.shared.borrow().window {
                    return Err("the editor has no window, where the person would answer".into());
                }
                let editor = self.editor.as_mut().ok_or(NOT_OPENED)?;
                self.proposals
                    .propose(editor, world, agent, (title, words, commands))
                    .map(|proposal| Reply::Proposed { proposal })
            }
            Request::Proposal(proposal) => return self.proposal(proposal),
            Request::Look { proposal, side } => {
                the_person_s(by)?;
                let editor = self.editor.as_mut().ok_or(NOT_OPENED)?;
                if !self.proposals.show(editor, world, proposal, side) {
                    return Err(NO_LONGER_WAITS.into());
                }
                Ok(Reply::Done)
            }
            Request::Keep { proposal, answer } => {
                the_person_s(by)?;
                let editor = self.editor.as_mut().ok_or(NOT_OPENED)?;
                let (agent, title, commands) =
                    self.proposals.kept(editor, world, proposal, answer)?;
                let texts: Vec<&str> = commands.iter().map(String::as_str).collect();
                // The agent's step, made now, as the person keeps it.
                let by = Signature::now(Some(Author::Agent(agent)));
                let made = editor.apply_text(world, by, &title, &texts, None);
                // One that the journal could not take is made all the same.
                if matches!(made, Ok(()) | Err(EditError::Journal(_))) {
                    self.proposals.answered(proposal, Outcome::Kept);
                }
                made.map(|()| Reply::Done)
            }
            Request::Refuse(proposal) => {
                the_person_s(by)?;
                if self
                    .proposals
                    .answered(proposal, Outcome::Refused)
                    .is_none()
                {
                    return Err(NO_LONGER_WAITS.into());
                }
                Ok(Reply::Done)
            }
        };
        if selects
            && reply.is_ok()
            && let Some(editor) = &self.editor
        {
            let opened = self.shared.borrow().opened;
            self.agents.saw_the_selection(
                origin_of(by.author.as_ref()),
                opened,
                editor.selection(),
            );
        }
        match reply {
            // What was asked is made: the program stops, as `broke` says.
            Err(EditError::Journal(why)) => Err(self.broke(why)),
            reply => reply.map_err(Into::into),
        }
    }

    /// What became of the proposal numbered `id`, which any agent reads.
    fn proposal(&self, id: u64) -> Result<Reply, AppError> {
        let state = |state: &str, why: Option<&str>| Reply::Proposal {
            state: state.to_owned(),
            why: why.map(str::to_owned),
        };
        Ok(match self.proposals.state(id) {
            Some(Ok(why)) => state("waiting", why),
            Some(Err(Outcome::Kept)) => state("kept", None),
            Some(Err(Outcome::Refused)) => state("refused", None),
            Some(Err(Outcome::Replaced)) => state("replaced", None),
            Some(Err(Outcome::Gone(why))) => state("gone", Some(why)),
            None => {
                return Err(format!(
                    "no proposal numbered {id} is known: those of an agent that left are \
                     forgotten, and all but the last of each"
                )
                .into());
            }
        })
    }

    /// Runs the operation that `call` names, asked as `by` says, as [`Session::handle`] says.
    fn run_operation(
        &mut self,
        world: &mut World,
        call: Call,
        by: &Signature,
    ) -> Result<Reply, AppError> {
        let operation = Operation::of(&call)
            .filter(|_| operation::actions().declares(&call))
            .ok_or_else(|| format!("the editor has no operation `{}`", call.name()))?;
        let origin = origin_of(by.author.as_ref());
        let windowed = self.shared.borrow().window;
        operation::actions().allowed(operation.name(), origin, windowed)?;
        let label = operation.label().to_owned();
        let request = match operation {
            Operation::FileOpen => {
                self.open_other(world, Path::new(call.text("path")))?;
                return Ok(Reply::Done);
            }
            Operation::FileQuit => {
                self.quit = true;
                return Ok(Reply::Done);
            }
            Operation::FileSave => Request::Write,
            Operation::EditUndo => Request::Undo,
            Operation::EditRedo => Request::Redo,
            Operation::EditSelectNone => Request::Select(Vec::new()),
            Operation::EditDrop | Operation::EditDropBottom => {
                let bottom = operation == Operation::EditDropBottom;
                Request::Apply {
                    label,
                    commands: self.drops(world, bottom)?,
                    selection: None,
                }
            }
            Operation::EditCopy => {
                let text = self.copied(world)?;
                if let Some(text) = self.agents.copied(origin, text) {
                    let mut shared = self.shared.borrow_mut();
                    shared.clipboard = Some(text);
                    shared.copies += 1;
                }
                return Ok(Reply::Done);
            }
            Operation::EditPaste if origin.is_agent() => {
                let text = self.agents.clipboard(origin);
                Request::Paste {
                    label,
                    text: text.ok_or(
                        "the agent that asks copied nothing: it pastes what it copied alone",
                    )?,
                }
            }
            // A window pastes what the system's clipboard holds, which it reads.
            Operation::EditPaste if windowed => {
                self.keep_last(call.clone(), by);
                return self.run_in_the_window(call, by);
            }
            Operation::EditPaste => {
                let text = self.shared.borrow().clipboard.clone();
                Request::Paste {
                    label,
                    text: text.ok_or("nothing was copied")?,
                }
            }
            Operation::EditDuplicate => Request::Paste {
                label,
                text: self.copied(world)?,
            },
            Operation::EditCreate => self.created(world)?,
            Operation::EditDelete => {
                let commands: Vec<Command> = self
                    .outermost(world)?
                    .into_iter()
                    .filter_map(|entity| world.persistent_id(entity))
                    .map(|entity| Command::Delete { entity })
                    .collect();
                Request::Apply {
                    label,
                    commands,
                    selection: Some(Vec::new()),
                }
            }
            Operation::EditGroup => self.grouped(world)?,
            Operation::FileNewPart => {
                let editor = self.editor.as_ref().ok_or(NOT_OPENED)?;
                Request::Apply {
                    label: label.to_owned(),
                    commands: vec![editor.new_part(world, call.text("name").trim())?],
                    selection: None,
                }
            }
            Operation::HierarchyMoveToFile => Request::Apply {
                label: label.to_owned(),
                commands: self.moved_to_file(world, call.text("file"))?,
                selection: None,
            },
            Operation::HierarchyMoveUp => self.rearranged(world, label, Way::Up)?,
            Operation::HierarchyMoveDown => self.rearranged(world, label, Way::Down)?,
            Operation::HierarchyOutdent => self.rearranged(world, label, Way::Out)?,
            Operation::HierarchyIndent => self.rearranged(world, label, Way::In)?,
            Operation::EditPlace => self.placed(world, call.text("prefab"))?,
            Operation::EditGoToStep => return self.go_to_step(world, call.whole("steps"), by),
            Operation::PlayStart => return self.play(world),
            Operation::PlayPause
            | Operation::PlayStep
            | Operation::PlaySpeed
            | Operation::PlayStop => return self.control(operation, &call),
            Operation::EditRepeat => {
                let last = self.last.iter().find(|(author, _)| *author == by.author);
                let (_, last) = last.ok_or("no operation that you ran made a step yet")?;
                return self.run_operation(world, last.clone(), by);
            }
            Operation::EditNudgeLeft => self.nudged(world, label, DVec3::NEG_X)?,
            Operation::EditNudgeRight => self.nudged(world, label, DVec3::X)?,
            Operation::EditNudgeForward => self.nudged(world, label, DVec3::NEG_Z)?,
            Operation::EditNudgeBack => self.nudged(world, label, DVec3::Z)?,
            Operation::EditNudgeUp => self.nudged(world, label, DVec3::Y)?,
            Operation::EditNudgeDown => self.nudged(world, label, DVec3::NEG_Y)?,
            Operation::FileChoose
            | Operation::FileListenForAgents
            | Operation::EditChoosePrefab
            | Operation::FileNamePart
            | Operation::HierarchyChooseFile
            | Operation::EditHandlesMove
            | Operation::EditHandlesTurn
            | Operation::EditHandlesScale
            | Operation::EditHandlesLocal
            | Operation::EditSnap
            | Operation::ViewFrameSelection
            | Operation::ViewShadeLit
            | Operation::ViewShadeBaseColor
            | Operation::ViewShadeLight
            | Operation::ViewShadeNormals
            | Operation::ViewShadeShadows
            | Operation::ViewWireframe
            | Operation::EditRename
            | Operation::HierarchyPrevious
            | Operation::HierarchyNext
            | Operation::HierarchyFold
            | Operation::HierarchyUnfold
            | Operation::ViewSplit
            | Operation::ViewMovePanel
            | Operation::ViewClosePanel
            | Operation::ViewOpenPanel
            | Operation::ViewResetLayout
            | Operation::ViewKeysDefault
            | Operation::ViewKeysBlender
            | Operation::ViewPalette
            | Operation::ViewShortcuts => {
                return self.run_in_the_window(call, by);
            }
        };
        let reply = self.answer(world, request, by)?;
        if operation.changes() == Changes::Level {
            self.keep_last(call, by);
        }
        Ok(reply)
    }

    /// Keeps `call`, which made a step as `by` says, for `edit.repeat`.
    fn keep_last(&mut self, call: Call, by: &Signature) {
        self.last.retain(|(author, _)| *author != by.author);
        if self.last.len() == REPEATERS
            && let Some(oldest) = self
                .last
                .iter()
                .position(|(author, _)| matches!(author, Some(Author::Agent(_))))
        {
            self.last.remove(oldest);
        }
        self.last.push((by.author.clone(), call));
    }

    /// Has the window run `call`, asked as `by` says, at its next frame.
    ///
    /// # Errors
    ///
    /// For a panel moved to itself.
    fn run_in_the_window(&mut self, call: Call, by: &Signature) -> Result<Reply, AppError> {
        if Operation::of(&call) == Some(Operation::ViewMovePanel) {
            panels::panel_move(call.text("panel"), call.text("to"))?;
        }
        self.shared
            .borrow_mut()
            .window_operations
            .push_back((call, by.author.clone()));
        Ok(Reply::Done)
    }

    /// The outermost of the entities selected below the level's root, each without an ancestor
    /// among them (`docs/adr/0162-creating-copying-and-arranging.md`).
    ///
    /// # Errors
    ///
    /// Without a level open, or when nothing below the level's root is selected.
    fn outermost(&self, world: &World) -> Result<Vec<Entity>, AppError> {
        let editor = self.editor.as_ref().ok_or("no level is open")?;
        let selected: Vec<Entity> = editor
            .selection()
            .iter()
            .filter_map(|id| world.find(id))
            .collect();
        let outermost = handles::outermost_below_root(world, &selected);
        if outermost.is_empty() {
            return Err("nothing below the level's root is selected".into());
        }
        Ok(outermost)
    }

    /// The text that copies the outermost of what is selected ([`Editor::copy`]).
    fn copied(&self, world: &World) -> Result<String, AppError> {
        let roots: Vec<PersistentId> = self
            .outermost(world)?
            .into_iter()
            .filter_map(|entity| world.persistent_id(entity))
            .collect();
        let editor = self.editor.as_ref().ok_or("no level is open")?;
        Ok(editor.copy(world, &roots)?)
    }

    /// The step that creates an entity named `entity` at the level's root, at the middle of what is
    /// selected or at the origin, and selects it.
    fn created(&self, world: &World) -> Result<Request, AppError> {
        let editor = self.editor.as_ref().ok_or("no level is open")?;
        let root = editor.root(world).ok_or("the level's root is not alive")?;
        let at = self
            .outermost(world)
            .ok()
            .and_then(|selected| handles::middle(world, &selected))
            .unwrap_or(DVec3::ZERO);
        let id = editor.new_id(world, "entity");
        let transform = Transform {
            translation: handles::into_parent(&handles::placed_at(world, Some(root)), at),
            ..Transform::IDENTITY
        };
        Ok(Request::Apply {
            label: "Create an entity".to_owned(),
            commands: vec![Command::Create {
                entity: id.clone(),
                parent: Some(PersistentId::new([editor.key()])),
                rank: None,
                file: None,
                components: vec![
                    ("Name".to_owned(), Name("entity".to_owned()).to_value()),
                    ("Transform".to_owned(), transform.to_value()),
                ],
            }],
            selection: Some(vec![id]),
        })
    }

    /// The step that puts the outermost of what is selected under a new entity named `group`, at
    /// their middle, under the parent that they share or at the level's root, each where it was in
    /// the world, and selects the group.
    ///
    /// # Errors
    ///
    /// As [`Session::outermost`], and for an entity that a placement holds but for its root, which
    /// a scene file cannot move out of its place.
    fn grouped(&self, world: &World) -> Result<Request, AppError> {
        let selected = arrange::tree_order(world, &self.outermost(world)?);
        if let Some(&held) = selected.iter().find(|&&entity| {
            world
                .placement_root(entity)
                .is_some_and(|root| root != entity)
        }) {
            let id = world.persistent_id(held).map(|id| id.to_string());
            return Err(format!(
                "`{}` belongs to a placement, out of which it cannot be moved",
                id.unwrap_or_default()
            )
            .into());
        }
        let editor = self.editor.as_ref().ok_or("no level is open")?;
        let root = editor.root(world).ok_or("the level's root is not alive")?;
        let first = world.parent(selected[0]);
        let parent = if selected.iter().all(|&entity| world.parent(entity) == first) {
            first.unwrap_or(root)
        } else {
            root
        };
        let parent_id = world
            .persistent_id(parent)
            .ok_or("the parent has no identity")?;
        // The group goes to the file of what it holds, where that is one.
        let file = world.file_of(selected[0]);
        let file = file.filter(|file| {
            let mut selected = selected.iter();
            arrange::in_files(world, parent)
                && selected.all(|&entity| world.file_of(entity) == Some(file))
        });
        let around = handles::placed_at(world, Some(parent));
        let pivot = handles::middle(world, &selected).unwrap_or(around.translation);
        let id = editor.new_id(world, "group");
        // The group turned and scaled as its parent is, where the middle is.
        let group = GlobalTransform {
            translation: pivot,
            ..around
        };
        let mut commands = vec![Command::Create {
            entity: id.clone(),
            parent: Some(parent_id),
            rank: None,
            file: file.map(str::to_owned),
            components: vec![
                ("Name".to_owned(), Name("group".to_owned()).to_value()),
                (
                    "Transform".to_owned(),
                    Transform {
                        translation: handles::into_parent(&around, pivot),
                        ..Transform::IDENTITY
                    }
                    .to_value(),
                ),
            ],
        }];
        for entity in selected {
            let Some(entity_id) = world.persistent_id(entity) else {
                continue;
            };
            commands.push(Command::Reparent {
                entity: entity_id.clone(),
                parent: Some(id.clone()),
                rank: None,
                file: None,
            });
            // Where it was in the world, if it is placed.
            if let Some(moved) = handles::kept(world, entity, &group) {
                commands.push(handles::set_transform(entity_id, &moved));
            }
        }
        Ok(Request::Apply {
            label: "Group".to_owned(),
            commands,
            selection: Some(vec![id]),
        })
    }

    /// The commands that move the outermost of what is selected, children of the level's root, to
    /// the file `file` of the level, as commands name it: a part's ID, or `.` for the level's own.
    ///
    /// # Errors
    ///
    /// As [`Session::outermost`], for an entity below another, which is in the file of its parent,
    /// and when each is in the file already. A file that the level does not have is refused as the
    /// commands apply.
    fn moved_to_file(&self, world: &World, file: &str) -> Result<Vec<Command>, AppError> {
        let selected = arrange::tree_order(world, &self.outermost(world)?);
        let editor = self.editor.as_ref().ok_or(NOT_OPENED)?;
        let root = editor.root(world).ok_or("the level's root is not alive")?;
        let mut commands = Vec::new();
        for entity in selected {
            let id = world.persistent_id(entity).ok_or("it has no identity")?;
            if world.parent(entity) != Some(root) {
                return Err(format!(
                    "`{id}` is below another entity, and in its file: move that one, or take it out of \
                     it first"
                )
                .into());
            }
            if world.file_of(entity) != Some(file) {
                commands.push(Command::Reparent {
                    entity: id,
                    parent: Some(PersistentId::new([editor.key()])),
                    rank: None,
                    file: Some(file.to_owned()),
                });
            }
        }
        if commands.is_empty() {
            return Err("what is selected is in that file already".into());
        }
        Ok(commands)
    }

    /// The reply to a writing of the level that did `saved`: the person is told too of what its files
    /// do not hold, of those that wait, and of those that another program changed.
    fn written(&self, saved: Saved) -> Reply {
        let left_out = saved
            .left_out
            .into_iter()
            .map(|aside| match aside.component {
                Some(component) => format!("{}, {component}: {}", aside.entity, aside.reason),
                None => format!("{}: {}", aside.entity, aside.reason),
            })
            .collect::<Vec<String>>();
        let waiting: Vec<String> = saved
            .waiting
            .iter()
            .map(|(file, why)| {
                format!(
                    "{} waits: {why}. Save again once it can be written, or open the level again",
                    file.display()
                )
            })
            .collect();
        let apart: Vec<String> = saved
            .apart
            .iter()
            .map(|file| {
                format!(
                    "{} changed apart from the editor, and is left as it is: open the level again to \
                     see it",
                    file.display()
                )
            })
            .collect();
        if let Some(first) = left_out.first() {
            let more = match left_out.len() - 1 {
                0 => String::new(),
                more => format!(", and {more} more"),
            };
            self.tell(
                true,
                format!("The level is written, but its files do not hold {first}{more}"),
            );
        }
        for said in &waiting {
            self.tell(true, said.clone());
        }
        for said in &apart {
            self.tell(false, said.clone());
        }
        Reply::Written {
            left_out,
            files: saved
                .files
                .iter()
                .map(|file| file.display().to_string())
                .collect(),
            waiting,
            apart,
        }
    }

    /// The step, `label`, that moves the outermost of what is selected the way `way` in the
    /// hierarchy ([`arrange::moves`]).
    ///
    /// # Errors
    ///
    /// As [`Session::outermost`], and when nothing selected moves, as when what is selected is
    /// first among its siblings already, or belongs to a placement.
    fn rearranged(&self, world: &World, label: String, way: Way) -> Result<Request, AppError> {
        let selected = arrange::tree_order(world, &self.outermost(world)?);
        let commands = arrange::moved(world, &arrange::moves(world, &selected, way));
        if commands.is_empty() {
            return Err("nothing selected moves so".into());
        }
        Ok(Request::Apply {
            label,
            commands,
            selection: None,
        })
    }

    /// The step that places the prefab `prefab`, its asset ID or its name, as the palette shows
    /// it, at the level's root, its root at the middle of what is selected or at the world's
    /// origin, not turned nor scaled, under an identity named after its file, and selects it
    /// (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
    ///
    /// # Errors
    ///
    /// Without a level open, for a prefab that the level cannot place, one that cannot be resolved,
    /// and one that places the level, which would then hold itself.
    fn placed(&mut self, world: &World, prefab: &str) -> Result<Request, AppError> {
        let asked: Option<AssetId> = prefab.parse().ok();
        let (id, name) = self
            .shared
            .borrow()
            .prefabs
            .iter()
            .find(|(id, name)| name == prefab || asked == Some(*id))
            .cloned()
            .ok_or_else(|| format!("`{prefab}` is not a prefab that the level can place"))?;
        let at = self
            .outermost(world)
            .ok()
            .and_then(|selected| handles::middle(world, &selected))
            .unwrap_or(DVec3::ZERO);
        let editor = self.editor.as_mut().ok_or("no level is open")?;
        let root = editor.root(world).ok_or("the level's root is not alive")?;
        let resolved = editor
            .scenes()
            .resolve(world.registry(), id)
            .map_err(|error| format!("`{name}` cannot be placed: {error}"))?;
        if resolved.places(editor.asset()) {
            return Err(format!("`{name}` places the level, which would then hold itself").into());
        }
        // Named after its file's name, without its directories and its extensions.
        let file = name.split(": ").next().unwrap_or(&name);
        let base = file
            .rsplit('/')
            .next()
            .and_then(|file| file.split('.').next())
            .filter(|base| !base.is_empty())
            .unwrap_or("prefab");
        let placement = editor.new_id(world, base);
        let transform = Transform {
            translation: handles::into_parent(&handles::placed_at(world, Some(root)), at),
            ..Transform::IDENTITY
        };
        Ok(Request::Apply {
            label: "Place a prefab".to_owned(),
            commands: vec![
                Command::Place {
                    entity: placement.clone(),
                    parent: Some(PersistentId::new([editor.key()])),
                    rank: None,
                    file: None,
                    prefab: resolved,
                },
                Command::Insert {
                    entity: placement.clone(),
                    component: "Transform".to_owned(),
                    value: transform.to_value(),
                },
            ],
            selection: Some(vec![placement]),
        })
    }

    /// Starts the game that the program plays (`docs/adr/0164-play.md`), on the level as the editor
    /// holds it: each of its files as writing the level would give it, written as private copies into
    /// a new directory of Play's own, which the game reads in place of the cooked ones, whether the
    /// cooked data is older than the files or not, the user's files left alone; and a save of the
    /// editor's own there. Play's thread builds it, when the program says how, starts it, and tells
    /// the editor when it runs; it builds it again as its code changes
    /// (`docs/adr/0166-building-the-game-again.md`).
    ///
    /// # Errors
    ///
    /// For a program that plays no game, a game that plays already, without a level open, while a
    /// gesture is under way, for a level that cannot be written as a scene file
    /// ([`Editor::texts`]), and when Play's directory cannot be made or written, which is removed
    /// then.
    fn play(&mut self, world: &mut World) -> Result<Reply, AppError> {
        // What the time to control counts from.
        let asked = std::time::Instant::now();
        if self.player.is_some() {
            return Err("a game plays already: it stops first".into());
        }
        let play = self.program.play.ok_or("the program plays no game")?;
        let waker = self.waker.clone().ok_or("the program has not started")?;
        let editor = self.editor.as_ref().ok_or("no level is open")?;
        // A gesture's live values would reach the game, and not its cancel.
        if editor.in_gesture() {
            return Err("a gesture is under way: it ends first".into());
        }
        let texts = editor.texts(world)?;
        // A directory that no other program made, of a name that it could not have guessed.
        let random = std::hash::BuildHasher::hash_one(
            &std::collections::hash_map::RandomState::new(),
            (std::process::id(), self.plays),
        );
        let directory = std::env::temp_dir().join(format!(
            "slime-editor-play-{}-{}-{random:016x}",
            std::process::id(),
            self.plays
        ));
        self.plays += 1;
        // The level and the run saved are the person's, where every account of the machine reads.
        let mut private = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
        private.create(&directory)?;
        if let Err(error) = write_scenes(&directory, texts) {
            let _ = fs::remove_dir_all(&directory);
            return Err(error.into());
        }
        let game = Game {
            play,
            assets: self.options.assets.clone(),
            headless: self.options.headless,
            build: self.program.build.clone(),
            asked,
        };
        self.player = Some(Player::start(game, directory, waker));
        // What the steps made from now on apply, sent to the game once it runs.
        if let Some(editor) = &mut self.editor {
            editor.record_applied(true);
        }
        let mut shared = self.shared.borrow_mut();
        shared.play = Playing::Starting;
        shared.played = true;
        shared.console.clear();
        shared.console_revision += 1;
        Ok(Reply::Done)
    }

    /// Asks the game that Play runs to pause or resume, step, run at a speed or stop, as
    /// `operation` says, `call` its call.
    ///
    /// # Errors
    ///
    /// When no game plays, while one starts but to stop it, and for a speed that is not one of
    /// [`slime_app::Control::SPEEDS`].
    fn control(&mut self, operation: Operation, call: &Call) -> Result<Reply, AppError> {
        let player = self
            .player
            .as_ref()
            .ok_or("no game plays: Play starts one")?;
        let mut shared = self.shared.borrow_mut();
        if operation == Operation::PlayStop {
            player.control(Control::Stop);
            return Ok(Reply::Done);
        }
        let Playing::Running { paused, speed } = shared.play else {
            return Err("the game starts: it runs first".into());
        };
        shared.play = match operation {
            Operation::PlayPause => {
                player.control(Control::Pause(!paused));
                Playing::Running {
                    paused: !paused,
                    speed,
                }
            }
            Operation::PlayStep => {
                player.control(Control::Step);
                Playing::Running {
                    paused: true,
                    speed,
                }
            }
            _ => {
                let speed = call.number("speed");
                let speeds = slime_app::Control::SPEEDS;
                if !speeds.contains(&speed) {
                    return Err(format!(
                        "{speed} is no speed: a number from {} to {} is",
                        speeds.start(),
                        speeds.end()
                    )
                    .into());
                }
                player.control(Control::Speed(speed));
                Playing::Running { paused, speed }
            }
        };
        Ok(Reply::Done)
    }

    /// Follows what Play's threads told: the game's build, which the toolbar marks, and whose errors
    /// the console shows; the game running, game time as the game says it stands, the lines of its
    /// log, which the console shows and the editor's log writes, a control that it refused; the
    /// game built again starting again, for which the level, as `world` holds it, is written again
    /// into Play's directory when the game did not save its run; and its end, which the user is told of, the
    /// editor going on; the editor's log says each, which agents read. The window is built again
    /// for what changes the toolbar, not for lines of the log, which the console follows by its own
    /// count.
    fn follow_play(&mut self, world: &mut World) {
        let events = std::mem::take(&mut self.told);
        let mut changed = false;
        for event in events {
            changed |= !matches!(event, Event::Log(_));
            match event {
                Event::Building => {
                    tracing::info!("Play: cargo builds the game");
                    self.shared.borrow_mut().build = BuildMark::Building;
                }
                Event::Built => {
                    tracing::info!("Play: the game is built");
                    self.shared.borrow_mut().build = BuildMark::None;
                }
                Event::BuildFailed(lines) => {
                    for line in &lines {
                        tracing::warn!(target: "build", "{line}");
                    }
                    let running = {
                        let mut shared = self.shared.borrow_mut();
                        shared.build = BuildMark::Failed;
                        for line in lines {
                            if shared.console.len() == CONSOLE_LINES {
                                shared.console.pop_front();
                            }
                            shared.console.push_back(line);
                        }
                        shared.console_revision += 1;
                        matches!(shared.play, Playing::Running { .. })
                    };
                    // As Play starts, its end tells the user.
                    if running {
                        let why =
                            "The game's code does not build: the game plays on its last build";
                        tracing::warn!("Play: {why}");
                        self.tell(true, why.to_owned());
                    }
                }
                Event::Restarting { unsaved } => {
                    self.played = None;
                    {
                        let mut shared = self.shared.borrow_mut();
                        shared.play = Playing::Starting;
                        shared.build = BuildMark::BuiltAgain;
                    }
                    let said = match unsaved {
                        None => "The game was built again, and starts again where its run stood"
                            .to_owned(),
                        Some(why) => self.write_level_again(world).map_or_else(
                            |error| {
                                format!(
                                    "The game was built again, and starts a new run, as it did \
                                     not save its run ({why}), on the level as Play started, \
                                     which could not be written again: {error}"
                                )
                            },
                            |()| {
                                format!(
                                    "The game was built again, and starts a new run on the level \
                                     as it stands, as it did not save its run: {why}"
                                )
                            },
                        ),
                    };
                    tracing::info!("Play: {said}");
                    self.tell(false, said);
                }
                Event::Started { address, token } => {
                    tracing::info!("Play: the game runs");
                    self.played = Some((address, token));
                    self.shared.borrow_mut().play = Playing::Running {
                        paused: false,
                        speed: 1.0,
                    };
                    self.send_applied();
                }
                Event::Controlled {
                    after,
                    writing,
                    building,
                    again,
                } => {
                    let (after, writing, building) = (
                        after.as_secs_f64(),
                        writing.as_secs_f64(),
                        building.as_secs_f64(),
                    );
                    if again {
                        tracing::info!(
                            "Play: the game built again gave control {after:.3} s after its build, \
                             which took {building:.3} s"
                        );
                    } else {
                        tracing::info!(
                            "Play: the game gave control {after:.3} s after Play was asked, \
                             {writing:.3} s of it writing the level and {building:.3} s building \
                             the game"
                        );
                    }
                }
                Event::Time { paused, speed } => {
                    let state = if paused { "paused" } else { "runs" };
                    tracing::info!("Play: game time {state}, at the speed {speed}");
                    self.shared.borrow_mut().play = Playing::Running { paused, speed };
                }
                Event::Log(lines) => {
                    let mut shared = self.shared.borrow_mut();
                    for line in lines {
                        tracing::info!(target: "game", "{line}");
                        if shared.console.len() == CONSOLE_LINES {
                            shared.console.pop_front();
                        }
                        shared.console.push_back(line);
                    }
                    shared.console_revision += 1;
                }
                Event::Refused(why) => {
                    tracing::warn!("Play: the game refused: {why}");
                    self.tell(true, format!("The game refused: {why}"));
                }
                Event::Ended { how, cleanly } => {
                    if cleanly {
                        tracing::info!("Play: {how}");
                    } else {
                        tracing::warn!("Play: {how}");
                    }
                    self.player = None;
                    self.played = None;
                    self.shared.borrow_mut().build = BuildMark::None;
                    if let Some(editor) = &mut self.editor {
                        editor.record_applied(false);
                    }
                    self.shared.borrow_mut().play = Playing::Stopped;
                    self.tell(!cleanly, how);
                }
            }
        }
        if changed {
            self.publish();
        }
    }

    /// Writes the level again into Play's directory, as the editor holds it, for the game built again
    /// that did not save its run, whose new run starts on it, and lets it start, [`Control::Written`]
    /// (`docs/adr/0166-building-the-game-again.md`): the steps not sent yet, which the level holds,
    /// are not sent.
    ///
    /// # Errors
    ///
    /// When the level cannot be written as a scene file, or into Play's directory: the new run
    /// starts on the level as Play wrote it as it started.
    fn write_level_again(&mut self, world: &mut World) -> Result<(), AppError> {
        let (Some(player), Some(editor)) = (&self.player, &mut self.editor) else {
            return Ok(());
        };
        let texts = editor.texts(world).map_err(AppError::from);
        let written = texts.and_then(|texts| Ok(write_scenes(player.directory(), texts)?));
        if written.is_ok() {
            editor.take_applied();
        }
        player.control(Control::Written);
        written
    }

    /// Sends the game that Play runs, once it runs, the texts of the commands that the steps made,
    /// undone and done again since the last call applied (`docs/adr/0165-editing-while-playing.md`):
    /// the game applies them as they come, a step at a time, and a refusal is told. An undone
    /// deletion, whose restoration no text holds, does not reach the game, which the user is told.
    fn send_applied(&mut self) {
        let Some(player) = &self.player else {
            return;
        };
        if !matches!(self.shared.borrow().play, Playing::Running { .. }) {
            return;
        }
        let Some(editor) = &mut self.editor else {
            return;
        };
        let applied = editor.take_applied();
        let restored = applied.iter().flatten().any(Option::is_none);
        let steps: Vec<Vec<String>> = applied
            .into_iter()
            .map(|texts| texts.into_iter().flatten().collect::<Vec<_>>())
            .filter(|texts| !texts.is_empty())
            .collect();
        if !steps.is_empty() {
            player.control(Control::Apply(steps));
        }
        if restored {
            let why = "An undone deletion does not reach the game, which plays on without it";
            tracing::warn!("Play: {why}");
            self.tell(true, why.to_owned());
        }
    }

    /// Puts in the shared value the prefabs that the level just opened can place
    /// ([`prefabs`]).
    fn list_prefabs(&mut self, world: &World) {
        let assets = self.shared.borrow().assets.clone();
        let (Some(assets), Some(editor)) = (assets, self.editor.as_mut()) else {
            return;
        };
        // The level, and its parts, which nothing places.
        let mut level = vec![editor.asset()];
        level.extend(world.parts(editor.key()).map(|part| part.scene));
        let listed = prefabs(&assets, &level, editor.scenes(), world.registry());
        self.shared.borrow_mut().prefabs = listed;
    }

    /// Undoes or does again the steps that bring the level to where `steps`, a count of steps done
    /// after the first kept, puts it, each journaled as an undo or a redo signed `by`: what a row of
    /// the history panel goes to (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
    ///
    /// # Errors
    ///
    /// Without a level open, for a count below zero or above the steps done and undone, and as an undo or a redo fails: the level then stays at the step reached, the
    /// undos and redos before journaled.
    fn go_to_step(
        &mut self,
        world: &mut World,
        steps: i64,
        by: &Signature,
    ) -> Result<Reply, AppError> {
        let editor = self.editor.as_ref().ok_or("no level is open")?;
        let (done, undone) = (editor.done().count(), editor.undone().count());
        let steps = usize::try_from(steps)
            .ok()
            .filter(|&steps| steps <= done + undone)
            .ok_or_else(|| {
                format!(
                    "the history holds {} steps, done and undone: none goes to {steps}",
                    done + undone
                )
            })?;
        for moved in 0..steps.abs_diff(done) {
            let next = if steps < done {
                Request::Undo
            } else {
                Request::Redo
            };
            if let Err(error) = self.answer(world, next, by) {
                return Err(match moved {
                    0 => error,
                    _ => format!(
                        "{moved} steps moved, then it stopped: {}",
                        slime_app::error_chain(&*error)
                    )
                    .into(),
                });
            }
        }
        Ok(Reply::Done)
    }

    /// The step, `label`, that moves the outermost of what is selected by a snap's distance
    /// towards `direction`, in the world.
    fn nudged(&self, world: &World, label: String, direction: DVec3) -> Result<Request, AppError> {
        let by = direction * handles::SNAP_DISTANCE;
        let commands = self
            .outermost(world)?
            .into_iter()
            .filter_map(|entity| {
                let id = world.persistent_id(entity)?;
                let mut moved = *world.get::<Transform>(entity)?;
                let at = world.interpolated_transform(entity, 1.0)?;
                let parent = handles::placed_at(world, world.parent(entity));
                moved.translation = handles::into_parent(&parent, at.translation + by);
                Some(handles::set_transform(id, &moved))
            })
            .collect();
        Ok(Request::Apply {
            label,
            commands,
            selection: None,
        })
    }

    /// The commands that drop each entity selected onto what lies below its origin, or below its
    /// meshes' lowest point if `bottom`, as the CPU's ray meets it, without physics
    /// (`docs/adr/0161-the-open-step-and-the-handles.md`): its own meshes and those below it in the
    /// hierarchy let the ray through, and what the user hid, which its lowest point counts all the
    /// same, since it moves whole. An entity with nothing below it stays.
    ///
    /// # Errors
    ///
    /// Without a level open, or when nothing lies below what is selected.
    fn drops(&mut self, world: &World, bottom: bool) -> Result<Vec<Command>, AppError> {
        let (assets, hidden) = {
            let shared = self.shared.borrow();
            let assets = shared.assets.clone().ok_or("no level is open")?;
            (assets, shared.eyes.hidden_entities(world))
        };
        let picker = self.picker.get_or_insert_with(|| Picker::new(assets));
        let selection: Vec<Entity> = self
            .editor
            .as_ref()
            .ok_or("no level is open")?
            .selection()
            .iter()
            .filter_map(|identity| world.find(identity))
            .collect();
        // What each ray starts from: the origin, or the lowest point of what it draws, what the user
        // hid of it included.
        picker.set_hidden(HashSet::new());
        let starts: Vec<_> = handles::outermost(world, &selection)
            .into_iter()
            .filter_map(|entity| {
                let at = world.interpolated_transform(entity, 1.0)?;
                let local = *world.get::<Transform>(entity)?;
                let id = world.persistent_id(entity)?;
                let from = match bottom.then(|| picker.bounds(world, entity, 1.0)).flatten() {
                    Some((low, _)) => DVec3::new(at.translation.x, low.y, at.translation.z),
                    None => at.translation,
                };
                Some((entity, at, local, id, from))
            })
            .collect();
        // What the user hid is not there to land on; what the user locked is
        // (`docs/adr/0169-the-eye-and-the-lock.md`).
        picker.set_hidden(hidden);
        let mut commands = Vec::new();
        for (entity, at, mut moved, id, from) in starts {
            let own = |hit: &Entity| {
                std::iter::successors(Some(*hit), |&each| world.parent(each))
                    .any(|each| each == entity)
            };
            let Some(hit) = picker
                .cast_through(world, 1.0, (from, DVec3::NEG_Y))
                .into_iter()
                .find(|hit| !own(&hit.entity))
            else {
                continue;
            };
            let parent = handles::placed_at(world, world.parent(entity));
            moved.translation =
                handles::into_parent(&parent, at.translation - DVec3::Y * hit.distance);
            commands.push(handles::set_transform(id, &moved));
        }
        if commands.is_empty() {
            return Err("nothing lies below what is selected".into());
        }
        Ok(commands)
    }

    /// Tries again the proposal that the person looks at if the level changed since, so that the
    /// viewports show what keeping it would make, and shows the level during a gesture.
    fn follow_the_look(&mut self, world: &World) {
        self.shared.borrow_mut().draft_due = None;
        let (Some(editor), Some(look)) = (&mut self.editor, self.proposals.look()) else {
            return;
        };
        let tried = look.level;
        match self.proposals.follows_at(editor, world) {
            Some(at) if at > Instant::now() => self.shared.borrow_mut().draft_due = Some(at),
            _ => self.proposals.follow(editor, world),
        }
        let Some(look) = self.proposals.look() else {
            return self.publish();
        };
        let shown = self.shared.borrow().draft.as_ref().map(|(side, _)| *side);
        let shows = look.tried.is_ok().then(|| self.side_shown(look.side));
        if look.level != tried || shown != shows {
            self.publish();
        }
    }

    /// Lets go the scenes that the editor read for proposals that wait no more.
    fn forget_scenes(&mut self) {
        if let Some(editor) = &mut self.editor {
            self.proposals.forget_scenes(editor.scenes());
        }
    }

    /// Tells the window `text`, a failure or not.
    fn tell(&self, failure: bool, text: String) {
        self.shared
            .borrow_mut()
            .notices
            .push(Notice { failure, text });
    }
}

/// Whose a journal found in a directory of journals is, as [`journal_in`] reads it.
pub(crate) enum Whose {
    /// The level's of that whole path, as its first entry says.
    Level(String),
    /// Of a level that this editor cannot tell: a journal of a later version, or a file that the
    /// system does not let it read.
    Unreadable,
    /// One that does not say its level: another file, or one torn in its first entry.
    Unknown,
}

/// What [`journal_in`] found.
#[derive(Debug, PartialEq)]
pub(crate) struct Found {
    /// The level's journal, or where it goes.
    pub(crate) journal: PathBuf,
    /// The levels that are no longer where their journals say, each with its journal.
    pub(crate) of_moved: Vec<(String, PathBuf)>,
}

/// What the person is told of `journal`, which holds what the level `of`, no longer there, did not
/// save. It may be the level open, moved or renamed since, or a copy of it deleted, whose steps would
/// be another's: the editor cannot tell.
fn moved(of: &str, journal: &Path) -> String {
    let journal = journal.display();
    format!(
        "{journal} holds steps never saved of {of}, which is no longer there. If this level is that \
         one, moved or renamed, quit without a change, and start the editor on it with --journal \
         {journal}, which brings them back; with --discard too, they are given up and set aside"
    )
}

/// The journal of the level whose whole path is `whole` and whose asset ID is `id`, in `directory`:
/// among `<id>.journal`, `<id>.2.journal` and on, whichever are missing, the one that `whose` says is
/// that level's; else the first that cannot be read, which may be its own and
/// whose opening is refused, so that what it holds is not passed by; else the first free name.
/// One that says no level is kept. A copy of a level, which has its asset ID, has a journal of its
/// own so.
pub(crate) fn journal_in(
    directory: &Path,
    id: &str,
    whole: &Path,
    whose: impl Fn(&Path) -> Whose,
) -> Found {
    let candidate = |count: u32| match count {
        1 => directory.join(format!("{id}.journal")),
        _ => directory.join(format!("{id}.{count}.journal")),
    };
    let number = |name: &str| {
        let number = name.strip_prefix(id)?.strip_suffix(".journal")?;
        match number.strip_prefix('.') {
            None => number.is_empty().then_some(1),
            Some(number) => number.parse::<u32>().ok().filter(|&number| number > 1),
        }
    };
    let entries = fs::read_dir(directory).into_iter().flatten().flatten();
    let mut numbers: Vec<u32> = entries
        .filter_map(|entry| number(entry.file_name().to_str()?))
        .collect();
    numbers.sort_unstable();
    let shown = whole.display().to_string();
    let (mut own, mut unreadable, mut of_moved) = (None, None, Vec::new());
    for journal in numbers.iter().map(|&number| candidate(number)) {
        match whose(&journal) {
            Whose::Level(level) if level == shown => {
                own.get_or_insert(journal);
            }
            Whose::Level(level) if journal::may_be_of(&level, whole) => {
                of_moved.push((level, journal));
            }
            Whose::Unreadable => {
                unreadable.get_or_insert(journal);
            }
            _ => {}
        }
    }
    let free = || {
        let mut names = (1..).map(candidate);
        let free = names.find(|name| fs::symlink_metadata(name).is_err());
        free.expect("a name is free past every journal")
    };
    Found {
        journal: own.or(unreadable).unwrap_or_else(free),
        of_moved,
    }
}

/// Who made `step`, and who undid it or did it again last, as the development channel says it: its
/// agents by their places in `agents`, where each is added once.
fn authors(step: HistoryStep<'_>, agents: &mut Vec<StepAgent>) -> StepAuthors {
    let mut author = |by: &Signature| {
        let agent = by.agent().map(|agent| {
            let agent = StepAgent {
                name: agent.agent.name.clone(),
                version: agent.agent.version.clone(),
                client: agent.client.name.clone(),
                client_version: agent.client.version.clone(),
                executable: agent.executable.clone(),
                session: agent.session,
            };
            let place = agents.iter().position(|each| *each == agent);
            place.unwrap_or_else(|| {
                agents.push(agent);
                agents.len() - 1
            }) as u32
        });
        StepAuthor {
            author: author_word(by).to_owned(),
            agent,
            at: by.at,
        }
    };
    StepAuthors {
        made: author(step.made),
        moved: step.moved.map(author),
    }
}

/// What the development channel says of who `by` is.
fn author_word(by: &Signature) -> &'static str {
    match by.author {
        Some(Author::Person) => "person",
        Some(Author::Agent(_)) => "agent",
        Some(_) | None => "unknown",
    }
}

/// `step`, which the agent of `asking` had undone or done again, as the actions' family says it.
fn step_moved(step: HistoryStep<'_>, undone: bool, asking: &Author) -> actions::StepMoved {
    let agent = step.made.agent();
    actions::StepMoved {
        label: step.label.to_owned(),
        undone,
        author: author_word(step.made).to_owned(),
        agent: agent.map(|agent| agent.agent.name.clone()),
        // The sessions' numbers start again at each run.
        yours: !step.recovered
            && matches!((agent, asking), (Some(made), Author::Agent(asks))
                if made.session == asks.session),
    }
}

/// Why the person's answer reaches no proposal.
const NO_LONGER_WAITS: &str = "the proposal no longer waits for an answer";

/// Refuses what `by` asks unless they are the person: no agent answers a proposal, nor changes what
/// the person looks at.
fn the_person_s(by: &Signature) -> Result<(), AppError> {
    match by.author {
        Some(Author::Person) => Ok(()),
        _ => Err("the person alone answers what an agent proposes".into()),
    }
}

/// The request that the development channel's `edit` makes.
fn request_of(edit: &Edit) -> Result<Request, AppError> {
    let identities = |texts: &[String]| -> Result<Vec<PersistentId>, AppError> {
        texts
            .iter()
            .map(|text| {
                text.parse::<PersistentId>()
                    .map_err(|error| AppError::from(error.to_string()))
            })
            .collect()
    };
    Ok(match edit {
        Edit::Step {
            label,
            commands,
            selection,
        } => Request::Step {
            label: label.clone(),
            commands: commands.clone(),
            selection: selection.as_deref().map(identities).transpose()?,
        },
        Edit::Undo => Request::Undo,
        Edit::Redo => Request::Redo,
        Edit::History => Request::History,
        Edit::Journal { .. } => {
            return Err("a page of the journal is read apart from the editor's requests".into());
        }
        Edit::Select { selection } => Request::Select(identities(selection)?),
        Edit::Write => Request::Write,
        Edit::Played => Request::Played,
        Edit::Propose {
            title,
            words,
            commands,
        } => Request::Propose {
            title: title.clone(),
            words: words.clone(),
            commands: commands.clone(),
        },
        Edit::Proposal { proposal, .. } => Request::Proposal(*proposal),
    })
}

impl Session {
    /// The journal that the editor keeps.
    fn kept_journal(&self) -> Result<&journal::Journal, AppError> {
        self.editor
            .as_ref()
            .ok_or(NOT_OPENED)?
            .kept_journal()
            .ok_or_else(|| "the editor keeps no journal".into())
    }

    /// The page of the journal from `cursor` within `page` and `bytes`
    /// ([`journal::Journal::page`]); a fault as [`Reply::Failed`].
    fn journal_page(
        &self,
        cursor: Option<&str>,
        bytes: Option<u64>,
        page: Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Reply, AppError> {
        Ok(self
            .kept_journal()?
            .page(cursor, page.within(None, bytes), time_up)
            .map_or_else(Reply::from, |page| Reply::Journal {
                text: page.text,
                next: page.next,
                end: page.end,
                lossy: page.lossy,
            }))
    }
}

/// The commands of the editor's own.
#[derive(Reflect)]
#[reflect(name = "slime_editor::Order")]
enum Order {
    /// Answers what the window asked and follows what Play told, sent in the frame that finds
    /// either waiting: both may change the world, a level written giving identities to what was
    /// created in it.
    Answer,
}

impl Session {
    /// Stops the run once the user quits, or once the journal cannot be written.
    fn stop_if_asked(&mut self, ctx: &mut SimulationContext<'_>) {
        if self.quit {
            ctx.request_exit();
        }
        if let Some(why) = self.broken.take() {
            ctx.exit_with_error(format!(
                "the editor's journal cannot be written, and the editor stops so as not to go on \
                 with what a crash would lose: {why}"
            ));
        }
    }
}

impl Simulation for Session {
    fn start(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
    ) -> Result<(), AppError> {
        self.waker = Some(ctx.waker());
        (self.program.register)(world);
        let first_run = match &self.recent {
            Some(file) => {
                let first = fs::symlink_metadata(file).is_err();
                match recent::read(file) {
                    Ok(levels) => self.shared.borrow_mut().recent = levels,
                    // Not written over: set aside, or left as it is.
                    Err(error) => match slime_files::set_aside(file, "unreadable") {
                        Ok(aside) => tracing::warn!(
                            file = %file.display(), %error, aside = %aside.display(),
                            "the recent levels cannot be read, and are set aside"
                        ),
                        Err(_) => {
                            tracing::warn!(
                                file = %file.display(), %error,
                                "the recent levels cannot be read, and are not kept"
                            );
                            self.recent = None;
                        }
                    },
                }
                first
            }
            None => false,
        };
        let level = self.options.level.clone();
        let (editor, journal) = self.open(
            world,
            &level,
            self.options.journal.as_deref(),
            self.options.discard,
        )?;
        self.editor = Some(editor);
        self.journal = journal;
        self.opened(&level::whole(&level));
        self.list_prefabs(world);
        if first_run {
            self.tell(false, hint());
        }
        self.publish();
        Ok(())
    }

    /// What the window asked and what Play told are answered by a command, which may change the
    /// level, before the image of the frame.
    fn update(&mut self, ctx: &mut SimulationContext<'_>, world: &World) {
        if let Some(player) = &self.player {
            self.told.extend(player.events());
        }
        let asked = !self.told.is_empty() || !self.shared.borrow().requests.is_empty();
        // Both wait for the next frame when the queue is full, which the log says.
        if !(asked && ctx.send(GameCommand::new(&Order::Answer)).is_ok()) {
            self.follow_the_look(world);
        }
        self.stop_if_asked(ctx);
    }

    /// Follows what Play told, then answers what the window asked, since the last frame.
    fn command(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
        command: &GameCommand,
    ) -> Result<(), AppError> {
        let Order::Answer = command.read()?;
        self.follow_play(world);
        let requests = std::mem::take(&mut self.shared.borrow_mut().requests);
        for Asked { request, by } in requests {
            // What an agent changes through the window's panels, a value or a drag, it changes in
            // what they show, which is what is selected.
            let known = match request {
                Request::Apply { .. } => self.knows_the_selection(origin_of(by.as_ref())),
                _ => Ok(()),
            };
            if let Err(error) = known.and_then(|()| self.handle(world, request, by)) {
                self.tell(true, error.to_string());
            }
            // What follows would go unjournaled: the program stops instead.
            if self.broken.is_some() {
                break;
            }
        }
        self.follow_the_look(world);
        self.stop_if_asked(ctx);
        Ok(())
    }

    /// A command that the presentation sends through `Context::send` is a step of the editor's
    /// history, the person's.
    fn apply(
        &mut self,
        _ctx: &mut SimulationContext<'_>,
        world: &mut World,
        command: &Command,
    ) -> Result<(), AppError> {
        self.apply_for(world, command, &Author::Person)
    }

    /// The level's library, through which the commands that a tool sends as text place prefabs.
    fn scenes(&mut self) -> Option<&mut SceneLibrary> {
        self.editor.as_mut().map(Editor::scenes)
    }
}

impl Editing for Session {
    /// A command that a tool sends is a step of the editor's history, its author's.
    fn apply_for(
        &mut self,
        world: &mut World,
        command: &Command,
        author: &Author,
    ) -> Result<(), AppError> {
        let label = format!("{} {}", command.kind(), command.entity());
        let request = Request::Apply {
            label,
            commands: vec![command.clone()],
            selection: None,
        };
        match self.handle(world, request, Some(author.clone())) {
            // The step is made: the program stops, as `broke` says.
            Err(_) if self.broken.is_some() => Ok(()),
            made => made.map(|_| ()),
        }
    }

    /// An agent's requests wait while a person's gesture is under way, and from the press that
    /// starts one, whose request the window sent but the core has not answered yet
    /// (`docs/adr/0161-the-open-step-and-the-handles.md`).
    fn edits_wait(&self) -> bool {
        self.editor.as_ref().is_some_and(Editor::in_gesture)
            || self
                .shared
                .borrow()
                .requests
                .iter()
                .any(|asked| matches!(asked.request, Request::Gesture(_)))
    }

    /// A check that took long is followed by a rest, so that agents never take the editor's thread
    /// by proposing.
    fn proposals_wait(&self) -> Option<Instant> {
        self.proposals.rests()
    }

    /// What an agent proposed goes with its session: nobody would learn the person's answer. The
    /// person who was looking at it is told why the viewports show the level again.
    fn sessions(&mut self, here: &dyn Fn(u64) -> bool) {
        self.agents.keep(here);
        let before = self.proposals.waiting().len();
        if let Some(proposal) = self.proposals.sessions(here) {
            let by = named_agent(&proposal.agent);
            let text = format!("{by} left: what it proposed went with it, and nothing changed");
            self.tell(false, text);
        }
        if self.proposals.waiting().len() != before {
            self.forget_scenes();
            self.publish();
        }
    }

    /// The editor's operations, those that find nothing to undo or to do again unavailable.
    fn actions(&self) -> Option<Offer<'_>> {
        let shared = self.shared.borrow();
        let unavailable = shared.unavailable().into_iter().filter_map(|(name, why)| {
            let why = why?;
            Some((name.to_owned(), why.to_owned()))
        });
        Some(Offer {
            actions: operation::actions(),
            windowed: shared.window,
            unavailable: unavailable.collect(),
        })
    }

    /// What came of an operation: `started` for what the game that plays is asked, which it does or
    /// refuses later, and for the program that quits; `given` for one that the window runs at its next frame,
    /// which alone knows; the steps moved through the history, each with who made it, as an agent
    /// may have undone another's.
    fn run(
        &mut self,
        world: &mut World,
        call: Call,
        author: &Author,
    ) -> Result<actions::Reply, AppError> {
        let operation = Operation::of(&call);
        let queued = self.shared.borrow().window_operations.len();
        let done = self.editor.as_ref().map_or(0, |each| each.done().len());
        let reply = self.handle(world, Request::Run(call), Some(author.clone()))?;
        let shared = self.shared.borrow();
        let outcome = match operation {
            Some(Operation::FileQuit) => actions::STARTED,
            Some(operation) if operation.changes() == Changes::Play => actions::STARTED,
            _ if shared.window_operations.len() > queued => actions::GIVEN,
            _ => actions::DONE,
        };
        let mut says = match (reply, operation, shared.play) {
            (
                Reply::Written {
                    left_out,
                    files,
                    waiting,
                    apart,
                },
                ..,
            ) => written_in_words(&left_out, &files, &waiting, &apart),
            (_, Some(Operation::PlayPause), Playing::Running { paused, .. }) => {
                vec![if paused { "it pauses" } else { "it resumes" }.to_owned()]
            }
            _ => Vec::new(),
        };
        let mut steps = Vec::new();
        if operation.is_some_and(|operation| operation.changes() == Changes::History)
            && let Some(editor) = &self.editor
        {
            let now = editor.done().len();
            let moved = done.abs_diff(now);
            let told = moved.min(actions::MAX_STEPS);
            if now < done {
                let undone = editor.undone().take(told);
                steps.extend(undone.map(|step| step_moved(step, true, author)));
            } else {
                let again = editor.done().skip(now - told);
                steps.extend(again.map(|step| step_moved(step, false, author)));
                steps.reverse();
            }
            if moved > told {
                says.push(format!("{} other steps moved before these", moved - told));
            }
        }
        Ok(actions::Reply::Ran {
            outcome: outcome.to_owned(),
            says,
            steps,
        })
    }

    /// The game that the editor plays gives an agent no more than the editor does: it is told what
    /// the person took away here, once it answers if it builds or starts. What the person gives
    /// back here, they give there at its own mark
    /// (`docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md`).
    fn limit_agent(&mut self, agent: &Named, client: &Named, to: AgentLimit) {
        if let Some(player) = &self.player {
            player.control(Control::LimitAgent {
                agent: agent.clone(),
                client: client.clone(),
                to,
            });
        }
    }

    fn edit(
        &mut self,
        world: &mut World,
        edit: &Edit,
        author: &Author,
        page: Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Reply, AppError> {
        // A page of the journal changes nothing that the window shows: it is read without
        // publishing to it. One asked with `wait` reaches `wait`; here, it is answered at once.
        if let Edit::Journal { cursor, bytes, .. } = edit {
            return self.journal_page(cursor.as_deref(), *bytes, page, time_up);
        }
        // Nor does reading what became of a proposal.
        if let Edit::Proposal { proposal, .. } = edit {
            return self.proposal(*proposal);
        }
        let request = request_of(edit)?;
        self.handle(world, request, Some(author.clone()))
    }

    /// A page of the journal from its end with `wait` is answered once the editor wrote past it,
    /// read as `edit` reads one, which the channel asks again in each frame; a proposal with
    /// `wait`, once it no longer waits, or the level refuses it.
    fn wait(
        &self,
        edit: &Edit,
        page: Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Option<Reply>, AppError> {
        let (cursor, bytes, wait) = match edit {
            Edit::Journal {
                cursor,
                bytes,
                wait,
            } => (cursor, bytes, wait),
            Edit::Proposal { proposal, wait } => {
                let reply = self.proposal(*proposal)?;
                let waits =
                    matches!(&reply, Reply::Proposal { state, why: None } if state == "waiting");
                return Ok((!(*wait && waits)).then_some(reply));
            }
            _ => return Err("only a page of the journal and a proposal wait".into()),
        };
        if *wait && let Some(cursor) = cursor {
            match self.kept_journal()?.at_end(cursor, page.program) {
                Ok(true) => return Ok(None),
                Ok(false) => {}
                Err(fault) => return Ok(Some(Reply::from(fault))),
            }
        }
        self.journal_page(cursor.as_deref(), *bytes, page, time_up)
            .map(Some)
    }
}

/// Writes `texts`, the scene files of a level by their asset IDs, into Play's directory, where the
/// game reads them in place of its cooked ones: every one beside its place first, so that a disk
/// without room leaves those of before. One that cannot be renamed then leaves some of each, and
/// the game is not started, nor told.
pub(crate) fn write_scenes(directory: &Path, texts: Vec<(AssetId, String)>) -> io::Result<()> {
    let mut beside = Vec::with_capacity(texts.len());
    for (id, text) in texts {
        let file = directory.join(format!("{id}.scene"));
        let part = directory.join(format!("{id}.scene.part"));
        fs::write(&part, text)?;
        beside.push((part, file));
    }
    beside
        .into_iter()
        .try_for_each(|(part, file)| fs::rename(part, file))
}

/// The files of the level of `editor`, as `world` has it, as the development channel says them.
fn files_of(editor: &Editor, world: &World) -> Vec<EditorFile> {
    let ids = world.parts(editor.key()).map(|part| part.id);
    let ids = std::iter::once(".").chain(ids);
    ids.zip(editor.files(world))
        .map(|(id, file)| EditorFile {
            id: id.to_owned(),
            path: file.display().to_string(),
        })
        .collect()
}

/// The prefabs of `assets` that a level of the files `level` can place: the scenes and the scene
/// files but those, each named by its source file, in their order; a file of several scenes,
/// as a glTF file may be, names each by the file and the scene's name, `props.glb: tree`, which
/// `scenes` resolves, or its asset ID where it cannot.
fn prefabs(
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

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use slime_app::{Host, HostConfig};
    use slime_assets::AssetKind;

    use uwui::declaration::{ParameterKind, Value};

    use super::*;
    use crate::signature::tests::agent;

    /// No agent turns the editor's listening for agents on or off by the operation's name: the
    /// person alone does, from the menu.
    #[test]
    fn no_agent_runs_the_operation_that_listens_for_agents() {
        let yard = Yard::new("listens");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        session.shared.borrow_mut().window = true;
        let refused =
            run(&mut host, &mut session, 1, "file.listen_for_agents", &[]).expect_err("refused");
        assert!(
            refused.to_string().contains("the person's alone"),
            "{refused}"
        );
        assert!(session.shared.borrow().window_operations.is_empty());
        let listen = Request::run("file.listen_for_agents", &[]);
        session
            .handle(host.world_mut(), listen, Some(Author::Person))
            .expect("the person's");
        assert_eq!(session.shared.borrow().window_operations.len(), 1);
    }

    /// The prefabs that a level can place: the scenes and the scene files of the cooked data but the
    /// level, by their sources, in their order; the scenes of one file named by the file and each
    /// scene, or by its asset ID where it cannot be resolved
    /// (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
    #[test]
    fn the_prefabs_are_the_scenes_but_the_level_each_named_once() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-prefabs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory");
        let mut manifest = slime_assets::Manifest::new();
        let entry = |kind, source: &str| slime_assets::ManifestEntry {
            kind,
            file: format!("{}.cooked", source.replace(['/', '.'], "_")),
            size: 0,
            needs: Vec::new(),
            source: source.to_owned(),
        };
        let id = AssetId::from_u128;
        manifest.insert(id(1), entry(AssetKind::SCENE_FILE, "yard.scene"));
        manifest.insert(id(2), entry(AssetKind::SCENE_FILE, "lamp.scene"));
        manifest.insert(id(3), entry(AssetKind::SCENE, "props.glb"));
        manifest.insert(id(4), entry(AssetKind::SCENE, "props.glb"));
        manifest.insert(id(5), entry(AssetKind::MESH, "props.glb"));
        manifest.insert(id(6), entry(AssetKind::SCENE, "a/sample.glb"));
        fs::write(
            directory.join(slime_assets::MANIFEST_FILE),
            manifest.to_bytes(),
        )
        .expect("written");
        let assets = CookedAssets::open(&directory).expect("opened");
        let world = World::new();
        let mut scenes = SceneLibrary::of(assets.clone());
        let listed = prefabs(&assets, &[id(1)], &mut scenes, world.registry());
        let names: Vec<&str> = listed.iter().map(|(_, name)| name.as_str()).collect();
        let (three, four) = (
            format!("props.glb: {}", id(3)),
            format!("props.glb: {}", id(4)),
        );
        assert_eq!(names, ["a/sample.glb", "lamp.scene", &three, &four]);
        let _ = fs::remove_dir_all(&directory);
    }
    use crate::program::Lighting;

    /// A yard of its own, without prefabs, and empty cooked data, in a directory of the test's own.
    struct Yard {
        directory: PathBuf,
    }

    impl Yard {
        fn new(name: &str) -> Self {
            let directory = std::env::temp_dir().join(format!(
                "slime-editor-program-{}-{name}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(directory.join("cooked")).expect("a directory");
            fs::write(
                directory.join("cooked").join(slime_assets::MANIFEST_FILE),
                slime_assets::Manifest::new().to_bytes(),
            )
            .expect("an empty manifest");
            fs::write(
                directory.join("yard.scene"),
                "# The yard.\n\nlayout = 2\n\n[entities]\nwell = { components = { Name = \"well\" } }\n",
            )
            .expect("the yard");
            fs::write(
                directory.join("yard.scene.meta"),
                "id = \"00000000-0000-0000-0000-000000000001\"\n",
            )
            .expect("its metadata");
            Self { directory }
        }

        fn journal(&self) -> PathBuf {
            self.directory.join("yard.journal")
        }

        /// A session of the yard, started with `arguments` and its journal.
        fn start(&self, arguments: &[&str]) -> Result<(Host, Session), String> {
            let mut arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
            arguments.extend(["--journal".into(), self.journal().into_os_string()]);
            self.start_with(arguments)
        }

        /// The journal that a session of the yard keeps without `--journal`, in its directory of
        /// journals: its asset ID's.
        fn journal_in_journals(&self) -> PathBuf {
            self.directory
                .join("journals")
                .join("00000000-0000-0000-0000-000000000001.journal")
        }

        /// A session of the yard, started with `arguments` alone.
        fn start_with(&self, arguments: Vec<OsString>) -> Result<(Host, Session), String> {
            self.start_program(arguments, |_| {})
        }

        /// A session of the yard, started with `arguments` alone, its program as `change` leaves
        /// it.
        fn start_program(
            &self,
            arguments: Vec<OsString>,
            change: impl FnOnce(&mut Program),
        ) -> Result<(Host, Session), String> {
            let mut program = Program {
                name: "editor",
                level: self.directory.join("yard.scene"),
                key: "yard",
                assets: self.directory.join("cooked"),
                sources: None,
                register: |_| {},
                lighting: Lighting::default(),
                play: None,
                build: None,
                layout: None,
            };
            change(&mut program);
            let options = crate::program::parse(&program, arguments)
                .expect("options")
                .expect("not --help");
            let mut session = Session::new(
                &program,
                options,
                Shared::default(),
                None,
                Some(self.directory.join("journals")),
            );
            let mut host = Host::new(&HostConfig::default());
            host.start(&mut session)
                .map_err(|error| error.to_string())?;
            Ok((host, session))
        }
    }

    impl Drop for Yard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.directory);
        }
    }

    /// What `session` answers to `edit` from a tool, a page within the most and without a clock.
    fn edit(host: &mut Host, session: &mut Session, edit: &Edit) -> Result<Reply, AppError> {
        session.edit(
            host.world_mut(),
            edit,
            &Author::Agent(agent("claude-code", 1)),
            Page::new(1, usize::MAX),
            &mut || false,
        )
    }

    /// What the agent of the session numbered `by` is told once it ran the operation `name` with
    /// `words`, its arguments.
    fn run(
        host: &mut Host,
        session: &mut Session,
        by: u64,
        name: &str,
        words: &[&str],
    ) -> Result<actions::Reply, AppError> {
        let operation = Operation::named(name).expect("an operation");
        let words = words.iter().map(|&word| word.to_owned());
        let call = operation.call_with_words(words)?;
        let by = Author::Agent(agent("claude-code", by));
        session.run(host.world_mut(), call, &by)
    }

    /// Has the agent of the session numbered `by` read the history.
    fn read(host: &mut Host, session: &mut Session, by: u64) {
        let by = Author::Agent(agent("claude-code", by));
        session
            .handle(host.world_mut(), Request::History, Some(by))
            .expect("the history");
    }

    /// Has the person ask `request`.
    fn person(host: &mut Host, session: &mut Session, request: Request) {
        session
            .handle(host.world_mut(), request, Some(Author::Person))
            .expect("the person's");
    }

    /// The labels of the steps that `reply` says were moved, each with whether it was undone and
    /// whether it is of the agent that asked.
    fn moved(reply: &actions::Reply) -> Vec<(&str, bool, bool)> {
        let actions::Reply::Ran { steps, .. } = reply else {
            panic!("{reply:?}");
        };
        let told = |step: &'_ actions::StepMoved| (step.undone, step.yours);
        steps
            .iter()
            .map(|step| (step.label.as_str(), told(step).0, told(step).1))
            .collect()
    }

    /// An agent undoes, does again and goes to a step of the history that it knows alone: the
    /// person's step made since it read refuses it, until it reads again; its own steps do not.
    #[test]
    fn an_agent_moves_through_the_history_that_it_saw_last_alone() {
        let yard = Yard::new("the history seen");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let take_away = |session: &mut Session, host: &mut Host, label: &str| {
            let command = "[Delete]\nentity = \"yard/well\"\n".to_owned();
            let made = Request::Step {
                label: label.to_owned(),
                commands: vec![command],
                selection: None,
            };
            person(host, session, made);
        };
        // What it did itself, it knows.
        run(&mut host, &mut session, 1, "edit.create", &[]).expect("its own");
        let undone = run(&mut host, &mut session, 1, "edit.undo", &[]).expect("its own");
        assert_eq!(moved(&undone), [("Create an entity", true, true)]);
        run(&mut host, &mut session, 1, "edit.redo", &[]).expect("its own again");

        take_away(&mut session, &mut host, "Take the well away");
        for (name, words) in [("edit.undo", &[][..]), ("edit.go_to_step", &["0"])] {
            let why = run(&mut host, &mut session, 1, name, words).expect_err("not seen");
            assert!(why.to_string().contains("reads it again"), "{name}: {why}");
        }
        let undo = edit(&mut host, &mut session, &Edit::Undo);
        assert!(undo.is_err(), "whichever way it asks");
        assert_eq!(done(&mut host, &mut session).0.len(), 2, "and now it read");
        let all = run(&mut host, &mut session, 1, "edit.go_to_step", &["0"]).expect("seen");
        assert_eq!(
            moved(&all),
            [
                ("Create an entity", true, true),
                ("Take the well away", true, false)
            ],
            "the last moved first"
        );
        let again = run(&mut host, &mut session, 1, "edit.go_to_step", &["2"]).expect("its own");
        assert_eq!(
            moved(&again),
            [
                ("Take the well away", false, false),
                ("Create an entity", false, true)
            ]
        );
        person(&mut host, &mut session, Request::Undo);
        let why = run(&mut host, &mut session, 1, "edit.redo", &[]).expect_err("not seen");
        assert!(why.to_string().contains("reads it again"), "{why}");
    }

    /// The sessions' numbers start again at each run: a step recovered is told as no agent's own,
    /// though the one that made it had the number of the one that asks.
    #[test]
    fn a_step_of_an_earlier_run_is_no_agent_s_own() {
        let yard = Yard::new("an earlier run");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        run(&mut host, &mut session, 1, "edit.create", &[]).expect("made");
        drop((host, session));
        let (mut host, mut session) = yard.start(&[]).expect("started again");
        let why = run(&mut host, &mut session, 1, "edit.undo", &[]).expect_err("not seen");
        assert!(why.to_string().contains("reads it again"), "{why}");
        read(&mut host, &mut session, 1);
        let undone = run(&mut host, &mut session, 1, "edit.undo", &[]).expect("read");
        assert_eq!(moved(&undone), [("Create an entity", true, false)]);
        let again = run(&mut host, &mut session, 1, "edit.redo", &[]).expect("read");
        assert_eq!(moved(&again), [("Create an entity", false, false)]);
        run(&mut host, &mut session, 1, "edit.create", &[]).expect("made");
        let undone = run(&mut host, &mut session, 1, "edit.undo", &[]).expect("its own");
        assert_eq!(moved(&undone), [("Create an entity", true, true)]);
    }

    /// An agent changes and copies what is selected as it saw it last alone, by the operation that
    /// it repeats too; another that saw it is let; and what it selects itself, it knows.
    #[test]
    fn an_agent_changes_the_selection_that_it_saw_last_alone() {
        let yard = Yard::new("the selection seen");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let select = |selection: &[&str]| {
            let each = |identity: &&str| identity.parse().expect("an identity");
            selection.iter().map(each).collect::<Vec<_>>()
        };
        let chosen = Edit::Select {
            selection: vec!["yard/well".to_owned()],
        };
        edit(&mut host, &mut session, &chosen).expect("selected");
        // It selects the group that it makes, which it knows.
        run(&mut host, &mut session, 1, "edit.group", &[]).expect("what it selected");
        let group = session.editor().expect("open").selection().to_vec();
        person(
            &mut host,
            &mut session,
            Request::Select(select(&["yard/well"])),
        );
        for name in ["edit.group", "edit.delete", "edit.copy", "edit.repeat"] {
            let why = run(&mut host, &mut session, 1, name, &[]).expect_err("not seen");
            assert!(why.to_string().contains("selected"), "{name}: {why}");
        }
        person(&mut host, &mut session, Request::Select(group));
        run(&mut host, &mut session, 1, "edit.repeat", &[]).expect("as it saw it");
        let why = run(&mut host, &mut session, 2, "edit.delete", &[]).expect_err("never read");
        assert!(why.to_string().contains("selected"), "{why}");
        read(&mut host, &mut session, 2);
        run(&mut host, &mut session, 2, "edit.delete", &[]).expect("read");
    }

    /// An agent's copy is its own: the person's clipboard, that of the system with it, stays as it
    /// was, and no other agent pastes it, nor what the person copied.
    #[test]
    fn an_agent_pastes_what_it_copied_and_no_other_does() {
        let yard = Yard::new("clipboards");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let chosen = Edit::Select {
            selection: vec!["yard/well".to_owned()],
        };
        edit(&mut host, &mut session, &chosen).expect("selected");
        for window in [false, true] {
            session.shared.borrow_mut().window = window;
            run(&mut host, &mut session, 1, "edit.copy", &[]).expect("copied");
            run(&mut host, &mut session, 1, "edit.paste", &[]).expect("pasted");
            assert!(session.shared.borrow().clipboard.is_none());
            assert_eq!(session.shared.borrow().copies, 0);
            edit(&mut host, &mut session, &chosen).expect("selected");
        }
        person(&mut host, &mut session, Request::run("edit.copy", &[]));
        assert_eq!(session.shared.borrow().copies, 1);
        let why = run(&mut host, &mut session, 2, "edit.paste", &[]).expect_err("nothing");
        assert!(why.to_string().contains("copied nothing"), "{why}");
        session.sessions(&|_| false);
        let why = run(&mut host, &mut session, 1, "edit.paste", &[]).expect_err("gone");
        assert!(why.to_string().contains("copied nothing"), "{why}");
    }

    /// What an agent is told of an operation: done, with what the editor says of it; given to the
    /// window, which runs it later; begun; refused.
    #[test]
    fn an_agent_is_told_how_far_what_it_ran_is() {
        let yard = Yard::new("outcomes");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let told = |reply: Result<actions::Reply, AppError>| match reply.expect("ran") {
            actions::Reply::Ran { outcome, says, .. } => (outcome, says.join("; ")),
            reply => panic!("{reply:?}"),
        };
        let listed = |session: &Session, name: &str| {
            let offer = Editing::actions(session).expect("an editor's");
            offer.unavailable.contains_key(name)
        };
        assert!(listed(&session, "edit.undo"));
        run(&mut host, &mut session, 1, "edit.create", &[]).expect("made");
        assert!(!listed(&session, "edit.undo") && listed(&session, "edit.redo"));
        let (outcome, says) = told(run(&mut host, &mut session, 1, "file.save", &[]));
        assert_eq!(outcome, actions::DONE);
        assert!(says.starts_with("the level is written, whole"), "{says}");
        session.shared.borrow_mut().window = true;
        let (outcome, _) = told(run(&mut host, &mut session, 1, "view.palette", &[]));
        assert_eq!(outcome, actions::GIVEN);
        let (outcome, _) = told(run(&mut host, &mut session, 1, "file.quit", &[]));
        assert_eq!(outcome, actions::STARTED);
        assert!(run(&mut host, &mut session, 1, "play.pause", &[]).is_err());
    }

    fn step(host: &mut Host, session: &mut Session, label: &str, command: &str) {
        let made = Edit::Step {
            label: label.to_owned(),
            commands: vec![command.to_owned()],
            selection: None,
        };
        edit(host, session, &made).expect("made");
    }

    fn done(host: &mut Host, session: &mut Session) -> (Vec<String>, u64) {
        match edit(host, session, &Edit::History).expect("the history") {
            Reply::History { history } => (history.done, history.recovered),
            reply => panic!("{reply:?}"),
        }
    }

    #[test]
    fn a_session_recovers_what_its_journal_holds_that_the_file_does_not_and_only_that() {
        let yard = Yard::new("recovers");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        step(
            &mut host,
            &mut session,
            "Rename",
            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n",
        );
        host.stop(&mut session);
        drop(session);
        // Stopped without writing: the step comes back, with its history.
        let (mut host, mut session) = yard.start(&[]).expect("started again");
        assert_eq!(
            done(&mut host, &mut session),
            (vec!["Rename".to_owned()], 1)
        );
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        assert!(
            fs::read_to_string(yard.directory.join("yard.scene"))
                .expect("the yard")
                .contains("old well")
        );
        drop(session);
        // Nothing unwritten: the level opens from its file, its journal anew.
        let (mut host, mut session) = yard.start(&[]).expect("started again");
        assert_eq!(done(&mut host, &mut session), (Vec::new(), 0));
    }

    /// The project's folder is moved or renamed after a crash: the journal, found by the level's ID,
    /// names a file that is no longer there.
    #[test]
    fn the_steps_of_a_level_moved_since_are_told_of_and_brought_back_when_asked() {
        let old = Yard::new("before the move");
        let arguments = |yard: &Yard| -> Vec<OsString> {
            vec![
                "--journal".into(),
                yard.journal_in_journals().into_os_string(),
            ]
        };
        let (mut host, mut session) = old.start_with(Vec::new()).expect("started");
        let text = "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n";
        step(&mut host, &mut session, "Rename", text);
        host.stop(&mut session);
        drop(session);
        let new = Yard {
            directory: old.directory.with_extension("moved"),
        };
        let _ = fs::remove_dir_all(&new.directory);
        let whole = level::whole(&old.directory.join("yard.scene"));
        fs::rename(&old.directory, &new.directory).expect("moved");
        let kept = fs::read_to_string(new.journal_in_journals()).expect("the journal");

        let (mut host, mut session) = new.start_with(Vec::new()).expect("opened from its file");
        assert_eq!(done(&mut host, &mut session), (Vec::new(), 0));
        let told = |session: &Session| {
            let shared = session.shared.borrow();
            let mut notices = shared.notices.iter();
            notices.any(|notice| {
                let named = notice.text.contains(&whole.display().to_string());
                notice.failure && named && notice.text.contains("--journal")
            })
        };
        assert!(told(&session));
        drop(session);
        let journal = fs::read_to_string(new.journal_in_journals()).expect("the journal");
        assert_eq!(journal, kept, "left as it was");

        let (mut host, mut session) = new.start_with(arguments(&new)).expect("brought back");
        assert_eq!(
            done(&mut host, &mut session),
            (vec!["Rename".to_owned()], 1)
        );
        drop(session);
        // It is this level's from then on: found without being named.
        let (mut host, mut session) = new.start_with(Vec::new()).expect("found");
        assert!(!told(&session));
        assert_eq!(
            done(&mut host, &mut session),
            (vec!["Rename".to_owned()], 1)
        );
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        drop(session);
        let (mut host, mut session) = new.start_with(Vec::new()).expect("saved");
        assert_eq!(done(&mut host, &mut session), (Vec::new(), 0));
    }

    /// The part `north` of the yard, whose level names it from now on.
    fn cut(yard: &Yard) -> PathBuf {
        let id = "00000000-0000-0000-0000-000000000002";
        let north = yard.directory.join("north.scene");
        fs::write(
            yard.directory.join("yard.scene"),
            format!(
                "layout = 2\n\n[assets]\nnorth = {{ id = \"{id}\", path = \"north.scene\" }}\n\n\
                 [parts.north]\nscene = \"north\"\n\n[entities.well]\n"
            ),
        )
        .expect("the yard");
        fs::write(&north, "layout = 2\n\n[entities.gate]\n").expect("the part");
        fs::write(
            yard.directory.join("north.scene.meta"),
            format!("id = \"{id}\"\n"),
        )
        .expect("its metadata");
        north
    }

    #[test]
    fn a_part_opened_alone_is_refused_and_names_its_level() {
        let yard = Yard::new("part alone");
        let north = cut(&yard);
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let north = north.display().to_string();
        let why = run(&mut host, &mut session, 1, "file.open", &[&north])
            .expect_err("refused")
            .to_string();
        assert!(
            why.contains("north.scene") && why.contains("yard.scene"),
            "{why}"
        );
        // The level open stays.
        let editor = session.editor().expect("a level open");
        assert_eq!(editor.file(), yard.directory.join("yard.scene"));
        assert!(
            host.world()
                .find(&"yard/gate".parse().expect("one"))
                .is_some()
        );
    }

    /// The record of a save of the yard's north, from `before` to `after`.
    fn record(yard: &Yard, before: &str, after: &str) -> PathBuf {
        let record = yard.directory.join("yard.scene.writing");
        let text = format!(
            "version = 1\nfiles = 1\n# file\npath = \"north.scene\"\n# before\ntext = {before:?}\n\
             # after\ntext = {after:?}\n"
        );
        fs::write(&record, text).expect("the record");
        record
    }

    /// The save that a first editor is in the middle of is its own: another, refused, leaves the
    /// level's files as they are.
    #[test]
    fn a_second_editor_refused_does_not_end_the_save_of_the_first() {
        let yard = Yard::new("second");
        let north = cut(&yard);
        let (_host, _session) = yard.start(&[]).expect("started");
        let before = fs::read_to_string(&north).expect("read");
        let record = record(&yard, &before, "layout = 2\n");
        let why = yard.start(&[]).map(drop).expect_err("refused");
        assert!(why.contains("another program"), "{why}");
        assert_eq!(fs::read_to_string(&north).expect("read"), before);
        assert!(record.exists());
    }

    /// A save cut whose file another program changed since stops the start, which says how to go
    /// on: `--discard` gives the save up, with the journal.
    #[test]
    fn discard_gives_up_a_save_that_cannot_be_ended() {
        let yard = Yard::new("given up");
        let north = cut(&yard);
        let theirs = fs::read_to_string(&north).expect("read");
        let record = record(&yard, "layout = 2\n", "layout = 2\n\n[entities.post]\n");
        let why = yard.start(&[]).map(drop).expect_err("refused");
        assert!(
            why.contains("north.scene") && why.contains("--discard"),
            "{why}"
        );
        let (host, session) = yard.start(&["--discard"]).expect("started");
        assert_eq!(fs::read_to_string(&north).expect("read"), theirs);
        assert!(!record.exists());
        let gate = &"yard/gate".parse().expect("one");
        assert!(host.world().find(gate).is_some());
        let kept = yard.directory.join("yard.scene.writing.discarded");
        let text = fs::read_to_string(&kept).expect("kept");
        assert!(text.contains("entities.post"));
        let shared = session.shared.borrow();
        let told = |notice: &crate::shared::Notice| {
            notice.failure
                && notice.text.contains("north.scene")
                && notice.text.contains(&kept.display().to_string())
        };
        assert!(shared.notices.iter().any(told));
    }

    /// The files of a save that wait, and those that another program changed, are told to the
    /// person, in the log that they read, and to the agent that asked.
    #[test]
    fn a_save_tells_the_files_that_wait_and_those_changed_apart() {
        let yard = Yard::new("told");
        cut(&yard);
        let (_host, session) = yard.start(&[]).expect("started");
        let file = |name: &str| yard.directory.join(name);
        let reply = session.written(Saved {
            files: vec![file("yard.scene")],
            waiting: vec![(file("north.scene"), "in use".to_owned())],
            apart: vec![file("south.scene")],
            ..Saved::default()
        });
        let Reply::Written {
            files,
            waiting,
            apart,
            ..
        } = reply
        else {
            panic!("{reply:?}");
        };
        assert_eq!((files.len(), waiting.len(), apart.len()), (1, 1, 1));
        let shared = session.shared.borrow();
        let said = |failure: bool, words: &str| {
            let mut notices = shared.notices.iter();
            notices.any(|notice| notice.failure == failure && notice.text == words)
        };
        assert!(waiting[0].contains("in use") && said(true, &waiting[0]));
        assert!(apart[0].contains("south.scene") && said(false, &apart[0]));
    }

    /// A save cut by a crash, and no cooked data: the cooker, which refuses such a level, finds it
    /// whole.
    #[test]
    fn a_save_cut_is_ended_before_the_editor_cooks() {
        let yard = Yard::new("cut before cooking");
        cut(&yard);
        let quoted = |file: &str, before: &str| {
            let text = fs::read_to_string(yard.directory.join(file)).expect("read");
            assert_eq!(text, before);
            format!("{text:?}")
        };
        let (gate, post) = (
            "layout = 2\n\n[entities.gate]\n",
            "layout = 2\n\n[entities.post]\n",
        );
        let record = yard.directory.join("yard.scene.writing");
        fs::write(
            &record,
            format!(
                "version = 1\nfiles = 1\n# file\npath = \"north.scene\"\n# before\ntext = {}\n\
                 # after\ntext = {post:?}\n",
                quoted("north.scene", gate)
            ),
        )
        .expect("the record");
        let cooked = yard.directory.join("cooked");
        fs::remove_dir_all(&cooked).expect("no cooked data");
        let sources = yard.directory.join("sources");
        fs::create_dir(&sources).expect("a directory");
        for file in ["yard.scene", "north.scene"] {
            for file in [file.to_owned(), format!("{file}.meta")] {
                fs::rename(yard.directory.join(&file), sources.join(&file)).expect("moved");
            }
        }
        let moved = sources.join("yard.scene.writing");
        fs::rename(&record, &moved).expect("moved");
        let (host, _session) = yard
            .start_program(Vec::new(), |program| {
                program.level = sources.join("yard.scene");
                program.sources = Some(sources);
            })
            .expect("cooked, then opened");
        let found = |id: &str| host.world().find(&id.parse().expect("one")).is_some();
        assert!(found("yard/post") && !found("yard/gate"));
        assert!(!moved.exists() && cooked.is_dir());
    }

    #[test]
    fn a_journal_that_cannot_be_played_again_stays_as_it_was_and_discard_sets_it_aside() {
        let yard = Yard::new("kept");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        step(
            &mut host,
            &mut session,
            "Rename",
            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n",
        );
        drop(session);
        let journal = fs::read(yard.journal()).expect("the journal");
        // The level changed apart from the editor: its journal cannot be played on it.
        fs::write(yard.directory.join("yard.scene"), "layout = 2\n").expect("changed by hand");
        let Err(why) = yard.start(&[]) else {
            panic!("a journal of another text of the level played again");
        };
        assert!(why.contains("--discard"), "{why}");
        assert_eq!(
            fs::read(yard.journal()).expect("kept"),
            journal,
            "the journal is kept whole"
        );
        // Twice set aside, neither over the other.
        for aside in ["yard.journal.discarded", "yard.journal.discarded.2"] {
            let (mut host, mut session) = yard.start(&["--discard"]).expect("discarded");
            assert_eq!(done(&mut host, &mut session), (Vec::new(), 0));
            step(
                &mut host,
                &mut session,
                "Again",
                "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n",
            );
            drop(session);
            assert!(yard.directory.join(aside).is_file(), "{aside}");
        }
        assert_eq!(
            fs::read(yard.directory.join("yard.journal.discarded")).expect("set aside"),
            journal
        );
    }

    #[test]
    fn a_journal_that_is_not_text_stops_the_start_and_discard_sets_it_aside() {
        let yard = Yard::new("not-text");
        fs::write(yard.journal(), b"# level\nkey = \"caf\xC3").expect("a torn journal");
        let Err(why) = yard.start(&[]) else {
            panic!("a journal that is not text started");
        };
        assert!(
            why.contains("not text") && why.contains("--discard"),
            "{why}"
        );
        yard.start(&["--discard"]).expect("set aside");
        assert!(yard.directory.join("yard.journal.discarded").is_file());
    }

    #[test]
    fn a_journal_whose_last_entry_is_torn_stops_the_start_and_stays_as_it_was() {
        let yard = Yard::new("torn");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        step(
            &mut host,
            &mut session,
            "Light",
            "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n",
        );
        drop(session);
        let mut journal = fs::read(yard.journal()).expect("the journal");
        journal.truncate(journal.len() - 4);
        fs::write(yard.journal(), &journal).expect("torn");
        let Err(why) = yard.start(&[]) else {
            panic!("a torn journal played again");
        };
        assert!(why.contains("--discard"), "{why}");
        assert_eq!(fs::read(yard.journal()).expect("kept"), journal);
    }

    #[test]
    fn a_crash_between_the_level_s_write_and_its_journal_s_mark_starts_again() {
        let yard = Yard::new("mark-lost");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        step(
            &mut host,
            &mut session,
            "Rename",
            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n",
        );
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        drop(session);
        // The editor crashed once the level's file was renamed, before its journal's mark.
        let marked = fs::read_to_string(yard.journal()).expect("the journal");
        let unmarked = marked
            .rfind("# written\n")
            .map(|mark| marked[..mark].to_owned())
            .expect("the mark last");
        fs::write(yard.journal(), &unmarked).expect("the mark lost");
        let level = fs::read(yard.directory.join("yard.scene")).expect("the yard");
        let (mut host, mut session) = yard.start(&[]).expect("started again");
        assert_eq!(
            done(&mut host, &mut session),
            (vec!["Rename".to_owned()], 1)
        );
        match edit(&mut host, &mut session, &Edit::History).expect("the history") {
            Reply::History { history } => assert_eq!(history.unwritten, 0),
            reply => panic!("{reply:?}"),
        }
        assert_eq!(fs::read_to_string(yard.journal()).expect("marked"), marked);
        assert_eq!(
            fs::read(yard.directory.join("yard.scene")).expect("kept"),
            level
        );
        drop(session);
        // Marked again: the level opens from its file, its journal anew.
        let (mut host, mut session) = yard.start(&[]).expect("started again");
        assert_eq!(done(&mut host, &mut session), (Vec::new(), 0));
    }

    /// Who did what each step's label names, and who moved it last, in the words and by the
    /// sessions of the reply.
    fn authors_of(
        host: &mut Host,
        session: &mut Session,
    ) -> Vec<(String, Option<u64>, Option<u64>)> {
        let Reply::History { history } = edit(host, session, &Edit::History).expect("the history")
        else {
            panic!("not the history");
        };
        let session_of =
            |by: &StepAuthor| by.agent.map(|place| history.agents[place as usize].session);
        history
            .done_by
            .iter()
            .chain(&history.undone_by)
            .map(|by| {
                let moved = by.moved.as_ref().and_then(session_of);
                (by.made.author.clone(), session_of(&by.made), moved)
            })
            .collect()
    }

    /// The steps that an operation makes, undoes or does again through others are of who ran it, each
    /// agent under its own session: a step gone to, an operation repeated.
    #[test]
    fn what_an_operation_does_through_others_is_of_who_ran_it() {
        let yard = Yard::new("operations by agents");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let mut ran = |session: &mut Session, name: &str, arguments: &[&str], by: u64| {
            read(&mut host, session, by);
            run(&mut host, session, by, name, arguments)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        };
        ran(&mut session, "edit.create", &[], 1);
        ran(&mut session, "edit.group", &[], 2);
        ran(&mut session, "edit.repeat", &[], 1);
        ran(&mut session, "edit.go_to_step", &["0"], 4);
        ran(&mut session, "edit.go_to_step", &["1"], 5);
        let made = |by: u64, moved: u64| ("agent".to_owned(), Some(by), Some(moved));
        assert_eq!(
            authors_of(&mut host, &mut session),
            [made(1, 5), made(2, 4), made(1, 4)]
        );
        let labels: Vec<String> = {
            let shared = session.shared.borrow();
            let steps = shared.done.iter().chain(&shared.undone);
            steps.map(|step| step.label.clone()).collect()
        };
        assert_eq!(labels[0], labels[2], "its own last, not the other's");
        assert_ne!(labels[0], labels[1]);
        // One who made no step has none to repeat.
        let refused = session
            .handle(
                host.world_mut(),
                Request::run("edit.repeat", &[]),
                Some(Author::Person),
            )
            .expect_err("nothing to repeat");
        assert!(refused.to_string().contains("that you ran"), "{refused}");
    }

    /// However many agents make a step after the person, `edit.repeat` keeps the person's last, and
    /// of the agents' the latest.
    #[test]
    fn no_number_of_agents_makes_the_editor_forget_what_the_person_repeats() {
        let yard = Yard::new("repeated by many");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let agent = |number: usize| {
            let number = u64::try_from(number).expect("small");
            Author::Agent(agent("claude-code", number))
        };
        let mut run = |session: &mut Session, name: &str, by: Author| {
            session
                .handle(host.world_mut(), Request::History, Some(by.clone()))
                .expect("read");
            session
                .handle(host.world_mut(), Request::run(name, &[]), Some(by))
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        };
        run(&mut session, "edit.create", Author::Person);
        for number in 0..REPEATERS {
            run(&mut session, "edit.group", agent(number));
        }
        let kept = |by: Author| {
            session
                .last
                .iter()
                .any(|(each, _)| *each == Some(by.clone()))
        };
        assert_eq!(session.last.len(), REPEATERS);
        assert!(kept(Author::Person));
        assert!(kept(agent(REPEATERS - 1)) && !kept(agent(0)));
    }

    /// Every operation that takes parameters reads them by the names and the kinds that it declares:
    /// one read by another name would panic. Those of the window are run by its own tests.
    #[test]
    fn every_operation_reads_the_parameters_that_it_declares() {
        let yard = Yard::new("parameters");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let mut ran = 0;
        for declared in operation::actions().iter() {
            let values = declared.parameters().iter().map(|parameter| {
                let value = match parameter.kind() {
                    ParameterKind::Whole => Value::Whole(0),
                    ParameterKind::Number => Value::Number(1.0),
                    ParameterKind::OneOf(choices) => Value::from(choices[0].value()),
                    _ => Value::from("nothing.scene.toml"),
                };
                (parameter.name(), value)
            });
            if values.len() == 0 {
                continue;
            }
            let call = operation::actions()
                .call(declared.name(), values)
                .expect("its own kinds");
            // Refused or done: what no such file, no game or no window answers.
            let _ = session.handle(host.world_mut(), Request::Run(call), Some(Author::Person));
            ran += 1;
        }
        assert_eq!(ran, 9, "an operation gained or lost its parameters");
    }

    /// Without a window, what works in it alone is refused, saying so, and nothing else is for that:
    /// the declaration says which are.
    #[test]
    fn without_a_window_what_is_declared_to_need_one_is_refused_and_that_alone() {
        let yard = Yard::new("no window");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        for declared in operation::actions().iter() {
            let Ok(call) = operation::actions().bare_call(declared.name()) else {
                // Those that move, close and open a panel take the names of panels.
                assert!(declared.needs_window() == declared.name().starts_with("view."));
                continue;
            };
            let run = Request::Run(call);
            let answer = session.handle(host.world_mut(), run, Some(Author::Person));
            let refused =
                answer.is_err_and(|why| why.to_string().contains("this run has no window"));
            assert_eq!(refused, declared.needs_window(), "{}", declared.name());
        }
    }

    /// A journal of version 1, sound, that the disk has no room to write again: the person is told
    /// that nothing is lost, not to set it aside.
    #[cfg(unix)]
    #[test]
    fn a_journal_that_cannot_be_written_again_is_not_told_as_one_to_discard() {
        use std::os::unix::fs::PermissionsExt;
        let yard = Yard::new("unwritable");
        drop(yard.start(&[]).expect("started"));
        let level = fs::read_to_string(yard.journal()).expect("the journal");
        // The level's text was in its own entry then.
        let file = level.find("# file\n").expect("the level's file");
        let text = level.find("text = ").expect("its text");
        let kept = level[..file].replace("# journal 3\n", "# journal 1\n")
            + &level[text..]
            + "# do\nlabel = \"Rename\"\n# command\n[SetProperty]\nentity = \"yard/well\"\n\
               component = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n";
        fs::write(yard.journal(), &kept).expect("a journal of version 1");
        let mode = |mode| fs::set_permissions(&yard.directory, fs::Permissions::from_mode(mode));
        // No file beside the journal can be made, as on a full disk.
        mode(0o555).expect("set");
        let started = yard.start(&[]).map(|_| ());
        mode(0o755).expect("given back");
        let why = started.expect_err("it cannot be written again");
        assert!(why.contains("nothing is lost"), "{why}");
        assert!(!why.contains("--discard"), "{why}");
        assert_eq!(fs::read_to_string(yard.journal()).expect("kept"), kept);
        let (mut host, mut session) = yard.start(&[]).expect("once it can");
        assert_eq!(
            done(&mut host, &mut session),
            (vec!["Rename".to_owned()], 1)
        );
    }

    #[test]
    fn a_journal_of_a_later_version_stops_the_start_and_stays_as_it_was() {
        let yard = Yard::new("later");
        // Whatever a later editor writes after its version, all of it written, or bytes that are
        // not UTF-8.
        let later: &[u8] = b"# journal 4 more\n# level\nkey = \"yard\"\n# written\n";
        let not_text: &[u8] = b"# journal 4\n\xC3";
        for (later, journal, arguments) in [
            (later, yard.journal(), None),
            (later, yard.journal_in_journals(), Some(Vec::new())),
            (not_text, yard.journal(), None),
            (not_text, yard.journal_in_journals(), Some(Vec::new())),
        ] {
            let _ = fs::remove_dir_all(yard.directory.join("journals"));
            for file in [
                yard.journal(),
                yard.journal().with_extension("journal.discarded"),
            ] {
                let _ = fs::remove_file(file);
            }
            fs::create_dir_all(journal.parent().expect("a directory")).expect("made");
            fs::write(&journal, later).expect("a later journal");
            let started = match arguments.clone() {
                None => yard.start(&[]),
                Some(arguments) => yard.start_with(arguments),
            };
            let Err(why) = started else {
                panic!("a later journal started");
            };
            assert!(
                why.contains("version 4, later than 3") && why.contains("--discard"),
                "{why}"
            );
            assert_eq!(fs::read(&journal).expect("kept"), later);
            // Set aside when asked, whole.
            let mut discard = arguments
                .unwrap_or_else(|| vec!["--journal".into(), yard.journal().into_os_string()]);
            discard.push("--discard".into());
            yard.start_with(discard).expect("set aside");
            let mut aside = journal.into_os_string();
            aside.push(".discarded");
            assert_eq!(fs::read(aside).expect("set aside"), later);
        }
    }

    #[test]
    fn a_later_journal_of_another_copy_does_not_hide_this_level_s_own() {
        let yard = Yard::new("later-beside");
        let (mut host, mut session) = yard.start_with(Vec::new()).expect("started");
        step(
            &mut host,
            &mut session,
            "Light",
            "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n",
        );
        drop(session);
        // The yard's journal second among its asset ID's, a later editor's journal of a copy first.
        let own = yard.journal_in_journals().with_extension("2.journal");
        fs::rename(yard.journal_in_journals(), &own).expect("moved");
        let later = "# journal 4\n# level\n";
        fs::write(yard.journal_in_journals(), later).expect("a later journal");
        let journal = fs::read(&own).expect("the yard's");
        let (mut host, mut session) = yard.start_with(Vec::new()).expect("recovered");
        assert_eq!(done(&mut host, &mut session), (vec!["Light".to_owned()], 1));
        drop(session);
        assert_eq!(fs::read(&own).expect("kept"), journal);
        assert_eq!(
            fs::read_to_string(yard.journal_in_journals()).expect("kept"),
            later
        );
    }

    #[test]
    fn one_editor_at_a_time_holds_a_journal_and_another_level_s_is_refused() {
        let yard = Yard::new("held");
        let (_host, first) = yard.start(&[]).expect("started");
        let Err(why) = yard.start(&[]) else {
            panic!("two editors of one journal");
        };
        assert!(why.contains("another program holds"), "{why}");
        drop(first);
        // A journal of the yard, given to another level under the yard's key.
        let other = Yard::new("held-other");
        fs::copy(yard.journal(), other.journal()).expect("copied");
        let Err(why) = other.start(&[]) else {
            panic!("another level's journal taken");
        };
        assert!(why.contains("is the journal of"), "{why}");
    }

    /// The page of the journal from `cursor` that `session` answers, bounded by `page`.
    fn journal_page(
        host: &mut Host,
        session: &mut Session,
        cursor: Option<String>,
        page: Page,
    ) -> Reply {
        session
            .edit(
                host.world_mut(),
                &Edit::Journal {
                    cursor,
                    bytes: None,
                    wait: false,
                },
                &Author::Agent(agent("claude-code", 1)),
                page,
                &mut || false,
            )
            .expect("answered")
    }

    /// The pages of the journal that `session` answers from `cursor` to the journal's end,
    /// joined, and how many there were.
    fn journal_from(
        host: &mut Host,
        session: &mut Session,
        mut cursor: Option<String>,
        page: Page,
    ) -> (Vec<u8>, usize) {
        let (mut joined, mut pages) = (Vec::new(), 0);
        loop {
            let Reply::Journal {
                text, next, lossy, ..
            } = journal_page(host, session, cursor.take(), page)
            else {
                panic!("a page of the journal");
            };
            assert!(!lossy);
            joined.extend_from_slice(text.as_bytes());
            pages += 1;
            match next {
                Some(next) => cursor = Some(next),
                None => return (joined, pages),
            }
        }
    }

    /// The editor's journal, past the tool's largest line, whose level's entry is larger than a
    /// page, read whole by pages, byte for byte
    /// (`docs/adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md`).
    #[test]
    fn a_journal_past_the_tool_s_line_is_read_whole_by_pages_byte_for_byte() {
        let yard = Yard::new("journal-pages");
        // A comment that the level's entry holds on its one line, some 10 MiB: as large as a
        // document may be is 16 MiB.
        let line = 16 << 20;
        fs::write(
            yard.directory.join("yard.scene"),
            format!(
                "# {}\n\nlayout = 2\n\n[entities]\nwell = {{ components = {{ Name = \"well\" }} }}\n",
                "a \"quoted\" \\ yard ".repeat((10 << 20) / 20)
            ),
        )
        .expect("a large yard");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        // Steps of long names past the tool's line.
        for at in 0..8 {
            step(
                &mut host,
                &mut session,
                "Rename",
                &format!(
                    "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\n\
                     value = \"{at}{}\"\n",
                    "w".repeat(1 << 20)
                ),
            );
        }
        let file = fs::read(yard.journal()).expect("the journal");
        assert!(file.len() > line);
        let page = Page::new(7, line);
        let longest = file.split(|&byte| byte == b'\n').map(<[u8]>::len).max();
        assert!(
            longest > Some(page.bytes),
            "the level's line larger than a page"
        );
        let (joined, pages) = journal_from(&mut host, &mut session, None, page);
        assert!(joined == file, "the pages joined are the journal");
        assert!(pages > file.len() / page.bytes, "{pages} pages");
    }

    /// A level opened between two pages makes the journal's cursor stale; the level that is open,
    /// opened again, or a level that cannot be opened, keeps it.
    #[test]
    fn a_level_opened_between_pages_makes_the_journal_s_cursor_stale() {
        let yard = Yard::new("journal-stale");
        fs::write(
            yard.directory.join("court.scene"),
            "layout = 2\n\n[entities]\nbench = { components = { Name = \"bench\" } }\n",
        )
        .expect("the court");
        fs::write(
            yard.directory.join("court.scene.meta"),
            "id = \"00000000-0000-0000-0000-000000000002\"\n",
        )
        .expect("its metadata");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let small = Page::new(1, usize::MAX).within(None, Some(16));
        let first =
            |host: &mut Host, session: &mut Session| match journal_page(host, session, None, small)
            {
                Reply::Journal {
                    next: Some(cursor), ..
                } => cursor,
                reply => panic!("a first page: {reply:?}"),
            };
        let from = |host: &mut Host, session: &mut Session, cursor: &str| {
            journal_page(host, session, Some(cursor.to_owned()), small)
        };
        let open = |host: &mut Host, session: &mut Session, level: &str| {
            let level = yard.directory.join(level).display().to_string();
            run(host, session, 1, "file.open", &[&level])
        };
        let stale = |reply: &Reply| {
            matches!(reply, Reply::Failed { code, message }
                if *code == slime_channel::Fault::STALE && message.contains("journal"))
        };
        // The level that is open, opened again, and a level that cannot be opened: the same
        // journal.
        let cursor = first(&mut host, &mut session);
        open(&mut host, &mut session, "yard.scene").expect("the level open");
        assert!(open(&mut host, &mut session, "nowhere.scene").is_err());
        let reply = from(&mut host, &mut session, &cursor);
        assert!(matches!(reply, Reply::Journal { .. }), "{reply:?}");
        // A place past what the journal wrote is a bad parameter, never a panic.
        let (kept, _) = cursor.rsplit_once(':').expect("a place");
        let past = from(&mut host, &mut session, &format!("{kept}:ffffffff"));
        assert!(
            matches!(&past, Reply::Failed { code, .. } if *code == slime_channel::Fault::BAD_PARAMS),
            "{past:?}"
        );
        // Another level, then the first again: its journal made anew.
        open(&mut host, &mut session, "court.scene").expect("another level");
        open(&mut host, &mut session, "yard.scene").expect("the first again");
        let reply = from(&mut host, &mut session, &cursor);
        assert!(stale(&reply), "{reply:?}");
        // A step that the level's file does not hold: opened again, the journal is resumed, each
        // time with a number of its own.
        step(
            &mut host,
            &mut session,
            "Rename",
            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n",
        );
        open(&mut host, &mut session, "court.scene").expect("another level");
        open(&mut host, &mut session, "yard.scene").expect("recovered");
        let cursor = first(&mut host, &mut session);
        open(&mut host, &mut session, "court.scene").expect("another level");
        open(&mut host, &mut session, "yard.scene").expect("recovered again");
        assert_eq!(done(&mut host, &mut session).0, ["Rename"]);
        let reply = from(&mut host, &mut session, &cursor);
        assert!(stale(&reply), "{reply:?}");
    }

    /// A page of the journal asked with `wait` from a cursor that the journal goes on past is
    /// answered at once; from its end, it gives none, without reading the file, until the editor
    /// writes past it, then the entries written, with a cursor at the new end; a level opened while
    /// it waits makes it stale
    /// (`docs/adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md`).
    #[test]
    fn a_page_that_waits_at_the_journal_s_end_is_answered_by_the_next_step() {
        let yard = Yard::new("journal-wait");
        fs::write(
            yard.directory.join("court.scene"),
            "layout = 2\n\n[entities]\nbench = { components = { Name = \"bench\" } }\n",
        )
        .expect("the court");
        fs::write(
            yard.directory.join("court.scene.meta"),
            "id = \"00000000-0000-0000-0000-000000000002\"\n",
        )
        .expect("its metadata");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let whole = Page::new(1, usize::MAX);
        let waiting = |session: &Session, cursor: &str| {
            session
                .wait(
                    &Edit::Journal {
                        cursor: Some(cursor.to_owned()),
                        bytes: None,
                        wait: true,
                    },
                    whole,
                    &mut || false,
                )
                .expect("answered")
        };
        let small = whole.within(None, Some(16));
        let Reply::Journal {
            next: Some(middle),
            end: None,
            ..
        } = journal_page(&mut host, &mut session, None, small)
        else {
            panic!("a first page that the journal goes on past");
        };
        let reply = waiting(&session, &middle);
        assert!(
            matches!(&reply, Some(Reply::Journal { text, .. }) if !text.is_empty()),
            "{reply:?}"
        );
        let Reply::Journal {
            next: None,
            end: Some(end),
            ..
        } = journal_page(&mut host, &mut session, None, whole)
        else {
            panic!("the whole journal, to its end");
        };
        assert_eq!(waiting(&session, &end), None);
        step(
            &mut host,
            &mut session,
            "Rename",
            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n",
        );
        let Some(Reply::Journal {
            text,
            next: None,
            end: Some(after),
            lossy: false,
        }) = waiting(&session, &end)
        else {
            panic!("the step, to the journal's new end");
        };
        assert!(text.starts_with("# do\nlabel = \"Rename\""), "{text:?}");
        assert_eq!(waiting(&session, &after), None, "each step seen once");
        // Cut apart from the editor, a file read would be stale: at its end, none is read.
        fs::OpenOptions::new()
            .write(true)
            .open(yard.journal())
            .and_then(|file| file.set_len(4))
            .expect("cut");
        assert_eq!(waiting(&session, &after), None, "nothing read");
        let court = yard.directory.join("court.scene").display().to_string();
        run(&mut host, &mut session, 1, "file.open", &[&court]).expect("another level");
        let reply = waiting(&session, &after);
        assert!(
            matches!(&reply, Some(Reply::Failed { code, .. }) if *code == slime_channel::Fault::STALE),
            "{reply:?}"
        );
    }

    /// A journal's file cut apart from the editor: a cursor is stale, and the journal's start is
    /// refused, as listing it again would not help; a page publishes nothing to the window.
    #[test]
    fn a_journal_cut_apart_from_the_editor_is_refused_from_its_start() {
        let yard = Yard::new("journal-cut");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let small = Page::new(1, usize::MAX).within(None, Some(16));
        let revision = session.shared.borrow().revision;
        let Reply::Journal {
            next: Some(cursor), ..
        } = journal_page(&mut host, &mut session, None, small)
        else {
            panic!("a first page");
        };
        assert_eq!(
            session.shared.borrow().revision,
            revision,
            "nothing published to the window"
        );
        fs::OpenOptions::new()
            .write(true)
            .open(yard.journal())
            .and_then(|file| file.set_len(4))
            .expect("cut");
        let reply = journal_page(&mut host, &mut session, Some(cursor), small);
        assert!(
            matches!(&reply, Reply::Failed { code, .. } if *code == slime_channel::Fault::STALE),
            "{reply:?}"
        );
        let refused = |reply: &Reply| {
            matches!(reply, Reply::Failed { code, message }
                if *code == slime_channel::Fault::REFUSED && message.contains("cut apart"))
        };
        let reply = journal_page(&mut host, &mut session, None, small);
        assert!(refused(&reply), "{reply:?}");
        // A step after the cut is added after it, not where the journal wrote last: the file
        // stays shorter than what the journal wrote, and its start refused.
        step(
            &mut host,
            &mut session,
            "Rename",
            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"old well\"\n",
        );
        let reply = journal_page(&mut host, &mut session, None, small);
        assert!(refused(&reply), "{reply:?}");
    }

    /// A page of the journal is read while a gesture goes on, without it; the gesture's step, once
    /// it ends, is in the pages that follow from the same cursor.
    #[test]
    fn the_step_of_a_gesture_that_ends_between_pages_is_in_the_pages_after() {
        let yard = Yard::new("journal-gesture");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let rename = Command::SetProperty {
            entity: "yard/well".parse().expect("an identity"),
            component: "Name".to_owned(),
            path: "0".parse().expect("a path"),
            value: slime_reflect::Value::Text("dragged".to_owned()),
        };
        session
            .handle(
                host.world_mut(),
                Request::Gesture(vec![rename]),
                Some(Author::Person),
            )
            .expect("under way");
        let small = Page::new(1, usize::MAX).within(None, Some(32));
        let Reply::Journal {
            text,
            next: Some(cursor),
            ..
        } = journal_page(&mut host, &mut session, None, small)
        else {
            panic!("a first page");
        };
        session
            .handle(
                host.world_mut(),
                Request::EndGesture("Drag".to_owned()),
                Some(Author::Person),
            )
            .expect("ended");
        let (rest, _) = journal_from(&mut host, &mut session, Some(cursor), small);
        let mut joined = text.into_bytes();
        joined.extend_from_slice(&rest);
        assert_eq!(joined, fs::read(yard.journal()).expect("the journal"));
        assert!(String::from_utf8_lossy(&rest).contains("# do\nlabel = \"Drag\""));
    }

    /// The median of `runs` times of `read`, each after `before`, in microseconds.
    #[cfg(target_os = "linux")]
    fn median_micros(runs: usize, mut before: impl FnMut(), mut read: impl FnMut()) -> f64 {
        let mut times: Vec<f64> = (0..runs)
            .map(|_| {
                before();
                let started = std::time::Instant::now();
                read();
                started.elapsed().as_secs_f64() * 1e6
            })
            .collect();
        times.sort_by(f64::total_cmp);
        times[runs / 2]
    }

    /// The time of a page of the journal read on the editor's thread, as `Session::edit` reads it,
    /// in a journal of 32 KiB, 1 MiB and 8 MiB: pages of 32 KiB and 1 MiB, from the journal's start
    /// and from its middle, the file in the system's cache and out of it, which GNU `dd` drops
    /// once the file is synced, and the answer counted again as the channel sends it. It prints
    /// the medians; by hand, in a release build, at rest
    /// (`docs/measurements.md`, M6d.9a1b3b2):
    /// `cargo test --release -p slime-editor --lib journal_pages_timed -- --ignored --nocapture`.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "a measure by hand, at rest, in a release build"]
    fn journal_pages_timed() {
        for size in [32 << 10, 1 << 20, 8 << 20] {
            let yard = Yard::new(&format!("journal-timed-{size}"));
            fs::write(
                yard.directory.join("yard.scene"),
                format!(
                    "# {}\n\nlayout = 2\n\n[entities]\nwell = {{ components = {{ Name = \"well\" }} }}\n",
                    "a yard of text ".repeat(size / 15)
                ),
            )
            .expect("a yard");
            let (mut host, mut session) = yard.start(&[]).expect("started");
            let journal = yard.journal();
            let length = fs::metadata(&journal).expect("the journal").len();
            fs::File::open(&journal)
                .and_then(|file| file.sync_all())
                .expect("synced");
            let drop_cache = || {
                let dropped = std::process::Command::new("dd")
                    .arg(format!("if={}", journal.display()))
                    .args(["iflag=nocache", "count=0", "status=none"])
                    .status()
                    .expect("dd");
                assert!(dropped.success());
            };
            for bytes in [32 << 10, 1 << 20] {
                let page = Page::new(1, 16 << 20).within(None, Some(bytes));
                // The middle's cursor, by pages of 1 MiB.
                let mut middle = None;
                let mut at = 0;
                while at < length / 2 {
                    let Reply::Journal { text, next, .. } =
                        journal_page(&mut host, &mut session, middle.take(), page)
                    else {
                        panic!("a page");
                    };
                    at += text.len() as u64;
                    middle = next;
                }
                // A journal of one page has no middle to read from.
                let places = [("start", None)]
                    .into_iter()
                    .chain(middle.is_some().then_some(("middle", middle)));
                for (place, cursor) in places {
                    let mut read = || {
                        journal_page(&mut host, &mut session, cursor.clone(), page);
                    };
                    let cached = median_micros(101, || {}, &mut read);
                    let uncached = median_micros(21, drop_cache, &mut read);
                    // Within a share of the frame as the channel gives it, 0.5 ms for a
                    // page alone in its round.
                    let mut given = 0;
                    let mut shared = || {
                        let until =
                            std::time::Instant::now() + std::time::Duration::from_micros(500);
                        let reply = session
                            .edit(
                                host.world_mut(),
                                &Edit::Journal {
                                    cursor: cursor.clone(),
                                    bytes: None,
                                    wait: false,
                                },
                                &Author::Agent(agent("claude-code", 1)),
                                page,
                                &mut || std::time::Instant::now() >= until,
                            )
                            .expect("a page");
                        if let Reply::Journal { text, .. } = reply {
                            given = text.len();
                        }
                    };
                    let within_share = median_micros(101, || {}, &mut shared);
                    // The answer counted again as the channel sends it, on the same thread.
                    let whole = journal_page(&mut host, &mut session, cursor.clone(), page);
                    let counted = median_micros(
                        101,
                        || {},
                        || {
                            std::hint::black_box(slime_channel::json_size(&whole));
                        },
                    );
                    eprintln!(
                        "journal {size} B ({length} B written), page {bytes} B from its {place}: \
                         {cached:.1} µs cached, {uncached:.1} µs uncached, its answer counted \
                         again in {counted:.1} µs; within 0.5 ms, {within_share:.1} µs for \
                         {given} B"
                    );
                }
            }
        }
    }

    #[test]
    fn copies_of_a_level_take_journals_of_their_own() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-copies-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory");
        // A journal here holds the level it names, or `later`.
        let level_of = |journal: &Path| match fs::read_to_string(journal) {
            Ok(text) if text == "later" => Whose::Unreadable,
            Ok(text) => Whose::Level(text),
            Err(_) => Whose::Unknown,
        };
        let copies = ["a", "b", "c"].map(|copy| directory.join(copy).join("yard.scene"));
        for copy in &copies {
            fs::create_dir_all(copy.parent().expect("its folder")).expect("a directory");
            fs::write(copy, "").expect("written");
        }
        let [a, b, c] = &copies;
        let journal_of = |level: &Path| {
            let found = journal_in(&directory, "id", level, level_of);
            assert_eq!(found.of_moved, []);
            found.journal
        };
        let first = journal_of(a);
        assert_eq!(first, directory.join("id.journal"));
        fs::write(&first, a.display().to_string()).expect("the journal of a");
        assert_eq!(journal_of(a), first);
        let second = journal_of(b);
        assert_eq!(second, directory.join("id.2.journal"));
        fs::write(&second, b.display().to_string()).expect("the journal of b");
        assert_eq!(journal_of(b), second);
        // Set aside or deleted, the first leaves its name free, and b's is still b's.
        fs::remove_file(&first).expect("removed");
        assert_eq!(journal_of(b), second);
        assert_eq!(journal_of(c), first);
        // A copy no longer there may be this level, moved.
        fs::write(&first, "/levels/gone/yard.scene").expect("the journal of one gone");
        let found = journal_in(&directory, "id", c, level_of);
        assert_eq!(found.journal, directory.join("id.3.journal"));
        assert_eq!(
            found.of_moved,
            [("/levels/gone/yard.scene".to_owned(), first.clone())]
        );
        // A later editor wrote a's journal anew: b still finds its own past it; a level without a
        // journal is given the later one, whose opening refuses it, rather than a name that would
        // pass it by.
        fs::write(&first, "later").expect("a later journal");
        assert_eq!(journal_of(b), second);
        assert_eq!(journal_of(c), first);
        fs::remove_dir_all(&directory).expect("removed");
    }
}
