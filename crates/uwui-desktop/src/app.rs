//! The application's side of the host: its look, its windows' settings and requests, and the calls
//! that the host makes of it (`docs/adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md`,
//! `docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`).

use std::error::Error;

use uwui::host::TargetId;
use uwui::text::Fonts;
use uwui::theme::{StyleSheet, Theme};
use uwui::tree::Ui;
use uwui_windowing::Activation;

/// What an application draws in (`docs/adr/0226-an-application-started-in-one-call-each-root-given-its-look.md`):
/// its fonts, then its style sheets and its themes, in their order, which the host gives the
/// interface before [`App::start`]. An application that declares tokens of its own declares them
/// in `start` and sets its style again ([`Ui::set_style`]).
pub struct Look {
    /// The fonts that the interface lays its text out with.
    pub fonts: Fonts,
    /// The style sheets, the last one's rules winning.
    pub sheets: Vec<StyleSheet>,
    /// The themes, stacked in their order.
    pub themes: Vec<Theme>,
}

/// How a window opens: its title, its identity, its size, its minimum size and whether it fills
/// the screen; and, for the first window, the application's version, which its crash reports name.
/// Sizes are in logical pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowSettings {
    title: String,
    app_id: String,
    pub(crate) version: Option<String>,
    size: [u32; 2],
    min_size: Option<[u32; 2]>,
    fullscreen: bool,
}

impl WindowSettings {
    /// A window of 800 × 600 logical pixels, titled `title`, of the application named `app_id`.
    ///
    /// The identity names the application to the system, which groups its windows and finds its
    /// icon and its name by it: on Wayland, the window's app id, on X11 its class, which matches
    /// the application's desktop file, by reverse domain name by convention, `org.example.Notes`;
    /// Windows groups the windows by their program, and takes none.
    /// It names the
    /// application's crash directory too ([`run`](crate::run)).
    pub fn new(title: impl Into<String>, app_id: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            app_id: app_id.into(),
            version: None,
            size: [800, 600],
            min_size: None,
            fullscreen: false,
        }
    }

    /// The size of the window's content as it opens, where the compositor leaves it to the
    /// application, below the bar that uwui draws where the platform draws none; a side of zero
    /// counts as one.
    #[must_use]
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.size = [width.max(1), height.max(1)];
        self
    }

    /// The smallest that the person may make the window's content, below uwui's bar where uwui
    /// draws one.
    #[must_use]
    pub fn min_size(mut self, width: u32, height: u32) -> Self {
        self.min_size = Some([width, height]);
        self
    }

    /// Whether the window opens filling the screen, without borders; on macOS, it goes there once
    /// it shows.
    #[must_use]
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// The application's version, which its crash reports name, as Cargo gives it to the
    /// application's crate: `.version(env!("CARGO_PKG_VERSION"))`. None by default, which the
    /// reports say.
    #[must_use]
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }
}

/// One of the application's windows, its state as the compositor last gave it and the requests
/// that the application makes of it. A request is a wish: the compositor may refuse it, and the
/// state shows what it chose. The host makes the requests after each [`App::step`] and
/// [`App::start`].
#[derive(Debug)]
pub struct Window {
    /// The interface's target that the window shows, which names it.
    target: TargetId,
    title: String,
    app_id: String,
    size: [u32; 2],
    min_size: Option<[u32; 2]>,
    fullscreen: bool,
    closing: bool,
    /// The requests made since the host last took them.
    requests: Requests,
}

/// The requests that the application made since the host last took them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Requests {
    /// The title changed.
    pub(crate) title: bool,
    /// The minimum size changed.
    pub(crate) min_size: bool,
    /// The application asked to fill the screen, or to stop.
    pub(crate) fullscreen: Option<bool>,
    /// The application asked the window maximized, or restored.
    pub(crate) maximized: Option<bool>,
    /// The application asked the window minimized.
    pub(crate) minimize: bool,
    /// The application asked the window to be brought to the front, or to ask for attention: the
    /// last request made.
    pub(crate) activation: Option<Activation>,
    /// The application asked the GPU's device lost, on purpose, and how many attempts to replace it
    /// fail first.
    pub(crate) lose_device: Option<u32>,
    /// The application asked the window's surface given up, on purpose.
    pub(crate) lose_surface: bool,
}

