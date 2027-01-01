//! Running a game: [`run`], the host of a game's program, and how it runs ([`AppConfig`]).

use std::panic::{self, AssertUnwindSafe};
use std::time::{Duration, Instant};

use slime_gfx::{GfxError, Gpu, PresentMode, RenderTarget, Surface, TextureFormat};
use slime_platform::WindowConfig;
use slime_sim::{HostConfig, Simulation};
use uwui::host::TargetId;
use uwui::tree::Ui;

use crate::context::{AppHost, ExitReason};
use crate::controls::Controls;
use crate::diagnostics::init_diagnostics;
use crate::drawing::InterfaceRenderer;
#[cfg(feature = "development")]
use crate::editing::Editing;
use crate::editing::Rules;
use crate::error::RunError;
use crate::error_chain;
use crate::game::Presentation;
use crate::runs::InProgress;
use crate::signal;
use crate::windowed::{next_due, run_windowed};

/// How [`run`] runs a game.
///
/// The fields are public so that a configuration is written as a struct literal, starting from
/// the defaults:
///
/// ```
/// use slime_platform::WindowConfig;
///
/// let config = slime_app::AppConfig {
///     window: Some(WindowConfig {
///         title: "My game".to_owned(),
///         ..WindowConfig::default()
///     }),
///     ..slime_app::AppConfig::default()
/// };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct AppConfig {
    /// The window to open, or `None` to run headless. Default: `None`, so that the default
    /// configuration runs anywhere, including on machines without a display.
    pub window: Option<WindowConfig>,
    /// Stop after this many frames. `None`, the default, runs until the game requests an exit or,
    /// with a window, until the window is closed. A window that holds its frames, hidden on Wayland
    /// or minimized on Windows, runs none of its own, and the run does not reach its limit until
    /// the window shows (`docs/adr/0187-a-hidden-window-at-rest.md`).
    pub frame_limit: Option<u64>,
    /// How the simulation's host cuts time into frames and fixed steps.
    pub host: HostConfig,
    /// Which keys and mouse buttons give the game's actions their values, which its simulation
    /// reads: from the window's events, and from the keys that a tool presses through the
    /// development channel, without a window too. Default: none.
    pub controls: Controls,
    /// With a window, the highest average number of frames per second that the engine asks for:
    /// frames are scheduled at this rate and the loop sleeps between them. This schedule paces the
    /// frames (`docs/adr/0021-frame-pacing.md`); the windowing system can ask for more, for
    /// example while the window is being resized, and the display can slow them down: on Wayland,
    /// where each frame waits for the compositor's signal, and with [`PresentMode::Fifo`]; so does a
    /// GPU that falls behind, a frame starting only once the GPU has one image at most left to
    /// finish (`docs/adr/0344-images-that-never-queue-up.md`).
    /// Headless runs ignore it, but those whose frames run on demand
    /// ([`AppConfig::on_demand`]). Default: 60.
    pub max_frame_rate: u32,
    /// With a window, how it shows the images drawn by [`Presentation::render`]. Headless runs
    /// ignore it. Default: [`PresentMode::Mailbox`], which never makes a frame wait for the
    /// display, and is replaced by [`PresentMode::Fifo`] on windows that do not offer it.
    pub present_mode: PresentMode,
    /// Whether a frame runs only when something asks for one, the loop waiting meanwhile, as an
    /// editor does (`docs/adr/0156-the-editors-window-and-its-operations.md`): an event of the
    /// window, a request of the development channel or its work that waits for a frame, the
    /// presentation's interface while it needs the next frame
    /// ([`Ui::needs_frame`](uwui::tree::Ui::needs_frame)) and once its next frame is due
    /// ([`Ui::next_frame_due`](uwui::tree::Ui::next_frame_due)), the frame before if a command or a
    /// tool changed something once its updates had run, the program through
    /// [`Control::request_frame`](crate::Control::request_frame) or, from another thread, a
    /// [`Waker`](crate::Waker); a termination signal and the end of the tool that started the
    /// program wake it too, to stop. The frames asked one after another are scheduled at
    /// [`AppConfig::max_frame_rate`], with a window or without; without one, each still represents
    /// one fixed step. With a window, the frame that ends a wait represents the time since what
    /// asked for it, not the wait, and the program changes this setting while it runs
    /// ([`Context::set_on_demand`](crate::Context::set_on_demand)). Default: `false`: a windowed
    /// run schedules its frames whether anything changed or not, as a game does, and a headless one
    /// runs them back to back, as tests and benchmarks do.
    pub on_demand: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            window: None,
            frame_limit: None,
            host: HostConfig::default(),
            controls: Controls::new(),
            max_frame_rate: 60,
            present_mode: PresentMode::default(),
            on_demand: false,
        }
    }
}

