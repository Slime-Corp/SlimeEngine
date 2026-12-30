//! The windowed driver: frames run from the callbacks of the platform's event loop, each time the
//! windowing system lets the window draw.

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::task::Wake;
use std::time::{Duration, Instant};

use slime_gfx::{Gpu, PresentMode, Surface};
use slime_platform::{Event, EventHandler, LoopControl, Window, WindowConfig};
use uwui::host::{TargetId, TargetSize, TargetSizeError};
use uwui::time::{EventTime, FrameShown, FrameSource};

use crate::app::{AppConfig, Frames};
use crate::context::{AppHost, ExitReason};
use crate::editing::Rules;
use crate::error::RunError;
use crate::game::Presentation;
use crate::host_clock::HostClock;

/// How many devices the run opens to replace lost ones within `RESTORE_WINDOW`: at the next loss
/// within it, it gives up, since a device lost again at once, or soon after each new one, will not
/// stay.
const MAX_RESTORES: usize = 3;
/// The time within which the run opens at most `MAX_RESTORES` devices.
const RESTORE_WINDOW: Duration = Duration::from_secs(5 * 60);
/// The longest that a frame asked for from outside the loop waits for the compositor's signal
/// (`docs/adr/0187-a-hidden-window-at-rest.md`): longer than a refresh of any display, so that a
/// window shown keeps its frames in step with it, and short enough that a request to a hidden
/// game, an agent's, is answered at once.
const SIGNAL_WAIT: Duration = Duration::from_millis(100);
/// The shortest wait before the loop asks again whether the GPU keeps up
/// (`docs/adr/0344-images-that-never-queue-up.md`).
const SHORTEST_ROOM_WAIT: Duration = Duration::from_millis(1);
/// The longest.
const LONGEST_ROOM_WAIT: Duration = Duration::from_millis(16);
/// The longest that the end of a run waits for the GPU to finish the images presented.
const EXIT_WAIT: Duration = Duration::from_secs(1);
/// The shortest time suspended that the log tells: what parts the two clocks while the machine is
/// awake is far below it.
const SUSPEND_TOLD: Duration = Duration::from_secs(1);
/// The first wait before a window's surface given up is made again; each attempt that fails
/// doubles it.
const FIRST_REMAKE_WAIT: Duration = Duration::from_secs(1);

pub(crate) fn run_windowed(
    rules: Rules<'_>,
    presentation: &mut impl Presentation,
    config: &AppConfig,
    window: &WindowConfig,
) -> Result<(), RunError> {
    assert!(
        config.max_frame_rate > 0,
        "the maximum frame rate must not be zero"
    );
    let now = Instant::now();
    let host = AppHost::new(config);
    let frames = Frames::new(config, &host);
    let ui_waker = host.sim.control().waker().task_waker();
    let mut driver = WindowedDriver {
        restore_lost_device: presentation.restores_lost_device(),
        rules,
        presentation,
        host,
        frames,
        surface: None,
        present_mode: config.present_mode,
        restores: Budget::default(),
        frame_period: Duration::from_secs(1) / config.max_frame_rate,
        last_frame: now,
        clock: HostClock::new(),
        ui_waker,
        next_frame: now,
        redraw_asked: None,
        asked_from_outside: false,
        checked_hold: false,
        behind_since: None,
        woken: false,
        resting: false,
        inputs: InputWait::default(),
        input: crate::interface::WindowInput::default(),
        occluded: false,
        remake: Remake::default(),
        holding: false,
        wanted: true,
        change_due: None,
        scale_refused: false,
        started: false,
        stop: None,
        error: None,
        panicked: false,
    };
    tracing::debug!(?config, "running with a window");
    slime_platform::run_event_loop(window, &mut driver)?;
    driver.error.map_or(Ok(()), Err)
}

struct WindowedDriver<'a, 'r, P> {
    rules: Rules<'r>,
    presentation: &'a mut P,
    host: AppHost,
    frames: Frames,
    /// The window's surface; the GPU that draws into it is in the host's context.
    surface: Option<Surface>,
    present_mode: PresentMode,
    /// Whether a lost device is replaced (`Presentation::restores_lost_device`); cleared when the run
    /// gives up replacing it.
    restore_lost_device: bool,
    /// When the run opened the devices that replaced lost ones, within `RESTORE_WINDOW`.
    restores: Budget,
    /// The interval at which frames are scheduled, from `AppConfig::max_frame_rate`.
    frame_period: Duration,
    last_frame: Instant,
    /// The host's clock, which gives the presentation's interface its times: each frame's start and
    /// each event's reception (`docs/adr/0227-the-time-that-motion-reads.md`). The loop's own
    /// pacing waits on `std::time::Instant`, as the platform's event loop does.
    clock: HostClock,
    /// The run's waker as the presentation's interface takes it (`Ui::set_waker`).
    ui_waker: std::task::Waker,
    /// When the next frame is due.
    next_frame: Instant,
    /// When the loop asked the window for a redraw that has not come: on Wayland, one that waits
    /// for the compositor's signal that the window can show a new image.
    redraw_asked: Option<Instant>,
    /// Whether something outside the loop asked for a frame since the last one ran: an event, a
    /// wake of the run's waker, which a thread, a termination signal, the tool's end and the
    /// development channel give, or a device restored. Unlike the program's own requests, these
    /// run a frame while the window holds its frames.
    asked_from_outside: bool,
    /// Whether the window, holding its frames since its last redraw, ran the one frame that checks
    /// that the image before reached the compositor (`held`).
    checked_hold: bool,
    /// Since when a frame that is due waits for the GPU, which has not finished the images before
    /// (`Surface::has_room`).
    behind_since: Option<Instant>,
    /// Whether the run's waker woke the loop since the last frame ran: a thread, the development
    /// channel or the interface waits for a frame, drawn or not.
    woken: bool,
    /// Whether the loop waits, frames running on demand, with no frame asked for: the frame that
    /// ends the wait represents the time since what asked for it, not the wait, so that what
    /// moves at real time does not jump by the frame's longest time.
    resting: bool,
    /// The inputs that wait for an image, whose intervals of input to present the trace holds.
    inputs: InputWait,
    /// What the presentation's interface is given of the window's events: the pointer's moves of
    /// a frame as one.
    input: crate::interface::WindowInput,
    /// Whether the system says that the window is covered whole (`Event::Occluded`), on X11 and
    /// macOS: it then holds its frames, as a hidden one.
    occluded: bool,
    /// The window's surface given up, and when the run makes it again.
    remake: Remake,
    /// Whether the window held its frames, for one of the reasons that `holds_frames` gives,
    /// since the last frame: the frame that ends the hold represents one period at most.
    holding: bool,
    /// Whether something asked for a frame that has not run yet, when frames run on demand.
    wanted: bool,
    /// When the presentation's interface changes on its own, which a frame then shows, when frames
    /// run on demand: a tooltip that shows, a notification that ends (`Ui::next_frame_due`); or when
    /// the presentation asked for a frame (`Context::request_frame_at`), the earlier.
    change_due: Option<Instant>,
    /// Whether the window's scale was refused for its interface, which the log says once.
    scale_refused: bool,
    /// Whether both `start` methods succeeded, which makes both `stop` methods due at the end.
    started: bool,
    /// Why the loop is ending, once it has been decided.
    stop: Option<&'static str>,
    /// Why the run failed, if it did.
    error: Option<RunError>,
    /// Whether a call of the loop panicked, after which no code of the game's runs.
    panicked: bool,
}