impl Window {
    pub(crate) fn new(target: TargetId, settings: WindowSettings) -> Self {
        let WindowSettings {
            title,
            app_id,
            version: _,
            size,
            min_size,
            fullscreen,
        } = settings;
        Self {
            target,
            title,
            app_id,
            size,
            min_size,
            fullscreen: false,
            closing: false,
            requests: Requests {
                fullscreen: fullscreen.then_some(true),
                ..Requests::default()
            },
        }
    }

    /// The interface's target that the window shows, which names it among the application's
    /// windows: [`TargetId::MAIN`] for the first.
    pub fn target(&self) -> TargetId {
        self.target
    }

    /// The window's title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Gives the window `title`.
    pub fn set_title(&mut self, title: impl Into<String>) {
        let title = title.into();
        if title != self.title {
            self.title = title;
            self.requests.title = true;
        }
    }

    /// The application's identity, as [`WindowSettings::new`] gave it.
    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    /// The size of the window's content in logical pixels, below the bar that uwui draws where the
    /// platform draws none: the compositor's last choice, or the size that the settings gave until
    /// it chose.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// The smallest that the person may make the window, in logical pixels.
    pub fn min_size(&self) -> Option<[u32; 2]> {
        self.min_size
    }

    /// Sets the smallest that the person may make the window, in logical pixels; none for no
    /// bound.
    pub fn set_min_size(&mut self, size: Option<[u32; 2]>) {
        if size != self.min_size {
            self.min_size = size;
            self.requests.min_size = true;
        }
    }

    /// Whether the window fills the screen, as the compositor last said.
    pub fn fullscreen(&self) -> bool {
        self.fullscreen
    }

    /// Asks the compositor to fill the screen with the window, without borders, or to stop. On
    /// macOS, it is the system's own full screen, in a space of its own.
    pub fn set_fullscreen(&mut self, fullscreen: bool) {
        self.requests.fullscreen = Some(fullscreen);
    }

    /// Asks the system to maximize the window, or to restore the size that it had: on macOS, its
    /// zoom. On Windows and macOS, nothing while the window is minimized, or fills the screen or is
    /// asked to in the same step.
    pub fn set_maximized(&mut self, maximized: bool) {
        self.requests.maximized = Some(maximized);
    }

    /// Asks the system to minimize the window, which the person brings back from the task bar or
    /// the Dock. On macOS, nothing while the window fills the screen.
    pub fn minimize(&mut self) {
        self.requests.minimize = true;
    }

    /// Asks the system to bring the window to the front and give it the focus. The system chooses:
    /// it may refuse a window that the person is not using, so that it does not take the keys from
    /// another program, and show it as asking for attention instead. On Wayland, the request names
    /// the person's last press of a key or a button in the window, a touch, or the keyboard's
    /// focus given to it, and does nothing where the compositor gives no `xdg_activation_v1`, as Weston.
    /// On X11, through `_NET_ACTIVE_WINDOW`, naming the person's last press of a button; nothing
    /// without a window manager. On Windows, through `SetForegroundWindow`, which Windows refuses
    /// to a program that the person did not last use: the window then flashes in the task bar. On
    /// macOS, the window comes above the application's others, and macOS decides whether the
    /// application comes in front.
    pub fn bring_to_front(&mut self) {
        self.requests.activation = Some(Activation::Front);
    }

