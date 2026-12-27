//! The host above the platform layer (`uwui-windowing`): the application's run, the pacing of its
//! windows' frames and its device, called back by the layer at each turn of the platform's loop
//! (`docs/adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md`,
//! `docs/adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md`,
//! `docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`).
//!
//! Each window shows one target of the interface, its first [`TargetId::MAIN`], and has its own
//! surface on the one device, its own pacing and its own budget of surfaces made again. At each
//! turn, in this order: what came to a window from outside asks it a frame even while it holds its
//! frames, and a wake, a termination signal or a resume asks every window
//! (`docs/adr/0187-a-hidden-window-at-rest.md`); a closing asked goes to the application, a
//! termination signal once for every window, and so does an application opened again without a
//! window; the platform's signal paces each window's frames;
//! each window's size and scale reach its surface; the person's input reaches the interface on its
//! window's target, each window's pointers' moves gathered, then what they did through a screen reader, then what
//! agents did; the application steps once; the
//! windows that it opened are asked of the layer, those that close told to it and their targets
//! removed, the last ending the run unless the application stays open; each window's requests are made; a device lost is replaced and
//! a surface given up made again, within their budget, after waits during which their windows draw
//! nothing (`recovery`); uwui's frame of each window is
//! told its title and whether it is solid, where they changed; each window whose pacing says so
//! draws a frame, its shape given to the layer before its image is taken, the signal asked just
//! before its present; the screen readers that read a window are told what changed in it
//! (`readers`). Where a trace is asked
//! (`crate::trace`), each frame and each input to the present of its window's image after it are
//! written.
//!
//! A panic in any call of the layer to the host, in the application's code, uwui's or the host's,
//! is caught before it leaves the call: the application is called no more and never dropped, the
//! device and the windows still let go of, and the process ends with `EXIT_PANICKED`
//! (`docs/adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md`). The run's
//! crash report and marker are `crate::crash`'s.

use std::error::Error;
use std::fmt::{self, Write as _};
use std::panic::{self, AssertUnwindSafe};
use std::time::SystemTime;

use uwui::host::{
    BAR_HEIGHT, Edge, Event, Input, Margins, PointKind, ReadId, TargetId, TargetSize, Tiled,
    WindowButton, WindowFrame, WindowRequest, WindowShape,
};
use uwui::time::{EventTime, Instant};
use uwui::tree::Ui;
use uwui_accesskit::accesskit::Rect;
use uwui_windowing::{
    BarButton, ClipboardRead, Configured, Control, Drawn, Handler, Happened, Layer, Opening,
    ReaderAsked, Reads, Region, Shape, Stopped, WindowHappened, WindowId,
};

use crate::app::{App, Asked, Look, Window, WindowSettings, Windows};
use crate::crash::{self, Crashes};
use crate::gpu::{Acquired, Device, Handles, Loss, Lost, Remade, Surface};
use crate::pacing::{Judge, Missed, Next, Pacing};
use crate::readers::{Readers, WindowNode};
use crate::recovery::{MAX_RECOVERIES, Remake, Replacement, WINDOW};
use crate::session::{Session, StartError, Unwound};
use crate::text_input::{self, Fields, Method};
use crate::trace::Trace;
use crate::{EXIT_HOST_FAILED, EXIT_PANICKED, EXIT_START_FAILED};

/// The variable of the environment that forces the shadow of uwui's frame, set to a value neither
/// empty nor `0`, on an adapter that draws on the processor, where the frame is solid otherwise:
/// the series of compositors draws it on lavapipe so
/// (`docs/adr/0332-the-frames-shadow-forced-by-a-variable-of-the-environment-its-pixels-read-on-westons-screen.md`).
pub(crate) const FRAME_SHADOW: &str = "UWUI_FRAME_SHADOW";

/// The variable of the environment that has Windows' frames drawn just in time, set to a value
/// neither empty nor `0`, their pacing told by DXGI's statistics: they start on the signal
/// otherwise, until a measure on a graphics card says which is better
/// (`docs/adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md`).
const JUST_IN_TIME: &str = "UWUI_JUST_IN_TIME";

/// Whether the environment forces the frame's shadow ([`FRAME_SHADOW`]), told in the log.
fn shadow_forced() -> bool {
    let forced =
        std::env::var_os(FRAME_SHADOW).is_some_and(|value| !value.is_empty() && value != "0");
    if forced {
        tracing::info!("{FRAME_SHADOW} is set: uwui's frame casts its shadow on any adapter");
    }
    forced
}

/// What judges the frames drawn just in time: the images that DXGI's statistics tell shown where the
/// environment asks such frames of Windows ([`JUST_IN_TIME`]), told in the log; else the signal, as
/// on every other platform, whose layer tells what paces them.
fn judge() -> Judge {
    let asked = cfg!(windows)
        && std::env::var_os(JUST_IN_TIME).is_some_and(|value| !value.is_empty() && value != "0");
    if asked {
        tracing::info!("{JUST_IN_TIME} is set: frames are drawn just in time");
        Judge::Shown
    } else {
        Judge::Signal
    }
}

/// Why the host stopped.
#[derive(Debug)]
struct HostError(String);

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for HostError {}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Device(error) | Self::Run(error) => write!(f, "{error}"),
            Self::Start(error) => write!(f, "the application did not start: {error}"),
            Self::Panicked(message) => write!(f, "a panic: {message}"),
        }
    }
}

/// `what` failed, by `cause`.
fn failed(what: &str, cause: impl fmt::Display) -> HostError {
    HostError(format!("{what}: {cause}"))
}

/// What ended the run, from the host's side.
#[derive(Debug)]
enum Failure {
    /// The first window's device could not be made.
    Device(HostError),
    /// The application did not start.
    Start(StartError),
    /// The host failed during the run.
    Run(HostError),
    /// A panic on the host's thread, with its message.
    Panicked(String),
}

/// Runs `app` in a first window of `settings`, in `look`, until it ends: the process's exit
/// status.
pub(crate) fn run<A: App>(look: Look, settings: WindowSettings, app: A) -> i32 {
    let version = settings.version.clone();
    let mut windows = Windows::new(settings);
    let first = windows
        .get_mut(TargetId::MAIN)
        .expect("a run's windows hold the first");
    // Before the window opens, so that a crash before the first frame is found too.
    let crashes = Crashes::start(first.app_id(), version.as_deref(), SystemTime::now());
    if crashes.is_some() {
        crash::install_hook();
    }
    let opening = opening_of(first);
    let judge = judge();
    let host = Host {
        waiting: Some(Unwound::new((look, windows, app))),
        session: None,
        #[cfg(feature = "agents")]
        agents: None,
        crashes,
        windows: vec![Shown::new(WindowId::FIRST, TargetId::MAIN, judge)],
        device: None,
        lost: None,
        devices: Replacement::default(),
        trace: None,
        failure: None,
        ended: None,
        served: Served::default(),
        shadow_forced: shadow_forced(),
        judge,
    };
    let (mut host, ran) = uwui_windowing::run(opening, host);
    host.end_application(ran, true)
}

/// How `window` opens: the requests that its opening makes taken, the others left for the turn.
fn opening_of(window: &mut Window) -> Opening {
    let fullscreen = window.take_opening_requests();
    Opening {
        title: window.title().to_owned(),
        app_id: window.app_id().to_owned(),
        size: window.size(),
        min_size: window.min_size(),
        fullscreen,
        bar: BAR_HEIGHT as u32,
    }
}

impl<A: App> Host<A> {
    /// The application's last call, its `stop`, after a failure too, so that it may keep its
    /// work, then the crash record's end: the process's exit status, from the host's failure and
    /// from how the layer's run `ran`. Once: called again, it answers the status that it gave.
    /// At the run's end, the window is gone, its device perhaps lost, and the application is
    /// dropped before its crash record ends, as `dropped` says; at the session's end, the window
    /// still shows, and the application is kept, the layer ending the process at once
    /// (`docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md`).
    /// Never after a panic, when the session is gone.
    fn end_application(&mut self, ran: Result<(), uwui_windowing::Error>, dropped: bool) -> i32 {
        if let Some(status) = self.ended {
            return status;
        }
        if let Some(mut session) = self.session.take() {
            #[cfg(feature = "agents")]
            let agents = self.agents.take();
            match panic::catch_unwind(AssertUnwindSafe(|| {
                #[cfg(feature = "agents")]
                if let Some(agents) = agents {
                    agents.stop(&mut session.ui);
                }
                session.stop();
            })) {
                Ok(()) if dropped => drop(session),
                Ok(()) => self.session = Some(session),
                Err(payload) => {
                    self.failure = Some(Failure::Panicked(crash::message(&*payload)));
                    forget_panicked(session, payload);
                }
            }
        }
        match (self.crashes.take(), &self.failure) {
            (Some(crashes), Some(Failure::Panicked(message))) => crashes.panicked(message),
            (Some(crashes), _) => crashes.end(),
            (None, _) => {}
        }
        let status = exit_status(self.failure.take(), ran, self.waiting.is_some());
        self.ended = Some(status);
        status
    }
}

/// The process's exit status, from the host's `failure` and how the layer's run `ran`, the
/// application still `waiting` if the window never opened; each failure reported.
fn exit_status(
    failure: Option<Failure>,
    ran: Result<(), uwui_windowing::Error>,
    waiting: bool,
) -> i32 {
    match (failure, ran) {
        (Some(Failure::Device(error)), _) => {
            report("uwui's desktop host cannot start", &error);
            EXIT_HOST_FAILED
        }
        (Some(Failure::Start(error)), _) => {
            let what = match error {
                StartError::Look(_) => "the application's look does not read",
                StartError::App(_) => "the application cannot start",
            };
            // Its `Display` holds the cause alone.
            report(what, &error);
            EXIT_START_FAILED
        }
        (Some(Failure::Run(error)), _) => {
            report("uwui's desktop host stopped", &error);
            EXIT_HOST_FAILED
        }
        (Some(Failure::Panicked(message)), _) => {
            report("uwui's desktop host ended on a panic", &HostError(message));
            EXIT_PANICKED
        }
        // The layer failed before the window opened: the application never started.
        (None, Err(error)) if waiting => {
            report("uwui's desktop host cannot start", &error);
            EXIT_HOST_FAILED
        }
        (None, Err(error)) => {
            report("uwui's desktop host stopped", &error);
            EXIT_HOST_FAILED
        }
        (None, Ok(())) => 0,
    }
}