impl<P: Presentation> WindowedDriver<'_, '_, P> {
    /// Opens the GPU for the window, then starts the simulation and the presentation.
    fn start(&mut self, window: &Window) -> Result<(), RunError> {
        let size = window.inner_size();
        let (gpu, surface) =
            Gpu::new_for_window(window.clone(), size.width, size.height, self.present_mode)?;
        self.host.shell.set_gpu(Some(gpu), Some(surface.format()));
        self.surface = Some(surface);
        self.host
            .sim
            .start(self.rules.simulation())
            .map_err(RunError::Init)?;
        let (world, mut ctx) = self.host.world_and_context();
        self.presentation
            .start(&mut ctx, world)
            .map_err(RunError::Init)
    }

    /// Makes the frame that ends a hold of the window's frames represent one period of the schedule
    /// at most, so that game time barely moves while the window is hidden.
    fn end_hold(&mut self, now: Instant) {
        if let Some(start) = now.checked_sub(self.frame_period) {
            self.last_frame = self.last_frame.max(start);
        }
    }

    /// Ends the loop's rest, if it rested: the next frame's time starts now.
    fn end_rest(&mut self) {
        if std::mem::take(&mut self.resting) {
            self.last_frame = Instant::now();
        }
    }

    /// Whether the GPU keeps up, so that a frame draws an image (`Surface::has_room`).
    fn has_room(&self) -> bool {
        self.surface.as_ref().is_none_or(Surface::has_room)
    }

    /// How long a frame that is due at `now` waits before it asks again whether the GPU keeps up;
    /// none when it does, and the frame may start.
    fn wait_for_room(&mut self, now: Instant) -> Option<Duration> {
        if self.has_room() {
            self.behind_since = None;
            return None;
        }
        let since = *self.behind_since.get_or_insert(now);
        Some(room_wait(now.saturating_duration_since(since)))
    }

    /// Runs a frame, unless the run is stopping, or ends with this frame: the redraw that the loop
    /// asked for, one that the windowing system asked for, or one that something outside the loop
    /// asked for while the window holds its frames.
    fn frame(&mut self) {
        if self.started {
            self.restore();
        }
        self.redraw_asked = None;
        self.asked_from_outside = false;
        self.woken = false;
        if self.started {
            self.follow_surface(Instant::now());
        }
        if !self.started
            || self.stop.is_some()
            || self
                .frames
                .check_stop(&mut self.host, self.restore_lost_device)
                .is_some()
        {
            return;
        }
        let now = Instant::now();
        if std::mem::take(&mut self.holding) {
            self.end_hold(now);
        }
        // The interface shows the frame at its start: the engine reads no time of presentation
        // yet.
        let shown = self.clock.now();
        let target_size = self.target_size();
        if let Some(ui) = self.presentation.ui() {
            // The size that its roots fill, before what the frame lays out.
            if let Some(size) = target_size {
                ui.set_target_size(TargetId::MAIN, size);
            }
            // The pointer's last move first, at its own time, before the frame moves the clock.
            self.input.give_moved(ui);
            ui.set_frame_shown(
                TargetId::MAIN,
                FrameShown {
                    at: shown,
                    source: FrameSource::Started,
                },
            );
            if !ui.waker().will_wake(&self.ui_waker) {
                ui.set_waker(self.ui_waker.clone());
            }
        }
        let room = self.has_room();
        let presented = self.frames.run_one(
            &mut self.host,
            &mut self.rules,
            self.presentation,
            now - self.last_frame,
            self.surface.as_mut(),
            room,
        );
        if self.host.shell.take_lose_surface()
            && let Some(surface) = &mut self.surface
        {
            surface.lose();
        }
        // What the interface asks of the window and the clipboard, as the frame left it, whether
        // or not it drew an image, a window hidden or covered included: the pointer's shape, the
        // input method, and the reads that the frame asked, the editor's paste among them,
        // answered at once, whose paste the next frame shows.
        let ui = self.presentation.ui();
        let answered = match self.host.shell.window() {
            Some(window) => {
                let time = EventTime::received(self.clock.now());
                self.frames.shown.show(window, ui, time)
            }
            None => false,
        };
        if presented {
            self.after_present();
        }
        self.last_frame = now;
        self.next_frame = next_due(self.next_frame, now, self.frame_period);
        let ui = self.presentation.ui();
        // On the loop's clock, which the platform waits on, from the host's.
        let interface_due = ui
            .as_ref()
            .and_then(|ui| ui.next_frame_due(TargetId::MAIN))
            .map(|due| now + due.saturating_duration_since(shown));
        // The earlier of the interface's change and the time that the presentation asked for.
        self.change_due = match (interface_due, self.host.shell.take_frame_due()) {
            (Some(interface), Some(asked)) => Some(interface.min(asked)),
            (due, None) | (None, due) => due,
        };
        // What a frame could not draw, the next one does.
        self.wanted = !room
            || answered
            || ui.is_some_and(|ui| interface_asks(ui, presented))
            || self.host.sim.take_frame_request()
            || self.frames.waiting()
            || self.host.sim.control().steps_asked() > 0;
    }