    /// Asks the system to show that the window wants the person's attention, as its entry in a
    /// task bar marked, without taking the focus. On Wayland, through `xdg_activation_v1`, which
    /// some compositors read as a request to bring it to the front; nothing where the compositor
    /// does not give it. On X11, through `_NET_WM_STATE_DEMANDS_ATTENTION`. On Windows, through
    /// `FlashWindowEx`, its entry in the task bar flashing until the window comes to the front. On
    /// macOS, the application's icon in the Dock bounces once, unless it is in front.
    pub fn request_attention(&mut self) {
        self.requests.activation = Some(Activation::Attention);
    }

    /// Loses the GPU device on purpose in the window's next frame, once drawn and before its
    /// submission, as a reset of the driver found there would: for the tests and the tools that
    /// check how an application goes on after a lost device. The device draws every window: the
    /// host drops that frame's image, opens a new device and draws every window again, the
    /// application told nothing; the
    /// fourth device lost within five minutes ends the run with
    /// [`EXIT_HOST_FAILED`](crate::EXIT_HOST_FAILED)
    /// (`docs/adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md`).
    ///
    /// The first `refusals` attempts to open the new device fail, as while a driver is updated: the
    /// host makes the first at once, then waits a second, twice as long after each that fails,
    /// drawing nothing meanwhile, and the application goes on. The seventh that fails, about a minute
    /// after the loss, ends the run the same way
    /// (`docs/adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md`).
    /// Asked while the device is lost already, it does nothing.
    pub fn lose_device(&mut self, refusals: u32) {
        self.requests.lose_device = Some(refusals);
    }

    /// Gives the window's surface up on purpose after this step, as a surface lost each time it
    /// is made would be: for the tests and the tools that check how an application goes on after a
    /// lost surface. The window holds its frames, and the host makes the surface again a second
    /// later, or at once when the window is resized or its scale changes; the fourth surface given
    /// up within five minutes ends the run with [`EXIT_HOST_FAILED`](crate::EXIT_HOST_FAILED)
    /// (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
    pub fn lose_surface(&mut self) {
        self.requests.lose_surface = true;
    }

    /// Closes the window after this step, as the application chose, without asking
    /// [`App::close_requested`]: [`App::window_closed`] tells it, and its target goes; the last
    /// window closed ends the run instead, through [`App::stop`], unless the application
    /// [stays open](App::stays_open).
    pub fn close(&mut self) {
        self.closing = true;
    }

    /// Whether the application closed the window.
    pub(crate) fn closing(&self) -> bool {
        self.closing
    }

    /// Takes the requests that the window's opening makes, its title, its smallest size and whether
    /// it fills the screen, which it answers; the others wait for the window.
    pub(crate) fn take_opening_requests(&mut self) -> bool {
        self.requests.title = false;
        self.requests.min_size = false;
        self.requests.fullscreen.take() == Some(true)
    }

    /// The requests made since the last call.
    pub(crate) fn take_requests(&mut self) -> Requests {
        std::mem::take(&mut self.requests)
    }

    /// The compositor's choice of the window's size and of its filling the screen.
    pub(crate) fn configured(&mut self, size: [u32; 2], fullscreen: bool) {
        self.size = size;
        self.fullscreen = fullscreen;
    }
}

/// Whether what was asked closes, when the person or the system asks ([`App::close_requested`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(
    clippy::exhaustive_enums,
    reason = "an application keeps its window open or lets it close"
)]
pub enum Close {
    /// It closes: the window, the run ending with the last unless the application
    /// [stays open](App::stays_open); the whole program, the run ending.
    #[default]
    Allow,
    /// It stays open, as an editor with unsaved work asks first. A termination signal asks once:
    /// any signal after it, half a second or more later, ends the process at once, without
    /// another call ([`EXIT_TERMINATED`](crate::EXIT_TERMINATED)).
    Keep,
}

/// What the person or the system asks to close ([`App::close_requested`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Asked {
    /// One window, by its target: its close button, a shortcut of the system.
    Window(TargetId),
    /// The whole program, every window: a termination signal, SIGTERM, SIGINT or SIGHUP, on
    /// Windows the console's Ctrl+C or Ctrl+Break, or on macOS the application's Quit, asked once
    /// for all the windows.
    Application,
}

