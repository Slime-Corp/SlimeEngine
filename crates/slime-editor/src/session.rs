//! The editor's core as the simulation of its program: the editor of the level that is open, its
//! journal, and the one handler of what the window and the development channel ask but a page
//! of the journal, which changes nothing (`docs/adr/0135-the-editors-program.md`,
//! `docs/adr/0156-the-editors-window-and-its-operations.md`,
//! `docs/adr/0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md`).

use std::path::{Path, PathBuf};

use slime_app::{AppError, Editing, GameCommand, Simulation, SimulationContext, Waker};
use slime_channel::{Author, Reply};
use slime_reflect::Reflect;
use slime_world::{Command, SceneLibrary, World};
use uwui::action::Origin;

use crate::editor::{Editor, Saved};
use crate::error::EditError;
use crate::journal::Journal;
use crate::level;
use crate::operation::{Changes, Operation};
use crate::program::{Options, Program};
use crate::proposal::Proposals;
use crate::seen::{Agents, Moment};
use crate::shared::{Asked, Request, Shared, origin_of};
use crate::signature::Signature;

mod clipboard;
mod editing;
mod history;
mod journals;
#[cfg(test)]
mod killed;
mod opening;
mod operations;
mod play;
mod play_folder;
mod proposals;
pub(crate) mod recent;
mod selected;

pub(crate) use clipboard::Clipboard;
pub(crate) use history::{ShownHistory, ShownStep};
use opening::Opener;
pub(crate) use opening::ShownLevel;
use operations::Repeats;
pub(crate) use operations::WindowOperations;
use play::Play;
pub(crate) use play::{BuildMark, Playing, ShownPlay};
#[cfg(test)]
pub(crate) use play_folder::write_scenes;
#[cfg(test)]
pub(crate) use proposals::ShownLook;
pub(crate) use proposals::{ShownProposal, ShownProposals};
pub(crate) use recent::Recent;
use selected::Dropper;

/// Why the editor answers nothing of its level yet.
const NOT_OPENED: &str = "the editor has not opened its level";

/// The directory of the user's data and state directories where the editor keeps its journals and
/// its lists of recent levels.
pub(crate) const DIRECTORY: &str = "slime-editor";

/// What the first run of a program tells the user, once: the palette's chord, as the platform
/// writes it.
fn hint() -> String {
    let chord = uwui::shortcuts::shown("Primary+Shift+P", uwui::shortcuts::Platform::BUILT)
        .expect("a chord");
    format!("{chord} finds every operation of the editor by its name.")
}

/// Counted up each time the core changes what the window shows, which builds its interface again
/// then: the core alone counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Revision(u64);

impl Revision {
    pub(crate) fn get(self) -> u64 {
        self.0
    }
}

/// The editor's program as a simulation: the editor's core, once a level is opened.
///
/// Each part holds what it alone changes; the session holds the level's editor, which they share,
/// and has them follow one another.
pub(crate) struct Session {
    opener: Opener,
    editor: Option<Editor>,
    journal: PathBuf,
    /// Why the journal cannot be written, once it could not: the program stops at the next frame,
    /// so as not to go on with what a crash would lose.
    broken: Option<String>,
    /// What the core shares with the window.
    shared: Shared,
    /// The run's, once it started, which each journal wakes when the disk refuses it.
    waker: Option<Waker>,
    /// Whether an operation asked the program to quit, which the next update does.
    quit: bool,
    /// Whether the program has a window, which runs the window's operations.
    windowed: bool,
    /// What drops what is selected (`edit.drop`).
    dropper: Dropper,
    /// What `edit.repeat` runs again.
    repeats: Repeats,
    /// The game that Play runs, while it runs (`docs/adr/0164-play.md`).
    play: Play,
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
    pub(crate) fn texts(&mut self, world: &mut World) -> Vec<(slime_assets::AssetId, String)> {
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
        shared.borrow_mut().recent = Recent::kept_in(recent);
        let play = Play::new(program, &options);
        Self {
            opener: Opener::new(program.clone(), options, journals),
            editor: None,
            journal: PathBuf::new(),
            broken: None,
            shared,
            waker: None,
            quit: false,
            windowed: false,
            dropper: Dropper::default(),
            repeats: Repeats::default(),
            play,
            proposals: Proposals::default(),
            agents: Agents::default(),
        }
    }