    /// The size of the window's target: its images', which may be smaller than the window
    /// (`Surface::size`), at the window's scale. None while the window has no area, its target then
    /// keeping its last size, for a scale that `TargetSize` refuses, logged once, or before the
    /// window and its surface exist
    /// (`docs/adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md`).
    fn target_size(&mut self) -> Option<TargetSize> {
        let (surface, window) = (self.surface.as_ref()?, self.host.shell.window()?);
        let scale = window.scale_factor();
        match TargetSize::new(surface.size(), scale as f32) {
            Ok(size) => {
                self.scale_refused = false;
                Some(size)
            }
            Err(TargetSizeError::Empty) => None,
            // A scale refused, or a refusal that uwui gained.
            Err(error) => {
                // Once, not at every frame, until a size is taken again.
                if !std::mem::replace(&mut self.scale_refused, true) {
                    tracing::warn!(
                        scale,
                        "the window's size or scale is refused, its interface kept at the last: {error}"
                    );
                }
                None
            }
        }
    }

    /// What follows the present of an image: the interval from the oldest input that it follows,
    /// written into the trace, and the time of the first image, logged.
    fn after_present(&mut self) {
        let now = Instant::now();
        match self.inputs.presented() {
            Presented::First => tracing::info!(
                "the first image is presented, {:.1} ms after the start",
                crate::since_start().as_secs_f64() * 1e3
            ),
            Presented::After(input) => crate::trace::input_presented(input, now),
            Presented::Alone => {}
        }
    }

    /// Whether the window holds its frames whatever the compositor says: it has no area to draw
    /// into, as a minimized window on Windows; the system says that it is covered whole, on X11 and
    /// macOS; or its surface was given up, until it is made again.
    fn holds_frames(&self) -> bool {
        let empty = self.host.shell.window().is_some_and(|window| {
            let size = window.inner_size();
            size.width == 0 || size.height == 0
        });
        empty || self.occluded || self.remake.waiting()
    }

    /// Notices a surface that `slime-gfx` gave up, and makes it again once due, rather than ending
    /// the run; stops the run once the surfaces given up, and the attempts that failed, pass the
    /// budget (`Remake`).
    fn follow_surface(&mut self, now: Instant) {
        let Some(surface) = &mut self.surface else {
            return;
        };
        if surface.check().is_ok() {
            // Made again, or never given up: nothing to wake for.
            self.remake.made();
            return;
        }
        if !self.remake.waiting() {
            if !self.remake.given_up(now) {
                tracing::error!(
                    "the window's surface was given up again after {MAX_RESTORES} within {} \
                     minutes: the run stops",
                    RESTORE_WINDOW.as_secs() / 60
                );
                self.host.exit_because(ExitReason::SurfaceLost);
                return;
            }
            tracing::warn!("the window holds its frames until its surface is made again");
        }
        if !self.remake.due(now) {
            return;
        }
        match surface.make_again() {
            Ok(()) => {
                self.remake.made();
                // An input's wait would hold the surface's wait, which is not a frame's.
                self.inputs.forget();
                // Its first frame runs even if the window holds its frames, as after a new device.
                self.asked_from_outside = true;
                self.wanted = true;
            }
            Err(error) => {
                tracing::warn!(%error, "the window's surface cannot be made again yet");
                if !self.remake.failed(now) {
                    tracing::error!("the run stops: the window's surface cannot be made again");
                    self.host.exit_because(ExitReason::SurfaceLost);
                }
            }
        }
    }

    /// What the loop does while the window holds its frames: a redraw asked for that has not come,
    /// as on Wayland until the compositor signals that the window can show a new image, which a
    /// hidden window may never get; or no area to draw into. The loop wakes on no schedule of its
    /// own meanwhile. What asks from outside runs a frame, once the compositor's signal is late
    /// (`held_due`); and so does each frame that the development channel still waits for.
    ///
    /// The first time a redraw waits that long, one frame runs too, whatever asks: an image
    /// presented to a device lost before the run knew it never reached the compositor, whose
    /// signal would then never come. That frame finds the loss, and the device restored draws.
    fn held(&mut self, now: Instant) -> LoopControl {
        let unchecked = self.redraw_asked.is_some() && !self.checked_hold;
        let Some(due) = held_due(
            self.asked_from_outside || self.frames.waiting() || unchecked,
            self.redraw_asked.unwrap_or(self.last_frame),
            self.next_frame,
        ) else {
            return LoopControl::Wait;
        };
        if now < due {
            return LoopControl::WaitUntil(due);
        }
        let pending = self.redraw_asked.is_some();
        self.checked_hold |= pending;
        self.end_hold(now);
        self.frame();
        // The redraw asked for still waits for the compositor's signal, from now on.
        if pending {
            self.redraw_asked = Some(Instant::now());
        }
        // The loop looks again at once, as after a redraw: the frame may have asked it to stop.
        LoopControl::WaitUntil(Instant::now())
    }