/// The application's windows: each open, or opening, until it closes.
#[derive(Debug)]
pub struct Windows {
    /// In the order that they were opened.
    windows: Vec<Window>,
    /// The windows asked open since the host last took them, by their targets.
    opening: Vec<TargetId>,
    /// The number of the next window's target: never one given before.
    next: u32,
    /// Whether the application asked the host to listen for agents, or to stop, since the host
    /// last took it.
    #[cfg(feature = "agents")]
    agents_asked: Option<bool>,
    /// Whether the host listens for agents, as it last said.
    #[cfg(feature = "agents")]
    agents_listening: bool,
}

impl Windows {
    /// The windows of a run, its first `first` on [`TargetId::MAIN`].
    pub(crate) fn new(first: WindowSettings) -> Self {
        Self {
            windows: vec![Window::new(TargetId::MAIN, first)],
            opening: Vec::new(),
            next: TargetId::MAIN.0 + 1,
            #[cfg(feature = "agents")]
            agents_asked: None,
            #[cfg(feature = "agents")]
            agents_listening: false,
        }
    }

    /// Listens for agents from the end of this call of the application's, or stops, as the person
    /// chose in the program: `UWUI_AGENTS=listen` in the environment does so as the program starts.
    /// Each agent that comes waits until the person allows it at the prompt that the host shows,
    /// or lets it in with a grant given before; a mark names those attached on each window, from
    /// which the person detaches them. Once stopped, each agent that comes is refused; those
    /// attached stay, and so does a prompt that shows, whose agent comes in if the person allows
    /// it.
    /// An agent attached reads and drives the interface of every window, as `uwui::agents` says,
    /// as the person does, but the prompt and the marks
    /// (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
    ///
    /// Only the person turns it on: an application calls it for a command of theirs, a button or a
    /// menu, never by itself, nor for an agent's press of that button, which reaches it as theirs
    /// does but for its origin ([`Origin::is_agent`](uwui::action::Origin::is_agent)).
    ///
    /// The programs that the application starts inherit its environment: it removes `UWUI_AGENTS`
    /// from theirs, so that none on uwui listens without the person's choice.
    #[cfg(feature = "agents")]
    pub fn listen_for_agents(&mut self, listen: bool) {
        self.agents_asked = Some(listen);
    }

    /// Whether the program listens for agents: what [`Windows::listen_for_agents`] asked, until the
    /// host does it at the end of the application's call; from then on, whether it does, which is
    /// not so where it cannot listen, as its log says.
    #[cfg(feature = "agents")]
    pub fn listens_for_agents(&self) -> bool {
        self.agents_asked.unwrap_or(self.agents_listening)
    }

    /// What the application asked of listening since the last call.
    #[cfg(feature = "agents")]
    pub(crate) fn take_agents_asked(&mut self) -> Option<bool> {
        self.agents_asked.take()
    }

    /// Tells the application whether the host listens for agents.
    #[cfg(feature = "agents")]
    pub(crate) fn set_agents_listening(&mut self, listening: bool) {
        self.agents_listening = listening;
    }

    /// Opens a window as `settings` say, after this call of the application's: its target, a
    /// number never given before, which the application adds its roots on at once
    /// ([`RootSettings::on`](uwui::tree::RootSettings::on)). The window counts as open from now
    /// on; one that the platform cannot open is closed as the host finds it, which
    /// [`App::window_closed`] tells.
    pub fn open(&mut self, settings: WindowSettings) -> TargetId {
        let target = TargetId(self.next);
        self.next += 1;
        self.windows.push(Window::new(target, settings));
        self.opening.push(target);
        target
    }

    /// The window of `target`, if it is open.
    pub fn get(&self, target: TargetId) -> Option<&Window> {
        self.windows.iter().find(|window| window.target == target)
    }

