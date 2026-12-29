//! Play: the game that the editor plays (`docs/adr/0164-play.md`), built by cargo as it starts and
//! again as its code changes (`docs/adr/0166-building-the-game-again.md`), started through
//! `slime_channel::launch_unless` and driven over the development channel by a thread of its own,
//! its log read from its standard error by another, so that a game that is slow to build or to
//! answer, hangs or crashes never holds the editor's window, and a game that does not stop when
//! asked is killed.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use slime_app::Waker;
use slime_channel::{
    AgentLimit, ChannelError, Client, GameTime, Named, Notice, Reply, Request, launch_unless,
};

use crate::program::{Build, Played};
use crate::shared::CONSOLE_LINES;

/// How long the game may take to say where it listens: a large zone loads before its first frame.
const START_TIMEOUT: Duration = Duration::from_secs(120);

/// How long the game may take to end once it is asked to stop, before it is killed.
pub(crate) const STOP_TIMEOUT: Duration = Duration::from_secs(10);

/// How often the thread wakes while the game runs and nothing comes: it looks whether the game's
/// sources changed, and whether the game ended, which its connection's end tells at once but for
/// a game that runs on without it.
const WATCH: Duration = Duration::from_secs(1);

/// What the editor asks of the game that it plays.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Control {
    /// The texts of the commands that steps applied while the game runs, for each step in their
    /// order, sent one step at a time, so that a step that the game refuses holds up no other.
    Apply(Vec<Vec<String>>),
    /// Game time stands still, or runs again.
    Pause(bool),
    /// Game time paused, then one fixed step run.
    Step,
    /// Game time runs at this speed, a number from 0.01 to 100.
    Speed(f64),
    /// What the person took away in the editor from an agent, carried by a client, taken away in
    /// the game too.
    LimitAgent {
        agent: Named,
        client: Named,
        to: AgentLimit,
    },
    /// The game asked to stop, and killed if it does not within [`STOP_TIMEOUT`]; a build under way
    /// stopped.
    Stop,
    /// The level written again into Play's directory, as the editor holds it, once the game built
    /// again did not save its run: the new build starts a new run on it.
    Written,
}

/// What Play's threads tell the editor of the game that it plays.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Event {
    /// cargo builds the game's program.
    Building,
    /// cargo built it, or found nothing to build.
    Built,
    /// cargo could not build it: what it wrote on its standard error, its errors among them, or
    /// why it did not run. As Play starts, Play ends; while the game runs, it plays on.
    BuildFailed(Vec<String>),
    /// The game, built again, stopped, and its new build starts, resuming the run that it saved;
    /// or, when it did not save it, why, and the new build waits for the level written again,
    /// [`Control::Written`], to start a new run on it.
    Restarting { unsaved: Option<String> },
    /// The game listens, and answers: where, and its token, which a tool connects to it with.
    Started { address: String, token: String },
    /// The game gave control, its game time no longer held, as when its zone loaded and drew, for
    /// the first time since it started, as the game told it at the end of that frame and the
    /// client read it: `after` Play was asked, `writing` of it the editor writing the level and
    /// `building` cargo building the game; or `again`, `after` its build again ended, as cargo's
    /// output closed, `building` before it (`docs/adr/0166-building-the-game-again.md`).
    Controlled {
        after: Duration,
        writing: Duration,
        building: Duration,
        again: bool,
    },
    /// Game time as the game tells it, each time it changes, whoever changed it; and again, as last
    /// told, after a control that the game refused or did not answer, which changed nothing:
    /// paused or not, and its speed.
    Time { paused: bool, speed: f64 },
    /// Lines of the game's log, the oldest first, as it wrote them to its standard error.
    Log(Vec<String>),
    /// The game refused a control, or did not answer it: why.
    Refused(String),
    /// The game ended, or could not start: how, and whether as it should, stopped or quit with
    /// success.
    Ended { how: String, cleanly: bool },
}

/// What Play's thread needs to start the game, and to start it again as its code changes.
pub(crate) struct Game {
    /// The command that starts it, [`Program::play`](crate::Program::play).
    pub(crate) play: fn(&Played<'_>) -> Command,
    /// The cooked data that the editor reads.
    pub(crate) assets: PathBuf,
    /// Whether the editor runs without a window.
    pub(crate) headless: bool,
    /// How cargo builds the game, [`Program::build`](crate::Program::build).
    pub(crate) build: Option<Build>,
    /// When Play was asked, before the editor wrote the level: what the time to control counts
    /// from; the thread starts once the level is written.
    pub(crate) asked: Instant,
}

/// The game's process, once it said where it listens, which a stop kills when it does not end in
/// time, and the player dropped at once.
type Process = Arc<Mutex<Option<Child>>>;

/// The game that the editor plays, and the threads that drive it: dropped, it kills the game, if
/// it still runs, and removes Play's directory.
#[derive(Debug)]
pub(crate) struct Player {
    controls: Sender<Input>,
    events: Receiver<Event>,
    log: Arc<Mutex<Log>>,
    process: Process,
    directory: PathBuf,
}

impl Player {
    /// Builds `game`, if it says how, then starts it on Play's `directory`, its private copies and
    /// save, on a thread of its own, which drives it and builds it again as its code changes, its
    /// standard error read as its log by another; each event that they tell wakes the editor
    /// through `waker`. `directory` is removed as the player is dropped.
    ///
    /// # Panics
    ///
    /// If the system refuses a new thread.
    pub(crate) fn start(game: Game, directory: PathBuf, waker: Waker) -> Self {
        let (controls, queue) = mpsc::channel();
        let (told, events) = mpsc::channel();
        let process: Process = Arc::new(Mutex::new(None));
        let log = Arc::new(Mutex::new(Log::default()));
        let kept = Arc::clone(&log);
        let tell = move |event: Event| {
            // The log waits apart, bounded, and its event says where it stands among the others.
            let event = match event {
                Event::Log(lines) => {
                    let mut log = kept.lock().unwrap_or_else(PoisonError::into_inner);
                    if !log.keep(lines) {
                        return;
                    }
                    Event::Log(Vec::new())
                }
                event => event,
            };
            // The editor gone, nothing is told.
            let _ = told.send(event);
            waker.wake();
        };
        let shared = Arc::clone(&process);
        let played = directory.clone();
        let sender = controls.clone();
        thread::Builder::new()
            .name("play".to_owned())
            .spawn(move || drive(&game, &played, &queue, &sender, &shared, &tell))
            .expect("a thread can be started");
        Self {
            controls,
            events,
            log,
            process,
            directory,
        }
    }