    /// When the loop wakes next, a surface given up apart: once the frame asked for is due, or
    /// when something asks while the window holds its frames; never while frames run on demand and
    /// nothing asks for one.
    fn next_wake(&mut self) -> LoopControl {
        let now = Instant::now();
        let woken = self.host.sim.take_wake();
        self.asked_from_outside |= woken;
        self.woken |= woken;
        if self.host.shell.on_demand() {
            self.wanted |= woken
                | self.host.sim.take_frame_request()
                | self.change_due.is_some_and(|due| due <= now);
            if !self.wanted {
                // An event, a wake, a signal, the tool's end or the interface's change runs this
                // again.
                self.resting = true;
                return self
                    .change_due
                    .map_or(LoopControl::Wait, LoopControl::WaitUntil);
            }
        }
        let holds = self.holds_frames();
        self.holding |= holds;
        if self.redraw_asked.is_none() && !holds {
            if now < self.next_frame {
                return LoopControl::WaitUntil(self.next_frame);
            }
            // Events and a stop wake the loop meanwhile.
            if let Some(wait) = self.wait_for_room(now) {
                // What waits for a frame, as a tool's request to stop the game, gets one that
                // draws nothing, at the pace of a window that holds its frames.
                if (self.woken || self.frames.waiting()) && now >= self.last_frame + SIGNAL_WAIT {
                    self.frame();
                    // The loop looks again at once: the frame may have asked it to stop.
                    return LoopControl::WaitUntil(Instant::now());
                }
                return LoopControl::WaitUntil(now + wait);
            }
            // The frame runs when the redraw arrives, which wakes the loop. Nothing else needs a
            // deadline: a termination signal, the tool's end and the development channel wake it.
            if let Some(window) = self.host.shell.window() {
                window.request_redraw();
                self.redraw_asked = Some(now);
            }
        }
        self.held(now)
    }

    /// When the GPU device is lost and the presentation goes on with a new one, lets the presentation drop its
    /// objects of the lost device (`Presentation::gpu_lost`), releases the run's own, opens a new
    /// device for the window and lets the presentation create its objects again
    /// (`Presentation::gpu_restored`), between frames. Does nothing when the run is stopping
    /// anyway, or while the window's surface is given up. Gives up, leaving the loss to stop the
    /// run, once `MAX_RESTORES` devices were opened within `RESTORE_WINDOW`; and when no device
    /// opens, stops the run with that error.
    fn restore(&mut self) {
        if !self.restore_lost_device
            || self.stop.is_some()
            || self.host.sim.control().exit_requested()
        {
            return;
        }
        let Some(Err(loss)) = self.host.shell.gpu().map(Gpu::check) else {
            return;
        };
        if !self
            .surface
            .as_ref()
            .is_some_and(|surface| surface.check().is_ok())
        {
            return;
        }
        let now = Instant::now();
        if !self.restores.left(now) {
            tracing::error!(
                %loss,
                "the GPU device was lost again after {MAX_RESTORES} new ones within {} minutes: \
                 no new one replaces it",
                RESTORE_WINDOW.as_secs() / 60
            );
            self.restore_lost_device = false;
            return;
        }
        // Nothing may hold the lost device when the new one opens: Direct3D 12 would not open it on
        // the same adapter (ADR-0075). The application drops its objects, then the run its own.
        self.presentation.gpu_lost(&mut self.host.context());
        self.frames.drop_gpu();
        let lost = self
            .host
            .shell
            .take_gpu()
            .expect("the device that was found lost");
        let surface = self.surface.take().expect("checked above");
        match surface.restore(lost) {
            Ok((gpu, surface)) => {
                self.restores.spend(now);
                // An input's wait would hold the new device's opening, which is not a frame's.
                self.inputs.forget();
                // The new device's first frame runs even if the window holds its frames: a frame
                // that the lost device presented may never have reached the compositor, whose
                // signal would then never come.
                self.asked_from_outside = true;
                self.wanted = true;
                tracing::warn!(%loss, "the GPU device was lost; a new one replaces it");
                let host = &mut self.host;
                host.shell.set_gpu(Some(gpu), Some(surface.format()));
                self.surface = Some(surface);
                // A loss of the new device that it returns is handled as any other
                // (`Context::exit_with_error`).
                let (world, mut ctx) = host.world_and_context();
                if let Err(error) = self.presentation.gpu_restored(&mut ctx, world) {
                    ctx.exit_with_error(error);
                }
            }
            Err(error) => {
                // The run has neither device nor surface left: it stops, with this error.
                tracing::error!(%error, "no new GPU device replaces the lost one");
                self.error.get_or_insert(RunError::Gfx(error));
                self.restore_lost_device = false;
                self.host.exit_because(ExitReason::DeviceLost);
            }
        }
    }
}

impl<P: Presentation> EventHandler for WindowedDriver<'_, '_, P> {
    fn window_created(&mut self, window: &Window) {
        self.guarded((), |driver| driver.created(window));
    }

    fn event(&mut self, event: Event) {
        self.guarded((), |driver| driver.handle(event));
    }

    fn redraw_requested(&mut self) {
        self.guarded((), Self::redraw);
    }

    fn about_to_wait(&mut self) -> LoopControl {
        self.guarded(LoopControl::Exit, Self::before_wait)
    }

    fn exiting(&mut self) {
        self.guarded((), Self::stop_both);
        // Released after a panic too: the guard lets them go, and catches what their drops raise.
        self.panicked = false;
        self.guarded((), Self::release);
    }
}

impl<P: Presentation> WindowedDriver<'_, '_, P> {
    /// What `call` returns, `otherwise` once the run panicked, in `call` or before: a panic is
    /// caught here, before it reaches the platform's loop, and ends the run without `stop`, nor any
    /// other call of the game's, so that the state that panicked is never handed back to be kept
    /// (ADR-0298). Nothing that `call` held is used after one but to drop it.
    fn guarded<R>(&mut self, otherwise: R, call: impl FnOnce(&mut Self) -> R) -> R {
        if self.panicked {
            return otherwise;
        }
        match panic::catch_unwind(AssertUnwindSafe(|| call(self))) {
            Ok(returned) => returned,
            Err(payload) => {
                self.panicked = true;
                // The first panic is the run's error: one in the release that follows it is not.
                if !matches!(self.error, Some(RunError::Panicked(_))) {
                    self.error = Some(RunError::panicked(&*payload));
                }
                otherwise
            }
        }
    }

    fn created(&mut self, window: &Window) {
        self.host.shell.set_window(Some(window.clone()));
        self.host
            .sim
            .set_window_waker(Arc::new(WindowWaker(window.waker())).into());
        match self.start(window) {
            Ok(()) => {
                self.started = true;
                let now = Instant::now();
                self.last_frame = now;
                self.next_frame = now;
            }
            Err(error) => {
                self.error = Some(error);
                self.stop = Some("the run failed to start");
            }
        }
    }

