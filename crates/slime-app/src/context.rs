//! What a presentation receives: the run's control, with the window and the GPU that the run adds
//! to the simulation's host.

#[cfg(feature = "development")]
use std::collections::VecDeque;
#[cfg(feature = "development")]
use std::time::Duration;
use std::time::Instant;

use slime_gfx::{GfxError, Gpu, TextureFormat};
use slime_platform::Window;
use slime_sim::time::Time;
use slime_sim::{
    Action, AppError, Control, Ending, Host, Input, QueueFull, Refused, RunCommand, Waker,
};
use slime_world::World;

use crate::app::AppConfig;
#[cfg(feature = "development")]
use crate::controls::Button;
use crate::controls::Hands;

/// What the run gives a presentation: both times, game time's speed and pause, the commands that
/// change the world, and the run's stop; with the window and the GPU when it has them. The world is
/// given apart, read only, to the presentation's methods that may read it.
///
/// The run stops for other reasons too, which [`Context::exit_requested`] says: another thread
/// stopped it ([`Stopper`](crate::Stopper)), the window was closed, the process received a termination signal, the tool that started the game with a token
/// ended (with the `development` feature, `slime_channel::TOKEN_ENV_VAR`), the GPU device was lost
/// and not replaced
/// ([`Presentation::restores_lost_device`](crate::Presentation::restores_lost_device)), or the window's surface was lost for
/// good. A stop, a signal and the end of the tool show there as soon as they come; a loss, between frames
/// only.
#[derive(Debug)]
pub struct Context<'a> {
    control: &'a mut Control,
    shell: &'a mut Shell,
}

/// What the run's [`Control`] does, but [`Context::exit_with_error`], which knows the GPU.
impl Context<'_> {
    /// Real time and game time: [`Control::time`].
    pub fn time(&self) -> &Time {
        self.control.time()
    }

    /// The speed of game time: [`Control::speed`].
    pub fn speed(&self) -> f64 {
        self.control.speed()
    }

    /// Sets the speed of game time from the next frame on: [`Control::set_speed`].
    ///
    /// # Panics
    ///
    /// If `speed` is not one of [`Control::SPEEDS`].
    pub fn set_speed(&mut self, speed: f64) {
        self.control.set_speed(speed);
    }

    /// Whether game time is paused: [`Control::paused`].
    pub fn paused(&self) -> bool {
        self.control.paused()
    }

    /// Pauses game time from the next frame on: [`Control::pause`].
    pub fn pause(&mut self) {
        self.control.pause();
    }

    /// Lets game time run again from the next frame on: [`Control::resume`].
    pub fn resume(&mut self) {
        self.control.resume();
    }

    /// Whether the program holds game time: [`Control::held`].
    pub fn held(&self) -> bool {
        self.control.held()
    }

    /// Holds game time from the next frame on, or lets it go: [`Control::hold`].
    pub fn hold(&mut self, held: bool) {
        self.control.hold(held);
    }

    /// While game time is paused, asks for one fixed step: [`Control::step`].
    pub fn step(&mut self) {
        self.control.step();
    }

    /// The input as the image has it, its latest look among it: [`Control::input`].
    pub fn input(&self) -> &Input {
        self.control.input()
    }

    /// Gives `action` the value `value` from here on: [`Control::set_input`].
    pub fn set_input(&mut self, action: Action, value: f32) {
        self.control.set_input(action, value);
    }

    /// Queues `command`, which the host applies before the frame's image when
    /// [`Presentation::update`](crate::Presentation::update) sends it, and in the next frame, which
    /// it asks for, when a later method does: [`Control::send`].
    ///
    /// # Errors
    ///
    /// [`QueueFull`], which hands the command back.
    pub fn send(&mut self, command: impl Into<RunCommand>) -> Result<(), QueueFull> {
        self.control.send(command)
    }

    /// The commands that the simulation refused when they were last applied, and why:
    /// [`Control::refused`].
    pub fn refused(&self) -> &[Refused] {
        self.control.refused()
    }

    /// Asks the run to stop: [`Control::request_exit`].
    pub fn request_exit(&mut self) {
        self.control.request_exit();
    }

    /// Whether the run is going to stop: [`Control::exit_requested`].
    pub fn exit_requested(&self) -> bool {
        self.control.exit_requested()
    }

    /// The run's [`Waker`]: [`Control::waker`].
    pub fn waker(&self) -> Waker {
        self.control.waker()
    }

    /// Asks for another frame, in a run whose frames run on demand: [`Control::request_frame`].
    pub fn request_frame(&mut self) {
        self.control.request_frame();
    }
}