    /// Asks `control` of the game; nothing once the game ended. A stop kills the game
    /// [`STOP_TIMEOUT`] later if it has not ended by then, whatever the thread that drives it
    /// waits on.
    pub(crate) fn control(&self, control: Control) {
        let stop = control == Control::Stop;
        let _ = self.controls.send(Input::Control(control));
        if stop {
            let process = Arc::clone(&self.process);
            let _ = thread::Builder::new()
                .name("play stop".to_owned())
                .spawn(move || {
                    thread::sleep(STOP_TIMEOUT);
                    kill(&process);
                });
        }
    }

    /// What the threads told since the last call, the oldest first.
    pub(crate) fn events(&self) -> Vec<Event> {
        let events = self.events.try_iter().map(|event| match event {
            Event::Log(_) => {
                let mut log = self.log.lock().unwrap_or_else(PoisonError::into_inner);
                Event::Log(log.take())
            }
            event => event,
        });
        events.collect()
    }

    /// Play's directory, which holds the level's private copy and the save.
    pub(crate) fn directory(&self) -> &Path {
        &self.directory
    }
}

impl Drop for Player {
    /// The game killed, if it still runs, as the editor that plays it quits, and Play's directory
    /// removed. Its thread is told first: the queue that it waits on has other senders, so that
    /// the editor's going is not its end.
    fn drop(&mut self) {
        let _ = self.controls.send(Input::Gone);
        kill(&self.process);
        let _ = fs::remove_dir_all(&self.directory);
    }
}

/// The lines of the game's log that the editor has not taken yet, the last ones: a game that logs
/// without end, faster than the editor's frames show it, fills neither its memory nor its frames.
#[derive(Debug, Default)]
struct Log {
    lines: VecDeque<String>,
    /// The bytes of `lines`.
    bytes: usize,
    /// How many lines before them were left out since the last were taken.
    left_out: u64,
}

impl Log {
    /// The most bytes of lines kept, but that the last line is, whatever its length.
    const MOST: usize = 256 * 1024;

    /// Keeps `lines` after the others, as many of the last as the console shows; whether there were
    /// none, which the editor has to be told.
    fn keep(&mut self, lines: Vec<String>) -> bool {
        let first = self.lines.is_empty();
        for line in lines {
            self.bytes += line.len();
            self.lines.push_back(line);
            while self.lines.len() > CONSOLE_LINES
                || self.bytes > Self::MOST && self.lines.len() > 1
            {
                let oldest = self.lines.pop_front().unwrap_or_default();
                self.bytes -= oldest.len();
                self.left_out += 1;
            }
        }
        first && !self.lines.is_empty()
    }