    fn handle(&mut self, event: Event) {
        if !self.started {
            return;
        }
        if is_input(&event) {
            self.inputs.arrived(Instant::now());
        }
        self.end_rest();
        // Its place in the frame to come, which represents the time since the last one.
        let came = self.last_frame.elapsed();
        tracing::trace!(event = ?Logged(&event), "platform event");
        // Whatever the window tells may change what it shows.
        self.wanted = true;
        self.asked_from_outside = true;
        if let (Event::Resized(size), Some(surface)) = (&event, &mut self.surface) {
            surface.resize(size.width, size.height);
        }
        if let Event::Occluded(occluded) = event {
            self.occluded = occluded;
        }
        // What may change the surface makes a surface given up again at once.
        if matches!(
            event,
            Event::Resized(_)
                | Event::ScaleFactorChanged { .. }
                | Event::Focused(true)
                | Event::Occluded(false)
        ) {
            self.remake.soon(Instant::now());
        }
        // What a screen reader asks reaches the interface alone.
        #[cfg(feature = "accessibility")]
        if let Event::Accessibility(asked) = &event {
            if let Some(window) = self.host.shell.window() {
                let now = self.clock.now();
                self.frames
                    .screen_readers
                    .asked(window, self.presentation.ui(), asked, now);
            }
            return;
        }
        // The interface first; what it takes, neither the presentation nor the game sees. Its
        // time stamped as it came, since winit gives none, so that what it starts, a pointer's
        // rest, starts then, not when the last frame ran, which waiting may have left long ago.
        let time = EventTime::received(self.clock.now());
        let taken_by_interface = match self.presentation.ui() {
            Some(ui) => {
                let taken = self.input.give(ui, &event, time);
                // What the event asked of the window and the clipboard, at once: a paste lands
                // in the step of its key.
                if taken && let Some(window) = self.host.shell.window() {
                    self.frames.shown.show(window, Some(ui), time);
                }
                taken
            }
            None => false,
        };
        let taken =
            taken_by_interface || self.presentation.on_event(&mut self.host.context(), &event);
        let AppHost { sim, hands, .. } = &mut self.host;
        hands.follow(sim.input_mut(), &event, taken, came);
        if event == Event::CloseRequested {
            self.host.exit_because(ExitReason::WindowClosed);
        }
    }

    fn redraw(&mut self) {
        self.end_rest();
        // The compositor's signal came.
        self.checked_hold = false;
        let now = Instant::now();
        self.remake.soon(now);
        if self
            .redraw_asked
            .is_some_and(|asked| now - asked >= SIGNAL_WAIT)
        {
            self.end_hold(now);
        }
        // Another redraw than the loop's own, which it asks for once the GPU keeps up.
        if self.started
            && let Some(wait) = self.wait_for_room(now)
        {
            self.redraw_asked = None;
            self.wanted = true;
            // While the person resizes the window on Windows, only another redraw runs a frame
            // (`EventHandler::redraw_requested`).
            if cfg!(windows)
                && let Some(window) = self.host.shell.window()
            {
                std::thread::sleep(wait);
                window.request_redraw();
            }
            return;
        }
        self.frame();
    }

    /// What the loop does once it delivered every pending event: the periodic work, and when it
    /// wakes next, or that it ends.
    fn before_wait(&mut self) -> LoopControl {
        // The loop left a wait: whether the machine slept meanwhile. The host's clock counted it,
        // so that what the interface waits for is due on time; the loop's waits end late by the
        // sleep's length, on a clock that stops during a suspend on Linux and as relative waits
        // that do not count one on Windows.
        let suspended = self.clock.take_suspended();
        if suspended >= SUSPEND_TOLD {
            tracing::info!(?suspended, "the system was suspended");
        }
        self.end_rest();
        if self.started {
            self.restore();
            self.follow_surface(Instant::now());
        }
        if self.stop.is_none() {
            self.stop = self
                .frames
                .check_stop(&mut self.host, self.restore_lost_device);
        }
        if self.stop.is_some() {
            return LoopControl::Exit;
        }
        // A surface given up wakes the loop to be made again.
        let control = self.next_wake();
        sooner(control, self.remake.next)
    }

    /// Stops the presentation and the simulation if both started, and takes the run's error.
    fn stop_both(&mut self) {
        if self.started {
            let reason = self.stop.unwrap_or("the event loop ended");
            tracing::info!(frames = self.frames.count(), "stopping: {reason}");
            self.frames.stop(&mut *self.presentation);
            self.presentation.stop(&mut self.host.context());
            self.host.sim.stop(self.rules.simulation());
        }
        // The game's error comes first, before the error of a restore that failed; not before the
        // error of a `start`, which `run` returns rather than any later one.
        if let Some(error) = self.host.sim.take_error()
            && !matches!(self.error, Some(RunError::Init(_)))
        {
            self.error = Some(RunError::App(error));
        }
        if let Some(Err(error)) = self.host.shell.gpu().map(Gpu::check) {
            self.error.get_or_insert(RunError::Gfx(error));
        }
        // A surface given up is the run's error only when it stopped the run: one that waits to be
        // made again as the run stops for another reason is not.
        if self.host.exit_reason() == Some(ExitReason::SurfaceLost)
            && let Some(Err(error)) = self.surface.as_ref().map(Surface::check)
        {
            self.error.get_or_insert(RunError::Gfx(error));
        }
    }

    /// Releases the surface, the GPU and the window while the connection to the windowing system
    /// is still open: the surface keeps the window alive. A GPU far behind is not waited for.
    fn release(&mut self) {
        self.frames.drop_gpu();
        if let (Some(surface), Some(gpu)) = (self.surface.take(), self.host.shell.take_gpu()) {
            surface.close(gpu, EXIT_WAIT);
        }
        self.host.shell.set_gpu(None, None);
        self.host.shell.set_window(None);
    }
}

/// The window's event loop, which the run's waker wakes too.
struct WindowWaker(slime_platform::Waker);

impl Wake for WindowWaker {
    fn wake(self: Arc<Self>) {
        self.0.wake();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.wake();
    }
}

