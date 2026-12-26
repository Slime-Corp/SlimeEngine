//! uwui's platform layer on macOS, on AppKit through the `objc2` crates
//! (`docs/adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md`).
//!
//! - *The run* ([`Run`]): the layer's wait is AppKit's own run, `NSApplication`'s, for the whole
//!   run: AppKit holds the thread, in loops of its own too while the person resizes a window. The
//!   host is turned from within, through the core's [`Turn`], by an observer of the main run loop
//!   as it is about to wait (`run_loop`), where something came or the deadline passed; and at once
//!   by a window's new size. A turn never nests: what comes during one waits for the next.
//! - *What the host asks of AppKit* that may call the layer back, or run a loop of its own, a window
//!   shown, brought to the front, zoomed, minimized or given the whole display, is done once its
//!   turn is off the stack; a window let go of closes once no loop of AppKit's own runs on it
//!   either, the person, who may drag it, let go of the mouse's button, and its change to full
//!   screen or back ended.
//! - *The windows* (`window`): a window of AppKit's with its own title bar, whose view the host
//!   draws into through a Metal layer; its size drawn within its change; its frames' signal, the
//!   display's link, paused while no image waits for it; the mouse; its closing told to the host
//!   rather than done.
//! - *The application* (`application`): in the Dock, unless its bundle says otherwise, and asking for
//!   the front once launched, which macOS may refuse; its menu bar (`menu`); its icon in the Dock
//!   clicked while it has no window told to the host; its Quit told to the host as a termination
//!   is; the session's end, a restart, a shutdown or a log-off, never refused: the host's last
//!   call, [`Turn::session_ends`], then the process's end. AppKit is refused the state that it would keep of
//!   the windows, which none restores and whose writes wake a program at rest, by a setting that
//!   Apple does not document and that WebKit uses too: ignored one day, it costs those wakes alone.
//! - *A panic* in a call of AppKit's is held, the run ended, and the panic resumed once AppKit's run
//!   returned: it never unwinds through AppKit. An exception of Objective-C's is not caught, and
//!   ends the process, as in any program that does not catch it.
//! - *The clock*: `CLOCK_MONOTONIC_RAW`, which counts sleep; the times that AppKit gives, on the
//!   clock that stops during one, placed on it (`crate::clock`).
//!
//! Not here yet: the keyboard, the focus and the wake told by the system (M6d.7d3).
//!
//! The run and each window change only through cells, and no borrow is held across a call of AppKit
//! that may call the layer back.

#![expect(unsafe_code, reason = "AppKit's calls, through objc2")]

mod application;
mod menu;
mod run_loop;
mod window;