/// Lets go of what a panic left without running any of its code: the application's value, which
/// panicked, is never dropped, nor the panic's payload, whose drop may panic again. The process ends
/// soon after.
fn forget_panicked<T>(value: T, payload: Box<dyn std::any::Any + Send>) {
    std::mem::forget(value);
    std::mem::forget(payload);
}

/// Tells that the trace stopped, `what`, by `error`, in the log and on the standard error, which a
/// tool that waits for the trace reads.
fn tell_trace_stopped(what: &str, error: &std::io::Error) {
    let told = format!("uwui's desktop host: {what}: {error}");
    tracing::warn!("{told}");
    crash::tell(&told);
}

/// Tells `error` and its causes on the standard error, which the application's log may not hold.
fn report(what: &str, error: &dyn Error) {
    let mut told = format!("{what}: {error}");
    let mut cause = error.source();
    while let Some(error) = cause {
        let _ = write!(told, ": {error}");
        cause = error.source();
    }
    tracing::error!("{told}");
    crash::tell(&told);
}

/// One of the host's windows: the layer's name of it, the interface's target that it shows, its
/// surface on the device, its frames' pacing and the budget of its surface made again.
struct Shown {
    window: WindowId,
    target: TargetId,
    /// Whether the layer told it opened, its size known, and so tells it closing.
    opened: bool,
    /// Its surface, from the layer's `opened` until it closes, but while a lost device is not
    /// replaced.
    surface: Option<Surface>,
    pacing: Pacing,
    /// How its images are drawn now.
    drawn: Drawn,
    /// When its surface given up is made again.
    remake: Remake,
    /// Each of its pointers' last move, given to the interface before the next event or frame.
    held_moves: Vec<(EventTime, uwui_windowing::Input)>,
    /// The frame that uwui draws, where the platform draws no bar, as the interface was last told.
    frame: Option<WindowFrame>,
    /// What screen readers read of it.
    readers: Readers,
}

impl Shown {
    fn new(window: WindowId, target: TargetId, judge: Judge) -> Self {
        Self {
            window,
            target,
            opened: false,
            surface: None,
            pacing: Pacing::judged_by(judge),
            drawn: Drawn {
                pixels: [1, 1],
                scale: 1.0,
            },
            remake: Remake::default(),
            held_moves: Vec::new(),
            frame: None,
            readers: Readers::new(target),
        }
    }

    /// The window's next image is drawn whole, even while it holds its frames, once the signal of
    /// the image before is late if it has not come.
    fn redraw_whole(&mut self) {
        self.pacing.asked_from_outside();
        self.pacing.host_changed();
    }
}

/// The host: the application, before and while it runs, its windows, its device and their frames'
/// pacing.
///
/// The application, waiting or running, is held in an [`Unwound`], so that a panic that leaves a
/// call never drops it, one of the layer's own code included.
struct Host<A> {
    /// The look, the windows and the application until the first window opens.
    waiting: Option<Unwound<(Look, Windows, A)>>,
    session: Option<Unwound<Session<A>>>,
    /// The channel for agents, while the application runs.
    #[cfg(feature = "agents")]
    agents: Option<crate::agents::Agents>,
    /// The run's crash directory, where the environment gives one.
    crashes: Option<Crashes>,
    /// Each window that the layer opens or opened, in their order. Their surfaces go before the
    /// device, which drew them.
    windows: Vec<Shown>,
    /// The windows' device, from the first window's opening until the last closes; a new one with
    /// the next, for an application that stays open without a window.
    device: Option<Device>,
    /// What a lost device leaves until another replaces it: no window draws meanwhile.
    lost: Option<Lost>,
    /// When a lost device is replaced.
    devices: Replacement,
    /// The trace that the environment asks for, from the first window's opening.
    trace: Option<Trace>,
    failure: Option<Failure>,
    /// The process's exit status, once the application ended.
    ended: Option<i32>,
    /// Whether the frame's shadow is drawn on an adapter that draws on the processor too
    /// ([`FRAME_SHADOW`]).
    shadow_forced: bool,
    /// What judges the frames drawn just in time: where the images shown do, DXGI's statistics pace
    /// them ([`JUST_IN_TIME`]).
    judge: Judge,
    /// What the outputs served leave under way.
    served: Served,
}

impl<A: App> Handler for Host<A> {
    fn opened(
        &mut self,
        layer: &mut Layer<'_>,
        window: WindowId,
        drawn: Drawn,
    ) -> Result<(), Stopped> {
        self.guarded(|host| host.open(layer, window, drawn))
            .unwrap_or(Err(Stopped))
    }

    fn turn(&mut self, layer: &mut Layer<'_>, happened: Happened) -> Control {
        self.guarded(|host| match host.turn_of(layer, happened) {
            Ok(control) => control,
            Err(error) => {
                host.failure = Some(Failure::Run(error));
                Control::Exit
            }
        })
        .unwrap_or(Control::Exit)
    }

    fn closing(&mut self, window: WindowId) {
        // The window's surface goes before its handles, after a panic too; the device with the
        // last window.
        let gone = self
            .windows
            .iter()
            .position(|shown| shown.window == window)
            .map(|at| self.windows.remove(at));
        self.served.fields.forget(window);
        let device = if self.windows.is_empty() {
            self.device.take()
        } else {
            None
        };
        if let Err(payload) = panic::catch_unwind(AssertUnwindSafe(|| {
            drop(gone);
            drop(device);
        })) {
            self.ended_on_panic(payload);
        }
    }

    fn session_ends(&mut self) -> i32 {
        tracing::info!("the session ends: the application stops");
        self.end_application(Ok(()), false)
    }

    fn point(&mut self, window: WindowId, at: [f32; 2]) -> Region {
        self.guarded(|host| {
            let target = host
                .windows
                .iter()
                .find(|shown| shown.window == window)?
                .target;
            let session = host.session.as_ref()?;
            Some(region_of(session.ui.point_kind(target, at[0], at[1])))
        })
        .flatten()
        .unwrap_or(Region::Client)
    }
}

impl<A: App> Host<A> {
    /// What `call` gives, run on the host unless a panic ended the run; none when it panics, which
    /// ends the run: the application, waiting or running, is let go of without a call nor a drop.
    fn guarded<R>(&mut self, call: impl FnOnce(&mut Self) -> R) -> Option<R> {
        if matches!(self.failure, Some(Failure::Panicked(_))) {
            return None;
        }
        match panic::catch_unwind(AssertUnwindSafe(|| call(self))) {
            Ok(given) => Some(given),
            Err(payload) => {
                self.ended_on_panic(payload);
                None
            }
        }
    }

    /// A panic of `payload` ends the run: the application, waiting or running, is let go of
    /// without a call nor a drop. The first panic is the run's failure; a failure before it is
    /// told, since the panic's status replaces its own.
    fn ended_on_panic(&mut self, payload: Box<dyn std::any::Any + Send>) {
        match self.failure.take() {
            Some(Failure::Panicked(first)) => self.failure = Some(Failure::Panicked(first)),
            earlier => {
                if let Some(earlier) = earlier {
                    let told = format!("uwui's desktop host had failed before a panic: {earlier}");
                    tracing::error!("{told}");
                    crash::tell(&told);
                }
                self.failure = Some(Failure::Panicked(crash::message(&*payload)));
            }
        }
        forget_panicked((self.waiting.take(), self.session.take()), payload);
    }

    /// `window` opened, its images drawn at `drawn`: its surface made; the device made with the
    /// first window's, or again where none was open, and the application started with the first.
    /// While a lost device is not replaced, its surface is made with those of the other windows.
    fn open(
        &mut self,
        layer: &mut Layer<'_>,
        window: WindowId,
        drawn: Drawn,
    ) -> Result<(), Stopped> {
        let Some(at) = self.windows.iter().position(|shown| shown.window == window) else {
            return Ok(());
        };
        let Some(handles) = layer.raw_handles(window) else {
            return Ok(());
        };
        let shown = &mut self.windows[at];
        shown.opened = true;
        shown.drawn = drawn;
        if let Some(device) = &self.device {
            #[expect(unsafe_code, reason = "the surface draws on the window's raw handles")]
            // SAFETY: the layer keeps the handles live until `closing` returns for the window,
            // which drops its surface, and drops the host before them otherwise.
            let surface = unsafe { device.surface(handles, drawn.pixels) };
            match surface {
                Ok(surface) => shown.surface = Some(surface),
                // The turn replaces the device, which this found lost, for this window too.
                Err(_) if device.lost() => {}
                Err(cause) => {
                    self.failure = Some(Failure::Run(failed("a window's surface", cause)));
                    return Err(Stopped);
                }
            }
            // Its first frame runs at once, its size given.
            shown.pacing.host_changed();
            return Ok(());
        }
        if self.lost.is_some() {
            shown.pacing.host_changed();
            return Ok(());
        }
        if self.waiting.is_none() && self.session.is_none() {
            return Err(Stopped);
        }
        #[expect(unsafe_code, reason = "the device draws on the window's raw handles")]
        // SAFETY: the layer keeps the handles live until `closing` returns for the window, which
        // drops its surface, and drops the host before them otherwise.
        let made = unsafe { Device::new(handles, drawn.pixels) };
        let (device, surface) = match made {
            Ok(made) => made,
            Err(cause) => {
                let error = failed("the window's device", cause);
                self.failure = Some(if self.session.is_some() {
                    Failure::Run(error)
                } else {
                    Failure::Device(error)
                });
                return Err(Stopped);
            }
        };
        if let Some(crashes) = &mut self.crashes {
            crashes.set_gpu(device.described());
        }
        self.device = Some(device);
        self.windows[at].surface = Some(surface);
        if self.session.is_some() {
            // The application runs already, and had no window: its device went with the last.
            self.windows[at].pacing.host_changed();
            return Ok(());
        }
        let (waker, now) = (layer.waker(), layer.now());
        self.trace = match Trace::from_env(now) {
            Some(Ok(trace)) => Some(trace),
            Some(Err(error)) => {
                tell_trace_stopped("the trace cannot be written", &error);
                None
            }
            None => None,
        };
        let Some(waiting) = self.waiting.take() else {
            return Err(Stopped);
        };
        // The session guards the application as soon as it takes it.
        let (look, windows, app) = waiting.into_inner();
        match Session::new(look, windows, app, waker, now) {
            Ok(session) => self.session = Some(Unwound::new(session)),
            Err(error) => {
                self.failure = Some(Failure::Start(error));
                return Err(Stopped);
            }
        }
        #[cfg(feature = "agents")]
        if let Some(session) = &mut self.session {
            let app_id = session.windows.iter().next().map(|window| window.app_id());
            let agents = crate::agents::Agents::new(app_id.unwrap_or_default(), layer.waker());
            session.windows.set_agents_listening(agents.listening());
            self.agents = Some(agents);
        }
        // Held by the host before the application's first call, so that a panic in it never drops
        // the application.
        if let Some(Err(error)) = self.session.as_mut().map(|session| session.start()) {
            self.session = None;
            self.failure = Some(Failure::Start(error));
            return Err(Stopped);
        }
        // The first frame runs at once, the window's size given.
        self.windows[at].pacing.host_changed();
        Ok(())
    }

