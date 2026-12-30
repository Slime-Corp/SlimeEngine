//! Play, on the core's side: the game started on the level as the editor holds it, driven, and
//! followed as it tells what becomes of it (`docs/adr/0164-play.md`). And Play as the window shows
//! it.

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

use slime_app::{AppError, Waker};
use slime_channel::{AgentLimit, Named};
use slime_world::World;
use uwui::declaration::Call;

use super::play_folder::{make_private, write_scenes};
use crate::editor::Editor;
use crate::operation::Operation;
use crate::play::output::CONSOLE_LINES;
use crate::play::{Control, Event, Game, Player};
use crate::program::{Build, Options, Played, Program};
use crate::shared::Shared;

/// Where Play stands (`docs/adr/0164-play.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Playing {
    /// No game runs.
    #[default]
    Stopped,
    /// The game starts, and has not said where it listens yet.
    Starting,
    /// The game runs, its time paused or not, at a speed.
    Running { paused: bool, speed: f64 },
}

/// What Play's build of the game stands at, which the toolbar marks
/// (`docs/adr/0166-building-the-game-again.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum BuildMark {
    /// No build runs, and the last one built the game.
    #[default]
    None,
    /// cargo builds the game.
    Building,
    /// cargo could not build the game, which plays on its last build.
    Failed,
    /// cargo built the game again, as its code changed, and the game started again.
    BuiltAgain,
}

/// Play as the window shows it, its toolbar and its console: the core alone changes it.
#[derive(Debug, Default)]
pub(crate) struct ShownPlay {
    stands: Playing,
    build: BuildMark,
    console: VecDeque<String>,
    console_revision: u64,
    ran: bool,
}

impl ShownPlay {
    /// The game that Play runs, as the toolbar shows it.
    pub(crate) fn stands(&self) -> Playing {
        self.stands
    }

    /// What Play's build of the game stands at, which the toolbar marks.
    pub(crate) fn build(&self) -> BuildMark {
        self.build
    }

    /// The last lines of the log of the game that Play ran, the oldest first, at most
    /// [`CONSOLE_LINES`], which the console shows; none before Play first ran.
    pub(crate) fn console(&self) -> &VecDeque<String> {
        &self.console
    }

    /// Counted up each time lines come to the console, which it follows.
    pub(crate) fn console_revision(&self) -> u64 {
        self.console_revision
    }

    /// Whether Play ran since the program started: the window shows the console then.
    pub(crate) fn ran(&self) -> bool {
        self.ran
    }

    fn is_running(&self) -> bool {
        matches!(self.stands, Playing::Running { .. })
    }

    /// A game starts, its console empty.
    fn starts(&mut self) {
        self.stands = Playing::Starting;
        self.ran = true;
        self.console.clear();
        self.console_revision += 1;
    }

    /// Adds `lines` to the console, in place of its first ones past what it holds.
    fn log(&mut self, lines: Vec<String>) {
        for line in lines {
            if self.console.len() == CONSOLE_LINES {
                self.console.pop_front();
            }
            self.console.push_back(line);
        }
        self.console_revision += 1;
    }
}

/// The game that the program plays, and the one that runs.
pub(super) struct Play {
    /// How the program starts its game, if it plays one, and how it builds it.
    starts: Option<fn(&Played<'_>) -> std::process::Command>,
    build: Option<Build>,
    /// The cooked data that the game reads, and whether it runs without a window.
    assets: PathBuf,
    headless: bool,
    /// The game that runs, and how many times Play started, which names its directories.
    player: Option<Player>,
    plays: u32,
    /// What Play told and the editor has not followed yet, the oldest first.
    told: Vec<Event>,
    /// What wakes the program's loop from Play's thread, as the program starts.
    waker: Option<Waker>,
    /// Where the game that runs listens, and its token, once it runs.
    listens: Option<(String, String)>,
}

impl Play {
    /// Play of `program`, run with `options`: no game runs.
    pub(super) fn new(program: &Program, options: &Options) -> Self {
        Self {
            starts: program.play,
            build: program.build.clone(),
            assets: options.assets.clone(),
            headless: options.headless,
            player: None,
            plays: 0,
            told: Vec::new(),
            waker: None,
            listens: None,
        }
    }