use std::cell::{Cell, OnceCell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::Arc;
use std::task::Waker;
use std::time::Duration;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, available};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEvent, NSEventModifierFlags, NSEventType,
    NSRequestUserAttentionType, NSRunningApplication, NSWindow,
};
use objc2_foundation::NSPoint;
use raw_window_handle::{
    AppKitDisplayHandle, AppKitWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use slime_input::{CursorShape, Pointer};
use uwui_time::{EventTime, Instant};

use self::application::Delegate;
use self::run_loop::RunLoop;
use self::window::{Window, primary_held};
use crate::clock::{self, Suspends, Uptime};
use crate::lent::Lent;
use crate::running::{self, Turn, Waited};
use crate::wake::{self, Asks};
use crate::{Activation, Control, Drawn, Edge, Error, Happened, Input, Opening, WindowId};

/// How long the windows that the host let go of wait before their close is tried again, while the
/// person holds the mouse's button, whose release macOS may not tell.
const HELD_AGAIN: Duration = Duration::from_millis(50);

/// What the host asks of a window, done once its turn is off the stack.
#[derive(Clone, Copy, Debug)]
enum Request {
    Activate(Activation),
    Maximize(bool),
    Minimize,
}

/// What belongs to the run, not to one window.
struct Run {
    mtm: MainThreadMarker,
    app: Retained<NSApplication>,
    /// The layer's part of the main run loop, which calls the run back: set as the run starts.
    run_loop: OnceCell<RunLoop>,
    /// The windows open, in the order that they opened.
    windows: RefCell<Vec<Rc<Window>>>,
    /// The name of the window that opens next.
    next: Cell<WindowId>,
    /// The person's input, in order, each with its window.
    inputs: RefCell<Vec<(EventTime, WindowId, Input)>>,
    /// Whether something came that the host must be told.
    pending: Cell<bool>,
    uptime: RefCell<Uptime>,
    suspends: RefCell<Suspends>,
    asks: OnceCell<Arc<Asks>>,
    /// Whether the application was asked to quit since the last turn.
    quit: Cell<bool>,
    /// Whether AppKit launched the application: what the host asked of it waits until then.
    launched: Cell<bool>,
    /// Whether the person opened the application again, while it had no window, since the last turn.
    reopened: Cell<bool>,
    /// What the host asked of its windows, in order.
    requests: RefCell<Vec<(WindowId, Request)>>,
    /// Whether they are being done ([`Run::perform`]).
    performing: Cell<bool>,
    /// Whether the loop came to do them meanwhile, from within one of them.
    perform_again: Cell<bool>,
    /// The windows that the host let go of, which close once no loop of AppKit's own may run on them
    /// and the person holds no button of the mouse's: alive until then, their views with them.
    closing: RefCell<Vec<Rc<Window>>>,
    deadline: Cell<Option<Instant>>,
    /// The host, lent by the layer's wait while it lasts, and a panic in a call of AppKit's,
    /// resumed once the layer has its thread back.
    lent: Lent,
    /// The run ended: by a turn, or by a panic held.
    ended: Cell<bool>,
}

impl Run {
    fn new(mtm: MainThreadMarker) -> Self {
        Self {
            mtm,
            app: NSApplication::sharedApplication(mtm),
            run_loop: OnceCell::new(),
            windows: RefCell::default(),
            next: Cell::new(WindowId::FIRST),
            inputs: RefCell::default(),
            pending: Cell::new(false),
            uptime: RefCell::default(),
            suspends: RefCell::new(Suspends::new()),
            asks: OnceCell::new(),
            quit: Cell::new(false),
            // An earlier run of the process had it launched, which AppKit tells once.
            launched: Cell::new(NSRunningApplication::currentApplication().isFinishedLaunching()),
            reopened: Cell::new(false),
            requests: RefCell::default(),
            performing: Cell::new(false),
            perform_again: Cell::new(false),
            closing: RefCell::default(),
            deadline: Cell::new(None),
            lent: Lent::default(),
            ended: Cell::new(false),
        }
    }

    /// The windows open, in their order: a copy, which no call of AppKit then borrows.
    fn windows(&self) -> Vec<Rc<Window>> {
        self.windows.borrow().clone()
    }

    fn window(&self, id: WindowId) -> Option<Rc<Window>> {
        self.windows
            .borrow()
            .iter()
            .find(|window| window.id == id)
            .cloned()
    }

    /// The window `id`, one that the host let go of and that is not closed yet too.
    fn window_or_closing(&self, id: WindowId) -> Option<Rc<Window>> {
        self.window(id).or_else(|| {
            let closing = self.closing.borrow();
            closing.iter().find(|window| window.id == id).cloned()
        })
    }

    /// `act` on the layer's part of the run loop, where it is added.
    fn on_loop(&self, act: impl FnOnce(&RunLoop)) {
        if let Some(run_loop) = self.run_loop.get() {
            act(run_loop);
        }
    }

    /// Something came that the host must be told: its next turn comes as the loop is about to wait,
    /// which what came precedes.
    fn tell(&self) {
        self.pending.set(true);
    }

    /// Gives the host `inputs` of `window`, which AppKit stamped `seconds`: never after now.
    fn tell_inputs(&self, window: WindowId, seconds: f64, inputs: impl IntoIterator<Item = Input>) {
        let received = clock::now();
        let at = self.uptime.borrow_mut().on_host(seconds);
        let at = at.map_or(EventTime::received(received), |at| {
            EventTime::anchored(at.min(received))
        });
        let mut told = self.inputs.borrow_mut();
        let before = told.len();
        told.extend(inputs.into_iter().map(|input| (at, window, input)));
        if told.len() > before {
            self.tell();
        }
    }

    /// The time `seconds` that AppKit gives of its display, on the host's clock: `received` where
    /// it gives none.
    fn on_host(&self, seconds: f64, received: Instant) -> Instant {
        self.uptime
            .borrow_mut()
            .on_host(seconds)
            .unwrap_or(received)
    }

    /// Runs `act` within a call of AppKit's, which no panic may unwind through: held, the first of
    /// them, it ends the run, whose wait resumes it.
    fn guarded(&self, act: impl FnOnce()) {
        if let Err(payload) = catch_unwind(AssertUnwindSafe(|| autoreleasepool(|_| act()))) {
            self.lent.hold(payload);
            self.end();
        }
    }

    /// What came since the last turn.
    fn happened(&self) -> Happened {
        let resumed = self.suspends.borrow_mut().resumed();
        self.pending.set(false);
        let inputs = std::mem::take(&mut *self.inputs.borrow_mut());
        let windows = self
            .windows()
            .iter()
            .filter_map(|window| Some((window.id, window.happened()?)))
            .collect();
        let asks = self.asks.get();
        // Each taken, whatever the other says.
        let quit = self.quit.take();
        let terminated = asks.is_some_and(|asks| asks.take_terminated());
        Happened {
            inputs,
            windows,
            terminated: quit || terminated,
            woken: asks.is_some_and(|asks| asks.take_woken()),
            resumed,
            reopened: self.reopened.take(),
            more: false,
            clipboard: Vec::new(),
        }
    }

    fn due(&self) -> bool {
        self.deadline
            .get()
            .is_some_and(|deadline| clock::now() >= deadline)
    }

    /// Arms the deadline, none to disarm it.
    fn arm(&self, deadline: Option<Instant>) {
        if self.deadline.replace(deadline) != deadline {
            self.arm_timer();
        }
    }

    fn arm_timer(&self) {
        let remains = self
            .deadline
            .get()
            .map(|deadline| deadline.saturating_duration_since(clock::now()));
        self.on_loop(|run_loop| run_loop.arm(remains));
    }

    /// The deadline's timer came: armed again where it came a little early, its clock being another
    /// than the host's; once the deadline passed, the loop turns the host before it waits.
    fn deadline_came(&self) {
        if !self.due() {
            self.arm_timer();
        }
    }

    /// The loop is about to wait, and Core Animation to commit: the host is turned if something
    /// came.
    fn before_waiting(self: &Rc<Self>) {
        self.turn();
        for window in &*self.windows.borrow() {
            window.committing();
        }
    }

    /// Turns the host, from within AppKit's run, where something came or the deadline passed; never
    /// from within its own turn, nor once the run ended.
    fn turn(self: &Rc<Self>) {
        if self.ended.get() || !self.lent.ready() || !(self.pending.get() || self.due()) {
            return;
        }
        let happened = self.happened();
        let turned = self.lent.call(|host| host.turn(&mut View(self), happened));
        let Some(control) = turned else {
            return;
        };
        // What the turn asked, which the loop may have come to do within it.
        if !self.requests.borrow().is_empty() {
            self.on_loop(RunLoop::perform);
        }
        if !self.closing.borrow().is_empty() {
            self.on_loop(|run_loop| run_loop.close(Duration::ZERO));
        }
        match control {
            Control::Wait(deadline) => {
                self.arm(deadline);
                // The loop may be about to wait for good: what came during the turn, or a deadline
                // that passed, turns the host again first.
                if self.pending.get() || self.due() {
                    self.on_loop(RunLoop::again);
                }
            }
            Control::Exit => self.end(),
        }
    }

    /// Shows the windows whose first image is drawn, takes those that the host asked to full screen
    /// or back, then does what else it asked of its windows, in the order that it asked, but for one
    /// that does not show yet or that AppKit takes to full screen or back, whose requests wait.
    /// Waits for the host's turn to end, which has the loop come back here, and for AppKit to launch
    /// the application.
    fn perform(self: &Rc<Self>) {
        if !self.launched.get() || self.lent.called() {
            return;
        }
        // AppKit's loop within a request, as a zoom's, may come here: a second zoom within the
        // first would start from a size on its way.
        if self.performing.replace(true) {
            self.perform_again.set(true);
            return;
        }
        for window in self.windows() {
            // One shown may turn the host, which may let go of another.
            if self.window(window.id).is_some() && window.to_show() {
                window.show();
            }
        }
        for window in self.windows() {
            window.settle_fullscreen();
        }
        // Each request taken as it is done: a turn within one may ask others.
        while let Some((window, request)) = self.next_request() {
            match request {
                Request::Activate(activation) => self.activate(&window, activation),
                Request::Maximize(maximized) => window.set_maximized(maximized),
                // Refused by AppKit in full screen, as its own button is.
                Request::Minimize => window.ns.miniaturize(None),
            }
        }
        self.performing.set(false);
        if self.perform_again.take() {
            self.on_loop(RunLoop::perform);
        }
    }

    /// Has `request` of `window` done once the host's turn is off the stack.
    fn request(&self, window: WindowId, request: Request) {
        self.requests.borrow_mut().push((window, request));
        self.on_loop(RunLoop::perform);
    }

    /// Takes the first request of a window that shows and that AppKit does not take to full screen
    /// or back, whose end has the loop come back to it; those of windows gone are forgotten.
    fn next_request(&self) -> Option<(Rc<Window>, Request)> {
        let mut requests = self.requests.borrow_mut();
        requests.retain(|&(window, _)| self.window(window).is_some());
        let (at, window) = requests.iter().enumerate().find_map(|(at, &(window, _))| {
            let window = self.window(window)?;
            (window.is_shown() && !window.passing()).then_some((at, window))
        })?;
        Some((window, requests.remove(at).1))
    }

    /// Closes the windows that the host let go of: called in the loop's default mode alone, which no
    /// loop of AppKit's own on a window runs in, and never within a turn. Tried again while the
    /// person holds the mouse's button, wherever: they may drag one of these windows, which macOS
    /// moves by itself, and which gone meanwhile would leave the application without any event of
    /// the mouse. Nothing tells which window is dragged, and the pointer may lie outside it. Tried
    /// again too while AppKit takes one of them to full screen, or back.
    fn close_windows(&self) {
        if self.lent.called() || self.closing.borrow().is_empty() {
            return;
        }
        let passes = self.closing.borrow().iter().any(|window| window.passing());
        if passes || primary_held() {
            self.on_loop(|run_loop| run_loop.close(HELD_AGAIN));
            return;
        }
        for window in self.closing.take() {
            window.close();
        }
    }

    /// Brings `window` to the front, or asks the person's attention for the application, whose
    /// windows macOS tells apart nowhere in the Dock.
    fn activate(&self, window: &Window, activation: Activation) {
        match activation {
            Activation::Front => {
                window.to_front();
                self.app.activate();
            }
            Activation::Attention => {
                self.app
                    .requestUserAttention(NSRequestUserAttentionType::InformationalRequest);
            }
        }
    }

    /// AppKit launched the application: it takes its place in the Dock, which a program without a
    /// bundle must ask, and a bundle says itself, not before its launch, which would leave its menu
    /// bar dead; it takes its menu bar; it asks for the front, which macOS gives or not; then what
    /// the host asked meanwhile is done.
    fn launched(&self) {
        if self.app.activationPolicy() == NSApplicationActivationPolicy::Prohibited {
            self.app
                .setActivationPolicy(NSApplicationActivationPolicy::Regular);
        }
        menu::set(&self.app, self.mtm);
        self.app.activate();
        self.launched.set(true);
        self.on_loop(RunLoop::perform);
    }

    /// The person quits the application, by its menu bar or the Dock: the host is asked, as by a termination, but
    /// never ended by a second one.
    fn quit_asked(&self) {
        self.quit.set(true);
        self.tell();
        self.on_loop(RunLoop::again);
    }

    /// The person opened the application again: the host is told where no window is open.
    fn reopened(&self) {
        if self.windows.borrow().is_empty() {
            self.reopened.set(true);
            self.tell();
            self.on_loop(RunLoop::again);
        }
    }

    /// The session ends: the host's last call, then the process's end with the status that it
    /// answers. Left to AppKit, with a warning, while the host's own turn runs, while no wait lends
    /// it, or while the layer holds a panic, which a clean end would hide.
    fn session_ends(&self) {
        if self.lent.panicked() {
            tracing::warn!(
                "the session ends on a panic of the layer: the application is not stopped"
            );
            return;
        }
        let Some(status) = self.lent.call(|host| host.session_ends()) else {
            tracing::warn!(
                "the session ends while the host is not waiting: the application is not stopped"
            );
            return;
        };
        std::process::exit(status);
    }

    /// Ends the run: AppKit's returns once its current event is done, one posted here where none
    /// is; the person's resize of a window, or drag, which may hold the thread until the button is
    /// let go of, by its release.
    fn end(&self) {
        if self.ended.replace(true) {
            return;
        }
        self.app.stop(None);
        let held = primary_held();
        let closing = self.closing.borrow().clone();
        for window in self.windows().into_iter().chain(closing) {
            if held || window.resizing() {
                self.let_go_of_border(&window.ns);
            }
        }
        let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::ApplicationDefined,
            NSPoint::ZERO,
            NSEventModifierFlags::empty(),
            0.0,
            0,
            None,
            0,
            0,
            0,
        );
        if let Some(event) = event {
            self.app.postEvent_atStart(&event, true);
        }
    }

    /// Ends the person's resize or drag of `window`, by the release of the button that holds it,
    /// where the pointer lies: anywhere else would size or move the window once more.
    fn let_go_of_border(&self, window: &NSWindow) {
        let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            NSEventType::LeftMouseUp,
            window.mouseLocationOutsideOfEventStream(),
            NSEventModifierFlags::empty(),
            0.0,
            window.windowNumber(),
            None,
            0,
            1,
            0.0,
        );
        if let Some(event) = event {
            self.app.postEvent_atStart(&event, true);
        }
    }

    fn open_window(self: &Rc<Self>, opening: &Opening) -> WindowId {
        let id = self.next.get();
        self.next.set(id.next());
        let window = Window::new(self, id, opening, self.window_in_use().as_deref());
        self.windows.borrow_mut().push(window);
        self.tell();
        id
    }

    /// The window that the next is placed after: the last asked open and not shown yet, else the one
    /// that has the keyboard, else the last shown.
    fn window_in_use(&self) -> Option<Retained<NSWindow>> {
        let windows = self.windows.borrow();
        let last = windows.last()?;
        let key = windows.iter().find(|window| window.ns.isKeyWindow());
        let used = key.filter(|_| last.is_shown()).unwrap_or(last);
        Some(used.ns.clone())
    }

    /// Lets go of the window `id`: it leaves the run at once, and closes once no call nor loop of
    /// AppKit's runs on it and the person holds no button of the mouse's, a resize ended at once, a
    /// drag of its title left to them.
    fn destroy_window(&self, id: WindowId) {
        let window = {
            let mut windows = self.windows.borrow_mut();
            let Some(at) = windows.iter().position(|window| window.id == id) else {
                return;
            };
            windows.remove(at)
        };
        window.let_go();
        if window.resizing() {
            self.let_go_of_border(&window.ns);
        }
        self.closing.borrow_mut().push(window);
        self.on_loop(|run_loop| run_loop.close(Duration::ZERO));
    }
}