    /// The window of the layer's name `window`.
    fn shown_mut(&mut self, window: WindowId) -> Option<&mut Shown> {
        self.windows.iter_mut().find(|shown| shown.window == window)
    }

    /// A turn of the loop: the application's run, given what `happened`.
    fn turn_of(&mut self, layer: &mut Layer<'_>, happened: Happened) -> Result<Control, HostError> {
        // A frame drawn at this turn counts its work from here.
        let woke = layer.now();
        let Happened {
            inputs,
            windows: told,
            terminated,
            woken,
            resumed,
            reopened,
            clipboard,
            more,
        } = happened;
        let everywhere = woken || terminated || resumed.is_some();
        for shown in &mut self.windows {
            shown.pacing.woke(woke);
            // A wake, an end asked or a resume asks every window, a frame drawn where its target
            // needs one.
            if everywhere {
                shown.pacing.asked_from_outside();
            }
        }
        for (window, part) in &told {
            let Some(shown) = self
                .windows
                .iter_mut()
                .find(|shown| shown.window == *window)
            else {
                continue;
            };
            // Before the signal, so that the frames that it lets run predict from the latest.
            for presentation in &part.presentations {
                // Nothing missed here: where the layer tells these, the signal judges, below.
                let _ = shown.pacing.presented(
                    presentation.image,
                    presentation.shown,
                    presentation.refresh,
                );
            }
            if let Some(reads) = part.reader.as_ref().and_then(|asked| asked.reads) {
                shown.pacing.read(reads == Reads::Tree);
            }
            if asks_from_outside(part) {
                shown.pacing.asked_from_outside();
            }
        }
        for (_, window, _) in &inputs {
            if let Some(shown) = self.shown_mut(*window) {
                shown.pacing.asked_from_outside();
            }
        }
        for (window, part) in &told {
            self.presentations(*window, &part.presentations);
            if part.signal.is_some()
                && let Some(at) = self
                    .windows
                    .iter()
                    .position(|shown| shown.window == *window)
            {
                self.read_statistics(at);
            }
            if let Some(at) = part.signal
                && let Some(shown) = self.shown_mut(*window)
                && let Some(missed) = shown.pacing.signalled(at)
            {
                let target = shown.target;
                self.missed(target, missed);
            }
        }
        let Some(session) = &mut self.session else {
            return Ok(Control::Exit);
        };
        let now = layer.now();
        // What the application does counts from now, though a rest left the last frame long ago; what
        // the person did, from when they did it: a press that waited behind a long frame is judged
        // at its own time.
        let first_input = inputs.iter().map(|(time, ..)| time.at).min();
        session
            .ui
            .set_now(first_input.map_or(now, |first| first.min(now)));
        let mut acts = Vec::new();
        for (window, part) in told {
            let WindowHappened {
                configured,
                drawn,
                close_asked,
                exposed,
                reader,
                // Read above.
                signal: _,
                presentations: _,
            } = part;
            let Some(shown) = self.windows.iter_mut().find(|shown| shown.window == window) else {
                continue;
            };
            if let Some(ReaderAsked { reads, actions }) = reader {
                if let Some(reads) = reads {
                    shown.readers.told(&mut session.ui, reads);
                }
                acts.push((window, actions));
            }
            // The platform lost the window's image: the next frame draws it again.
            if exposed {
                shown.pacing.host_changed();
            }
            if let Some(configured) = configured {
                let solid = solid_frame(self.device.as_ref(), shown, self.shadow_forced);
                if let Some(window) = session.windows.get_mut(shown.target) {
                    window.configured(content_size(&configured), configured.fullscreen);
                    shown.frame = configured.host_bar.then(|| {
                        let mut frame = frame_of(&configured, solid);
                        window.title().clone_into(&mut frame.title);
                        frame
                    });
                    session
                        .ui
                        .set_window_frame(shown.target, shown.frame.clone());
                }
                // The commit that follows the acknowledgement carries the new size.
                shown.pacing.host_changed();
                shown.remake.soon(now);
            }
            if let Some(drawn) = drawn {
                shown.drawn = drawn;
                if let Some(surface) = &mut shown.surface {
                    surface.resize(drawn.pixels);
                }
                shown.pacing.host_changed();
                shown.remake.soon(now);
            }
            if close_asked {
                session.close_requested(Asked::Window(shown.target));
            }
        }
        if terminated {
            session.close_requested(Asked::Application);
        }
        if session.ending() {
            // What the application copied as it was asked.
            serve_windows(session, layer, &self.windows, &mut self.served, now);
            return Ok(Control::Exit);
        }
        if reopened {
            session.reopened();
        }
        // The inputs' own times, which an input that waited behind a long frame keeps.
        if let Some(trace) = &mut self.trace {
            for shown in &self.windows {
                let theirs = || {
                    inputs
                        .iter()
                        .filter(|(_, window, _)| *window == shown.window)
                };
                if let Some(oldest) = theirs().map(|(time, _, _)| time.at).min() {
                    let wheel = theirs()
                        .filter(|(_, _, input)| matches!(input, uwui_windowing::Input::Wheel(_)))
                        .count();
                    trace.input(
                        shown.target.0,
                        oldest,
                        u32::try_from(wheel).unwrap_or(u32::MAX),
                    );
                }
            }
        }
        // Before the turn's inputs, so that the program learns that what it holds may be old before
        // it acts on any of them.
        if let Some(suspended) = resumed {
            session.resumed(suspended);
        }
        let held = gather(inputs, &mut self.windows, |shown| {
            shown.pacing.holds_moves(now)
        });
        // Before the turn's inputs, which came while the clipboard's text did.
        for (read, text) in clipboard {
            let waiting = &mut self.served.waiting;
            let Some(at) = waiting.iter().position(|&(each, ..)| each == read) else {
                continue;
            };
            let (_, asked, target) = waiting.swap_remove(at);
            let input = Input::ClipboardText {
                read: asked,
                text: text.as_deref(),
            };
            let _ = session
                .ui
                .event(Event::new(target, EventTime::received(now), input));
            // What it pasted shows at once, as what is typed does.
            if let Some(shown) = self.windows.iter_mut().find(|each| each.target == target) {
                shown.pacing.asked_from_outside();
            }
        }
        for (time, window, input) in held {
            let Some(target) = self
                .windows
                .iter()
                .find(|shown| shown.window == window)
                .map(|shown| shown.target)
            else {
                continue;
            };
            #[cfg(feature = "agents")]
            if let (uwui_windowing::Input::Focus(true), Some(agents)) = (&input, &mut self.agents) {
                agents.focused(target);
            }
            let served = &mut self.served;
            give(session, layer, served, now, (window, target), (time, input));
        }
        session.ui.set_now(now);
        // What the person did through a screen reader, as their other input: before the agents',
        // so that what they answered or stopped holds for what an agent asks at the same turn.
        for (window, actions) in acts {
            let Some(shown) = self.windows.iter().find(|shown| shown.window == window) else {
                continue;
            };
            let ui = &mut session.ui;
            for request in &actions {
                shown.readers.act(ui, request, now);
            }
            let window = (window, shown.target);
            if !actions.is_empty() && serve_outputs(ui, layer, &mut self.served, window, now) {
                session.close_requested(Asked::Window(shown.target));
            }
        }
        // What agents did reaches the step as the person's input does.
        #[cfg(feature = "agents")]
        if let Some(agents) = &mut self.agents {
            let session = &mut **session;
            let served = agents.serve(&mut session.ui, &session.windows);
            for shown in &mut self.windows {
                if served.took {
                    shown.pacing.asked_from_outside();
                }
                if served.acted {
                    let window = (shown.window, shown.target);
                    if serve_outputs(&mut session.ui, layer, &mut self.served, window, now) {
                        session.close_requested(Asked::Window(shown.target));
                    }
                }
            }
        }
        // The step reads what was refused until now.
        self.served.refused = false;
        session.step();
        // At once, before a run that this step ends: what the step copied is on the clipboard then,
        // and what it asks waits for no frame, which it may not need.
        serve_windows(session, layer, &self.windows, &mut self.served, now);
        if session.ending() {
            return Ok(Control::Exit);
        }
        self.open_and_close(layer, now);
        let Some(session) = &mut self.session else {
            return Ok(Control::Exit);
        };
        if session.ending() {
            // What the application copied as it was told a window closed.
            serve_windows(session, layer, &self.windows, &mut self.served, now);
            return Ok(Control::Exit);
        }
        // The prompt and the marks on the windows that stay, the attention that the prompt asks
        // among their requests.
        #[cfg(feature = "agents")]
        if let Some(agents) = &mut self.agents {
            let session = &mut **session;
            let shown: Vec<TargetId> = self
                .windows
                .iter()
                // Not one whose surface was given up, or lost with its device, which shows no mark
                // until it is made again.
                .filter(|shown| shown.surface.is_some() && shown.remake.next().is_none())
                .map(|shown| shown.target)
                .filter(|&target| session.windows.get(target).is_some())
                .collect();
            agents.tend(&mut session.ui, &mut session.windows, &shown);
        }
        for shown in &mut self.windows {
            if let Some(window) = session.windows.get_mut(shown.target)
                && make_requests(window, layer, shown, self.device.as_mut())
            {
                shown.pacing.host_changed();
            }
        }
        let now = layer.now();
        self.recover(|window| layer.raw_handles(window), now)?;
        self.tell_frames();
        let mut deadline: Option<Instant> = None;
        let mut earlier = |at: Instant| deadline = Some(deadline.map_or(at, |due| due.min(at)));
        // While a lost device is not replaced, no window has a surface: the next attempt alone wakes
        // the loop.
        if let Some(attempt) = self.devices.next() {
            earlier(attempt);
        }
        // The agents' requests that this turn's budget left run another at once.
        #[cfg(feature = "agents")]
        if self
            .agents
            .as_ref()
            .is_some_and(crate::agents::Agents::waiting)
        {
            earlier(now);
        }
        let mut drew = false;
        for at in 0..self.windows.len() {
            let Some(session) = &self.session else {
                return Ok(Control::Exit);
            };
            let shown = &mut self.windows[at];
            // Not sized yet, its device lost, or closed in this turn: its surface goes at the
            // layer's `closing`.
            if shown.surface.is_none() || layer.raw_handles(shown.window).is_none() {
                continue;
            }
            // The next turn draws what waits too.
            if more {
                continue;
            }
            if let Some(remade) = shown.remake.next() {
                // The window holds its frames until its surface is made again.
                earlier(remade);
                continue;
            }
            let target = shown.target;
            let ui = &session.ui;
            let now = layer.now();
            let mut next =
                shown
                    .pacing
                    .next(now, ui.needs_frame(target), ui.next_frame_due(target));
            if next == Next::Frame {
                // A window drawn after another in this turn counts its work from its own draw.
                if drew {
                    shown.pacing.woke(now);
                }
                let started = if drew { now } else { woke };
                // The last image before a rest, which no signal followed closely enough.
                self.read_statistics(at);
                self.frame(layer, at, now, started)?;
                drew = true;
                let (Some(session), Some(shown)) = (&self.session, self.windows.get_mut(at)) else {
                    return Ok(Control::Exit);
                };
                let ui = &session.ui;
                next = shown.pacing.next(
                    layer.now(),
                    ui.needs_frame(target),
                    ui.next_frame_due(target),
                );
            }
            let (Some(session), Some(shown)) = (&self.session, self.windows.get(at)) else {
                return Ok(Control::Exit);
            };
            // Inputs that the interface answered with no frame are no input to present; a
            // pointer's move held for the next frame, or a frame owed, still answers them.
            if next != Next::Frame
                && shown.held_moves.is_empty()
                && !shown.pacing.owes_frame()
                && !session.ui.needs_frame(target)
                && let Some(trace) = &mut self.trace
            {
                trace.unanswered(target.0);
            }
            match next {
                Next::WaitUntil(due) => earlier(due),
                Next::Wait => {}
                // A frame just drawn waits for its signal: never two in a turn.
                Next::Frame => earlier(layer.now()),
            }
        }
        self.tell_readers(layer);
        // The application reads at its next step the reads refused since this one: no other event
        // may come.
        if std::mem::take(&mut self.served.refused) {
            deadline = Some(now);
        }
        Ok(Control::Wait(deadline))
    }