impl Context<'_> {
    /// Makes the frames of a run with a window run only when something asks for one, or on their
    /// schedule again, once this frame ends: [`AppConfig::on_demand`](crate::AppConfig::on_demand),
    /// which the run starts with, says what asks for one. A game sets it while nothing moves on its
    /// own, as while it is paused, so that it draws nothing and none of its threads wakes
    /// (`docs/adr/0185-rest-checked-in-ci.md`); what it still moves at real time, it asks frames
    /// for ([`request_frame`](Self::request_frame),
    /// [`SimulationContext::request_frame`](slime_sim::SimulationContext::request_frame)). Game
    /// time advances only in the frames that run, and steps asked for while paused
    /// ([`step`](Self::step)) run in frames of their own.
    pub fn set_on_demand(&mut self, on_demand: bool) {
        self.shell.on_demand = on_demand;
    }

    /// Asks for a frame at `at`, or as soon as can be once it has passed, in a run with a window
    /// whose frames run on demand ([`AppConfig::on_demand`](crate::AppConfig::on_demand)): what
    /// changes then without an event, a view's new size that has held still
    /// (`slime_render::View::resize_due`), shows at that frame. Of several times asked for before
    /// a frame, the earliest holds; a frame that runs before it, for another reason, forgets it,
    /// and the program asks again if it still needs it. Any other run runs its frames anyway.
    pub fn request_frame_at(&mut self, at: Instant) {
        self.shell.frame_due = Some(self.shell.frame_due.map_or(at, |due| due.min(at)));
    }

    /// Listens for agents from the next frame, as the person asks through the program's own
    /// command, an operation of an editor; or stops listening. Listening, the run opens its channel
    /// for agents if it has none, and asks the person about each agent that comes, on its
    /// presentation's interface: an agent without a token or the person's grant attaches only once
    /// the person allows it. Stopped, the run asks no one; the agents attached stay until the
    /// person detaches them from the mark
    /// (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
    /// The person turns it on as the program starts with `UWUI_AGENTS=listen`.
    #[cfg(feature = "development")]
    pub fn listen_for_agents(&mut self, listen: bool) {
        self.shell.agents_asked = Some(listen);
        self.control.request_frame();
    }

    /// Whether the run listens for agents that the person allows, or will from the next frame
    /// ([`Context::listen_for_agents`]).
    #[cfg(feature = "development")]
    pub fn listens_for_agents(&self) -> bool {
        self.shell
            .agents_asked
            .unwrap_or(self.shell.agents_listening)
    }

    /// Who made an action that the presentation's interface emitted, by its
    /// [`origin`](uwui::action::Action::origin): the person, or the agent that acted through the
    /// development channel, by its name; none for a session that the run does not know, or no
    /// longer, whose action is then no one's rather than the person's.
    #[cfg(feature = "development")]
    pub fn author(&self, origin: uwui::action::Origin) -> Option<slime_channel::Author> {
        match origin {
            uwui::action::Origin::Person => Some(slime_channel::Author::Person),
            uwui::action::Origin::Agent(session) => self
                .shell
                .acting
                .iter()
                .find(|agent| agent.session == session)
                .cloned()
                .map(slime_channel::Author::Agent),
            // An origin that uwui gained.
            _ => None,
        }
    }

    /// Gives the window's surface up at the end of this frame, as a loss that comes again each
    /// time would ([`Surface::lose`](slime_gfx::Surface::lose)): for the tests and the tools that
    /// check how a program goes on after a lost surface, as [`Gpu::lose`] does for a device. The
    /// run then holds its frames, makes the surface again after a wait, and goes on; the fourth
    /// surface given up within five minutes stops it
    /// (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
    /// Headless, it does nothing.
    pub fn lose_surface(&mut self) {
        self.shell.lose_surface = true;
    }

    /// Stops the run because of `error`, which [`run`](crate::run) then returns as
    /// [`RunError::App`](crate::RunError::App): this is how a game fails in a method that returns
    /// no error. The run stops as after [`request_exit`](Self::request_exit): the current frame
    /// finishes, then both `stop` methods are called. They can call it too, and so fail a run that
    /// stopped for another reason.
    ///
    /// Only the first error is returned; a later one is logged as an error. When the GPU device or
    /// the window's surface is lost as well, `run` returns the game's error, and the loss is in the
    /// log, where the engine writes it when it happens; but for an error that the loss causes.
    ///
    /// An error that is, or is caused by, the loss of the GPU device ([`GfxError::DeviceLost`]),
    /// once the device of [`Context::gpu`] is lost, does not stop the run: the loss is the run's to
    /// handle, as when the engine finds it. It opens a new device, if the presentation goes on with
    /// one ([`Presentation::restores_lost_device`](crate::Presentation::restores_lost_device)), or stops with
    /// [`RunError::Gfx`](crate::RunError::Gfx). The error is logged at the `debug` level. An error
    /// that hides its cause, a message made of it, cannot be told from another one: it stops the
    /// run.
    pub fn exit_with_error(&mut self, error: impl Into<AppError>) {
        let error = error.into();
        if self.gpu().is_some_and(|gpu| gpu.check().is_err()) && is_device_lost(&*error) {
            tracing::debug!(
                "the application met the loss of the GPU device, which the run handles: {error}"
            );
            return;
        }
        self.control.exit_with_error(error);
    }

    /// The window of the game, or `None` when it runs headless.
    pub fn window(&self) -> Option<&Window> {
        self.shell.window.as_ref()
    }

    /// The GPU that draws into the window, or `None` when the game runs headless: headless runs
    /// open no GPU.
    pub fn gpu(&self) -> Option<&Gpu> {
        self.shell.gpu.as_ref()
    }

    /// The format of the window's images, which
    /// [`Presentation::render`](crate::Presentation::render) draws into, or `None` when the game
    /// runs headless. Pipelines that draw into the window are created for it.
    pub fn surface_format(&self) -> Option<TextureFormat> {
        self.shell.surface_format
    }
}