    /// Says whether the program has a window, which runs the window's operations.
    pub(crate) fn set_windowed(&mut self, windowed: bool) {
        self.windowed = windowed;
    }

    fn editor(&mut self) -> Result<&mut Editor, AppError> {
        self.editor.as_mut().ok_or_else(|| NOT_OPENED.into())
    }

    /// Notes that the journal cannot be written, `why`, after a change was made: the program stops.
    fn broke(&mut self, why: String) -> AppError {
        let error = format!("the editor's journal cannot be written, and the editor stops: {why}");
        self.broken = Some(why);
        error.into()
    }

    /// Opens the level `level` in place of the one open, as [`Opener::open_other`] does, into a new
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
        if self.play.has_game() {
            return Err("a game plays the level open: Stop it first".into());
        }
        // The journal left is on the disk, or the level stays open.
        if let Some(journal) = self.editor.as_ref().and_then(Editor::kept_journal) {
            journal.sync()?;
        }
        let (fresh, editor, journal) = self.opener.open_other(&self.shared, level, &whole)?;
        *world = fresh;
        self.editor = Some(editor);
        self.journal = journal;
        self.proposals.level_opened();
        // What drops reads the cooked data opened again with the level; what the user hid and
        // locked was the other level's.
        self.dropper.level_opened();
        self.shared.borrow_mut().level.replaced();
        self.opened(world, &whole);
        Ok(())
    }

    /// Follows the level just opened into `world`, whose whole path is `whole`: it is the first of
    /// the recent ones, and its prefabs are listed.
    fn opened(&mut self, world: &World, whole: &Path) {
        let shared = &mut *self.shared.borrow_mut();
        shared.recent.opened(whole);
        if let Some(editor) = &mut self.editor {
            shared.level.list_prefabs(editor, world);
            if let Some((journal, waker)) = editor.kept_journal().zip(self.waker.clone()) {
                journal.wakes(waker);
            }
        }
    }

    /// Writes into the shared value what the window shows of the core.
    fn publish(&self) {
        let shared = &mut *self.shared.borrow_mut();
        let editor = self.editor.as_ref();
        if let Some(editor) = editor {
            shared.level.follow(editor);
            shared.history.follow(editor);
        }
        shared.proposals.follow(&self.proposals, editor);
        shared.revision.0 += 1;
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
        self.play.send_applied(self.editor.as_mut(), &self.shared);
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
            opened: shared.level.opened(),
            history: shared.history.revision(),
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
    /// away ([`Requests::typing`](crate::window::Requests::typing)).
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
            Some(Operation::EditRepeat) => self.repeats.of(by).and_then(Operation::of),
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
        if changes && origin.is_agent() && self.shared.borrow().requests.typing() {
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
                    .play
                    .listens()
                    .ok_or("no game plays: Play starts one, which answers once it runs")?;
                Ok(Reply::Played { address, token })
            }
            Request::History => {
                let journal = self.journal.display().to_string();
                let history = history::said(self.editor()?, world, journal);
                Ok(Reply::History { history })
            }
            Request::Select(selection) => {
                self.editor()?.select(selection);
                Ok(Reply::Done)
            }
            Request::Hide { entity, hidden } => {
                self.shared
                    .borrow_mut()
                    .level
                    .eyes_mut()
                    .set_hidden(entity, hidden);
                Ok(Reply::Done)
            }
            Request::Lock { entity, locked } => {
                self.shared
                    .borrow_mut()
                    .level
                    .eyes_mut()
                    .set_locked(entity, locked);
                Ok(Reply::Done)
            }
            Request::Write => {
                let saved = self.editor()?.write(world);
                saved.map(|saved| self.written(saved))
            }
            Request::Run(call) => return self.run_operation(world, call, by),
            Request::Propose {
                title,
                words,
                commands,
            } => return self.propose(world, (title, words, commands), by),
            Request::Proposal(proposal) => return proposals::state(&self.proposals, proposal),
            Request::Look { proposal, side } => return self.look_at(world, proposal, side, by),
            Request::Keep { proposal, answer } => return self.keep(world, proposal, answer, by),
            Request::Refuse(proposal) => return self.refuse(proposal, by),
        };
        if selects
            && reply.is_ok()
            && let Some(editor) = &self.editor
        {
            let opened = self.shared.borrow().level.opened();
            let origin = origin_of(by.author.as_ref());
            self.agents
                .saw_the_selection(origin, opened, editor.selection());
        }
        self.told_of(reply)
    }

    /// The answer `made` of the editor, or why it refused: a journal that cannot be written once
    /// the change is made stops the program, as [`Session::broke`] says.
    fn told_of(&mut self, made: Result<Reply, EditError>) -> Result<Reply, AppError> {
        match made {
            Err(EditError::Journal(why)) => Err(self.broke(why)),
            made => made.map_err(Into::into),
        }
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
            self.shared.tell(
                true,
                format!("The level is written, but its files do not hold {first}{more}"),
            );
        }
        for said in &waiting {
            self.shared.tell(true, said.clone());
        }
        for said in &apart {
            self.shared.tell(false, said.clone());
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

    /// Tries again the proposal that the person looks at if the level changed since, so that the
    /// viewports show what keeping it would make, and shows the level during a gesture.
    fn follow_the_look(&mut self, world: &World) {
        let editor = self.editor.as_mut();
        let changed = {
            let shown = &mut self.shared.borrow_mut().proposals;
            proposals::follow_the_look(&mut self.proposals, editor, world, shown)
        };
        if changed {
            self.publish();
        }
    }

    /// Lets go the scenes that the editor read for proposals that wait no more.
    fn forget_scenes(&mut self) {
        if let Some(editor) = &mut self.editor {
            self.proposals.forget_scenes(editor.scenes());
        }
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
        let journal = self.editor.as_ref().and_then(Editor::kept_journal);
        let lost = journal.and_then(Journal::lost);
        if let Some(why) = self.broken.take().or(lost) {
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
        self.play.wakes(ctx.waker());
        self.waker = Some(ctx.waker());
        self.opener.register(world);
        let first_run = self.shared.borrow_mut().recent.start();
        let (editor, journal) = self.opener.open_first(&self.shared, world)?;
        self.editor = Some(editor);
        self.journal = journal;
        let whole = level::whole(self.opener.first_level());
        self.opened(world, &whole);
        if first_run {
            self.shared.tell(false, hint());
        }
        self.publish();
        Ok(())
    }

    /// What the window asked and what Play told are answered by a command, which may change the
    /// level, before the image of the frame.
    fn update(&mut self, ctx: &mut SimulationContext<'_>, world: &World) {
        let told = self.play.hears();
        let asked = told || !self.shared.borrow().requests.is_empty();
        // Both wait for the next frame when the queue is full, which the log says.
        if !(asked && ctx.send(GameCommand::new(&Order::Answer)).is_ok()) {
            self.follow_the_look(world);
        }
        self.stop_if_asked(ctx);
    }

    /// Waits until the journal is on the disk: a step that it lost is told, as the run ends in error.
    fn stop(&mut self, ctx: &mut SimulationContext<'_>, _: &mut World) {
        let journal = self.editor.as_ref().and_then(Editor::kept_journal);
        if let Some(Err(error)) = journal.map(Journal::sync) {
            ctx.exit_with_error(format!(
                "the editor's last steps may be lost, as its journal cannot be written: {error}"
            ));
        }
    }

    /// Follows what Play told, then answers what the window asked, since the last frame.
    fn command(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
        command: &GameCommand,
    ) -> Result<(), AppError> {
        let Order::Answer = command.read()?;
        if self.play.follow(self.editor.as_mut(), world, &self.shared) {
            self.publish();
        }
        let requests = self.shared.borrow_mut().requests.take();
        for Asked { request, by } in requests {
            // What an agent changes through the window's panels, a value or a drag, it changes in
            // what they show, which is what is selected.
            let known = match request {
                Request::Apply { .. } => self.knows_the_selection(origin_of(by.as_ref())),
                _ => Ok(()),
            };
            if let Err(error) = known.and_then(|()| self.handle(world, request, by)) {
                self.shared.tell(true, error.to_string());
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

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;

    use slime_app::{Host, HostConfig};
    use slime_assets::{AssetId, AssetKind, CookedAssets};
    use slime_channel::page::Page;
    use slime_channel::{Edit, StepAuthor, actions};

    use uwui::declaration::{ParameterKind, Value};

    use super::opening::prefabs;
    use super::operations::REPEATERS;
    use super::*;
    use crate::operation;
    use crate::signature::tests::agent;

    /// No agent turns the editor's listening for agents on or off by the operation's name: the
    /// person alone does, from the menu.
    #[test]
    fn no_agent_runs_the_operation_that_listens_for_agents() {
        let yard = Yard::new("listens");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        session.windowed = true;
        let refused =
            run(&mut host, &mut session, 1, "file.listen_for_agents", &[]).expect_err("refused");
        assert!(
            refused.to_string().contains("the person's alone"),
            "{refused}"
        );
        assert!(session.shared.borrow().operations.len() == 0);
        let listen = Request::run("file.listen_for_agents", &[]);
        session
            .handle(host.world_mut(), listen, Some(Author::Person))
            .expect("the person's");
        assert_eq!(session.shared.borrow().operations.len(), 1);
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
    pub(super) struct Yard {
        pub(super) directory: PathBuf,
    }

    impl Yard {
        pub(super) fn new(name: &str) -> Self {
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

        pub(super) fn journal(&self) -> PathBuf {
            self.directory.join("yard.journal")
        }

        /// A session of the yard, started with `arguments` and its journal.
        pub(super) fn start(&self, arguments: &[&str]) -> Result<(Host, Session), String> {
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
            session.windowed = window;
            run(&mut host, &mut session, 1, "edit.copy", &[]).expect("copied");
            run(&mut host, &mut session, 1, "edit.paste", &[]).expect("pasted");
            assert!(session.shared.borrow().clipboard.text().is_none());
            assert_eq!(session.shared.borrow().clipboard.copies(), 0);
            edit(&mut host, &mut session, &chosen).expect("selected");
        }
        person(&mut host, &mut session, Request::run("edit.copy", &[]));
        assert_eq!(session.shared.borrow().clipboard.copies(), 1);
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
        session.windowed = true;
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
        // Its journal, or the second of its name, which a copy of the level had made it take.
        for name in ["journal", "2.journal"] {
            brings_back(name);
        }
    }

    fn brings_back(name: &str) {
        let old = Yard::new("before the move");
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
        let brought = new.journal_in_journals().with_extension(name);
        fs::rename(new.journal_in_journals(), &brought).expect("renamed");
        let kept = fs::read_to_string(&brought).expect("the journal");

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
        let journal = fs::read_to_string(&brought).expect("the journal");
        assert_eq!(journal, kept, "left as it was");

        let (mut host, mut session) = new
            .start_with(vec!["--journal".into(), brought.into_os_string()])
            .expect("brought back");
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

    /// The level opens with every whole step, whether it holds one that is not saved or not; the
    /// person is told, once, and the journal as it was is kept.
    #[test]
    fn a_journal_whose_last_entry_is_torn_opens_and_the_person_is_told() {
        for whole in [&["Light"][..], &[]] {
            let yard = Yard::new("torn");
            let (mut host, mut session) = yard.start(&[]).expect("started");
            for (index, label) in whole.iter().chain(&["Torn"]).enumerate() {
                let torch =
                    format!("[Create]\nentity = \"yard/torch-{index}\"\nparent = \"yard\"\n");
                step(&mut host, &mut session, label, &torch);
            }
            drop(session);
            let mut journal = fs::read(yard.journal()).expect("the journal");
            journal.truncate(journal.len() - 40);
            fs::write(yard.journal(), &journal).expect("torn");
            let kept = yard.directory.join("yard.journal.cut");
            let told = |session: &Session| {
                let shared = session.shared.borrow();
                let named = kept.display().to_string();
                let told = shared
                    .notices
                    .iter()
                    .filter(|notice| notice.failure && notice.text.contains(&named));
                told.count()
            };
            let (mut host, mut session) = yard.start(&[]).expect("opened");
            assert_eq!(done(&mut host, &mut session).0, whole);
            assert_eq!(told(&session), 1);
            assert_eq!(fs::read(&kept).expect("kept"), journal);
            drop(session);
            let (mut host, mut session) = yard.start(&[]).expect("opened again");
            assert_eq!(done(&mut host, &mut session).0, whole);
            assert_eq!(told(&session), 0);
        }
    }

    /// A journal that the disk no longer takes: the editor stops, though each write was handed to the
    /// system.
    #[cfg(unix)]
    #[test]
    fn a_journal_that_cannot_be_forced_to_the_disk_stops_the_editor() {
        let yard = Yard::new("unforced");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let editor = session.editor.as_mut().expect("a level open");
        let _reader = editor.journal_into_a_pipe();
        step(
            &mut host,
            &mut session,
            "Light",
            "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n",
        );
        // Asked to save, it refuses, the level's file as it was.
        let level = fs::read(yard.directory.join("yard.scene")).expect("the yard");
        let refused = edit(&mut host, &mut session, &Edit::Write);
        assert!(
            refused
                .expect_err("refused")
                .to_string()
                .contains("journal")
        );
        let now = fs::read(yard.directory.join("yard.scene")).expect("the yard");
        assert_eq!(now, level);
        // Another level would take its place, and the journal with it.
        session
            .open_other(host.world_mut(), &yard.directory.join("other.scene"))
            .expect_err("refused");
        host.update(&mut session);
        let why = host.take_error().expect("stopped").to_string();
        assert!(why.contains("cannot be forced to the disk"), "{why}");
    }

    /// A step whose entry the disk refuses as the program quits, before any update sees it.
    #[cfg(unix)]
    #[test]
    fn a_journal_that_cannot_be_forced_as_the_editor_quits_is_told() {
        let yard = Yard::new("unforced-quit");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let editor = session.editor.as_mut().expect("a level open");
        let _reader = editor.journal_into_a_pipe();
        let torch = "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n";
        step(&mut host, &mut session, "Light", torch);
        host.stop(&mut session);
        let why = host.take_error().expect("told").to_string();
        assert!(why.contains("last steps may be lost"), "{why}");
    }

    /// A crash of the system may bring back the file that a save replaced, once the journal says that
    /// it was saved: the steps are kept, told, and brought back.
    #[test]
    fn a_level_brought_back_as_it_was_before_its_last_save_keeps_the_steps_of_the_journal() {
        let yard = Yard::new("brought-back");
        let level = yard.directory.join("yard.scene");
        let rename = |name: &str| {
            format!(
                "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\n\
                 value = \"{name}\"\n"
            )
        };
        let (mut host, mut session) = yard.start(&[]).expect("started");
        step(&mut host, &mut session, "First", &rename("first"));
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        let first = fs::read(&level).expect("the level");
        step(&mut host, &mut session, "Second", &rename("second"));
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        step(&mut host, &mut session, "Third", &rename("third"));
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        drop(session);
        let journal = fs::read(yard.journal()).expect("the journal");
        let kept = yard.directory.join("yard.journal.unsaved");
        let told = |session: &Session| {
            let shared = session.shared.borrow();
            let notices = shared.notices.iter().filter(|notice| notice.failure);
            notices
                .filter(|notice| notice.text.contains("before the editor last saved"))
                .count()
        };

        // As the editor left it, or as another program changed it since, nothing is kept.
        for text in [None, Some("layout = 2\n\n[entities.fountain]\n")] {
            let last = fs::read(&level).expect("the level");
            if let Some(text) = text {
                fs::write(&level, text).expect("changed");
            }
            let (_, session) = yard.start(&[]).expect("opened");
            assert_eq!((told(&session), kept.exists()), (0, false), "{text:?}");
            drop(session);
            fs::write(&level, last).expect("put back");
            fs::write(yard.journal(), &journal).expect("put back");
        }

        fs::write(&level, &first).expect("brought back");
        let (mut host, mut session) = yard.start(&[]).expect("opened");
        assert_eq!(done(&mut host, &mut session).0, [""; 0]);
        assert_eq!(told(&session), 1);
        drop(session);
        fs::copy(&kept, yard.journal()).expect("given back");
        let (mut host, mut session) = yard.start(&[]).expect("opened with it");
        assert_eq!(
            done(&mut host, &mut session).0,
            ["First", "Second", "Third"]
        );
        let editor = session.editor().expect("a level open");
        assert_eq!((editor.unwritten(), editor.cut()), (2, None));
        drop(session);

        // A step made since the save, whole or cut by the same crash, changes nothing of that.
        let step = crate::journal::sealed(format!(
            "# do\nlabel = \"Fourth\"\nauthor = \"person\"\n# command\n{}",
            rename("fourth")
        ));
        for (more, labels) in [
            (step.as_str(), &["First", "Second", "Third", "Fourth"][..]),
            (&step[..60], &["First", "Second", "Third"]),
        ] {
            fs::remove_file(&kept).expect("removed");
            fs::write(&level, &first).expect("brought back");
            let journal = [&journal, more.as_bytes()].concat();
            fs::write(yard.journal(), &journal).expect("given back");
            let (mut host, mut session) = yard.start(&[]).expect("opened");
            assert_eq!(done(&mut host, &mut session).0, [""; 0]);
            assert_eq!(told(&session), 1);
            drop(session);
            fs::copy(&kept, yard.journal()).expect("given back");
            let (mut host, mut session) = yard.start(&[]).expect("opened with it");
            assert_eq!(done(&mut host, &mut session).0, labels);
        }
        let cut = fs::read(yard.directory.join("yard.journal.cut")).expect("kept too");
        assert!(cut.starts_with(&journal) && cut.len() == journal.len() + 60);
    }

    /// One file of a level put back as it was before the last save, and a step never saved on another:
    /// the step is played, as nothing that it changed is at stake.
    #[test]
    fn a_step_never_saved_is_played_though_another_file_of_the_level_was_put_back() {
        let yard = Yard::new("other-part-back");
        let north = yard.directory.join("north.scene");
        let id = "00000000-0000-0000-0000-0000000000aa";
        fs::write(&north, "layout = 2\n\n[entities.gate]\n").expect("a part");
        let metadata = slime_cook::metadata::write(id.parse().expect("an ID"));
        fs::write(yard.directory.join("north.scene.meta"), metadata).expect("its metadata");
        let level = yard.directory.join("yard.scene");
        let text = fs::read_to_string(&level).expect("the yard");
        let table = format!("[assets]\nnorth = {{ id = \"{id}\", path = \"north.scene\" }}\n");
        let text = match text.contains("[assets]\n") {
            true => text.replacen("[assets]\n", &table, 1),
            false => text.replacen("layout = 2\n", &format!("layout = 2\n\n{table}"), 1),
        };
        fs::write(&level, text + "\n[parts.north]\nscene = \"north\"\n").expect("cut in two");

        let (mut host, mut session) = yard.start(&[]).expect("started");
        let old = fs::read(&north).expect("the part");
        let made = |name: &str, parent: &str| {
            format!("[Create]\nentity = \"yard/{name}\"\nparent = \"{parent}\"\n")
        };
        step(&mut host, &mut session, "On the yard", &made("a", "yard"));
        step(
            &mut host,
            &mut session,
            "On the north",
            &made("b", "yard/gate"),
        );
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        assert_ne!(fs::read(&north).expect("the part"), old);
        step(&mut host, &mut session, "Unsaved", &made("c", "yard"));
        drop(session);
        fs::write(&north, &old).expect("put back");
        let (mut host, mut session) = yard.start(&[]).expect("opened");
        let labels = ["On the yard", "On the north", "Unsaved"];
        assert_eq!(done(&mut host, &mut session).0, labels);
        assert!(!yard.directory.join("yard.journal.unsaved").exists());
    }

    /// A journal of an earlier version is kept as it was, all of its steps saved or not.
    #[test]
    fn a_journal_of_version_3_that_starts_anew_is_kept() {
        let yard = Yard::new("version-3-anew");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let torch = "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n";
        step(&mut host, &mut session, "Light", torch);
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        drop(session);
        let journal = fs::read_to_string(yard.journal()).expect("the journal");
        let lines = journal.split_inclusive('\n');
        let lines =
            lines.filter(|line| !line.starts_with("# end ") && !line.starts_with("left_out"));
        let third = lines
            .collect::<String>()
            .replace("# journal 4\n", "# journal 3\n");
        fs::write(yard.journal(), &third).expect("a journal of version 3");
        let (mut host, mut session) = yard.start(&[]).expect("opened");
        assert_eq!(done(&mut host, &mut session).0, [""; 0]);
        let kept = fs::read_to_string(yard.directory.join("yard.journal.version-3"));
        assert_eq!(kept.expect("kept"), third);
    }

    /// A level's file that is not where the journal says was moved, renamed or removed: no step is
    /// lacking, and nothing is kept nor told.
    #[test]
    fn a_level_renamed_since_its_last_save_is_no_loss() {
        let yard = Yard::new("renamed-saved");
        let (mut host, mut session) = yard.start(&[]).expect("started");
        let torch = "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n";
        step(&mut host, &mut session, "Light", torch);
        edit(&mut host, &mut session, &Edit::Write).expect("written");
        drop(session);
        for end in ["scene", "scene.meta"] {
            let of = |name: &str| yard.directory.join(format!("{name}.{end}"));
            fs::rename(of("yard"), of("renamed")).expect("renamed");
        }
        let renamed = yard.directory.join("renamed.scene");
        let level = renamed.to_str().expect("text");
        let (_, session) = yard.start(&["--level", level]).expect("opened");
        assert_eq!(
            session
                .shared
                .borrow()
                .notices
                .iter()
                .filter(|told| told.failure)
                .count(),
            0
        );
        assert!(!yard.directory.join("yard.journal.unsaved").exists());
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
            let steps = shared.history.done().iter().chain(shared.history.undone());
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
                .repeats
                .last
                .iter()
                .any(|(each, _)| *each == Some(by.clone()))
        };
        assert_eq!(session.repeats.last.len(), REPEATERS);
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
        let kept = level[..file].replace("# journal 4\n", "# journal 1\n")
            + &level[text..level.find("# end ").expect("its seal")]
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
        let later: &[u8] = b"# journal 5 more\n# level\nkey = \"yard\"\n# written\n";
        let not_text: &[u8] = b"# journal 5\n\xC3";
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
                why.contains("version 5, later than 4") && why.contains("--discard"),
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
        let later = "# journal 5\n# level\n";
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
}