/// Runs a game, its `simulation` and its `presentation`, until it stops, then returns: the host of
/// a game's program (`docs/adr/0107-the-execution-model.md`), which drives a
/// [`Host`](crate::Host) with the window's events and draws its frames. A program with no rules
/// passes `&mut ()` as its simulation, and one that shows nothing `&mut ()` as its presentation.
/// An editor runs by `run_editor`, with the `development` feature: run here, it refuses what tools
/// ask of an editor, as a game does.
///
/// It first calls [`init_diagnostics`], so logging works from the first line of a `start`, and
/// installs a handler for termination signals. It then calls [`Simulation::start`] and, with a
/// window, [`Presentation::start`], runs frames until the game requests an exit, another thread
/// stops the run ([`Stopper`](crate::Stopper)), the window is closed, the process receives a
/// termination signal, the tool that started it with a token ends (with the `development` feature,
/// below) or [`AppConfig::frame_limit`] is reached, and calls [`Presentation::stop`] then
/// [`Simulation::stop`]. An exit requested during a `start` runs no frame; an error returned by a
/// `start` runs no frame and no `stop`.
///
/// Termination signals are SIGINT (Ctrl+C in a terminal), SIGTERM (a service manager stopping the
/// process) and SIGHUP (the terminal closing). The first one stops the run cleanly, like an exit
/// request; a second one, half a second or more after the first, ends the process at once with exit
/// code 130, for a game that no longer finishes its frames, while one that comes sooner, as when a
/// closing terminal sends SIGHUP twice, is ignored. A signal received once stops every later run in
/// the process too. The handler stays installed after `run` returns, and a signal then no longer
/// ends the process by itself: if none was received yet, the first one only stops later runs; the
/// next one, half a second or more later, ends the process with exit code 130. The handler
/// replaces whatever the process had set for these signals, including another library's handlers
/// and an inherited "ignore" (as under `nohup`). The only exception is a handler installed earlier
/// through the `ctrlc` crate, for example by the game: it is kept, and signals then do not stop
/// runs cleanly.
///
/// On Windows, Ctrl+C and Ctrl+Break in a console stop the run the same way. Closing the console
/// window ends the process at once, without the `stop` methods. Logging off and shutting down end
/// it without them too: Windows tells a window of them with messages that the windowing library
/// does not report.
///
/// - **Headless** ([`AppConfig::window`] is `None`): frames run back to back, as fast as the
///   machine allows, or, on demand ([`AppConfig::on_demand`]), when something asks for one,
///   with simulated time: each frame represents exactly one fixed step, so it runs
///   exactly one fixed step at a speed of 1, and every run gives the same times (as long as the
///   fixed step is not longer than the maximum frame delta, which would limit it). The windowing
///   system is never touched, and the presentation never called.
/// - **With a window**: the window and the GPU that draws into it are opened before the `start`
///   methods. Frames represent the real time measured between them. The engine asks for a frame
///   on average at most [`AppConfig::max_frame_rate`] times per second, and a frame runs each time
///   the windowing system lets the window draw: when the engine asked, and when the system asks
///   on its own, for example while the window is being resized. While the GPU has more than one image
///   left to finish, no frame runs but, without an image, for a wake or the development channel,
///   every 100 ms at most, and the end of the run waits for those images for one second at most
///   (`docs/adr/0344-images-that-never-queue-up.md`). Each frame runs the host's phases
///   ([`Host`](crate::Host)), [`Presentation::update`] before the simulation's update, then
///   [`Presentation::extract`] and, when the window can
///   show a new image, [`Presentation::render`], whose image the engine then shows as
///   [`AppConfig::present_mode`] says. Between frames, the loop sleeps until the next frame is due
///   or an event arrives. On Wayland, a frame also waits for the compositor's signal that the
///   window can show a new image. While that signal has not come, as for a hidden window, while the
///   window's size is zero, as a minimized window's on Windows, while the system says that it is
///   covered whole, on X11 without a compositing manager and on macOS, or while its surface is
///   given up, the window
///   *holds its frames*: the loop wakes on no schedule of its own, but to make the surface again,
///   and runs a frame only for what asks from outside, an event, a wake or the development
///   channel, after a short wait, each such frame, and the one that ends the hold, representing one
///   period of the schedule at most (`docs/adr/0187-a-hidden-window-at-rest.md`). Each event is
///   passed to the presentation's interface ([`Presentation::ui`]), then, unless the interface took
///   it, to [`Presentation::on_event`], then to the game's actions ([`AppConfig::controls`]), with
///   when it came. After each frame
///   drawn, the window shows the pointer's shape that the interface asks, and allows the input
///   method while one of its fields takes text.
///
/// Each frame is recorded as a `trace`-level profiling span named `frame`, containing one
/// `fixed_step` span per fixed step, one `update` span, one `commands` span, one `transforms` span
/// and, with a window, a `presentation_update` span before the `update` one, an `extract` span, an
/// `acquire` span unless the GPU is behind and, when the frame is drawn, a `render` span (containing `submit`, recorded by
/// `slime-gfx`) and a `present` span.
///
/// # Errors
///
/// - [`RunError::Init`] if a `start` returns an error.
/// - [`RunError::Panicked`] if the run panicked in a `start` method, a frame, an event, a `stop`
///   method or the release of the window: in the game's code, or in the engine's that the run
///   calls there. The panic is caught there; the run ends at once without calling `stop`, nor any
///   other method of the game's, and lets go of what it holds; the panic hook has logged it
///   (`docs/adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md`). It is
///   returned rather than any error before it. What the game kept before stays, its last save
///   written whole; nothing of the moment of the panic is written. The `simulation` and the
///   `presentation` lent to the run then hold the state that panicked: their owner must not save
///   it, nor let a `Drop` of theirs do so. A panic inside the windowing layer itself is not caught:
///   in `slime_platform`'s making of the window, its translation of events and its accessibility
///   adapter, or in the windowing library, as below.
/// - [`RunError::App`] if the game passed an error to
///   [`Context::exit_with_error`](crate::Context::exit_with_error) or
///   [`SimulationContext::exit_with_error`](crate::SimulationContext::exit_with_error), from any
///   method; it is returned even when the GPU device or the window's surface was lost too, but for
///   an error that the device's loss causes, which the run handles as its own loss.
/// - With a window, [`RunError::Platform`]: no windowing system can be reached, the window cannot
///   be created, a windowed run was already attempted in this process (the windowing library
///   allows one attempt per process, even a failed one), or the event loop fails.
/// - With a window, [`RunError::Gfx`]: no GPU can draw into the window, the GPU device was lost
///   during the run (`GfxError::DeviceLost`: the driver crashed or was reset, the GPU was removed,
///   or it ran out of memory), or the window's surface was given up a fourth time within five
///   minutes (`GfxError::SurfaceLost`: after a loss, it could not be created again, or was lost
///   again each time). A surface given up before that is made again after a wait, the window
///   holding its frames meanwhile
///   (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
///   After a loss that stops it, the run stops like after an exit request: the frame in progress
///   finishes, without drawing, and the `stop` methods are called. A presentation that
///   [`restores_lost_device`](Presentation::restores_lost_device) goes on with a new device instead
///   ([`Presentation::gpu_lost`], [`Presentation::gpu_restored`]): its
///   run returns `GfxError::DeviceLost` at a loss that comes after three new devices within five
///   minutes, and `GfxError::CannotRestore`, or the error of opening a device, when none replaces
///   the lost one.
///
/// When the window or the GPU could not be opened, neither `start` nor `stop` is called. Headless
/// runs fail only when the game does. A failed run is logged at the `error` level, with the message
/// of each of the error's causes in turn, as [`error_chain`] gives them (`the run failed: cannot
/// draw into the window: no GPU adapter is available: ...`), so that a caller only has to exit with
/// a failure.
///
/// Built with the `development` feature, a run whose environment gives a token listens for the
/// tools that drive it, before its `start` methods, and answers them in each frame, between two
/// steps, once the frame's commands are applied, a request that waits for a change of the
/// simulation in the frame that brings it, and one that waits on the presentation's interface once
/// the frame framed it, after [`Presentation::extract`] or [`Presentation::render`] (the crate's
/// documentation says what they ask). It stops, as at a termination signal, once its standard input
/// closes, which the tool that started it holds as a pipe, unless that input is a terminal: an
/// input that is empty or missing, as `/dev/null`, stops it at once
/// (`slime_channel::TOKEN_ENV_VAR`).
///
/// # Panics
///
/// If a field of `config.host` is zero. With a window, or [`AppConfig::on_demand`], also if
/// `config.max_frame_rate` is zero. With a window, also if the window's width or height is zero or
/// above 16 384 logical pixels, if its title contains a NUL byte, or if `run` is not called from
/// the main thread. On Linux, also when the windowing library cannot load libxkbcommon, or
/// libxkbcommon-x11 on X11 (see [`slime_platform::run_event_loop`]); on Wayland, this can happen
/// during the run, when a keyboard first appears.
pub fn run(
    simulation: &mut impl Simulation,
    presentation: &mut impl Presentation,
    config: &AppConfig,
) -> Result<(), RunError> {
    run_rules(Rules::Game(simulation), presentation, config)
}