    /// The window of `target`, if it is open, to make its requests.
    pub fn get_mut(&mut self, target: TargetId) -> Option<&mut Window> {
        self.windows
            .iter_mut()
            .find(|window| window.target == target)
    }

    /// The windows, in the order that they were opened.
    pub fn iter(&self) -> impl Iterator<Item = &Window> {
        self.windows.iter()
    }

    /// The windows, in the order that they were opened, to make their requests.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Window> {
        self.windows.iter_mut()
    }

    /// How many windows are open, those that the application or the host closes in this step
    /// included.
    pub fn len(&self) -> usize {
        self.windows.len()
    }

    /// Whether no window is open: during a call of the application's, only for one that stays open
    /// without a window ([`App::stays_open`]).
    pub fn is_empty(&self) -> bool {
        self.windows.is_empty()
    }

    /// The windows asked open since the last call, by their targets.
    pub(crate) fn take_opening(&mut self) -> Vec<TargetId> {
        std::mem::take(&mut self.opening)
    }

    /// The windows that close after this step: the application closed them, or allowed them.
    pub(crate) fn closing(&self) -> Vec<TargetId> {
        self.windows
            .iter()
            .filter(|window| window.closing)
            .map(|window| window.target)
            .collect()
    }

    /// Whether a window stays open after this step.
    pub(crate) fn any_stays(&self) -> bool {
        self.windows.iter().any(|window| !window.closing)
    }

    /// Takes the window of `target` away: it closed.
    pub(crate) fn remove(&mut self, target: TargetId) -> Option<Window> {
        let at = self
            .windows
            .iter()
            .position(|window| window.target == target)?;
        self.opening.retain(|&each| each != target);
        Some(self.windows.remove(at))
    }
}

/// An application on uwui, which the host runs ([`run`](crate::run)).
///
/// The host calls [`start`](Self::start) once its first window and interface are made, then
/// [`step`](Self::step) each time it wakes, after the events that came and before the frames;
/// [`close_requested`](Self::close_requested) when the person or the system asks a window, or the
/// whole program, to close; [`window_closed`](Self::window_closed) as a window closes during the
/// run; and [`stop`](Self::stop) once, as the run ends, after a failure of the host too. The run
/// ends with its last window
/// (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`),
/// unless the application stays open without one on macOS ([`stays_open`](Self::stays_open)).
/// Nothing runs while nothing happens: a step runs on an event, a wake of the interface's waker
/// ([`Ui::waker`](uwui::tree::Ui::waker)), a frame of the interface, or a time that it waits for.
pub trait App {
    /// Builds the application's roots and reads what it needs. The interface's style is the look's;
    /// its first window shows the target [`TargetId::MAIN`], and the windows that it opens
    /// ([`Windows::open`]) theirs.
    ///
    /// # Errors
    ///
    /// What keeps the application from starting, which the host reports before it ends with
    /// [`EXIT_START_FAILED`](crate::EXIT_START_FAILED).
    fn start(&mut self, ui: &mut Ui, windows: &mut Windows) -> Result<(), Box<dyn Error>>;

    /// Reads the interface's actions ([`Ui::take_actions`]) and serves them, builds what changed,
    /// and makes its windows' requests.
    fn step(&mut self, ui: &mut Ui, windows: &mut Windows);

    /// The person or the system asked `asked` to close: a window, by its button or a shortcut of
    /// the system, or the whole program, by a termination signal, SIGTERM, SIGINT or SIGHUP, on
    /// Windows the console's Ctrl+C or Ctrl+Break, or on macOS the application's Quit, asked once
    /// for all its windows. By default, it closes. A Quit is asked each time, and never ends the
    /// process by itself. Only the first termination signal is asked: one after it, half a second or more
    /// later, however late, ends the process at once, so that an application that keeps its
    /// windows or no longer returns still ends ([`EXIT_TERMINATED`](crate::EXIT_TERMINATED)).
    fn close_requested(&mut self, ui: &mut Ui, windows: &mut Windows, asked: Asked) -> Close {
        let _ = (ui, windows, asked);
        Close::Allow
    }