/// The oldest input that no image presented since has followed: the start of its interval of input
/// to present (`docs/adr/0189-first-measures-of-time.md`).
#[derive(Default)]
struct InputWait {
    /// When that input arrived.
    since: Option<Instant>,
    /// Whether the run presented an image yet.
    first_image_presented: bool,
}

/// What an image presented ends.
#[derive(Debug, PartialEq)]
enum Presented {
    /// The run's first image: an input before it waited for the run's start, not for a frame, and
    /// is forgotten.
    First,
    /// The wait of the input that arrived then.
    After(Instant),
    /// No input's wait.
    Alone,
}

impl InputWait {
    /// An input arrived at `now`: it starts a wait, unless an older one waits already.
    fn arrived(&mut self, now: Instant) {
        self.since.get_or_insert(now);
    }

    /// An image was presented: ends the wait.
    fn presented(&mut self) -> Presented {
        let since = self.since.take();
        if !std::mem::replace(&mut self.first_image_presented, true) {
            return Presented::First;
        }
        since.map_or(Presented::Alone, Presented::After)
    }

    /// Forgets the input that waits, whose wait would hold more than frames.
    fn forget(&mut self) {
        self.since = None;
    }
}

/// Whether `event` is a person's input, whose interval to the image after it the trace holds: a
/// key, a button, the pointer, the wheel or the input method; not what the window tells of itself.
fn is_input(event: &Event) -> bool {
    matches!(
        event,
        Event::Key(_)
            | Event::MouseButton { .. }
            | Event::CursorMoved { .. }
            | Event::RawMotion { .. }
            | Event::MouseWheel(_)
            | Event::Ime(_)
    )
}

/// A platform's event as the log writes it: without the text that a key or an input method types,
/// nor the value that a screen reader sets, for a field may hold a secret, which the log would give
/// to whoever reads it, agents among them
/// (`docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md`).
/// A key that types text, Space among them, is written as a character, its press and its release,
/// and one that types nothing, or a control character, by its name, as `Enter`.
struct Logged<'a>(&'a Event);

impl std::fmt::Debug for Logged<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use slime_platform::{Ime, Key, NamedKey};
        match self.0 {
            Event::Key(key) => {
                let mut written = f.debug_struct("Key");
                match &key.logical {
                    // Space is the one named key that types a character of its own.
                    Key::Named(named) if *named != NamedKey::Space => {
                        written.field("logical", named)
                    }
                    _ => written.field("logical", &format_args!("a character")),
                };
                written
                    .field("state", &key.state)
                    .field("repeat", &key.repeat)
                    .finish()
            }
            Event::Ime(Ime::Preedit { .. }) => f.write_str("Ime(Preedit)"),
            Event::Ime(Ime::Commit(_)) => f.write_str("Ime(Commit)"),
            #[cfg(feature = "accessibility")]
            Event::Accessibility(slime_platform::Accessibility::Action(request)) => f
                .debug_struct("Accessibility")
                .field("action", &request.action)
                .finish_non_exhaustive(),
            event => event.fmt(f),
        }
    }
}

/// How many losses of one kind the run recovers from within `RESTORE_WINDOW`: the devices that it
/// replaced, or the surfaces given up and the attempts to make one again that failed. The one that
/// would pass `MAX_RESTORES` stops the run.
#[derive(Debug, Default)]
struct Budget {
    /// When each was spent, within `RESTORE_WINDOW`.
    spent: Vec<Instant>,
}

impl Budget {
    /// Whether one more may be spent at `now`.
    fn left(&mut self, now: Instant) -> bool {
        self.spent
            .retain(|&spent| now.duration_since(spent) < RESTORE_WINDOW);
        self.spent.len() < MAX_RESTORES
    }

    /// Spends one at `now`.
    fn spend(&mut self, now: Instant) {
        self.spent.push(now);
    }
}

/// What the run does about a window's surface that `slime-gfx` gave up
/// (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`):
/// it makes it again after `FIRST_REMAKE_WAIT`, or at once at an event that may change it, the
/// window resized or shown again; after an attempt that failed, only after a wait that doubles,
/// never at every frame. Each surface given up and each attempt that failed spends the budget
/// that a device's restores spend, apart from them.
#[derive(Debug, Default)]
struct Remake {
    /// The surfaces given up and the attempts that failed.
    budget: Budget,
    /// When the surface given up is made again next; none while the surface shows images.
    next: Option<Instant>,
    /// The wait after the last attempt.
    wait: Duration,
    /// Whether an attempt failed since the surface was given up: events no longer hasten the next.
    failed: bool,
}

impl Remake {
    /// Spends the budget at `now`: whether the run goes on.
    fn spend(&mut self, now: Instant) -> bool {
        let left = self.budget.left(now);
        self.budget.spend(now);
        left
    }

    /// The surface was found given up at `now`: whether the run goes on. The first attempt to make
    /// it again comes `FIRST_REMAKE_WAIT` later.
    fn given_up(&mut self, now: Instant) -> bool {
        self.wait = FIRST_REMAKE_WAIT;
        self.next = Some(now + self.wait);
        self.failed = false;
        self.spend(now)
    }

    /// An attempt at `now` failed: whether the run goes on. The next waits twice as long.
    fn failed(&mut self, now: Instant) -> bool {
        self.wait *= 2;
        self.next = Some(now + self.wait);
        self.failed = true;
        self.spend(now)
    }

    /// The surface shows images again.
    fn made(&mut self) {
        self.next = None;
    }

    /// An event at `now` that may change the surface: the next attempt comes at once, unless one
    /// failed since the surface was given up.
    fn soon(&mut self, now: Instant) {
        if let Some(next) = &mut self.next
            && !self.failed
        {
            *next = (*next).min(now);
        }
    }

    /// Whether the surface is given up, and waits to be made again.
    fn waiting(&self) -> bool {
        self.next.is_some()
    }

    /// Whether an attempt is due at `now`.
    fn due(&self, now: Instant) -> bool {
        self.next.is_some_and(|next| next <= now)
    }
}