/// Runs an editor, its `simulation` and its `presentation`, as [`run`] does a game: with the
/// development channel, which its simulation also answers ([`Editing`]).
///
/// # Errors
///
/// As [`run`].
///
/// # Panics
///
/// As [`run`].
#[cfg(feature = "development")]
pub fn run_editor(
    simulation: &mut impl Editing,
    presentation: &mut impl Presentation,
    config: &AppConfig,
) -> Result<(), RunError> {
    run_rules(Rules::Editor(simulation), presentation, config)
}

fn run_rules(
    mut rules: Rules<'_>,
    presentation: &mut impl Presentation,
    config: &AppConfig,
) -> Result<(), RunError> {
    init_diagnostics();
    signal::install_handler();
    let result = match &config.window {
        None => run_headless(&mut rules, config),
        Some(window) => run_windowed(rules, presentation, config, window),
    };
    if let Err(RunError::Panicked(_)) = &result {
        crate::crashes::run_panicked();
    }
    if let Err(error) = &result {
        tracing::error!("the run failed: {}", error_chain(error));
    }
    result
}

fn run_headless(rules: &mut Rules<'_>, config: &AppConfig) -> Result<(), RunError> {
    let mut host = AppHost::new(config);
    let mut frames = Frames::new(config, &host);

    let period = config.on_demand.then(|| {
        assert!(
            config.max_frame_rate > 0,
            "a run on demand has a frame rate"
        );
        Duration::from_secs(1) / config.max_frame_rate
    });
    tracing::debug!(?config, "running headless");
    // A panic ends the run where it is, without `stop`: the state that panicked is never handed
    // back to be kept (ADR-0298). Nothing that the closure held is used after one but to drop it.
    panic::catch_unwind(AssertUnwindSafe(|| {
        run_headless_frames(rules, config, &mut host, &mut frames, period)
    }))
    .unwrap_or_else(|payload| Err(RunError::panicked(&*payload)))
}