    /// Tells uwui each window's frame again where it changed: the window's title, and whether it is
    /// solid, as the device and the window's surface ask, after a device replaced or a surface made
    /// again too, before the turn's frames are drawn.
    fn tell_frames(&mut self) {
        let Some(session) = &mut self.session else {
            return;
        };
        for shown in &mut self.windows {
            let solid = solid_frame(self.device.as_ref(), shown, self.shadow_forced);
            if let (Some(frame), Some(window)) =
                (&mut shown.frame, session.windows.get(shown.target))
                && (frame.title != window.title() || frame.solid != solid)
            {
                window.title().clone_into(&mut frame.title);
                frame.solid = solid;
                let frame = frame.clone();
                session.ui.set_window_frame(shown.target, Some(frame));
            }
        }
    }

    /// Tells the screen readers of each window what changed in it, once this turn's frames laid it
    /// out: nothing where none reads.
    fn tell_readers(&mut self, layer: &mut Layer<'_>) {
        let Some(session) = &mut self.session else {
            return;
        };
        for shown in &mut self.windows {
            // Closed in this turn, it is read no more.
            if !shown.readers.ready() || layer.raw_handles(shown.window).is_none() {
                continue;
            }
            let Some(window) = session.windows.get(shown.target) else {
                continue;
            };
            let margins = session
                .ui
                .window_shape(shown.target)
                .unwrap_or_default()
                .margins;
            let node = WindowNode {
                title: window.title().to_owned(),
                bounds: window_box(shown.drawn, margins),
                space: layer.reader_space(shown.window),
            };
            if let Some(update) = shown.readers.update(&mut session.ui, node) {
                layer.update_reader(shown.window, update);
            }
        }
    }

    /// Closes the windows that close while another stays, each told to the application and its
    /// outputs served before its target goes, then asks the layer for the windows that the
    /// application opened, those that `App::window_closed` opened among them; a window closed
    /// before the platform sized it never reaches the platform, or, asked of it already, is
    /// forgotten at once, since the layer tells no window closing that it never told opened. A
    /// window that the layer cannot open closes as the application's own would.
    fn open_and_close(&mut self, layer: &mut Layer<'_>, now: Instant) {
        loop {
            let Some(session) = &mut self.session else {
                return;
            };
            let windows = &mut self.windows;
            let served = &mut self.served;
            #[cfg(feature = "agents")]
            let agents = &mut self.agents;
            let closed = session.close_windows(|ui, target| {
                #[cfg(feature = "agents")]
                if let Some(agents) = agents {
                    agents.window_closed(ui, target);
                }
                // The window closes: a close that its frame asks changes nothing.
                if let Some(shown) = windows.iter_mut().find(|shown| shown.target == target) {
                    shown.readers.closes(ui);
                    let _ = serve_outputs(ui, layer, served, (shown.window, target), now);
                }
            });
            for target in closed {
                if let Some(at) = self.windows.iter().position(|shown| shown.target == target) {
                    // Its surface goes at the layer's `closing`, before the window; for one that the
                    // platform never sized, no `closing` comes.
                    layer.close(self.windows[at].window);
                    if !self.windows[at].opened {
                        let shown = self.windows.remove(at);
                        self.served.fields.forget(shown.window);
                    }
                }
                if let Some(trace) = &mut self.trace {
                    trace.unanswered(target.0);
                }
            }
            let opening = session.windows.take_opening();
            // As the run ends, no window opens.
            if opening.is_empty() || session.ending() {
                return;
            }
            for target in opening {
                let Some(window) = session.windows.get_mut(target) else {
                    continue;
                };
                match layer.open(opening_of(window)) {
                    Ok(window) => self.windows.push(Shown::new(window, target, self.judge)),
                    Err(error) => {
                        tracing::warn!(%error, target = target.0, "a window cannot open");
                        session.window_failed(target);
                    }
                }
            }
            // A window that failed closes through the next round.
        }
    }

    /// Replaces a lost device and makes the surfaces given up again, at `now`, within their budget
    /// (`crate::recovery`), on the raw handles that `handles` gives of each window open: the first
    /// frame after either runs even while its window holds its
    /// frames, since the image that the lost device presented may never reach the compositor,
    /// whose signal would then never come. An image that the GPU failed, on a device that goes on, is
    /// drawn again after a wait, and spends nothing of that budget.
    ///
    /// # Errors
    ///
    /// When the losses pass their budget, or no device replaces the lost one after every attempt.
    fn recover(
        &mut self,
        handles: impl Fn(WindowId) -> Option<Handles>,
        now: Instant,
    ) -> Result<(), HostError> {
        if self.device.as_ref().is_some_and(Device::lost) {
            if !self.devices.lost(now) {
                return Err(HostError(format!(
                    "the GPU's device was lost again after {MAX_RECOVERIES} new ones within {} \
                     minutes",
                    WINDOW.as_secs() / 60
                )));
            }
            // Every surface of the lost device goes first, then the device.
            for shown in &mut self.windows {
                shown.surface = None;
            }
            self.lost = self.device.take().map(Device::let_go);
        }
        if self.lost.is_some() {
            return self.replace(handles, now);
        }
        let Some(device) = &self.device else {
            return Ok(());
        };
        for shown in &mut self.windows {
            let Some(surface) = &mut shown.surface else {
                continue;
            };
            if surface.failed() {
                shown.pacing.failed(now);
            }
            if !surface.given_up() {
                continue;
            }
            if shown.remake.next().is_none() {
                if !shown.remake.given_up(now) {
                    return Err(HostError(format!(
                        "a window's surface was given up again after {MAX_RECOVERIES} within {} \
                         minutes",
                        WINDOW.as_secs() / 60
                    )));
                }
                tracing::warn!("the window holds its frames until its surface is made again");
            }
            if !shown.remake.due(now) {
                continue;
            }
            match surface.make_again(device) {
                Ok(()) => {
                    shown.remake.made();
                    shown.redraw_whole();
                    if let Some(trace) = &mut self.trace {
                        trace.unanswered(shown.target.0);
                    }
                }
                Err(cause) => {
                    tracing::warn!(%cause, "the window's surface cannot be made again yet");
                    if !shown.remake.failed(now) {
                        return Err(failed("a window's surface cannot be made again", cause));
                    }
                }
            }
        }
        Ok(())
    }