/// The run's requests and reads: the platform's own, and the view that a turn from within AppKit's
/// run is given.
struct View<'a>(&'a Rc<Run>);

impl running::Platform for View<'_> {
    fn happened(&mut self) -> Result<Happened, Error> {
        Ok(self.0.happened())
    }

    /// Never called: the layer's own wait serves the loop, which a turn from within it never
    /// reaches.
    fn wait(&mut self, _: Option<Instant>, _: &mut dyn Turn) -> Result<Waited, Error> {
        Ok(Waited::Ready)
    }

    fn sized(&mut self) -> Vec<(WindowId, Drawn)> {
        self.0
            .windows()
            .iter()
            .filter(|window| !window.told_sized.replace(true))
            .map(|window| (window.id, window.drawn()))
            .collect()
    }

    fn open(&mut self, opening: Opening) -> Result<WindowId, Error> {
        Ok(self.0.open_window(&opening))
    }

    fn has(&self, window: WindowId) -> bool {
        self.0.window(window).is_some()
    }

    fn destroy(&mut self, window: WindowId) {
        self.0.destroy_window(window);
    }

    fn raw_handles(&self, window: WindowId) -> Option<(RawDisplayHandle, RawWindowHandle)> {
        let window = self.0.window(window)?;
        Some((
            RawDisplayHandle::AppKit(AppKitDisplayHandle::new()),
            RawWindowHandle::AppKit(AppKitWindowHandle::new(NonNull::from(window.view()).cast())),
        ))
    }

    fn now(&self) -> Instant {
        clock::now()
    }

    fn waker(&self) -> Waker {
        self.0
            .asks
            .get()
            .map_or_else(|| Waker::noop().clone(), Asks::waker)
    }

    fn set_title(&mut self, window: WindowId, title: &str) {
        if let Some(window) = self.0.window(window) {
            window
                .ns
                .setTitle(&objc2_foundation::NSString::from_str(title));
        }
    }

    fn set_min_size(&mut self, window: WindowId, size: Option<[u32; 2]>) -> bool {
        if let Some(window) = self.0.window(window) {
            window.set_min_size(size);
        }
        false
    }

    fn set_fullscreen(&mut self, window: WindowId, fullscreen: bool) {
        if let Some(window) = self.0.window(window) {
            window.want_fullscreen(fullscreen);
            self.0.on_loop(RunLoop::perform);
        }
    }

    fn activate(&mut self, window: WindowId, activation: Activation) {
        self.0.request(window, Request::Activate(activation));
    }

    fn set_maximized(&mut self, window: WindowId, maximized: bool) {
        self.0.request(window, Request::Maximize(maximized));
    }

    fn minimize(&mut self, window: WindowId) {
        self.0.request(window, Request::Minimize);
    }

    fn set_cursor(&mut self, window: WindowId, shape: CursorShape) {
        if let Some(window) = self.0.window(window) {
            window.set_cursor(shape);
        }
    }

    fn ask_signal(&mut self, window: WindowId) -> u64 {
        let Some(window) = self.0.window(window) else {
            return 0;
        };
        let image = window.ask_signal();
        if image == 0 {
            // Shown with it.
            self.0.on_loop(RunLoop::perform);
        }
        image
    }

    // macOS draws the bar, moves, resizes and shows the menu of its windows itself.
    fn start_move(&mut self, _: WindowId, _: Pointer) {}
    fn start_resize(&mut self, _: WindowId, _: Pointer, _: Edge) {}
    fn show_menu(&mut self, _: WindowId, _: Pointer, _: [f32; 2]) {}
}