/// The frames of a headless run, from its `start` to its `stop`, at `period` when it runs on
/// demand.
fn run_headless_frames(
    rules: &mut Rules<'_>,
    config: &AppConfig,
    host: &mut AppHost,
    frames: &mut Frames,
    period: Option<Duration>,
) -> Result<(), RunError> {
    host.sim.start(rules.simulation()).map_err(RunError::Init)?;
    let mut due = Instant::now();
    // The first frame runs at once.
    let mut wanted = true;
    let reason = loop {
        if let Some(reason) = frames.check_stop(host, false) {
            break reason;
        }
        if let Some(period) = period {
            wanted |= host.sim.take_wake() | host.sim.take_frame_request();
            if !wanted {
                // A signal, the tool's end or a request wakes it, which the loop then sees.
                host.sim.wait_for_wake();
                continue;
            }
            let now = Instant::now();
            if now < due {
                std::thread::sleep(due - now);
            }
            due = next_due(due, Instant::now(), period);
        }
        frames.run_one(host, rules, &mut (), config.host.fixed_step, None, false);
        wanted = host.sim.take_frame_request() || frames.waiting();
    };
    tracing::info!(frames = frames.count(), "stopping: {reason}");
    frames.stop(&mut ());
    host.sim.stop(rules.simulation());
    host.sim
        .take_error()
        .map_or(Ok(()), |error| Err(RunError::App(error)))
}

/// The frame logic shared by every driver: the frames counted, drawing, and when to stop.
pub(crate) struct Frames {
    /// The run named among those in progress, which a signal or the end of the tool that started
    /// the program stops.
    _in_progress: InProgress,
    count: u64,
    limit: Option<u64>,
    /// The development channel, when the environment gave a token.
    #[cfg(feature = "development")]
    channel: Option<crate::channel::DevChannel>,
    /// What draws the person's roots over the frame's image, made with the run's device at the
    /// first frame that shows one, and dropped once none does ([`Frames::draw_person`]).
    person: Option<InterfaceRenderer>,
    /// Whether the last frame failed to draw them.
    person_failed: bool,
    /// What the window shows of the presentation's interface, and the clipboard it serves.
    pub(crate) shown: crate::interface::Shown,
    /// What screen readers read of the presentation's interface.
    #[cfg(feature = "accessibility")]
    pub(crate) screen_readers: crate::accessibility::ScreenReaders,
}

impl Frames {
    /// The frames of the run of `host`, whose waker the development channel's listener wakes as a
    /// request comes, and which a signal or the end of the tool that started the program stops from
    /// now on.
    pub(crate) fn new(config: &AppConfig, host: &AppHost) -> Self {
        Self {
            _in_progress: InProgress::new(host.sim.control().stopper()),
            count: 0,
            limit: config.frame_limit,
            #[cfg(feature = "development")]
            channel: crate::channel::DevChannel::open(
                host.sim.control().waker(),
                config.window.is_some(),
            ),
            person: None,
            person_failed: false,
            shown: crate::interface::Shown::default(),
            #[cfg(feature = "accessibility")]
            screen_readers: crate::accessibility::ScreenReaders::new(
                config
                    .window
                    .as_ref()
                    .map_or("", |window| window.title.as_str()),
            ),
        }
    }

    /// The number of frames run so far.
    pub(crate) fn count(&self) -> u64 {
        self.count
    }

    /// Listens for agents, or stops, as the program asked of `host` since the last frame, opening
    /// the channel for the person if the run has none; then tells `host` whether it listens.
    #[cfg(feature = "development")]
    fn listen_as_asked(&mut self, host: &mut AppHost) {
        if let Some(listen) = host.shell.take_agents_asked() {
            match &mut self.channel {
                Some(channel) => channel.set_listening(listen),
                None if listen => {
                    self.channel = crate::channel::DevChannel::open_for_the_person(
                        host.sim.control().waker(),
                        host.shell.window().is_some(),
                    );
                }
                None => {}
            }
        }
        let listening = self
            .channel
            .as_ref()
            .is_some_and(crate::channel::DevChannel::listening);
        host.shell.set_agents_listening(listening);
    }

    /// Whether work of the run waits for the next frame: what the development channel was asked,
    /// a capture, steps, a picking or an edit.
    pub(crate) fn waiting(&self) -> bool {
        #[cfg(feature = "development")]
        return self
            .channel
            .as_ref()
            .is_some_and(crate::channel::DevChannel::waiting);
        #[cfg(not(feature = "development"))]
        false
    }