    /// Asks for a device in place of the lost one, if an attempt is due at `now`, for every window
    /// open on the raw handles that `handles` gives: the windows closed since the last attempt are
    /// left out, those opened since taken. Without one, the loss waits for the next to open.
    ///
    /// # Errors
    ///
    /// When the last attempt fails.
    fn replace(
        &mut self,
        handles: impl Fn(WindowId) -> Option<Handles>,
        now: Instant,
    ) -> Result<(), HostError> {
        let Some(lost) = &mut self.lost else {
            return Ok(());
        };
        let (on, windows): (Vec<usize>, Vec<Remade>) = self
            .windows
            .iter()
            .enumerate()
            .filter(|(_, shown)| shown.opened)
            .filter_map(|(at, shown)| {
                let remade = Remade {
                    handles: handles(shown.window)?,
                    size: shown.drawn.pixels,
                };
                Some((at, remade))
            })
            .unzip();
        if windows.is_empty() {
            lost.close();
            self.devices.start_again();
            return Ok(());
        }
        let replaced = self.devices.attempt(now, || {
            #[expect(unsafe_code, reason = "the device draws on the windows' raw handles")]
            // SAFETY: each window's handles, which the layer gave in this turn, stay live until
            // `closing` returns for it, which drops its surface, and the layer drops the host before
            // them otherwise.
            unsafe {
                lost.replace(&windows)
            }
        });
        let Some((device, surfaces)) =
            replaced.map_err(|cause| failed("no new GPU device replaces the lost one", cause))?
        else {
            return Ok(());
        };
        tracing::warn!("the GPU's device was lost; a new one replaces it");
        if let Some(crashes) = &mut self.crashes {
            crashes.set_gpu(device.described());
        }
        self.lost = None;
        self.device = Some(device);
        for (at, surface) in on.into_iter().zip(surfaces) {
            let shown = &mut self.windows[at];
            shown.surface = Some(surface);
            // The new device's surface is new too.
            shown.remake.made();
            shown.redraw_whole();
            if let Some(trace) = &mut self.trace {
                trace.unanswered(shown.target.0);
            }
        }
        Ok(())
    }

    /// The images of the layer's `window` whose presentation the platform told, to the trace.
    fn presentations(&mut self, window: WindowId, presentations: &[uwui_windowing::Presentation]) {
        let Some(target) = self
            .windows
            .iter()
            .find(|shown| shown.window == window)
            .map(|shown| shown.target)
        else {
            return;
        };
        for presentation in presentations {
            if let (Some(trace), Some(shown)) = (&mut self.trace, presentation.shown)
                && let Err(error) = trace.shown(target.0, presentation.image, shown)
            {
                tell_trace_stopped("the trace stops: its file refuses its writes", &error);
                self.trace = None;
            }
        }
    }

    /// Whether something asks when the images showed: the trace, or the frames drawn just in time.
    fn reads_statistics(&self) -> bool {
        self.trace.is_some() || self.judge == Judge::Shown
    }

    /// The image that DXGI's statistics tell shown on the window at `at` since they were last read:
    /// to the trace, and to the pacing where frames are drawn just in time on them. Nothing where
    /// neither asks, nor on another platform, whose layer tells it.
    fn read_statistics(&mut self, at: usize) {
        if !self.reads_statistics() {
            return;
        }
        let shown = &mut self.windows[at];
        let Some(told) = shown.surface.as_mut().and_then(Surface::told) else {
            return;
        };
        let (window, target) = (shown.window, shown.target);
        let missed = if self.judge == Judge::Shown {
            // The period is the display's own: the signals' gaps follow the frames, and a period read
            // from them too long would keep the frames at that rate.
            shown
                .pacing
                .presented(told.image, Some(told.shown), told.period)
        } else {
            None
        };
        self.presentations(
            window,
            &[uwui_windowing::Presentation {
                image: told.image,
                shown: Some(told.shown),
                refresh: told.period,
            }],
        );
        if let Some(missed) = missed {
            self.missed(target, missed);
        }
    }

    /// A frame of the window of `target`, drawn just in time, missed the refresh that it aimed at:
    /// in the log and the trace.
    fn missed(&mut self, target: TargetId, missed: Missed) {
        tracing::debug!(
            target = target.0,
            image = missed.image,
            late = ?missed.came.saturating_duration_since(missed.aimed),
            "a frame drawn just in time missed the refresh that it aimed at"
        );
        if let Some(trace) = &mut self.trace
            && let Err(error) = trace.missed(target.0, missed.image, missed.aimed, missed.came)
        {
            tell_trace_stopped("the trace stops: its file refuses its writes", &error);
            self.trace = None;
        }
    }

    /// Draws a frame of the window at `at`, started at `now`, its work counted from `started`, and
    /// presents it with the platform's signal asked.
    fn frame(
        &mut self,
        layer: &mut Layer<'_>,
        at: usize,
        now: Instant,
        started: Instant,
    ) -> Result<(), HostError> {
        let reads_statistics = self.reads_statistics();
        let (Some(session), Some(device)) = (&mut self.session, &mut self.device) else {
            return Ok(());
        };
        let shown = &mut self.windows[at];
        let Some(surface) = &mut shown.surface else {
            return Ok(());
        };
        // The window's shape, which its frame decides, reaches the layer before its image is
        // taken: the image holds the frame's margins, translucent where it shows what lies behind.
        let shape = session.ui.window_shape(shown.target);
        if let Some(drawn) =
            layer.set_shape(shown.window, shape.map_or(Shape::default(), layer_shape))
            && drawn != shown.drawn
        {
            shown.drawn = drawn;
            surface.resize(drawn.pixels);
        }
        let translucent = shape.is_some_and(|shape| shape.translucent());
        let image = match surface.acquire(device, translucent) {
            Ok(Acquired::Image(image)) => image,
            // No image now: tried again a signal's wait later, rather than at once.
            Ok(Acquired::Late) => {
                shown.pacing.no_image(now);
                return Ok(());
            }
            Ok(Acquired::Hidden) => {
                shown.pacing.hidden(now);
                return Ok(());
            }
            // Replaced or made again before the next frame, which the interface's changes wait for.
            Err(Loss::Device | Loss::Surface) => {
                shown.pacing.host_changed();
                return Ok(());
            }
        };
        let (window, target) = (shown.window, shown.target);
        for (time, held) in std::mem::take(&mut shown.held_moves) {
            let served = &mut self.served;
            give(session, layer, served, now, (window, target), (time, held));
        }
        let ui = &mut session.ui;
        // Never refused: each side is one pixel at least, and the scale above zero.
        let drawn = shown.drawn;
        if let Ok(size) = TargetSize::new(drawn.pixels, drawn.scale as f32) {
            ui.set_target_size(target, size);
        }
        ui.set_frame_shown(target, shown.pacing.shown(now));
        let (list, _) = ui.frame(target);
        shown.readers.framed();
        #[cfg(feature = "agents")]
        if let Some(agents) = &mut self.agents {
            agents.check(ui, target);
        }
        let person = ui.person_frame(target);
        let close = serve_outputs(ui, layer, &mut self.served, (window, target), now);
        let (drawn, result) = device.draw(image, ui.fonts(), &list, person.as_ref());
        if close {
            session.close_requested(Asked::Window(target));
        }
        if device.lost() {
            // Replaced before the next frame, which draws the interface whole.
            surface.discard(drawn, device);
            shown.pacing.host_changed();
            return Ok(());
        }
        if let Err(error) = result {
            // The window keeps its last image whole rather than show this one, and draws again
            // later: the frame's changes are spent.
            tracing::warn!(%error, "a frame drawn in part is not presented");
            surface.discard(drawn, device);
            shown.pacing.not_presented(now);
            return Ok(());
        }
        // Asked before the present, whose commit carries it.
        let Some(image) = layer.ask_signal(window) else {
            surface.discard(drawn, device);
            return Ok(());
        };
        surface.present(drawn, device);
        let ready = layer.now();
        shown.pacing.drew(now, ready, image);
        if reads_statistics {
            surface.presented(image, ready);
        }
        if let Some(trace) = &mut self.trace
            && let Err(error) = trace.presented(target.0, started, ready, image)
        {
            tell_trace_stopped("the trace stops: its file refuses its writes", &error);
            self.trace = None;
        }
        Ok(())
    }
}

/// Whether what came to a window, `happened`, asks it a frame from outside: an event of the
/// window. It runs one even while the window holds its frames, once their signal is late
/// (ADR-0187): a signal asked before a suspend may never come. Every field is named, so that a
/// field that the layer adds is weighed here.
fn asks_from_outside(happened: &WindowHappened) -> bool {
    let WindowHappened {
        configured,
        drawn,
        close_asked,
        exposed,
        reader,
        // The platform's own pace, which asks nothing.
        signal: _,
        presentations: _,
    } = happened;
    // A screen reader that goes asks nothing.
    let read = reader
        .as_ref()
        .is_some_and(|asked| asked.reads == Some(Reads::Tree) || !asked.actions.is_empty());
    *close_asked || configured.is_some() || drawn.is_some() || *exposed || read
}