/// The platform: the run, where every call of AppKit's finds it.
pub(crate) struct Platform {
    run: Rc<Run>,
    /// The application's delegate, which AppKit does not keep alive.
    _delegate: Retained<Delegate>,
}

impl Platform {
    /// Joins the main run loop and opens the first window as `opening` says.
    pub(crate) fn open(opening: Opening) -> Result<Self, Error> {
        let cannot = |why: &str| Error::new("the window could not open", why);
        let mtm = MainThreadMarker::new()
            .ok_or_else(|| cannot("AppKit runs on the program's main thread alone"))?;
        if !available!(macos = 15.0) {
            return Err(cannot("uwui needs macOS 15 or later"));
        }
        autoreleasepool(|_| {
            application::keep_no_state();
            let run = Rc::new(Run::new(mtm));
            if run.app.isRunning() {
                return Err(cannot("the application already runs"));
            }
            // Each window is one: macOS gathers none as tabs of another.
            NSWindow::setAllowsAutomaticWindowTabbing(false, mtm);
            let delegate = Delegate::new(mtm, Rc::downgrade(&run));
            run.app
                .setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            // Owned first, so that what follows is undone however it ends.
            let platform = Self {
                run: Rc::clone(&run),
                _delegate: delegate,
            };
            // SAFETY: the platform's drop takes the run's part out of the loop, before the run,
            // which holds it, goes.
            let run_loop = unsafe { RunLoop::new(&run, mtm) }?;
            let wakes = run_loop.wakes();
            // The waker outlives the run, in the interface's tasks and in the termination's
            // handler: it wakes nothing once the run's part is out of the loop.
            let asks = Asks::new(move || wakes.wake());
            wake::on_termination(&asks);
            let _ = run.asks.set(asks);
            let _ = run.run_loop.set(run_loop);
            run.open_window(&opening);
            Ok(platform)
        })
    }
}