    /// As the run stops, before `presentation` stops: the development channel lets go the waits
    /// that it holds on the presentation's interface, and answers each request that waits that the
    /// game stops ([`DevChannel::stop`](crate::channel::DevChannel::stop)). After a panic, which
    /// calls no `stop`, the waits are dropped with the run.
    pub(crate) fn stop(&mut self, presentation: &mut impl Presentation) {
        #[cfg(feature = "development")]
        if let Some(channel) = &mut self.channel {
            channel.stop(presentation);
        }
        #[cfg(not(feature = "development"))]
        let _ = presentation;
    }

    /// Draws the person's roots that `ui` holds, the prompt and the mark of the agents, over
    /// `target`, the frame's image, of `format`, once the captures read it: what an agent sees of
    /// the program is the program, without them
    /// (`docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`).
    /// An error is logged, and the next frame tries again; a device lost is the run's to notice.
    /// Whether another frame is to run for it, in a run at rest: once after a failure, so that one
    /// that lasts runs no frame after frame.
    fn draw_person(
        &mut self,
        gpu: &Gpu,
        target: &RenderTarget,
        format: TextureFormat,
        ui: Option<&Ui>,
    ) -> bool {
        let Some((ui, list)) = ui.and_then(|ui| Some((ui, ui.person_frame(TargetId::MAIN)?)))
        else {
            // Its atlas and its pipelines go with it: a run seldom shows the person anything.
            self.person = None;
            self.person_failed = false;
            return false;
        };
        let renderer = match self.person.take() {
            Some(renderer) => Ok(renderer),
            None => InterfaceRenderer::new(gpu, format),
        };
        let drawn = renderer.and_then(|mut renderer| {
            renderer.draw(gpu, ui.fonts(), &list, |_| None, target)?;
            Ok(renderer)
        });
        self.person_drawn(drawn)
    }

    /// Keeps what `drawn` the person's roots, or tells why they are not, and gives whether another
    /// frame is to run for them ([`Frames::draw_person`]).
    fn person_drawn(&mut self, drawn: Result<InterfaceRenderer, GfxError>) -> bool {
        let failed_before = std::mem::replace(&mut self.person_failed, false);
        match drawn {
            Ok(renderer) => {
                self.person = Some(renderer);
                false
            }
            Err(GfxError::DeviceLost { .. }) => false,
            Err(error) => {
                tracing::error!(%error, "the prompt and the mark of the agents are not drawn");
                self.person_failed = true;
                !failed_before
            }
        }
    }

    /// Renders the frame into `target`, its image, of the window's format: the presentation, what the tools'
    /// captures read of it, then the person's roots over it.
    fn render(
        &mut self,
        host: &mut AppHost,
        presentation: &mut impl Presentation,
        target: &RenderTarget,
    ) {
        {
            let _span = tracing::trace_span!("render").entered();
            presentation.render(&mut host.context(), target);
        }
        // Again once it drew, where an overlay frames its interface.
        #[cfg(feature = "development")]
        if let Some(channel) = &mut self.channel {
            channel.check_interface(presentation);
        }
        // What changed in what the interface means, while a screen reader reads the window.
        #[cfg(feature = "accessibility")]
        if let Some(window) = host.shell.window() {
            self.screen_readers.update(window, presentation.ui());
        }
        #[cfg(feature = "development")]
        if let (Some(channel), Some(gpu)) = (&mut self.channel, host.shell.gpu())
            && channel.wants_capture()
        {
            let views = presentation.views();
            channel.capture(gpu, target, &views, presentation.ui().as_deref());
        }
        // Over the image that the captures read.
        let again = match (host.shell.gpu(), host.shell.surface_format()) {
            (Some(gpu), Some(format)) => {
                let ui = presentation.ui();
                self.draw_person(gpu, target, format, ui.as_deref())
            }
            _ => false,
        };
        if again {
            host.sim.control_mut().request_frame();
        }
    }

    /// Drops what the frames made with the run's GPU device, before the run lets it go.
    pub(crate) fn drop_gpu(&mut self) {
        self.person = None;
    }