/// Makes the requests of `window` that the application made, on the layer's window of `shown`:
/// whether an image must follow to apply one, as the platform says. The losses asked on purpose
/// are made on `device` and on the window's surface, where there is one: the surface's at once, the
/// device's in the next frame's draw.
fn make_requests(
    window: &mut Window,
    layer: &mut Layer<'_>,
    shown: &mut Shown,
    device: Option<&mut Device>,
) -> bool {
    let requests = window.take_requests();
    let on = shown.window;
    let mut image = false;
    if let (Some(refusals), Some(device)) = (requests.lose_device, device) {
        device.lose_at_next_draw(refusals);
        // A device is lost in a frame's draw, which must follow.
        image = true;
    }
    if requests.lose_surface
        && let Some(surface) = &mut shown.surface
    {
        surface.give_up("the application gave it up on purpose");
    }
    if requests.title {
        layer.set_title(on, window.title());
    }
    if requests.min_size {
        image |= layer.set_min_size(on, window.min_size());
    }
    if let Some(fullscreen) = requests.fullscreen {
        layer.set_fullscreen(on, fullscreen);
    }
    if let Some(maximized) = requests.maximized {
        layer.set_maximized(on, maximized);
    }
    if requests.minimize {
        layer.minimize(on);
    }
    if let Some(activation) = requests.activation {
        layer.activate(on, activation);
    }
    image
}

/// The person's input in the order that the interface takes it, each with its window: each
/// window's pointers' moves gathered, each pointer's last move held in its window's `held_moves`,
/// in the order that the pointers first moved, and given only before the event that follows them
/// on that window; held while that window's frame `awaits` its signal or its start just in time,
/// to be given before its next event or frame. An input of a window that the host no longer holds
/// is dropped.
fn gather(
    inputs: Vec<(EventTime, WindowId, uwui_windowing::Input)>,
    windows: &mut [Shown],
    awaits: impl Fn(&Shown) -> bool,
) -> Vec<(EventTime, WindowId, uwui_windowing::Input)> {
    let mut given = Vec::with_capacity(inputs.len());
    for (time, window, input) in inputs {
        let Some(shown) = windows.iter_mut().find(|shown| shown.window == window) else {
            continue;
        };
        let held = &mut shown.held_moves;
        if let uwui_windowing::Input::PointerMoved { pointer, .. } = input {
            let same = held.iter_mut().find(|(_, before)| {
                matches!(before, uwui_windowing::Input::PointerMoved { pointer: other, .. }
                    if other.id == pointer.id)
            });
            match same {
                Some(before) => *before = (time, input),
                None => held.push((time, input)),
            }
            continue;
        }
        given.extend(held.drain(..).map(|(time, input)| (time, window, input)));
        given.push((time, window, input));
    }
    for shown in windows {
        if !awaits(shown) {
            let window = shown.window;
            given.extend(
                shown
                    .held_moves
                    .drain(..)
                    .map(|(time, input)| (time, window, input)),
            );
        }
    }
    given
}

/// The interface's event for the layer's `input`; none for the input method's, which [`give`]
/// translates, and for one that the host does not know yet, which it leaves.
fn translated(input: &uwui_windowing::Input) -> Option<Input<'_>> {
    use uwui_windowing::Input as Given;
    Some(match input {
        &Given::PointerMoved { pointer, x, y } => Input::PointerMoved { pointer, x, y },
        &Given::PointerLeft { pointer } => Input::PointerLeft { pointer },
        &Given::PointerButton {
            pointer,
            button,
            state,
        } => Input::PointerButton {
            pointer,
            button,
            state,
        },
        &Given::Wheel(delta) => Input::Wheel(delta),
        Given::Key(key) => Input::Key(key),
        &Given::Modifiers(modifiers) => Input::Modifiers(modifiers),
        &Given::Focus(given) => Input::Focus(given),
        _ => return None,
    })
}

/// What the outputs served leave under way: the clipboard's reads, and the fields that take text.
#[derive(Default)]
struct Served {
    /// The reads that the layer answers later, each with uwui's name of it and the target that asked:
    /// sixteen at most, as many as the layer takes.
    waiting: Vec<(ClipboardRead, ReadId, TargetId)>,
    /// Whether the layer refused one, answered at once with no text, since the application's last
    /// step.
    refused: bool,
    /// The fields that the input method writes in.
    fields: Fields,
}

/// Serves the outputs of every window of `windows` ([`serve_outputs`]).
fn serve_windows<A: App>(
    session: &mut Session<A>,
    layer: &mut Layer<'_>,
    windows: &[Shown],
    served: &mut Served,
    now: Instant,
) {
    for shown in windows {
        let window = (shown.window, shown.target);
        if serve_outputs(&mut session.ui, layer, served, window, now) {
            session.close_requested(Asked::Window(shown.target));
        }
    }
}

/// Gives the interface one event on `target`, which the layer's `window` shows, then, if it took
/// it, serves what it asks; `now` is the time of what it serves. An edit of the input method's is
/// several events, served once whole; one of a field that the window has no more is left.
fn give<A: App>(
    session: &mut Session<A>,
    layer: &mut Layer<'_>,
    served: &mut Served,
    now: Instant,
    (window, target): (WindowId, TargetId),
    (time, input): (EventTime, uwui_windowing::Input),
) {
    use uwui_windowing::Input as Given;
    let ui = &mut session.ui;
    let mut taken = false;
    let mut event = |input: Input<'_>| {
        taken |= ui.event(Event::new(target, time, input)).taken();
    };
    match &input {
        Given::Text { start, edit } if served.fields.holds(window, *start) => {
            text_input::events(edit, &mut event);
        }
        input => {
            if let Some(input) = translated(input) {
                event(input);
            }
        }
    }
    if taken && serve_outputs(ui, layer, served, (window, target), now) {
        session.close_requested(Asked::Window(target));
    }
}

/// Reads the outputs of `target`, shown by the layer's `window`, and serves them at `now`: the
/// cursor's shape; what the window's frame asks of the platform; the clipboard's text written, then
/// its reads asked, which `served` keeps until their answers, one that the platform refuses answered
/// at once with no text; the field that takes text, told to its input method.
/// Whether the frame asked the window closed, which the caller asks the application.
#[must_use = "a close that the frame asked is asked of the application"]
fn serve_outputs(
    ui: &mut Ui,
    layer: &mut Layer<'_>,
    served: &mut Served,
    (window, target): (WindowId, TargetId),
    now: Instant,
) -> bool {
    let outputs = ui.outputs(target);
    if let Some(shape) = outputs.cursor {
        layer.set_cursor(window, shape);
    }
    let mut close = false;
    for request in outputs.window {
        match request {
            WindowRequest::Move { pointer } => layer.start_move(window, pointer),
            WindowRequest::Resize { pointer, edge } => {
                layer.start_resize(window, pointer, edge_of(edge));
            }
            WindowRequest::Menu { pointer, at } => layer.show_menu(window, pointer, at),
            WindowRequest::Minimize => layer.minimize(window),
            WindowRequest::Maximize => layer.set_maximized(window, true),
            WindowRequest::Restore => layer.set_maximized(window, false),
            // Asked of the application, as the platform's own button asks it.
            _ => close = true,
        }
    }
    if let Some(text) = outputs.clipboard_write {
        layer.write_clipboard(text);
    }
    for read in outputs.clipboard_reads {
        if let Some(asked) = layer.read_clipboard() {
            served.waiting.push((asked, read, target));
            continue;
        }
        served.refused = true;
        let input = Input::ClipboardText { read, text: None };
        let _ = ui.event(Event::new(target, EventTime::received(now), input));
    }
    let method = Method {
        state: outputs.input_method,
        changed: outputs.text_changed,
        area: outputs.input_area,
    };
    served.fields.serve(ui, layer, (window, target), method);
    close
}

/// The frame that uwui draws for a window as the platform `configured` it, untitled, `solid` or
/// not: the host gives it the window's title.
fn frame_of(configured: &Configured, solid: bool) -> WindowFrame {
    let mut frame = WindowFrame::new("");
    frame.maximized = configured.maximized;
    frame.fullscreen = configured.fullscreen;
    frame.tiled = Tiled {
        top: configured.tiled.top,
        bottom: configured.tiled.bottom,
        left: configured.tiled.left,
        right: configured.tiled.right,
    };
    frame.active = configured.active;
    frame.minimize = configured.allows.minimize;
    frame.maximize = configured.allows.maximize;
    frame.menu = configured.allows.menu;
    frame.solid = solid;
    frame.platform_frame = configured.platform_frame;
    frame
}

/// Whether the frame that uwui draws for `shown` is solid, without margins, shadow or rounded
/// corners: on an adapter that draws on the processor, the lowest tier, unless `shadow_forced`;
/// where the window's surface offers no premultiplied alpha, or has none yet. Without a device, as it
/// was last told, for the one that replaces a lost one most often answers the same; solid at first.
fn solid_frame(device: Option<&Device>, shown: &Shown, shadow_forced: bool) -> bool {
    let Some(device) = device else {
        return shown.frame.as_ref().is_none_or(|frame| frame.solid);
    };
    (device.software() && !shadow_forced)
        || !shown
            .surface
            .as_ref()
            .is_some_and(Surface::offers_translucency)
}

/// The layer's shape of uwui's `shape`, its radii rounded up to whole logical pixels.
fn layer_shape(shape: WindowShape) -> Shape {
    let margins = |margins: Margins| uwui_windowing::Margins {
        top: margins.top,
        bottom: margins.bottom,
        left: margins.left,
        right: margins.right,
    };
    Shape {
        margins: margins(shape.margins),
        reach: margins(shape.reach),
        radii: shape.radii.map(|radius| radius.max(0.0).ceil() as u32),
    }
}

/// The box of a window whose images are drawn at `drawn`, in their pixels: the `margins` of its
/// frame, in logical pixels, left out.
fn window_box(drawn: Drawn, margins: Margins) -> Rect {
    let [width, height] = drawn.pixels.map(f64::from);
    let pixels = |margin: u32| f64::from(margin) * drawn.scale;
    Rect {
        x0: pixels(margins.left),
        y0: pixels(margins.top),
        x1: width - pixels(margins.right),
        y1: height - pixels(margins.bottom),
    }
}

/// The size of a window's content as the platform `configured` it, which the application reads:
/// the window's, less the bar that uwui draws there, but while it fills the screen, without one.
fn content_size(configured: &Configured) -> [u32; 2] {
    let [width, height] = configured.size;
    if configured.host_bar && !configured.fullscreen {
        [width, height.saturating_sub(BAR_HEIGHT as u32).max(1)]
    } else {
        [width, height]
    }
}