impl running::Platform for Platform {
    /// AppKit's run, turning the host from within, until a turn ends it; a run that something else
    /// of the program's stopped starts again.
    fn wait(&mut self, deadline: Option<Instant>, host: &mut dyn Turn) -> Result<Waited, Error> {
        let run = &*self.run;
        run.arm(deadline);
        run.lent.during(host, || autoreleasepool(|_| run.app.run()));
        run.lent.resume();
        Ok(if run.ended.get() {
            Waited::Ended
        } else {
            Waited::Ready
        })
    }

    fn happened(&mut self) -> Result<Happened, Error> {
        View(&self.run).happened()
    }
    fn sized(&mut self) -> Vec<(WindowId, Drawn)> {
        View(&self.run).sized()
    }
    fn open(&mut self, opening: Opening) -> Result<WindowId, Error> {
        View(&self.run).open(opening)
    }
    fn has(&self, window: WindowId) -> bool {
        View(&self.run).has(window)
    }
    fn destroy(&mut self, window: WindowId) {
        View(&self.run).destroy(window);
    }
    fn raw_handles(&self, window: WindowId) -> Option<(RawDisplayHandle, RawWindowHandle)> {
        View(&self.run).raw_handles(window)
    }
    fn now(&self) -> Instant {
        View(&self.run).now()
    }
    fn waker(&self) -> Waker {
        View(&self.run).waker()
    }
    fn set_title(&mut self, window: WindowId, title: &str) {
        View(&self.run).set_title(window, title);
    }
    fn set_min_size(&mut self, window: WindowId, size: Option<[u32; 2]>) -> bool {
        View(&self.run).set_min_size(window, size)
    }
    fn set_fullscreen(&mut self, window: WindowId, fullscreen: bool) {
        View(&self.run).set_fullscreen(window, fullscreen);
    }
    fn activate(&mut self, window: WindowId, activation: Activation) {
        View(&self.run).activate(window, activation);
    }
    fn set_cursor(&mut self, window: WindowId, shape: CursorShape) {
        View(&self.run).set_cursor(window, shape);
    }
    fn start_move(&mut self, window: WindowId, pointer: Pointer) {
        View(&self.run).start_move(window, pointer);
    }
    fn start_resize(&mut self, window: WindowId, pointer: Pointer, edge: Edge) {
        View(&self.run).start_resize(window, pointer, edge);
    }
    fn show_menu(&mut self, window: WindowId, pointer: Pointer, at: [f32; 2]) {
        View(&self.run).show_menu(window, pointer, at);
    }
    fn set_maximized(&mut self, window: WindowId, maximized: bool) {
        View(&self.run).set_maximized(window, maximized);
    }
    fn minimize(&mut self, window: WindowId) {
        View(&self.run).minimize(window);
    }
    fn ask_signal(&mut self, window: WindowId) -> u64 {
        View(&self.run).ask_signal(window)
    }
}

impl Drop for Platform {
    /// Takes the layer out of AppKit's hands: its part of the run loop, the delegate, then the
    /// windows, those still open and those that the host let go of.
    fn drop(&mut self) {
        let run = &self.run;
        run.on_loop(RunLoop::invalidate);
        run.app.setDelegate(None);
        for window in run.windows.take() {
            window.let_go();
            window.close();
        }
        for window in run.closing.take() {
            window.close();
        }
    }
}