    /// Why no further frame must run, if that is the case. A termination signal received since the
    /// last check, a stop from another thread, or the loss of the GPU, is recorded in `host` first,
    /// as the reason the run stops; not the loss of the GPU when the run can still replace it, as
    /// `restorable` says, which it does before the next frame. A window's surface given up is the
    /// windowed driver's to make again, which records it here once it gives up. From then on, the
    /// game also sees a loss as an exit request; it sees a signal as one as soon as it arrives
    /// (`Control::exit_requested`).
    pub(crate) fn check_stop(&self, host: &mut AppHost, restorable: bool) -> Option<&'static str> {
        // Read first: a signal and the tool's end are recorded, then stop the run through its `Stopper`
        // too, so that one that comes meanwhile is told as what it is.
        let stopped = host.sim.control().stopper().stopped();
        if signal::received() {
            host.exit_because(ExitReason::Signal);
        }
        #[cfg(feature = "development")]
        if crate::channel::tool_ended() {
            host.exit_because(ExitReason::ToolEnded);
        }
        if stopped {
            host.exit_because(ExitReason::Stopped);
        }
        if !restorable && host.shell.gpu().is_some_and(|gpu| gpu.check().is_err()) {
            host.exit_because(ExitReason::DeviceLost);
        }
        match host.exit_reason() {
            Some(ExitReason::Requested) => Some("the application requested an exit"),
            Some(ExitReason::WindowClosed) => Some("the window was closed"),
            Some(ExitReason::Signal) => Some("a termination signal was received"),
            #[cfg(feature = "development")]
            Some(ExitReason::ToolEnded) => Some("the tool that started the game ended"),
            Some(ExitReason::Stopped) => Some("the run was stopped from another thread"),
            Some(ExitReason::DeviceLost) => Some("the GPU device was lost"),
            Some(ExitReason::SurfaceLost) => Some("the window's surface was lost"),
            Some(ExitReason::Failed) => Some("the application stopped with an error"),
            None if self.limit.is_some_and(|limit| self.count >= limit) => {
                Some("the frame limit was reached")
            }
            None => None,
        }
    }

    /// Runs one frame that represents `raw_delta` of time: its steps, its logic, the presentation's
    /// then the simulation's, the commands, the tools' requests and the world's transforms; then,
    /// with a window's `surface`, the presentation's extraction and, when the surface can show a
    /// new image and the GPU has `room` for one, its rendering into it. Returns whether it
    /// presented an image.
    pub(crate) fn run_one(
        &mut self,
        host: &mut AppHost,
        rules: &mut Rules<'_>,
        presentation: &mut impl Presentation,
        raw_delta: Duration,
        surface: Option<&mut Surface>,
        room: bool,
    ) -> bool {
        // The host's clock numbers its frames as this count does: one each.
        let index = self.count;
        let _frame_span = tracing::trace_span!("frame", index).entered();
        #[cfg(feature = "development")]
        self.listen_as_asked(host);
        host.sim.steps(rules.simulation(), raw_delta);
        if surface.is_some() {
            let _span = tracing::trace_span!("presentation_update").entered();
            let (world, mut ctx) = host.world_and_context();
            presentation.update(&mut ctx, world);
        }
        host.sim.update(rules.simulation());
        host.sim.apply_commands(rules.simulation());
        // The tools', after the game's own commands, so that this frame's image shows what they
        // change; the keys that they press and the steps that they ask for are the next frame's.
        #[cfg(feature = "development")]
        if let Some(channel) = &mut self.channel {
            channel.answer(
                host,
                rules,
                presentation,
                index,
                raw_delta,
                surface.is_some(),
            );
        }
        // What waits for a change of the simulation, before the frame is drawn: nothing after
        // changes what it waits for.
        #[cfg(feature = "development")]
        if let Some(channel) = &mut self.channel {
            channel.answer_waits(rules);
        }
        host.sim.settle();
        let mut presented = false;
        if let Some(surface) = surface {
            {
                let _span = tracing::trace_span!("extract").entered();
                let (world, mut ctx) = host.world_and_context();
                presentation.extract(&mut ctx, world);
            }
            // The waits on the interface, once it framed it, as an editor's extraction does.
            #[cfg(feature = "development")]
            if let Some(channel) = &mut self.channel {
                channel.check_interface(presentation);
            }
            let image = if room {
                let _span = tracing::trace_span!("acquire").entered();
                surface.acquire(&format!("window, frame {index}"))
            } else {
                None
            };
            if let Some(image) = image {
                self.render(host, presentation, image.target());
                let _span = tracing::trace_span!("present").entered();
                // On Wayland, the window's next redraw then waits for the compositor's signal,
                // which a hidden window does not get (`docs/adr/0187-a-hidden-window-at-rest.md`).
                // A device known to be lost presents nothing, and no signal would come.
                if let Some(window) = host.shell.window()
                    && host.shell.gpu().is_some_and(|gpu| gpu.check().is_ok())
                {
                    window.pre_present_notify();
                }
                image.present();
                presented = true;
            }
        }
        // How game time stands after all that changed it in the frame, for the tools subscribed.
        #[cfg(feature = "development")]
        if let Some(channel) = &mut self.channel {
            channel.publish(host.sim.control());
        }
        self.count += 1;
        presented
    }
}

#[cfg(all(test, feature = "development"))]
mod tests {
    use slime_channel::{Agent, Attached, Named, Reply, Request};
    use slime_platform::KeyCode;
    use slime_sim::{Action, SimulationContext};
    use slime_world::{Command, Transform, World};
    use uwui::agents::consent::Person;
    use uwui::host::TargetSize;
    use uwui::text::Fonts;

    use super::*;

    /// A run that listens to no one opens its channel for the person once the program asks it to
    /// listen for agents; without a window, it asks no one, and tells the program so; asked to stop,
    /// it says it no longer listens.
    #[test]
    fn the_program_turns_listening_on_and_off_while_it_runs() {
        assert!(
            !cfg!(target_os = "linux") || std::env::var_os("XDG_RUNTIME_DIR").is_some(),
            "the channel's sockets go in XDG_RUNTIME_DIR, which is not set"
        );
        let config = AppConfig::default();
        let mut host = AppHost::new(&config);
        let mut frames = Frames::new(&config, &host);
        assert!(frames.channel.is_none(), "no token, no listening asked");
        frames.listen_as_asked(&mut host);
        assert!(!host.context().listens_for_agents());
        host.context().listen_for_agents(true);
        assert!(host.context().listens_for_agents(), "from the next frame");
        frames.listen_as_asked(&mut host);
        assert!(frames.channel.is_some(), "opened for the person");
        assert!(
            !host.context().listens_for_agents(),
            "a run without a window asks no one"
        );
        host.context().listen_for_agents(false);
        frames.listen_as_asked(&mut host);
        assert!(!host.context().listens_for_agents());
    }