/// The layer's region of uwui's kind of a point: the caption and the edges, which the platform acts
/// on itself where it keeps a frame of its own; the bar's buttons, named to it but the window's
/// input still; anything else the window's input alone.
fn region_of(kind: PointKind) -> Region {
    match kind {
        PointKind::Button(WindowButton::Minimize) => Region::Button(BarButton::Minimize),
        PointKind::Button(WindowButton::Maximize) => Region::Button(BarButton::Maximize),
        PointKind::Button(WindowButton::Close) => Region::Button(BarButton::Close),
        PointKind::Caption => Region::Caption,
        PointKind::Edge(edge) => Region::Edge(edge_of(edge)),
        _ => Region::Client,
    }
}

/// The layer's edge of uwui's `edge`.
fn edge_of(edge: Edge) -> uwui_windowing::Edge {
    use uwui_windowing::Edge as Layered;
    match edge {
        Edge::Top => Layered::Top,
        Edge::Bottom => Layered::Bottom,
        Edge::Left => Layered::Left,
        Edge::Right => Layered::Right,
        Edge::TopLeft => Layered::TopLeft,
        Edge::TopRight => Layered::TopRight,
        Edge::BottomLeft => Layered::BottomLeft,
        Edge::BottomRight => Layered::BottomRight,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::task::Waker;

    use slime_input::Pointer;
    use uwui::text::Fonts;
    use uwui_windowing::Input as Given;

    use super::*;

    /// What an application asks of a window in the step that opens it is asked of the system: what
    /// the opening itself does once, the rest after it.
    #[test]
    fn what_is_asked_of_a_window_as_it_opens_is_kept() {
        let settings = WindowSettings::new("a window", "org.example.Test");
        let mut windows = Windows::new(settings);
        let window = windows.get_mut(TargetId::MAIN).expect("its window");
        window.set_title("another title");
        window.set_min_size(Some([200, 100]));
        window.set_fullscreen(true);
        window.set_maximized(true);
        window.minimize();
        window.bring_to_front();
        let opening = opening_of(window);
        assert_eq!(opening.title, "another title");
        assert_eq!(opening.min_size, Some([200, 100]));
        assert!(opening.fullscreen);
        let left = window.take_requests();
        assert!(!left.title && !left.min_size && left.fullscreen.is_none());
        assert_eq!(left.maximized, Some(true));
        assert!(left.minimize && left.activation.is_some());
    }

    /// What screen readers are told lies in the window that the person sees: neither the shadow
    /// around it, which its image holds, nor a pixel of another scale.
    #[test]
    fn a_windows_box_leaves_its_frames_margins_out_at_its_scale() {
        let drawn = Drawn {
            pixels: [1260, 945],
            scale: 1.5,
        };
        let margins = Margins {
            top: 20,
            bottom: 40,
            left: 30,
            right: 30,
        };
        let shown = window_box(drawn, margins);
        assert_eq!(
            (shown.x0, shown.y0, shown.x1, shown.y1),
            (45.0, 30.0, 1215.0, 885.0)
        );
    }

    /// An application that writes down its calls and its drop.
    struct Calls(Rc<RefCell<Vec<&'static str>>>);

    impl App for Calls {
        fn start(&mut self, _: &mut Ui, _: &mut Windows) -> Result<(), Box<dyn Error>> {
            self.0.borrow_mut().push("start");
            Ok(())
        }

        fn step(&mut self, _: &mut Ui, _: &mut Windows) {}

        fn stop(&mut self, _: &mut Ui) {
            self.0.borrow_mut().push("stop");
        }
    }

    impl Drop for Calls {
        fn drop(&mut self) {
            self.0.borrow_mut().push("dropped");
        }
    }

    /// A host whose application started, without a window nor a device.
    fn started(calls: &Rc<RefCell<Vec<&'static str>>>) -> Host<Calls> {
        let look = Look {
            fonts: Fonts::new(),
            sheets: Vec::new(),
            themes: Vec::new(),
        };
        let windows = Windows::new(WindowSettings::new("a window", "org.example.Test"));
        let app = Calls(Rc::clone(calls));
        let mut session = Session::new(
            look,
            windows,
            app,
            Waker::noop().clone(),
            Instant::from_nanos(7),
        )
        .unwrap_or_else(|_| panic!("the session starts"));
        session
            .start()
            .unwrap_or_else(|_| panic!("the application starts"));
        Host {
            waiting: None,
            session: Some(Unwound::new(session)),
            #[cfg(feature = "agents")]
            agents: None,
            crashes: None,
            windows: Vec::new(),
            device: None,
            lost: None,
            devices: Replacement::default(),
            trace: None,
            failure: None,
            ended: None,
            served: Served::default(),
            shadow_forced: false,
            judge: Judge::Signal,
        }
    }

    #[test]
    fn the_sessions_end_stops_the_application_once_and_keeps_it() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut host = started(&calls);
        assert_eq!(Handler::session_ends(&mut host), 0);
        // Stopped, not dropped: the process ends at once.
        assert_eq!(*calls.borrow(), ["start", "stop"]);
        // Called again, as the run's end would: the status given, no second stop; the
        // application goes with the host.
        assert_eq!(host.end_application(Ok(()), true), 0);
        assert_eq!(*calls.borrow(), ["start", "stop"]);
        drop(host);
        assert_eq!(*calls.borrow(), ["start", "stop", "dropped"]);
    }

    #[test]
    fn the_runs_end_stops_the_application_then_drops_it() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut host = started(&calls);
        assert_eq!(host.end_application(Ok(()), true), 0);
        assert_eq!(*calls.borrow(), ["start", "stop", "dropped"]);
    }

    const FIRST: WindowId = WindowId::FIRST;

    /// A host whose windows of `windows` are open and wait for a device in place of one lost at 0 s,
    /// which the first `refusals` attempts do not give.
    fn without_its_device(windows: &[WindowId], refusals: u32) -> Host<Calls> {
        let mut host = started(&Rc::default());
        for (&window, target) in windows.iter().zip(0..) {
            let mut shown = Shown::new(window, TargetId(target), Judge::Signal);
            shown.opened = true;
            host.windows.push(shown);
        }
        host.lost = Some(Lost::refused(refusals));
        assert!(host.devices.lost(Instant::from_nanos(0)));
        host
    }

    /// The raw handles of any window: those of none, since every attempt is refused before it reads
    /// them.
    fn nowhere(_: WindowId) -> Option<Handles> {
        use raw_window_handle::{
            RawDisplayHandle, RawWindowHandle, WebDisplayHandle, WebWindowHandle,
        };
        Some((
            RawDisplayHandle::Web(WebDisplayHandle::new()),
            RawWindowHandle::Web(WebWindowHandle::new(1)),
        ))
    }

    /// A driver that never comes back: the host wakes for each attempt alone, and the run ends with
    /// the last one's error.
    #[test]
    fn a_device_that_never_comes_back_ends_the_run_with_its_error() {
        let mut host = without_its_device(&[FIRST], u32::MAX);
        let mut now = Instant::from_nanos(0);
        let mut wakes = 0;
        let ended = loop {
            if let Err(ended) = host.recover(nowhere, now) {
                break ended;
            }
            assert!(host.device.is_none() && host.windows[0].surface.is_none());
            now = host.devices.next().expect("another attempt comes");
            wakes += 1;
        };
        assert_eq!((wakes, now), (6, Instant::from_nanos(63_000_000_000)));
        assert_eq!(
            ended.to_string(),
            "no new GPU device replaces the lost one: the application has this attempt refused"
        );
    }

    /// A window closed while the device is lost is left out of the next attempt, and once the last one
    /// closed, nothing is asked for nor ends the run, however long it lasts, until another opens.
    #[test]
    fn a_window_closed_while_the_device_is_lost_asks_for_none() {
        let second = FIRST.next();
        let mut host = without_its_device(&[FIRST, second], u32::MAX);
        let asked = RefCell::new(Vec::new());
        let handles = |window| {
            asked.borrow_mut().push(window);
            nowhere(window)
        };
        let at = |second: u64| Instant::from_nanos(second * 1_000_000_000);
        host.recover(handles, at(0)).expect("it waits");
        assert_eq!(asked.take(), [FIRST, second]);
        host.closing(FIRST);
        host.recover(handles, at(1)).expect("it waits");
        assert_eq!(asked.take(), [second]);
        assert_eq!(host.devices.next(), Some(at(3)));
        // The other one closes, asked first: the layer gives its handles no more.
        host.recover(|_| None, at(2)).expect("it waits");
        assert_eq!(host.devices.next(), None, "nothing wakes the host");
        host.closing(second);
        for hour in 1..8 {
            host.recover(handles, at(hour * 3600)).expect("it goes on");
            assert_eq!(host.devices.next(), None);
        }
        // Another is asked for, which no attempt is made for before the platform sized it.
        host.windows
            .push(Shown::new(second.next(), TargetId(2), Judge::Signal));
        host.recover(handles, at(36_000)).expect("it goes on");
        assert_eq!((asked.take(), host.devices.next()), (Vec::new(), None));
        host.windows[0].opened = true;
        host.recover(handles, at(36_001)).expect("it waits");
        assert_eq!(asked.take(), [second.next()]);
        assert_eq!(host.devices.next(), Some(at(36_002)));
    }

    /// The interface is not laid out anew, without its frame's margins, for a device that comes back.
    #[test]
    fn a_frame_stays_as_it_was_while_the_device_is_lost() {
        let mut shown = Shown::new(FIRST, TargetId::MAIN, Judge::Signal);
        assert!(solid_frame(None, &shown, false), "solid before any device");
        shown.frame = Some(WindowFrame::new(""));
        assert!(!solid_frame(None, &shown, false));
    }

    fn moved(at: u64, x: f32) -> (EventTime, WindowId, Given) {
        (
            EventTime::received(Instant::from_nanos(at)),
            FIRST,
            Given::PointerMoved {
                pointer: Pointer::MOUSE,
                x,
                y: 0.0,
            },
        )
    }

    fn told(inputs: &[(EventTime, WindowId, Given)]) -> Vec<String> {
        inputs
            .iter()
            .map(|(time, _, input)| {
                format!("{} {:?}", time.at.as_nanos(), translated(input).unwrap())
            })
            .collect()
    }

    #[test]
    fn each_event_of_the_window_asks_from_outside() {
        let asking: [(&str, WindowHappened); 4] = [
            (
                "close asked",
                WindowHappened {
                    close_asked: true,
                    ..WindowHappened::default()
                },
            ),
            (
                "configured",
                WindowHappened {
                    configured: Some(uwui_windowing::Configured {
                        size: [8, 8],
                        fullscreen: false,
                        maximized: false,
                        tiled: uwui_windowing::Tiled::default(),
                        active: true,
                        host_bar: false,
                        allows: uwui_windowing::Allows::ALL,
                        platform_frame: false,
                    }),
                    ..WindowHappened::default()
                },
            ),
            (
                "drawn",
                WindowHappened {
                    drawn: Some(Drawn {
                        pixels: [8, 8],
                        scale: 1.0,
                    }),
                    ..WindowHappened::default()
                },
            ),
            (
                "exposed",
                WindowHappened {
                    exposed: true,
                    ..WindowHappened::default()
                },
            ),
        ];
        for (what, happened) in &asking {
            assert!(asks_from_outside(happened), "{what} asks from outside");
        }
        // Nothing, the signal alone and a presentation alone are no ask.
        let presented = uwui_windowing::Presentation {
            image: 1,
            shown: Some(Instant::from_nanos(4)),
            refresh: None,
        };
        let quiet: [(&str, WindowHappened); 3] = [
            ("nothing", WindowHappened::default()),
            (
                "the signal",
                WindowHappened {
                    signal: Some(Instant::from_nanos(5)),
                    ..WindowHappened::default()
                },
            ),
            (
                "a presentation",
                WindowHappened {
                    presentations: vec![presented],
                    ..WindowHappened::default()
                },
            ),
        ];
        for (what, happened) in &quiet {
            assert!(!asks_from_outside(happened), "{what} asks nothing");
        }
    }

    #[test]
    fn the_pointers_moves_are_gathered_and_the_last_held_while_a_frame_waits() {
        let left = (
            EventTime::received(Instant::from_nanos(3)),
            FIRST,
            Given::PointerLeft {
                pointer: Pointer::MOUSE,
            },
        );
        let mut windows = [Shown::new(FIRST, TargetId::MAIN, Judge::Signal)];
        // Two moves then the pointer leaving: the last move before it, the first dropped.
        let given = gather(
            vec![moved(1, 1.0), moved(2, 2.0), left],
            &mut windows,
            |_| true,
        );
        assert_eq!(
            told(&given),
            [
                "2 PointerMoved { pointer: Pointer { id: PointerId(0), device: Mouse }, x: 2.0, y: 0.0 }",
                "3 PointerLeft { pointer: Pointer { id: PointerId(0), device: Mouse } }"
            ]
        );
        // While a frame waits, the last move is held, then replaced by a later one.
        assert!(gather(vec![moved(4, 4.0)], &mut windows, |_| true).is_empty());
        assert!(gather(vec![moved(5, 5.0)], &mut windows, |_| true).is_empty());
        // Once nothing waits, the held move is given.
        let given = gather(Vec::new(), &mut windows, |_| false);
        assert_eq!(
            told(&given),
            [
                "5 PointerMoved { pointer: Pointer { id: PointerId(0), device: Mouse }, x: 5.0, y: 0.0 }"
            ]
        );
        assert!(windows[0].held_moves.is_empty());
    }

    #[test]
    fn each_pointers_last_move_is_held_apart() {
        let finger = |id, at: u64, x| {
            (
                EventTime::received(Instant::from_nanos(at)),
                FIRST,
                Given::PointerMoved {
                    pointer: Pointer::finger(slime_input::PointerId(id)),
                    x,
                    y: 0.0,
                },
            )
        };
        let mut windows = [Shown::new(FIRST, TargetId::MAIN, Judge::Signal)];
        // One frame of touch: both fingers move, then the mouse; each keeps its last move.
        let given = gather(
            vec![
                finger(1, 1, 1.0),
                finger(2, 2, 50.0),
                finger(1, 3, 2.0),
                moved(4, 9.0),
            ],
            &mut windows,
            |_| true,
        );
        assert!(given.is_empty());
        let given = gather(Vec::new(), &mut windows, |_| false);
        assert_eq!(
            told(&given),
            [
                "3 PointerMoved { pointer: Pointer { id: PointerId(1), device: Finger }, x: 2.0, y: 0.0 }",
                "2 PointerMoved { pointer: Pointer { id: PointerId(2), device: Finger }, x: 50.0, y: 0.0 }",
                "4 PointerMoved { pointer: Pointer { id: PointerId(0), device: Mouse }, x: 9.0, y: 0.0 }",
            ]
        );
    }

    /// The same pointer's moves in two windows are held apart, each window's given before its own
    /// next event, or once its frame no longer waits: a move in one never stands for the other's
    /// (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`).
    #[test]
    fn each_windows_moves_are_held_apart_and_given_by_their_own_window() {
        let second = FIRST.next();
        let mut windows = [
            Shown::new(FIRST, TargetId::MAIN, Judge::Signal),
            Shown::new(second, TargetId(1), Judge::Signal),
        ];
        let in_second = (
            EventTime::received(Instant::from_nanos(2)),
            second,
            Given::PointerMoved {
                pointer: Pointer::MOUSE,
                x: 7.0,
                y: 0.0,
            },
        );
        let pressed = (
            EventTime::received(Instant::from_nanos(4)),
            second,
            Given::PointerButton {
                pointer: Pointer::MOUSE,
                button: slime_input::MouseButton::Left,
                state: slime_input::ButtonState::Pressed,
            },
        );
        let given = gather(
            vec![moved(1, 1.0), in_second, moved(3, 3.0), pressed],
            &mut windows,
            |shown| shown.window == FIRST,
        );
        // The second window's move goes before its press; the first's stays held, its frame
        // waiting.
        assert_eq!(given.len(), 2);
        assert!(given.iter().all(|(_, window, _)| *window == second));
        assert_eq!(windows[0].held_moves.len(), 1);
        let given = gather(Vec::new(), &mut windows, |_| false);
        assert_eq!(
            told(&given),
            [
                "3 PointerMoved { pointer: Pointer { id: PointerId(0), device: Mouse }, x: 3.0, y: 0.0 }"
            ]
        );
    }

    /// uwui's shape of a window reaches the layer as it is, its radii rounded up.
    #[test]
    fn the_layer_takes_uwuis_shape_its_radii_in_whole_pixels() {
        let mut shape = WindowShape::default();
        shape.margins = Margins {
            top: 22,
            bottom: 26,
            left: 24,
            right: 24,
        };
        shape.reach = Margins {
            top: 12,
            bottom: 12,
            left: 12,
            right: 12,
        };
        shape.radii = [12.0, 11.2, 0.0, -1.0];
        let given = layer_shape(shape);
        assert_eq!(
            given.margins,
            uwui_windowing::Margins {
                top: 22,
                bottom: 26,
                left: 24,
                right: 24,
            }
        );
        assert_eq!(given.reach.bottom, 12);
        assert_eq!(given.radii, [12, 12, 0, 0]);
        assert_eq!(layer_shape(WindowShape::default()), Shape::default());
    }

    /// The platform acts on the caption and the edges itself, and is told the buttons; the
    /// interface's points and those that it lets through are the window's input.
    #[test]
    fn the_caption_the_edges_and_the_buttons_are_told_the_platform_the_rest_the_client() {
        assert_eq!(region_of(PointKind::Caption), Region::Caption);
        assert_eq!(
            region_of(PointKind::Edge(Edge::TopLeft)),
            Region::Edge(uwui_windowing::Edge::TopLeft)
        );
        for (button, told) in [
            (WindowButton::Minimize, BarButton::Minimize),
            (WindowButton::Maximize, BarButton::Maximize),
            (WindowButton::Close, BarButton::Close),
        ] {
            assert_eq!(region_of(PointKind::Button(button)), Region::Button(told));
        }
        for kind in [PointKind::Interface, PointKind::Through] {
            assert_eq!(region_of(kind), Region::Client, "{kind:?}");
        }
    }

    /// The content's size is the window's less uwui's bar, where uwui draws one and the window
    /// does not fill its display; uwui's frame follows the window's states and what the platform
    /// allows.
    #[test]
    fn the_content_lies_below_uwuis_bar_whose_frame_follows_the_window() {
        let mut configured = uwui_windowing::Configured {
            size: [720, 516],
            fullscreen: false,
            maximized: true,
            tiled: uwui_windowing::Tiled {
                left: true,
                ..uwui_windowing::Tiled::default()
            },
            active: false,
            host_bar: true,
            allows: uwui_windowing::Allows {
                minimize: false,
                maximize: true,
                menu: false,
            },
            platform_frame: false,
        };
        assert_eq!(content_size(&configured), [720, 516 - BAR_HEIGHT as u32]);
        let frame = frame_of(&configured, false);
        assert!(frame.maximized && !frame.active && frame.tiled.left && !frame.tiled.right);
        assert!(!frame.minimize && frame.maximize && !frame.menu);
        assert!(!frame.solid && !frame.platform_frame);
        assert!(frame_of(&configured, true).solid);
        configured.platform_frame = true;
        assert!(frame_of(&configured, false).platform_frame);
        configured.platform_frame = false;
        configured.fullscreen = true;
        assert_eq!(content_size(&configured), [720, 516]);
        configured.fullscreen = false;
        configured.host_bar = false;
        assert_eq!(content_size(&configured), [720, 516]);
        configured.host_bar = true;
        configured.size = [10, 20];
        assert_eq!(content_size(&configured), [10, 1], "one pixel at least");
    }
}