/// The simulation's host with what a run of [`run`](crate::run) adds to it.
pub(crate) struct AppHost {
    pub(crate) sim: Host,
    pub(crate) shell: Shell,
    /// The keys and the buttons held, whoever holds them, and what they give the game's actions.
    pub(crate) hands: Hands,
}

impl AppHost {
    pub(crate) fn new(config: &AppConfig) -> Self {
        Self {
            sim: Host::new(&config.host),
            shell: Shell::new(config.on_demand),
            hands: Hands::new(config.controls.clone()),
        }
    }

    /// Puts `button` down or lets it go, as `down` says, for a tool: the next frame's first step
    /// reads it, as one that a device sent now, and a run at rest runs that frame, its window
    /// hidden too.
    #[cfg(feature = "development")]
    pub(crate) fn hold(&mut self, button: impl Into<Button>, down: bool) {
        let input = self.sim.input_mut();
        self.hands.set(input, button.into(), down, Duration::ZERO);
        self.sim.control().waker().wake();
    }

    /// What the presentation receives.
    pub(crate) fn context(&mut self) -> Context<'_> {
        self.world_and_context().1
    }

    /// What the presentation receives, with the world that it reads.
    pub(crate) fn world_and_context(&mut self) -> (&World, Context<'_>) {
        let (world, control) = self.sim.world_and_control();
        let shell = &mut self.shell;
        (world, Context { control, shell })
    }

    /// Records why the run stops; the first reason is kept, the game's own among them.
    pub(crate) fn exit_because(&mut self, reason: ExitReason) {
        if self.sim.end() {
            self.shell.exit_reason = Some(reason);
        }
    }

    /// Why the run stops, if it does.
    pub(crate) fn exit_reason(&self) -> Option<ExitReason> {
        match self.sim.ending()? {
            Ending::Requested => Some(ExitReason::Requested),
            Ending::Failed => Some(ExitReason::Failed),
            // The run's own, which `exit_because` recorded.
            _ => self.shell.exit_reason,
        }
    }
}

/// What a run holds beside the simulation's host: the window, the GPU, and what the program asked
/// of them and of the run's agents.
#[derive(Debug)]
pub(crate) struct Shell {
    window: Option<Window>,
    gpu: Option<Gpu>,
    surface_format: Option<TextureFormat>,
    /// Why the run stops, when it is for a reason of its own.
    exit_reason: Option<ExitReason>,
    /// The earliest time at which the program asked for a frame since the run last looked.
    frame_due: Option<Instant>,
    /// Whether frames run only when something asks for one: `AppConfig::on_demand`, then as the
    /// program sets it.
    on_demand: bool,
    /// Whether the program asked the window's surface given up at the end of this frame.
    lose_surface: bool,
    /// Whether the program asked to listen for agents, or to stop, since the run last looked.
    #[cfg(feature = "development")]
    agents_asked: Option<bool>,
    /// Whether the run's channel asks the person about the agents that come.
    #[cfg(feature = "development")]
    agents_listening: bool,
    /// The last agents that acted on the presentation's interface, the latest last, each once, at
    /// most [`ACTING_AGENTS`].
    #[cfg(feature = "development")]
    acting: VecDeque<slime_channel::Agent>,
}