    /// What W does.
    const WALK: Action = Action::new("walk");

    /// Counts its updates, and sends the count to the world by a command, as the hero's x.
    #[derive(Default)]
    struct Counter {
        updates: u32,
        /// Whether W was down as the last update read it.
        walks: bool,
        /// The commands of the world that it carried out.
        carried_out: u32,
    }

    impl Simulation for Counter {
        fn start(
            &mut self,
            _: &mut SimulationContext<'_>,
            world: &mut World,
        ) -> Result<(), crate::AppError> {
            let hero = world.spawn_keyed("hero")?;
            world.insert(hero, Transform::IDENTITY);
            Ok(())
        }

        fn update(&mut self, ctx: &mut SimulationContext<'_>, _: &World) {
            self.updates += 1;
            self.walks = ctx.input().held(WALK);
            let count = Command::SetProperty {
                entity: "hero".parse().expect("an identity"),
                component: "Transform".to_owned(),
                path: "translation.x".parse().expect("a path"),
                value: slime_reflect::Value::F64(f64::from(self.updates)),
            };
            ctx.send(count).expect("room");
        }

        fn apply(
            &mut self,
            _: &mut SimulationContext<'_>,
            world: &mut World,
            command: &Command,
        ) -> Result<(), crate::AppError> {
            self.carried_out += 1;
            world.carry_out(command).map_err(Into::into)
        }
    }

    /// The tools' turn comes after the game's own commands: a request reads what they changed in
    /// its frame. What a tool changes then, the world, through the game as its own commands do,
    /// game time or a key, wakes a run at rest for one frame more, whose updates read it; what it
    /// only reads wakes none.
    #[test]
    fn a_tool_s_turn_follows_the_commands_and_its_changes_ask_for_a_frame() {
        let config = AppConfig {
            controls: Controls::new().button(WALK, KeyCode::KeyW),
            ..AppConfig::default()
        };
        let token = slime_channel::Token::generate().expect("random bits");
        let listener = slime_channel::Listener::open(
            Some(token.clone()),
            slime_channel::Door::closed(),
            slime_channel::Grants::for_the_run(),
            "slime-app's frames",
            || {},
        )
        .expect("it listens");
        let named = Named::new("slime-app's tests", "");
        let pass = token.for_the_person();
        let tool = slime_channel::Client::connect(listener.address(), &pass, &named, &named)
            .expect("connected");
        let mut host = AppHost::new(&config);
        let mut frames = Frames::new(&config, &host);
        frames.channel = Some(crate::channel::DevChannel::listening_with(
            listener,
            "slime-app's frames".to_owned(),
        ));
        let mut game = Counter::default();
        host.sim.start(&mut game).expect("it starts");

        // The reply to `request`, taken in one frame, and whether it woke the run for another.
        let mut ask = |game: &mut Counter, request: Request| {
            host.sim.take_wake();
            let sent = tool.send(&request).expect("sent");
            let until = Instant::now() + Duration::from_secs(30);
            while !frames.waiting() {
                assert!(Instant::now() < until, "the request never came");
                std::thread::sleep(Duration::from_millis(1));
            }
            let step = config.host.fixed_step;
            frames.run_one(
                &mut host,
                &mut Rules::Game(game),
                &mut (),
                step,
                None,
                false,
            );
            let reply = sent.wait_for(Duration::from_secs(30)).expect("answered").0;
            (reply, host.sim.take_wake())
        };
        let hero = || Request::Entity {
            entity: "hero".to_owned(),
        };
        let (reply, woke) = ask(&mut game, hero());
        let Reply::Entity { components, .. } = reply else {
            panic!("the hero: {reply:?}");
        };
        assert!(
            components
                .iter()
                .any(|component| component.value.contains("translation = { x = 1.0")),
            "after the command of its frame: {components:?}"
        );
        assert!(!woke, "a reading asks for no frame");
        let press = Request::Press {
            key: "KeyW".to_owned(),
        };
        let lift = Request::SetProperty {
            entity: "hero".to_owned(),
            component: "Transform".to_owned(),
            path: "translation.y".to_owned(),
            value: "3.0".to_owned(),
        };
        for change in [lift, press, Request::Pause] {
            let asked = format!("{change:?}");
            assert_eq!(ask(&mut game, change), (Reply::Done, true), "{asked}");
        }
        assert_eq!(
            game.carried_out,
            game.updates + 1,
            "one a frame, and the tool's"
        );
        ask(&mut game, hero());
        assert!(game.walks, "the frame after the press reads it");
    }

    /// A presentation of an interface alone, which draws nothing in the frame's image.
    struct Shown(Ui);

    impl Presentation for Shown {
        fn ui(&mut self) -> Option<&mut Ui> {
            Some(&mut self.0)
        }
    }