    /// The lines kept, after one that says how many were left out, if any.
    fn take(&mut self) -> Vec<String> {
        let Self {
            lines, left_out, ..
        } = std::mem::take(self);
        let said = (left_out > 0).then(|| {
            format!(
                "({left_out} lines left out here: the game writes them faster than they are shown)"
            )
        });
        said.into_iter().chain(lines).collect()
    }
}

/// Kills the game of `process` if it still runs.
fn kill(process: &Process) {
    let mut process = process.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(child) = process.as_mut()
        && matches!(child.try_wait(), Ok(None))
    {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// How the game of `process` ended, if it did.
fn status(process: &Process) -> Option<std::process::ExitStatus> {
    process
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_mut()
        .and_then(|child| child.try_wait().ok().flatten())
}

/// What Play's thread waits for, all on one queue, so that it waits for nothing else: the
/// controls, what the game's connection tells, a build's end and the editor's
/// (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`).
#[derive(Debug)]
enum Input {
    /// A control that the editor asked.
    Control(Control),
    /// How game time stands, as the game of the `start`-th start told it, read `at`.
    Time {
        start: u32,
        time: GameTime,
        at: Instant,
    },
    /// The connection to the game of the `start`-th start closed.
    Closed { start: u32 },
    /// The `build`-th build's output closed, `at`: cargo ends.
    Built { build: u32, at: Instant },
    /// The editor let go of its player, which kills the game.
    Gone,
}

impl Input {
    /// Whether it comes of what runs now: the `starts`-th start of the game, and the build that
    /// runs, if any; an input of a start or a build before is dropped, as an old connection that
    /// closes after the new game started.
    fn current(&self, starts: u32, building: Option<u32>) -> bool {
        match self {
            Input::Time { start, .. } | Input::Closed { start } => *start == starts,
            Input::Built { build, .. } => building == Some(*build),
            Input::Control(_) | Input::Gone => true,
        }
    }
}

/// Whether `input` ends Play: a stop asked, or the editor gone.
fn ends(input: &Input) -> bool {
    matches!(input, Input::Control(Control::Stop) | Input::Gone)
}

/// The time to control under measure: since when, its parts writing the level and building the
/// game, and whether the game was built again.
type Measure = (Instant, Duration, Duration, bool);

/// Builds `game`, starts it on Play's `directory`, then drives it until it ends, building it again
/// and starting it again as its code changes: `queue` gives the controls and what the threads tell,
/// which `sender` posts, `tell` tells the events, `process` holds the game once it listens. The
/// editor gone ends the build, the start or the drive, the player's drop killing the game.
fn drive(
    game: &Game,
    directory: &Path,
    queue: &Receiver<Input>,
    sender: &Sender<Input>,
    process: &Process,
    tell: &(impl Fn(Event) + Clone + Send + 'static),
) {
    // The controls asked while the game builds or starts, but a stop, kept for the drive: a step
    // sent while the game built again starts again reaches the new game.
    let pending = RefCell::new(VecDeque::new());
    // The level written, as the thread starts.
    let thread_started = Instant::now();
    // A stop asked, or the editor gone, while the game builds or starts gives it up; what the
    // threads tell meanwhile is of no game that runs.
    let stopped = || {
        // One kept for later, as after a control refused.
        if pending.borrow().iter().any(ends) {
            return true;
        }
        loop {
            match queue.try_recv() {
                Ok(Input::Control(Control::Stop) | Input::Gone)
                | Err(TryRecvError::Disconnected) => return true,
                Ok(Input::Control(control)) => {
                    pending.borrow_mut().push_back(Input::Control(control))
                }
                Ok(_) => {}
                Err(TryRecvError::Empty) => return false,
            }
        }
    };
    // The program that cargo built, when, and its sources, which the thread watches.
    let mut built = None;
    let mut built_at = None;
    let mut sources = None;
    let mut builds = 0;
    if let Some(build) = &game.build {
        tell(Event::Building);
        builds += 1;
        let mut cargo = match Cargo::start(build, builds, sender) {
            Ok(cargo) => cargo,
            Err(error) => {
                tell(Event::BuildFailed(vec![format!(
                    "cargo did not run: {error}"
                )]));
                tell(Event::Ended {
                    how: "the game could not be built".to_owned(),
                    cleanly: false,
                });
                return;
            }
        };
        // Its end posted as its outputs close, and when; a stop asked, or the editor gone,
        // meanwhile gives it up.
        let (outcome, ended) = loop {
            match queue.recv() {
                Ok(Input::Built { build, at }) if build == cargo.build => {
                    if let Some(outcome) = cargo.wait() {
                        break (outcome, at);
                    }
                }
                Ok(Input::Control(Control::Stop) | Input::Gone) | Err(_) => {
                    tell(Event::Ended {
                        how: "Play was stopped while the game was built".to_owned(),
                        cleanly: true,
                    });
                    return;
                }
                Ok(Input::Control(control)) => {
                    pending.borrow_mut().push_back(Input::Control(control));
                }
                Ok(_) => {}
            }
        };
        match outcome {
            Ok(program) => {
                tell(Event::Built);
                sources = Some(Sources::of(&program, cargo.since));
                built = Some(program);
                built_at = Some(ended);
            }
            Err(lines) => {
                tell(Event::BuildFailed(lines));
                tell(Event::Ended {
                    how: "the game's code does not build".to_owned(),
                    cleanly: false,
                });
                return;
            }
        }
    }
    let mut starts = 1;
    // When the program that runs was last written: a build that leaves another starts it again.
    let mut running = built.as_deref().and_then(modified);
    let started = start(
        game,
        directory,
        built.as_deref(),
        starts,
        false,
        &stopped,
        sender,
        process,
        tell,
    );
    let mut client = match started {
        Ok(client) => client,
        Err(ended) => {
            tell(ended);
            return;
        }
    };
    let mut measuring: Option<Measure> = Some((
        game.asked,
        thread_started.duration_since(game.asked),
        built_at
            .unwrap_or(thread_started)
            .duration_since(thread_started),
        false,
    ));
    // Game time as last told to the editor, paused or not and its speed: running at its speed, as
    // the game starts.
    let mut told = (false, 1.0);
    // How game time stands, as told: what the toolbar reads, and when the game gives control.
    let follow =
        |time: GameTime, at: Instant, told: &mut (bool, f64), measuring: &mut Option<Measure>| {
            if *told != (time.paused, time.speed) {
                *told = (time.paused, time.speed);
                tell(Event::Time {
                    paused: time.paused,
                    speed: time.speed,
                });
            }
            // The first time that the game no longer holds gives control, whether the user paused it
            // or not.
            if !time.held
                && let Some((since, writing, building, again)) = measuring.take()
            {
                tell(Event::Controlled {
                    after: at.saturating_duration_since(since),
                    writing,
                    building,
                    again,
                });
            }
        };
    // The build under way, and when the sources were last looked at.
    let mut cargo: Option<Cargo> = None;
    let mut looked = Instant::now();
    loop {
        let waiting = pending.borrow_mut().pop_front();
        // Play wakes each second, for the sources and to see whether the game ended.
        let input = match waiting.map_or_else(
            || queue.recv_timeout(WATCH.saturating_sub(looked.elapsed())),
            Ok,
        ) {
            Ok(input) => Some(input),
            Err(RecvTimeoutError::Timeout) => None,
            // The build under way, dropped, is stopped.
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let building = cargo.as_ref().map(|cargo| cargo.build);
        // The build under way, once it ended, and when.
        let mut ended = None;
        // Each second, whatever came meanwhile, so that a stream of controls holds up neither the
        // look at the sources nor at the game's end; not as Play ends.
        if looked.elapsed() >= WATCH && !input.as_ref().is_some_and(ends) {
            looked = Instant::now();
            if let Some(status) = status(process) {
                tell(Event::Ended {
                    how: format!("the game ended: {status}"),
                    cleanly: status.success(),
                });
                return;
            }
            if cargo.is_none()
                && let (Some(build), Some(watched)) = (&game.build, &mut sources)
                && watched.changed()
            {
                builds += 1;
                match Cargo::start(build, builds, sender) {
                    Ok(started) => {
                        tell(Event::Building);
                        cargo = Some(started);
                    }
                    Err(error) => {
                        watched.look(SystemTime::now());
                        tell(Event::BuildFailed(vec![format!(
                            "cargo did not run: {error}"
                        )]));
                    }
                }
            }
        }
        match input {
            None => {}
            Some(input) if !input.current(starts, building) => {}
            Some(Input::Gone) => return,
            Some(Input::Time { time, at, .. }) => follow(time, at, &mut told, &mut measuring),
            Some(Input::Closed { .. }) => {
                // The connection closes as the game's process ends; the game may also run on
                // without it, which the second's wake then sees end.
                let until = Instant::now() + Duration::from_secs(1);
                while Instant::now() < until {
                    if let Some(status) = status(process) {
                        tell(Event::Ended {
                            how: format!("the game ended: {status}"),
                            cleanly: status.success(),
                        });
                        return;
                    }
                    thread::sleep(Duration::from_millis(20));
                }
            }
            Some(Input::Built { at, .. }) => {
                ended = cargo
                    .as_mut()
                    .and_then(Cargo::wait)
                    .map(|outcome| (outcome, at));
            }
            Some(Input::Control(control)) => {
                let requests = match &control {
                    Control::Written => Vec::new(),
                    Control::Apply(steps) => steps
                        .iter()
                        .map(|commands| Request::Apply {
                            commands: commands.clone(),
                        })
                        .collect(),
                    Control::Pause(true) => vec![Request::Pause],
                    Control::Pause(false) => vec![Request::Resume],
                    Control::Step => vec![Request::Pause, Request::Step { steps: 1 }],
                    Control::Speed(speed) => vec![Request::Speed { speed: *speed }],
                    Control::LimitAgent { agent, client, to } => vec![Request::LimitAgent {
                        agent: agent.name.clone(),
                        client: client.name.clone(),
                        to: *to,
                    }],
                    Control::Stop => vec![Request::Stop],
                };
                let mut refused = false;
                for request in &requests {
                    match client.request(request) {
                        Ok((Reply::Failed { message, .. }, _)) => {
                            refused = true;
                            tell(Event::Refused(message));
                        }
                        Ok(_) => {}
                        Err(error) => {
                            refused = true;
                            tell(Event::Refused(format!("the game does not answer: {error}")));
                        }
                    }
                }
                if control == Control::Stop {
                    drop(cargo.take());
                    // Ended by itself, or killed by the stop's watch.
                    let wait = STOP_TIMEOUT + Duration::from_secs(1);
                    tell(end(process, "stopped", wait, || Event::Ended {
                        how: "the game did not stop: it was killed".to_owned(),
                        cleanly: false,
                    }));
                    return;
                }
                // A control refused changed nothing, so no event comes, and the toolbar shows
                // what was asked: it is told how game time stands as last told, once the events
                // that came meanwhile are followed.
                if refused {
                    while let Ok(input) = queue.try_recv() {
                        match input {
                            Input::Time { start, time, at } if start == starts => {
                                follow(time, at, &mut told, &mut measuring);
                            }
                            other => pending.borrow_mut().push_back(other),
                        }
                    }
                    tell(Event::Time {
                        paused: told.0,
                        speed: told.1,
                    });
                }
            }
        }
        // A build that ended: a program other than the one that runs starts again on a save of
        // the run; a build that failed leaves the game playing.
        let Some((outcome, ended)) = ended else {
            continue;
        };
        let (since, building) = cargo.take().map_or_else(
            || (SystemTime::now(), Duration::ZERO),
            |cargo| (cargo.since, ended.duration_since(cargo.started)),
        );
        match outcome {
            Ok(program) => {
                tell(Event::Built);
                sources = Some(Sources::of(&program, since));
                let again = modified(&program) != running || Some(&program) != built.as_ref();
                if again {
                    built = Some(program);
                    let unsaved = save(&client, directory).err();
                    tell(Event::Restarting {
                        unsaved: unsaved.clone(),
                    });
                    let _ = client.request(&Request::Stop);
                    let wait = STOP_TIMEOUT + Duration::from_secs(1);
                    let _ = end(process, "stopped", wait, || Event::Refused(String::new()));
                    let _ = fs::remove_dir_all(copies(directory, starts));
                    // A new run starts on the level as the editor holds it, which the editor
                    // writes again, the steps sent meanwhile in it.
                    if unsaved.is_some() && !written(queue, &pending) {
                        tell(Event::Ended {
                            how: "Play was stopped while the game was built again".to_owned(),
                            cleanly: true,
                        });
                        return;
                    }
                    starts += 1;
                    running = built.as_deref().and_then(modified);
                    let resume = unsaved.is_none();
                    let started = start(
                        game,
                        directory,
                        built.as_deref(),
                        starts,
                        resume,
                        &stopped,
                        sender,
                        process,
                        tell,
                    );
                    client = match started {
                        Ok(client) => client,
                        Err(ended) => {
                            tell(ended);
                            return;
                        }
                    };
                    measuring = Some((ended, Duration::ZERO, building, true));
                    // Game time as it stood, which the new game is told, and the toolbar once
                    // the game tells how it stands.
                    if told.0 {
                        let _ = client.request(&Request::Pause);
                    }
                    if told.1 != 1.0 {
                        let _ = client.request(&Request::Speed { speed: told.1 });
                    }
                    told = (false, 1.0);
                }
            }
            Err(lines) => {
                if let Some(sources) = &mut sources {
                    sources.look(since);
                }
                tell(Event::BuildFailed(lines));
            }
        }
    }
}

/// Waits until the editor wrote the level again, [`Control::Written`]: `false` once Stop is asked,
/// or the editor is gone. The steps sent before, which the level written holds, are dropped; the
/// other controls are kept in `pending`; what the threads tell meanwhile is of the game that
/// stopped, and dropped.
fn written(queue: &Receiver<Input>, pending: &RefCell<VecDeque<Input>>) -> bool {
    if pending.borrow().iter().any(ends) {
        return false;
    }
    pending
        .borrow_mut()
        .retain(|input| !matches!(input, Input::Control(Control::Apply(_))));
    loop {
        match queue.recv() {
            Ok(Input::Control(Control::Written)) => return true,
            Ok(Input::Control(Control::Stop) | Input::Gone) | Err(_) => return false,
            Ok(Input::Control(Control::Apply(_))) => {}
            Ok(Input::Control(control)) => pending.borrow_mut().push_back(Input::Control(control)),
            Ok(_) => {}
        }
    }
}

/// When `file` was last written, if the system says.
fn modified(file: &Path) -> Option<SystemTime> {
    fs::metadata(file)
        .and_then(|metadata| metadata.modified())
        .ok()
}

/// Asks the game of `client` to save its run into Play's save, in `directory`: why it did not, if it
/// did not.
fn save(client: &Client, directory: &Path) -> Result<(), String> {
    let file = directory.join("save.toml");
    let file = file
        .to_str()
        .ok_or("the save's path is not text")?
        .to_owned();
    match client.request(&Request::Save { file }) {
        Ok((Reply::Done, _)) => Ok(()),
        Ok((Reply::Failed { message, .. }, _)) => Err(message),
        Ok(_) => Err("the game answered as to another request".to_owned()),
        Err(error) => Err(format!("the game does not answer: {error}")),
    }
}

/// Starts `game` on Play's `directory`, the `starts`-th time, its program the one that cargo
/// built, `built`, if any, resuming Play's save or not, as `slime_channel::launch_unless` does,
/// given up once `stopped` says so; its log read on a thread of its own, the process kept in
/// `process`. Gives a client connected to it and subscribed to how its time stands, which it posts
/// with its connection's end to `sender`, marked with `starts`; or the event of its end.
#[expect(
    clippy::too_many_arguments,
    reason = "what a start needs, from the one function that starts the game"
)]
fn start(
    game: &Game,
    directory: &Path,
    built: Option<&Path>,
    starts: u32,
    resume: bool,
    stopped: &impl Fn() -> bool,
    sender: &Sender<Input>,
    process: &Process,
    tell: &(impl Fn(Event) + Clone + Send + 'static),
) -> Result<Client, Event> {
    let program = built
        .map(|built| started(built, directory, starts))
        .transpose()
        .map_err(|error| Event::Ended {
            how: format!("the game's program could not be copied: {error}"),
            cleanly: false,
        })?;
    let save = directory.join("save.toml");
    let played = Played {
        assets: &game.assets,
        save: &save,
        resume,
        headless: game.headless,
        built: program.as_deref(),
    };
    let mut command = (game.play)(&played);
    command
        .env(slime_world::PLAY_SCENES_ENV_VAR, directory)
        .stderr(Stdio::piped());
    no_console(&mut command);
    // Asked once more, `stopped` would not say again the stop that it took.
    let given_up = Cell::new(false);
    let stopped = || {
        given_up.set(given_up.get() || stopped());
        given_up.get()
    };
    let mut launched = launch_unless(&mut command, START_TIMEOUT, stopped).map_err(|error| {
        // Given up as the person asked, which is no failure.
        let cleanly = given_up.get();
        Event::Ended {
            how: if cleanly {
                "Play was stopped while the game started".to_owned()
            } else {
                format!("the game did not start: {error}")
            },
            cleanly,
        }
    })?;
    if let Some(stderr) = launched.child.stderr.take() {
        let tell = tell.clone();
        let _ = thread::Builder::new()
            .name("play log".to_owned())
            .spawn(move || lines_of(stderr).for_each(|line| tell(Event::Log(vec![line]))));
    }
    let (address, token) = (launched.address.clone(), launched.token.clone());
    *process.lock().unwrap_or_else(PoisonError::into_inner) = Some(launched.child);
    // The editor drives the game that it plays for the person, by the pass that says so.
    let editor = Named::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    let posted = sender.clone();
    let notify = move |notice| {
        let _ = posted.send(match notice {
            Notice::Event(slime_channel::Event::Time(time)) => Input::Time {
                start: starts,
                time,
                at: Instant::now(),
            },
            Notice::Closed(_) => Input::Closed { start: starts },
            _ => return, // A notice that the channel gained later changes nothing here.
        });
    };
    // A game that crashed as it started, or one that does not answer.
    let unanswered = |error: ChannelError| {
        end(process, "ended", Duration::from_secs(1), || Event::Ended {
            how: format!("the game does not answer: {error}"),
            cleanly: false,
        })
    };
    let client = Client::connect_with(&address, &token.for_the_person(), &editor, &editor, notify)
        .map_err(unanswered)?;
    if !client
        .events()
        .iter()
        .any(|event| event == slime_channel::Event::TIME)
    {
        kill(process);
        return Err(Event::Ended {
            how: format!(
                "the game does not tell how its time stands, `{}`: its engine is not the editor's",
                slime_channel::Event::TIME
            ),
            cleanly: false,
        });
    }
    client
        .subscribe(&[slime_channel::Event::TIME])
        .map_err(unanswered)?;
    tell(Event::Started {
        address: address.to_string(),
        token: token.to_string(),
    });
    Ok(client)
}

/// The program to start for the one that cargo built, `built`: itself, but on Windows, where a copy
/// of it, of the same name, and of the libraries beside it, the shader compiler's among them, in a
/// directory of Play's `directory` of the start's count, `starts`, leaves the one built free for
/// the next build to replace, which Windows forbids while it runs.
fn started(built: &Path, directory: &Path, starts: u32) -> io::Result<PathBuf> {
    if !cfg!(windows) {
        return Ok(built.to_path_buf());
    }
    let copies = copies(directory, starts);
    fs::create_dir_all(&copies)?;
    let name = built.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let copy = copies.join(name);
    fs::copy(built, &copy)?;
    if let Some(beside) = built.parent() {
        for entry in fs::read_dir(beside)? {
            let path = entry?.path();
            if path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("dll"))
            {
                fs::copy(&path, copies.join(path.file_name().unwrap_or_default()))?;
            }
        }
    }
    Ok(copy)
}

/// The directory of Play's `directory` that holds the copies of the `starts`-th start, on Windows.
fn copies(directory: &Path, starts: u32) -> PathBuf {
    directory.join(format!("program-{starts}"))
}

/// Starts `command` without a console window on Windows; nothing elsewhere.
fn no_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        /// `CREATE_NO_WINDOW`, of the flags with which Windows creates a process.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// How the game of `process` ended, waiting at most `wait` for it to end by itself, its status
/// told then after `verb`, `ended` or `stopped`; `killed` otherwise, the game killed.
fn end(process: &Process, verb: &str, wait: Duration, killed: impl Fn() -> Event) -> Event {
    let until = Instant::now() + wait;
    loop {
        if let Some(status) = status(process) {
            return Event::Ended {
                how: format!("the game {verb}: {status}"),
                cleanly: status.success(),
            };
        }
        if Instant::now() >= until {
            kill(process);
            return killed();
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// The most bytes of one line of a program's that the editor keeps.
const LINE_MOST: u64 = 64 * 1024;

/// The lines of `output`, a program's, until it closes it: its bytes that are not UTF-8 replaced,
/// since a driver or a library may write them, and a line past [`LINE_MOST`] cut there.
fn lines_of(output: impl Read) -> impl Iterator<Item = String> {
    let mut output = BufReader::new(output);
    std::iter::from_fn(move || {
        let mut line = Vec::new();
        let read = (&mut output)
            .take(LINE_MOST)
            .read_until(b'\n', &mut line)
            .ok()?;
        if read == 0 {
            return None;
        }
        if line.last() == Some(&b'\n') {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
        } else if read as u64 == LINE_MOST {
            output.skip_until(b'\n').ok()?;
        }
        Some(String::from_utf8_lossy(&line).into_owned())
    })
}

/// A build of the game's program under way: cargo, which is stopped if it is dropped before it
/// ends, and the threads that read what it writes.
struct Cargo {
    child: Child,
    /// Its number among the builds of this Play, which its end is posted with.
    build: u32,
    /// When it started: a source changed since, while it built, is built again.
    since: SystemTime,
    /// When it started, as the time that it builds is counted.
    started: Instant,
    /// The program that its messages say it built.
    program: Option<JoinHandle<Option<PathBuf>>>,
    /// The lines that it writes on its standard error, its errors among them.
    errors: Option<JoinHandle<Vec<String>>>,
}

impl Cargo {
    /// Starts cargo on `build`, the `number`-th build of this Play, in the profile that the
    /// editor's own program was built in, its messages in JSON; posts [`Input::Built`] to `sender`
    /// once its outputs closed, as cargo ends.
    ///
    /// # Errors
    ///
    /// When cargo cannot be started.
    fn start(build: &Build, number: u32, sender: &Sender<Input>) -> io::Result<Self> {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let mut command = Command::new(cargo);
        command
            .args([
                "build",
                "--quiet",
                "--message-format=json-render-diagnostics",
            ])
            .args(std::env::current_exe().map_or_else(|_| Vec::new(), |own| profile(&own)))
            .args(build.arguments)
            .current_dir(&build.directory)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        no_console(&mut command);
        let (since, started) = (SystemTime::now(), Instant::now());
        let mut child = command.spawn()?;
        let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
        // The build's end is posted once both outputs closed, by the reader that sees the last
        // close, so that waiting for the readers then never blocks Play's thread.
        let open = Arc::new(AtomicUsize::new(2));
        let closed = move |sender: &Sender<Input>, open: &AtomicUsize| {
            if open.fetch_sub(1, Ordering::AcqRel) == 1 {
                let _ = sender.send(Input::Built {
                    build: number,
                    at: Instant::now(),
                });
            }
        };
        let program = {
            let (sender, open) = (sender.clone(), Arc::clone(&open));
            thread::spawn(move || {
                let program = stdout.and_then(|stdout| {
                    lines_of(stdout).filter_map(|line| executable(&line)).last()
                });
                closed(&sender, &open);
                program
            })
        };
        let errors = {
            let sender = sender.clone();
            thread::spawn(move || {
                let errors = stderr.map_or_else(Vec::new, |stderr| lines_of(stderr).collect());
                closed(&sender, &open);
                errors
            })
        };
        Ok(Self {
            child,
            build: number,
            since,
            started,
            program: Some(program),
            errors: Some(errors),
        })
    }

    /// What the build gave once its outputs closed, as cargo ends, waiting for cargo to end: as
    /// [`Cargo::finished`].
    fn wait(&mut self) -> Option<Result<PathBuf, Vec<String>>> {
        let _ = self.child.wait();
        self.finished()
    }

    /// What the build gave once cargo ended, none while it runs: the program built, or the lines
    /// that cargo wrote on its standard error, its errors among them.
    fn finished(&mut self) -> Option<Result<PathBuf, Vec<String>>> {
        let status = match self.child.try_wait() {
            Ok(Some(status)) => status,
            Ok(None) => return None,
            Err(error) => {
                return Some(Err(vec![format!("cargo could not be waited for: {error}")]));
            }
        };
        let program = self.program.take()?.join().ok().flatten();
        let errors = self.errors.take()?.join().unwrap_or_default();
        Some(match program {
            Some(program) if status.success() => Ok(program),
            _ if status.success() => Err(vec![
                "cargo built no program: the build's arguments name none".to_owned(),
            ]),
            _ if errors.is_empty() => Err(vec![format!("cargo failed: {status}")]),
            _ => Err(errors),
        })
    }
}

impl Drop for Cargo {
    /// cargo stopped if it still builds.
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// The arguments that make cargo build in the profile that the editor's own program, `own`, was
/// built in: none for `debug`, cargo's default. The profile names the directory that holds the
/// program, or its directory of examples; a test program lies deeper, in
/// `<profile>/build/<package>/<hash>/out/`, where Cargo's build directory puts it since Cargo
/// 1.100. That layout is Cargo's own, free to change: a test reads the running test program's path
/// (`docs/debt.md`).
fn profile(own: &Path) -> Vec<String> {
    fn name(path: Option<&Path>) -> Option<&str> {
        path.and_then(Path::file_name)
            .and_then(|name| name.to_str())
    }
    let parent = own.parent();
    let directory = match name(parent) {
        Some("examples") => parent.and_then(Path::parent),
        Some("out") if name(own.ancestors().nth(4)) == Some("build") => own.ancestors().nth(5),
        _ => parent,
    };
    match name(directory) {
        None | Some("debug") => Vec::new(),
        Some("release") => vec!["--release".to_owned()],
        Some(profile) => vec!["--profile".to_owned(), profile.to_owned()],
    }
}

/// The program that a message of cargo, `line`, in JSON, says it built: none for a message of
/// another kind, or for what is not a program, a library.
fn executable(line: &str) -> Option<PathBuf> {
    let message: serde_json::Value = serde_json::from_str(line).ok()?;
    if message["reason"] != "compiler-artifact" {
        return None;
    }
    message["executable"].as_str().map(PathBuf::from)
}

/// The sources of the game's program, as the file of its dependencies that cargo writes beside it
/// lists them, as they were once it ended: a source changed since is built again.
#[derive(Debug)]
struct Sources {
    /// Each with the date and the size that it had, none if it could not be read.
    files: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
    /// Whether one was changed while the build ran, which it may not have read.
    during: bool,
}

impl Sources {
    /// The sources of `program`, made by a build that started at `since`, and the manifests and
    /// locks of cargo above them, which the file of its dependencies does not list: none when that
    /// file cannot be read.
    fn of(program: &Path, since: SystemTime) -> Self {
        let mut files = fs::read_to_string(program.with_extension("d"))
            .map(|text| listed(&text))
            .unwrap_or_default();
        let directories: BTreeSet<&Path> = files
            .iter()
            .flat_map(|file| file.ancestors().skip(1))
            .collect();
        let manifests: Vec<PathBuf> = directories
            .into_iter()
            .flat_map(|directory| ["Cargo.toml", "Cargo.lock"].map(|name| directory.join(name)))
            .filter(|file| file.is_file())
            .collect();
        files.extend(manifests);
        let mut sources = Self {
            files: files.into_iter().map(|file| (file, None)).collect(),
            during: false,
        };
        sources.look(since);
        sources
    }

    /// Takes the sources as they are now, after a build that started at `since`. A date ahead of the
    /// clock, as an archive or another machine may give, says nothing of when a source changed: it
    /// would have it built again for ever.
    fn look(&mut self, since: SystemTime) {
        let now = SystemTime::now();
        self.during = false;
        for (file, seen) in &mut self.files {
            *seen = Self::seen(file);
            self.during |= seen.is_some_and(|(modified, _)| modified > since && modified <= now);
        }
    }

    /// Whether a source changed since the build started; a source that is gone is not counted, so
    /// that a build that fails for it is not run again until another source changes.
    fn changed(&self) -> bool {
        self.during
            || self.files.iter().any(|(file, seen)| {
                let now = Self::seen(file);
                now.is_some() && now != *seen
            })
    }

    /// The date and the size of `file`.
    fn seen(file: &Path) -> Option<(SystemTime, u64)> {
        let metadata = fs::metadata(file).ok()?;
        Some((metadata.modified().ok()?, metadata.len()))
    }
}

/// The files that the file of dependencies `text` lists after each target, `target: a b c`, in
/// make's notation, a space in a path written `\ `: a target's colon is followed by a space, where
/// a drive's on Windows is not.
fn listed(text: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let Some((_, list)) = line.split_once(": ") else {
            continue;
        };
        let mut file = String::new();
        let mut characters = list.chars().peekable();
        while let Some(character) = characters.next() {
            match character {
                '\\' if characters.peek() == Some(&' ') => {
                    file.push(' ');
                    characters.next();
                }
                ' ' => {
                    if !file.is_empty() {
                        files.push(PathBuf::from(std::mem::take(&mut file)));
                    }
                }
                character => file.push(character),
            }
        }
        if !file.is_empty() {
            files.push(PathBuf::from(file));
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stop_kept_for_later_ends_the_wait_for_the_level_written_again() {
        let (sender, queue) = mpsc::channel();
        sender
            .send(Input::Control(Control::Written))
            .expect("queued");
        // As after a control refused, the stop asked meanwhile kept with the steps.
        let pending = RefCell::new(VecDeque::from([
            Input::Control(Control::Apply(vec![vec!["a step".to_owned()]])),
            Input::Control(Control::Stop),
        ]));
        assert!(!written(&queue, &pending), "stopped, not written");
        let pending = RefCell::new(VecDeque::from([Input::Control(Control::Apply(Vec::new()))]));
        assert!(written(&queue, &pending), "written");
        assert!(
            pending.borrow().is_empty(),
            "the steps that the level holds dropped"
        );
    }

    /// A driver or a library may write to the game's standard error what is not text, or without end:
    /// the console goes on, and the game never waits for a pipe that nobody reads.
    #[test]
    fn a_program_s_lines_go_on_past_one_that_is_no_text_or_too_long() {
        let long = vec![b'x'; 3 * LINE_MOST as usize];
        let written = [b"one\r\n\xff!\n\n".as_slice(), &long, b"\nthree\nlast"].concat();
        let lines: Vec<String> = lines_of(&written[..]).collect();
        let cut = "x".repeat(LINE_MOST as usize);
        assert_eq!(lines, ["one", "\u{fffd}!", "", &cut, "three", "last"]);
    }

    #[test]
    fn a_log_that_no_frame_takes_keeps_its_last_lines_and_says_how_many_it_left_out() {
        let mut log = Log::default();
        assert!(!log.keep(Vec::new()));
        assert!(log.keep(vec!["0".to_owned()]), "the first is told of");
        assert!(!log.keep(vec!["1".to_owned()]), "once");
        assert_eq!(log.take(), ["0", "1"]);
        assert!(log.take().is_empty());
        assert!(
            log.keep(
                (0..CONSOLE_LINES + 7)
                    .map(|line| line.to_string())
                    .collect()
            )
        );
        let lines = log.take();
        assert_eq!(lines.len(), CONSOLE_LINES + 1);
        assert!(lines[0].starts_with("(7 lines left out"), "{}", lines[0]);
        assert_eq!(lines[1], "7");
        // Long lines, as many as their bytes let, and the last whatever its length.
        let long = "x".repeat(Log::MOST / 2);
        log.keep(vec![long.clone(), long.clone(), long]);
        assert_eq!(log.take().len(), 3);
        log.keep(vec!["y".repeat(2 * Log::MOST)]);
        assert_eq!(log.take().len(), 1);
        assert_eq!((log.bytes, log.left_out), (0, 0));
    }

    #[test]
    fn what_a_start_or_a_build_before_tells_is_dropped() {
        let time = GameTime {
            paused: false,
            speed: 1.0,
            held: false,
        };
        let at = Instant::now();
        let told = |start| Input::Time { start, time, at };
        assert!(told(2).current(2, None));
        assert!(!told(1).current(2, None), "of the game before");
        assert!(
            !Input::Closed { start: 1 }.current(2, None),
            "the old connection's end"
        );
        assert!(Input::Closed { start: 2 }.current(2, Some(1)));
        let built = |build| Input::Built { build, at };
        assert!(built(3).current(1, Some(3)));
        assert!(!built(2).current(1, Some(3)), "a build dropped");
        assert!(!built(3).current(1, None), "a build already seen to end");
        assert!(Input::Gone.current(5, None));
        assert!(Input::Control(Control::Stop).current(5, None));
    }

    #[test]
    fn the_files_of_dependencies_are_read_as_cargo_writes_them() {
        let text = "/w/target/debug/world: /w/examples/world.rs /w/crates/a\\ b/src/lib.rs \
                    /w/README.md\n";
        assert_eq!(
            listed(text),
            [
                PathBuf::from("/w/examples/world.rs"),
                PathBuf::from("/w/crates/a b/src/lib.rs"),
                PathBuf::from("/w/README.md"),
            ]
        );
        // Windows: a drive's colon, and backslashes that separate the parts of a path.
        let text = "C:\\w\\target\\debug\\game.exe: C:\\w\\src\\main.rs C:\\w\\my\\ game\\lib.rs\n";
        assert_eq!(
            listed(text),
            [
                PathBuf::from("C:\\w\\src\\main.rs"),
                PathBuf::from("C:\\w\\my game\\lib.rs"),
            ]
        );
        assert!(listed("# env-dep:A=1\n").is_empty());
    }

    #[test]
    fn cargo_builds_in_the_profile_of_the_editor_s_program() {
        let profile = |path: &str| profile(Path::new(path));
        assert!(profile("/w/target/debug/hunnawood-editor").is_empty());
        assert!(profile("/w/target/debug/examples/editor").is_empty());
        assert!(
            profile("/w/target/debug/build/slime-editor/0123/out/slime_editor-0123").is_empty()
        );
        assert_eq!(profile("/w/target/release/examples/editor"), ["--release"]);
        assert_eq!(
            profile("/w/target/release/build/slime-editor/0123/out/slime_editor-0123"),
            ["--release"]
        );
        assert_eq!(profile("/w/target/ci/editor"), ["--profile", "ci"]);
        // Where cargo really put this test program: built in debug by `cargo test`, in release by
        // `cargo test --release`, the workspace's two profiles that tests run in.
        let own = std::env::current_exe().expect("the test program");
        let built: &[&str] = if cfg!(debug_assertions) {
            &[]
        } else {
            &["--release"]
        };
        assert_eq!(super::profile(&own), built, "{}", own.display());
    }

    #[test]
    fn cargo_s_messages_give_the_program_built() {
        let program = r#"{"reason":"compiler-artifact","target":{"name":"world"},"executable":"/w/target/debug/examples/world","fresh":false}"#;
        assert_eq!(
            executable(program),
            Some(PathBuf::from("/w/target/debug/examples/world"))
        );
        let library = r#"{"reason":"compiler-artifact","target":{"name":"slime_app"},"executable":null,"fresh":true}"#;
        assert_eq!(executable(library), None);
        assert_eq!(
            executable(r#"{"reason":"build-finished","success":true}"#),
            None
        );
        assert_eq!(executable("not a message"), None);
    }

    #[test]
    fn a_source_changed_after_the_build_started_is_seen() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-sources-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory of the test's own");
        let source = directory.join("main.rs");
        fs::write(&source, "fn main() {}\n").expect("written");
        let program = directory.join("game");
        let gone = directory.join("gone.rs");
        fs::write(
            program.with_extension("d"),
            format!(
                "{}: {} {}\n",
                program.display(),
                source.display(),
                gone.display()
            ),
        )
        .expect("written");
        let later = SystemTime::now() + Duration::from_secs(60);
        let mut sources = Sources::of(&program, later);
        let files: Vec<&PathBuf> = sources.files.iter().map(|(file, _)| file).collect();
        assert_eq!(files, [&source, &gone]);
        assert!(
            !sources.changed(),
            "nothing changed since; a source gone not counted"
        );
        // Dated ahead of the clock: built again once, not for ever.
        let ahead = |by: u64| {
            let file = fs::File::options().write(true).open(&source);
            let date = SystemTime::now() + Duration::from_secs(by);
            file.and_then(|file| file.set_modified(date))
                .expect("dated");
        };
        ahead(3600);
        assert!(sources.changed());
        sources.look(SystemTime::now());
        assert!(!sources.changed(), "built since");
        ahead(7200);
        assert!(sources.changed());
        fs::write(&source, "fn main() {}\n").expect("written");
        fs::write(&gone, "").expect("back");
        sources.look(later);
        fs::remove_file(&gone).expect("gone again");
        assert!(!sources.changed());
        assert!(Sources::of(&program, SystemTime::UNIX_EPOCH).changed());
        assert!(
            Sources::of(&directory.join("other"), later)
                .files
                .is_empty()
        );
        let _ = fs::remove_dir_all(&directory);
    }
}