/// How many agents that acted on the interface the run keeps the names of. An act is read by
/// the presentation in the frame that takes it, or soon after, and a run has a few agents at once:
/// far more than can wait to be named.
#[cfg(feature = "development")]
const ACTING_AGENTS: usize = 64;

impl Shell {
    fn new(on_demand: bool) -> Self {
        Self {
            window: None,
            gpu: None,
            surface_format: None,
            exit_reason: None,
            frame_due: None,
            on_demand,
            lose_surface: false,
            #[cfg(feature = "development")]
            agents_asked: None,
            #[cfg(feature = "development")]
            agents_listening: false,
            #[cfg(feature = "development")]
            acting: VecDeque::new(),
        }
    }

    /// The run's window.
    pub(crate) fn window(&self) -> Option<&Window> {
        self.window.as_ref()
    }

    /// The GPU that draws into the window.
    pub(crate) fn gpu(&self) -> Option<&Gpu> {
        self.gpu.as_ref()
    }

    /// The format of the window's images.
    pub(crate) fn surface_format(&self) -> Option<TextureFormat> {
        self.surface_format
    }

    /// Whether frames run only when something asks for one
    /// ([`AppConfig::on_demand`](crate::AppConfig::on_demand)), as the program last set it.
    pub(crate) fn on_demand(&self) -> bool {
        self.on_demand
    }

    pub(crate) fn set_window(&mut self, window: Option<Window>) {
        self.window = window;
    }

    pub(crate) fn set_gpu(&mut self, gpu: Option<Gpu>, surface_format: Option<TextureFormat>) {
        if let Some(gpu) = &gpu {
            crate::crashes::keep_gpu(gpu);
        }
        self.gpu = gpu;
        self.surface_format = surface_format;
    }

    /// Takes the GPU out, with the format of the window's images.
    pub(crate) fn take_gpu(&mut self) -> Option<Gpu> {
        self.surface_format = None;
        self.gpu.take()
    }

    /// The time at which the program asked for a frame since the last call, which forgets it.
    pub(crate) fn take_frame_due(&mut self) -> Option<Instant> {
        self.frame_due.take()
    }

    /// Whether the program asked the surface given up since the last call, which forgets it.
    pub(crate) fn take_lose_surface(&mut self) -> bool {
        std::mem::take(&mut self.lose_surface)
    }

    /// What the program asked of listening since the run last looked, taken.
    #[cfg(feature = "development")]
    pub(crate) fn take_agents_asked(&mut self) -> Option<bool> {
        self.agents_asked.take()
    }

    /// Whether the run's channel listens for agents that the person allows, as the run found it.
    #[cfg(feature = "development")]
    pub(crate) fn set_agents_listening(&mut self, listening: bool) {
        self.agents_listening = listening;
    }

    /// Keeps the name of `agent`, which acts on the presentation's interface, for
    /// [`Context::author`].
    #[cfg(feature = "development")]
    pub(crate) fn acts(&mut self, agent: &slime_channel::Agent) {
        let known = self
            .acting
            .iter()
            .position(|each| each.session == agent.session);
        let agent = known
            .and_then(|at| self.acting.remove(at))
            .unwrap_or_else(|| agent.clone());
        if self.acting.len() == ACTING_AGENTS {
            self.acting.pop_front();
        }
        self.acting.push_back(agent);
    }
}

/// Whether `error`, or one of its causes, is the loss of a GPU device.
fn is_device_lost(error: &(dyn std::error::Error + 'static)) -> bool {
    std::iter::successors(Some(error), |error| error.source()).any(|error| {
        matches!(
            error.downcast_ref::<GfxError>(),
            Some(GfxError::DeviceLost { .. })
        )
    })
}

/// Why a run stops before reaching its frame limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExitReason {
    Requested,
    WindowClosed,
    Signal,
    /// The run alone, by its [`Stopper`](slime_sim::Stopper).
    Stopped,
    /// The tool that started the game with a token ended (`channel::tool_ended`).
    #[cfg(feature = "development")]
    ToolEnded,
    DeviceLost,
    SurfaceLost,
    Failed,
}