    /// The program starts: `waker` wakes its loop.
    pub(super) fn wakes(&mut self, waker: Waker) {
        self.waker = Some(waker);
    }

    /// Whether a game plays, or starts.
    pub(super) fn has_game(&self) -> bool {
        self.player.is_some()
    }

    /// Where the game that runs listens, and its token, once it runs.
    pub(super) fn listens(&self) -> Option<(String, String)> {
        self.listens.clone()
    }

    /// Hears what Play's threads told, and gives whether some of it is left to follow
    /// ([`Play::follow`]).
    pub(super) fn hears(&mut self) -> bool {
        if let Some(player) = &self.player {
            self.told.extend(player.events());
        }
        !self.told.is_empty()
    }

    /// Tells the game what the person took away from `agent`, carried by `client`.
    pub(super) fn limit_agent(&self, agent: &Named, client: &Named, to: AgentLimit) {
        if let Some(player) = &self.player {
            player.control(Control::LimitAgent {
                agent: agent.clone(),
                client: client.clone(),
                to,
            });
        }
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
    pub(super) fn start(
        &mut self,
        editor: Option<&mut Editor>,
        world: &mut World,
        shared: &Shared,
    ) -> Result<(), AppError> {
        // What the time to control counts from.
        let asked = std::time::Instant::now();
        if self.player.is_some() {
            return Err("a game plays already: it stops first".into());
        }
        let play = self.starts.ok_or("the program plays no game")?;
        let waker = self.waker.clone().ok_or("the program has not started")?;
        let editor = editor.ok_or("no level is open")?;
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
        make_private(&directory)?;
        if let Err(error) = write_scenes(&directory, texts) {
            let _ = fs::remove_dir_all(&directory);
            return Err(error.into());
        }
        let game = Game {
            play,
            assets: self.assets.clone(),
            headless: self.headless,
            build: self.build.clone(),
            asked,
        };
        self.player = Some(Player::start(game, directory, waker));
        // What the steps made from now on apply, sent to the game once it runs.
        editor.record_applied(true);
        shared.borrow_mut().play.starts();
        Ok(())
    }

    /// Asks the game that Play runs to pause or resume, step, run at a speed or stop, as
    /// `operation` says, `call` its call.
    ///
    /// # Errors
    ///
    /// When no game plays, while one starts but to stop it, and for a speed that is not one of
    /// [`slime_app::Control::SPEEDS`].
    pub(super) fn control(
        &self,
        operation: Operation,
        call: &Call,
        shared: &Shared,
    ) -> Result<(), AppError> {
        let player = self
            .player
            .as_ref()
            .ok_or("no game plays: Play starts one")?;
        let shown = &mut shared.borrow_mut().play;
        if operation == Operation::PlayStop {
            player.control(Control::Stop);
            return Ok(());
        }
        let Playing::Running { paused, speed } = shown.stands else {
            return Err("the game starts: it runs first".into());
        };
        shown.stands = match operation {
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
        Ok(())
    }

    /// Follows what Play's threads told: the game's build, which the toolbar marks, and whose errors
    /// the console shows; the game running, game time as the game says it stands, the lines of its
    /// log, which the console shows and the editor's log writes, a control that it refused; the
    /// game built again starting again, for which the level, as `world` holds it, is written again
    /// into Play's directory when the game did not save its run; and its end, which the user is told of, the
    /// editor going on; the editor's log says each, which agents read. The window is built again
    /// for what changes the toolbar, not for lines of the log, which the console follows by its own
    /// count.
    ///
    /// Gives whether the window is to be built again.
    pub(super) fn follow(
        &mut self,
        mut editor: Option<&mut Editor>,
        world: &mut World,
        shared: &Shared,
    ) -> bool {
        let mut changed = false;
        for event in std::mem::take(&mut self.told) {
            changed |= !matches!(event, Event::Log(_));
            let editor = editor.as_deref_mut();
            match event {
                Event::Building => {
                    tracing::info!("Play: cargo builds the game");
                    shared.borrow_mut().play.build = BuildMark::Building;
                }
                Event::Built => {
                    tracing::info!("Play: the game is built");
                    shared.borrow_mut().play.build = BuildMark::None;
                }
                Event::BuildFailed(lines) => build_failed(lines, shared),
                Event::Restarting { unsaved } => self.restarts(unsaved, editor, world, shared),
                Event::Started { address, token } => {
                    tracing::info!("Play: the game runs");
                    self.listens = Some((address, token));
                    shared.borrow_mut().play.stands = Playing::Running {
                        paused: false,
                        speed: 1.0,
                    };
                    self.send_applied(editor, shared);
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
                    shared.borrow_mut().play.stands = Playing::Running { paused, speed };
                }
                Event::Log(lines) => {
                    for line in &lines {
                        tracing::info!(target: "game", "{line}");
                    }
                    shared.borrow_mut().play.log(lines);
                }
                Event::Refused(why) => {
                    tracing::warn!("Play: the game refused: {why}");
                    shared.tell(true, format!("The game refused: {why}"));
                }
                Event::Ended { how, cleanly } => self.ended(how, cleanly, editor, shared),
            }
        }
        changed
    }

    /// The game, built again, starts again: `unsaved` is why it did not save its run, if it did not.
    fn restarts(
        &mut self,
        unsaved: Option<String>,
        editor: Option<&mut Editor>,
        world: &mut World,
        shared: &Shared,
    ) {
        self.listens = None;
        {
            let shown = &mut shared.borrow_mut().play;
            shown.stands = Playing::Starting;
            shown.build = BuildMark::BuiltAgain;
        }
        let said = match unsaved {
            None => "The game was built again, and starts again where its run stood".to_owned(),
            Some(why) => self.write_level_again(editor, world).map_or_else(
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
        shared.tell(false, said);
    }

    /// The game ended, `how`, by itself or as asked if `cleanly`.
    fn ended(&mut self, how: String, cleanly: bool, editor: Option<&mut Editor>, shared: &Shared) {
        if cleanly {
            tracing::info!("Play: {how}");
        } else {
            tracing::warn!("Play: {how}");
        }
        self.player = None;
        self.listens = None;
        if let Some(editor) = editor {
            editor.record_applied(false);
        }
        {
            let shown = &mut shared.borrow_mut().play;
            shown.build = BuildMark::None;
            shown.stands = Playing::Stopped;
        }
        shared.tell(!cleanly, how);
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
    fn write_level_again(
        &self,
        editor: Option<&mut Editor>,
        world: &mut World,
    ) -> Result<(), AppError> {
        let (Some(player), Some(editor)) = (&self.player, editor) else {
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
    pub(super) fn send_applied(&self, editor: Option<&mut Editor>, shared: &Shared) {
        let Some(player) = &self.player else {
            return;
        };
        if !shared.borrow().play.is_running() {
            return;
        }
        let Some(editor) = editor else {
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
            shared.tell(true, why.to_owned());
        }
    }
}

/// cargo could not build the game, saying `lines`: the console shows them, and the user is told if a
/// game plays on.
fn build_failed(lines: Vec<String>, shared: &Shared) {
    for line in &lines {
        tracing::warn!(target: "build", "{line}");
    }
    let running = {
        let shown = &mut shared.borrow_mut().play;
        shown.build = BuildMark::Failed;
        shown.log(lines);
        shown.is_running()
    };
    // As Play starts, its end tells the user.
    if running {
        let why = "The game's code does not build: the game plays on its last build";
        tracing::warn!("Play: {why}");
        shared.tell(true, why.to_owned());
    }
}