    /// The window of `target` closes during the run: the application closed it, allowed it to
    /// close, or the platform could not open it. Its roots and the interface's target are whole
    /// still, so that the application may keep what they hold; they go once this returns
    /// ([`Ui::remove_target`]), and the window is no longer among `windows`. The last window's
    /// close ends the run instead, through [`stop`](Self::stop), the interface whole, unless the
    /// application [stays open](Self::stays_open). By default, nothing.
    fn window_closed(&mut self, ui: &mut Ui, windows: &mut Windows, target: TargetId) {
        let _ = (ui, windows, target);
    }

    /// Whether the application stays open once its last window closed, as macOS' own do that a
    /// person comes back to: its icon stays in the Dock and its menu bar at the top, by which they
    /// open it again ([`reopened`](Self::reopened)) or quit it. On macOS alone: elsewhere nothing
    /// would lead back to it, and the run ends with its last window whatever this answers. Asked as
    /// the last window closes, which [`window_closed`](Self::window_closed) then tells as any other,
    /// then after each step while none is open: the run ends at the first no. Meanwhile,
    /// the interface goes on without a target, where a layer opened over a window gone panics
    /// ([`Ui::open_layer`]); the GPU's device goes until the next window; and no agent attached
    /// acts, which no window would mark. By default, no
    /// (`docs/adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md`).
    fn stays_open(&self) -> bool {
        false
    }

    /// The person opened the application again while it has no window, by its icon in macOS' Dock:
    /// it opens the one that they expect ([`Windows::open`]). Called for an application that
    /// [stays open](Self::stays_open) alone. By default, nothing.
    fn reopened(&mut self, ui: &mut Ui, windows: &mut Windows) {
        let _ = (ui, windows);
    }

    /// The run ends: the last window closed, the application allowed the whole program to close,
    /// or the host failed, its connection to the compositor broken, its device or a surface lost
    /// more often than it makes them again, or no device replacing a lost one within a minute, the
    /// windows then perhaps gone. The last call, so that
    /// the application may keep its work; the interface is still whole, every window's roots
    /// included. By default, nothing.
    ///
    /// Never called after a panic on the host's thread, in the application's code or in uwui's:
    /// the state that panicked is never handed back to be kept, where it could write over the last
    /// good copy of the person's work. The application is called no more, its value never dropped,
    /// and the process ends with [`EXIT_PANICKED`](crate::EXIT_PANICKED)
    /// (`docs/adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md`). What
    /// survives a panic is what the application kept before, as an editor's journal of its steps.
    /// Nor is it called when a second termination signal ends the process at once
    /// ([`EXIT_TERMINATED`](crate::EXIT_TERMINATED)).
    ///
    /// It comes once the windows closed, and up to a second later where the program just copied a
    /// text, which other programs may read meanwhile. A text that it copies itself goes nowhere: the
    /// last is copied in [`close_requested`](App::close_requested), or in the step that closes the
    /// last window
    /// (`docs/adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md`).
    ///
    /// On Windows and macOS, the session's end, a restart, a shutdown or a log-off, calls it with the windows
    /// still open, without [`close_requested`](App::close_requested), which the end never waits
    /// for; the process then ends at once, the application never dropped. Windows offers the
    /// person to end a program that takes more than five seconds there: work that needs longer is
    /// kept before. An end that comes while the application's own call runs, as within a dialog of
    /// the system that it opened, is left to Windows, without `stop`. An installer's end of the
    /// program (Windows' Restart Manager) ends the run as a close allowed does, `stop` called after
    /// the windows closed, then the application dropped
    /// (`docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md`).
    fn stop(&mut self, ui: &mut Ui) {
        let _ = ui;
    }
}