/// `control`, woken at `at` at the latest, unless it ends the loop.
fn sooner(control: LoopControl, at: Option<Instant>) -> LoopControl {
    match (control, at) {
        (LoopControl::Exit, _) | (_, None) => control,
        (LoopControl::Wait, Some(at)) => LoopControl::WaitUntil(at),
        (LoopControl::WaitUntil(due), Some(at)) => LoopControl::WaitUntil(due.min(at)),
    }
}

/// When the frame after one that was due at `due` and started at `started` is due.
///
/// Frames stay on a regular schedule, so that a frame starting a little late does not lower the
/// average rate. The schedule restarts from the frame that just started in two cases: after
/// falling a whole period behind, since catching up would run frames back to back; and after a
/// frame that ran before it was due, because the windowing system asked for it (during a resize)
/// or the application did. Counting such a frame as the scheduled one would push the schedule one
/// period further away at each of them, and the loop would then sleep until the schedule caught
/// up, without running frames or noticing signals.
pub(crate) fn next_due(due: Instant, started: Instant, period: Duration) -> Instant {
    let next = due + period;
    if started < due || next <= started {
        started + period
    } else {
        next
    }
}

/// Whether the interface asks for the next frame after one that `presented` an image or not. What
/// it holds to draw waits for a frame that draws an image: a window that gave none, covered or
/// without an image ready, may not have run the interface's frame at all, as a game's overlay runs
/// it only into an image, and would otherwise ask again at every frame until the window shows. A
/// transition asks either way, as it always did
/// (`docs/adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md`).
fn interface_asks(ui: &uwui::tree::Ui, presented: bool) -> bool {
    if presented {
        ui.needs_frame(TargetId::MAIN)
    } else {
        ui.animating(TargetId::MAIN)
    }
}

/// How long a frame that has waited for the GPU for `waited` waits before it asks again: a
/// sixteenth of it, within bounds. The GPU still has an image to draw behind the one that it
/// finishes, so a wake that much late leaves it none the less busy, and a long wait wakes the loop
/// seldom.
fn room_wait(waited: Duration) -> Duration {
    (waited / 16).clamp(SHORTEST_ROOM_WAIT, LONGEST_ROOM_WAIT)
}