    const SIDE: u32 = 256;

    /// A frame's image and a host that draws in it, with the interface that a presentation shows
    /// and an agent attached to mark on it.
    fn marked() -> (AppHost, Shown, Person, [Attached; 1]) {
        let gpu =
            Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers");
        let mut host = AppHost::new(&AppConfig::default());
        host.shell
            .set_gpu(Some(gpu), Some(TextureFormat::Rgba8UnormSrgb));
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new([SIDE, SIDE], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let named = Named::new("claude", "1");
        let attached = Attached {
            agent: Agent {
                agent: named.clone(),
                client: named,
                executable: None,
                session: 1,
            },
            granted: false,
            level: slime_channel::Level::Act,
            asked_to_act: false,
        };
        (host, Shown(ui), Person::new("a game"), [attached])
    }

    fn image(host: &AppHost, format: TextureFormat) -> RenderTarget {
        let gpu = host.shell.gpu().expect("a GPU");
        gpu.create_render_target("a frame", SIDE, SIDE, format)
            .expect("an image")
    }

    /// The frame rendered holds the mark of an agent attached, over what the presentation drew:
    /// its pixels change where the mark lies, and none elsewhere; gone, nothing is drawn, and its
    /// renderer goes with it. That the captures read the image before it, `slime-mcp`'s `attach`
    /// test checks.
    #[test]
    fn the_frame_rendered_holds_the_mark() {
        let (mut host, mut shown, mut person, attached) = marked();
        let mut frames = Frames::new(&AppConfig::default(), &host);
        let target = image(&host, TextureFormat::Rgba8UnormSrgb);
        let read = |host: &AppHost| {
            let gpu = host.shell.gpu().expect("a GPU");
            gpu.read_render_target(&target).expect("read").pixels
        };
        let blank = read(&host);
        shown.0.frame(TargetId::MAIN);
        frames.render(&mut host, &mut shown, &target);
        assert_eq!(read(&host), blank, "nothing shows");
        assert!(frames.person.is_none());

        person.show(&mut shown.0, &[TargetId::MAIN], None, &attached);
        shown.0.frame(TargetId::MAIN);
        frames.render(&mut host, &mut shown, &target);
        let marked = read(&host);
        let panel = shown
            .0
            .element_by_path("agents-mark/panel")
            .and_then(|panel| shown.0.rect(panel))
            .expect("laid out");
        let mut changed = 0;
        for (at, (before, after)) in blank
            .as_chunks::<4>()
            .0
            .iter()
            .zip(marked.as_chunks::<4>().0)
            .enumerate()
        {
            let (x, y) = (at as u32 % SIDE, at as u32 / SIDE);
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let within = (panel.x - 1.0..panel.x + panel.width + 1.0).contains(&x)
                && (panel.y - 1.0..panel.y + panel.height + 1.0).contains(&y);
            assert!(within || before == after, "({x}, {y}) lies past the mark");
            changed += u32::from(before != after);
        }
        assert!(changed > 1000, "the mark shows: {changed} pixels");
        assert!(!host.sim.take_frame_request(), "drawn: no other frame");

        person.show(&mut shown.0, &[TargetId::MAIN], None, &[]);
        shown.0.frame(TargetId::MAIN);
        frames.render(&mut host, &mut shown, &target);
        assert!(frames.person.is_none(), "its renderer goes with the mark");
    }

    /// A frame that fails to draw the mark asks for another, which a run at rest would not run,
    /// and once alone while it keeps failing; not for a lost device, which the run replaces.
    #[test]
    fn a_mark_not_drawn_asks_for_one_frame_more() {
        let config = AppConfig::default();
        let mut frames = Frames::new(&config, &AppHost::new(&config));
        let failed = || Err(GfxError::SurfaceWithoutEncoding);
        assert!(frames.person_drawn(failed()));
        assert!(!frames.person_drawn(failed()), "once");
        let lost = GfxError::DeviceLost {
            kind: slime_gfx::LossKind::Driver,
            message: "a test's".to_owned(),
        };
        assert!(!frames.person_drawn(Err(lost)));
        assert!(frames.person_drawn(failed()), "failed anew");
    }

    /// The frame rendered that fails to draw the mark, in an image that the canvas cannot blend into,
    /// asks the run for the other frame itself: a run at rest runs none on its own.
    #[test]
    fn a_render_that_fails_to_draw_the_mark_asks_the_run_for_a_frame() {
        let (mut host, mut shown, mut person, attached) = marked();
        let format = TextureFormat::Rg32Uint;
        let gpu = host.shell.gpu().cloned();
        host.shell.set_gpu(gpu, Some(format));
        let mut frames = Frames::new(&AppConfig::default(), &host);
        let target = image(&host, format);
        person.show(&mut shown.0, &[TargetId::MAIN], None, &attached);
        shown.0.frame(TargetId::MAIN);
        frames.render(&mut host, &mut shown, &target);
        assert!(frames.person.is_none(), "not drawn");
        assert!(host.sim.take_frame_request(), "another frame tries again");
        frames.render(&mut host, &mut shown, &target);
        assert!(!host.sim.take_frame_request(), "once");
    }
}