/// When a frame runs while the window holds its frames, if something asks for one: once it is due
/// (`next_frame`), and `SIGNAL_WAIT` after `since`, when the loop asked for the redraw that waits
/// for the compositor's signal, or when the last frame ran for a window without area; `None` while
/// nothing asks.
fn held_due(asked: bool, since: Instant, next_frame: Instant) -> Option<Instant> {
    asked.then(|| next_frame.max(since + SIGNAL_WAIT))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PERIOD: Duration = Duration::from_millis(16);

    #[test]
    fn the_oldest_input_waits_until_an_image_is_presented() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut inputs = InputWait::default();
        // Before the first image, an input waits for the run's start: it is forgotten.
        inputs.arrived(at(0));
        assert_eq!(inputs.presented(), Presented::First);
        assert_eq!(inputs.presented(), Presented::Alone);
        // Of several inputs before an image, the oldest's wait.
        inputs.arrived(at(10));
        inputs.arrived(at(12));
        assert_eq!(inputs.presented(), Presented::After(at(10)));
        assert_eq!(inputs.presented(), Presented::Alone);
        // A wait forgotten, as over a new device's opening, ends with no interval.
        inputs.arrived(at(20));
        inputs.forget();
        assert_eq!(inputs.presented(), Presented::Alone);
    }

    /// A frame that waits for the GPU asks again within a sixteenth of what it waited, at least each
    /// millisecond at first, never more than 16 ms late.
    #[test]
    fn a_frame_that_waits_for_the_gpu_asks_again_less_and_less_often() {
        let millis = Duration::from_millis;
        assert_eq!(room_wait(Duration::ZERO), millis(1));
        assert_eq!(room_wait(millis(16)), millis(1));
        assert_eq!(room_wait(millis(80)), millis(5));
        assert_eq!(room_wait(millis(2000)), millis(16));
    }

    #[test]
    fn the_log_writes_no_text_that_a_key_or_an_input_method_types() {
        use slime_platform::{ButtonState, Ime, Key, KeyCode, KeyEvent, NamedKey};
        let key = |logical: Key, text: Option<&str>| {
            Event::Key(KeyEvent {
                physical: KeyCode::KeyS,
                logical,
                text: text.map(str::to_owned),
                state: ButtonState::Pressed,
                repeat: false,
            })
        };
        let written = |event: &Event| format!("{:?}", Logged(event));
        let typed = written(&key(Key::Character("ж".to_owned()), Some("ж")));
        assert!(!typed.contains('ж'), "{typed}");
        assert!(!typed.contains("KeyS"), "where it was typed: {typed}");
        for text in [Some(" "), None] {
            let space = written(&key(Key::Named(NamedKey::Space), text));
            assert!(
                !space.contains("Space"),
                "where a secret's words end: {space}"
            );
        }
        let enter = written(&key(Key::Named(NamedKey::Enter), Some("\r")));
        assert!(enter.contains("Enter"), "{enter}");
        assert!(!enter.contains("\\r"), "{enter}");
        for ime in [
            Ime::Preedit {
                text: "secret".to_owned(),
                cursor: None,
            },
            Ime::Commit("secret".to_owned()),
        ] {
            let ime = written(&Event::Ime(ime));
            assert!(!ime.contains("secret"), "{ime}");
        }
        assert_eq!(written(&Event::CursorLeft), "CursorLeft");
    }

    #[test]
    fn a_persons_input_is_an_input_and_the_windows_own_events_are_not() {
        use slime_platform::{ButtonState, MouseButton, PhysicalSize, ScrollDelta};
        let inputs = [
            Event::CursorMoved { x: 1.0, y: 2.0 },
            Event::RawMotion { delta: [1.0, 0.0] },
            Event::MouseButton {
                button: MouseButton::Left,
                state: ButtonState::Pressed,
            },
            Event::MouseWheel(ScrollDelta::Lines { x: 0.0, y: 1.0 }),
        ];
        for event in &inputs {
            assert!(is_input(event), "{event:?}");
        }
        let own = [
            Event::CloseRequested,
            Event::Resized(PhysicalSize {
                width: 1,
                height: 1,
            }),
            Event::Focused(true),
            Event::CursorEntered,
            Event::CursorLeft,
        ];
        for event in &own {
            assert!(!is_input(event), "{event:?}");
        }
    }

    #[test]
    fn an_interface_asks_for_a_frame_to_draw_its_changes_only_after_one_that_drew_an_image() {
        use uwui::tree::{Element, RootSettings, Ui};
        let mut ui = Ui::new(uwui::text::Fonts::new());
        let size = TargetSize::new([200, 100], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
        ui.frame(TargetId::MAIN);
        // A change that no frame drew: a window that showed no image, covered, leaves it until
        // it shows again, rather than asking at every frame.
        ui.build(root, 1, |children| {
            children.add("waiting", Element::progress(None), |_| {});
        });
        assert!(interface_asks(&ui, true));
        assert!(!interface_asks(&ui, false));
        // A waiting bar drawn moves on its own, and asks either way.
        ui.frame(TargetId::MAIN);
        assert!(interface_asks(&ui, true));
        assert!(interface_asks(&ui, false));
    }

    #[test]
    fn a_surface_given_up_is_made_again_after_a_wait_that_an_event_hastens() {
        let start = Instant::now();
        let mut remake = Remake::default();
        assert!(!remake.waiting());
        assert!(remake.given_up(start));
        assert!(remake.waiting());
        assert!(!remake.due(start));
        assert!(remake.due(start + FIRST_REMAKE_WAIT));
        // An event that may change the surface makes the attempt due at once.
        let soon = start + Duration::from_millis(10);
        remake.soon(soon);
        assert!(remake.due(soon));
        remake.made();
        assert!(!remake.waiting());
        // Nothing to hasten once it shows images.
        remake.soon(soon);
        assert!(!remake.waiting());
    }

    #[test]
    fn after_an_attempt_that_failed_the_wait_doubles_and_no_event_hastens_it() {
        let start = Instant::now();
        let mut remake = Remake::default();
        assert!(remake.given_up(start));
        let first = start + FIRST_REMAKE_WAIT;
        assert!(remake.failed(first));
        assert_eq!(remake.next, Some(first + FIRST_REMAKE_WAIT * 2));
        // A burst of redraws or resizes spends no attempt meanwhile.
        remake.soon(first);
        assert!(!remake.due(first));
        let second = first + FIRST_REMAKE_WAIT * 2;
        assert!(remake.failed(second));
        assert_eq!(remake.next, Some(second + FIRST_REMAKE_WAIT * 4));
        // Given up again after it was made again, events hasten it again.
        remake.made();
        assert!(!remake.given_up(second), "the fourth spent stops the run");
        remake.soon(second);
        assert!(remake.due(second));
    }

    #[test]
    fn the_fourth_surface_given_up_within_five_minutes_stops_the_run() {
        let start = Instant::now();
        let mut remake = Remake::default();
        for loss in 0..3 {
            assert!(remake.given_up(start + Duration::from_secs(loss)), "{loss}");
            remake.made();
        }
        assert!(!remake.given_up(start + Duration::from_secs(3)));
        // Losses older than five minutes no longer count; a failed attempt counts as one.
        let later = start + RESTORE_WINDOW + Duration::from_secs(2);
        let mut remake = Remake::default();
        assert!(remake.given_up(start));
        assert!(remake.failed(start + Duration::from_secs(1)));
        assert!(remake.given_up(later));
        assert!(remake.failed(later));
        assert!(remake.failed(later));
        assert!(!remake.failed(later));
    }

    #[test]
    fn the_loop_wakes_to_make_the_surface_again() {
        let now = Instant::now();
        let soon = now + Duration::from_millis(5);
        let late = now + Duration::from_secs(1);
        assert_eq!(sooner(LoopControl::Wait, None), LoopControl::Wait);
        assert_eq!(
            sooner(LoopControl::Wait, Some(soon)),
            LoopControl::WaitUntil(soon)
        );
        assert_eq!(
            sooner(LoopControl::WaitUntil(late), Some(soon)),
            LoopControl::WaitUntil(soon)
        );
        assert_eq!(
            sooner(LoopControl::WaitUntil(soon), Some(late)),
            LoopControl::WaitUntil(soon)
        );
        assert_eq!(sooner(LoopControl::Exit, Some(soon)), LoopControl::Exit);
    }

    #[test]
    fn a_window_that_holds_its_frames_runs_one_only_when_something_asks() {
        let now = Instant::now();
        assert_eq!(held_due(false, now, now), None);
    }

    #[test]
    fn a_frame_asked_while_held_waits_signal_wait_and_until_it_is_due() {
        let since = Instant::now();
        let next_frame = since + PERIOD;
        assert_eq!(held_due(true, since, next_frame), Some(since + SIGNAL_WAIT));
        let late = since + SIGNAL_WAIT * 2;
        assert_eq!(held_due(true, since, late), Some(late));
    }

    #[test]
    fn a_frame_on_time_schedules_the_next_one_period_later() {
        let due = Instant::now();
        assert_eq!(next_due(due, due, PERIOD), due + PERIOD);
    }

    #[test]
    fn a_slightly_late_frame_keeps_the_schedule() {
        let due = Instant::now();
        let started = due + Duration::from_millis(5);
        assert_eq!(next_due(due, started, PERIOD), due + PERIOD);
    }

    #[test]
    fn a_frame_that_ran_before_it_was_due_restarts_the_schedule() {
        let started = Instant::now();
        let due = started + Duration::from_millis(10);
        assert_eq!(next_due(due, started, PERIOD), started + PERIOD);
    }

    #[test]
    fn a_frame_late_by_a_period_or_more_restarts_the_schedule() {
        let due = Instant::now();
        for late in [PERIOD, PERIOD * 3 + Duration::from_millis(2)] {
            let started = due + late;
            assert_eq!(next_due(due, started, PERIOD), started + PERIOD);
        }
    }
}
