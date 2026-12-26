//! The platform layer of uwui's desktop host: its windows, the person's input with its times, and
//! the platform's signal of frames, given to a host above that knows the interface and the GPU,
//! which this crate knows neither of
//! (`docs/adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md`).
//!
//! The layer runs the platform's loop and calls the host back ([`run`], [`Handler`]), the shape that
//! Win32's modal loops and AppKit's run loop ask for as well as Wayland's and X11's
//! (`docs/adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md`):
//!
//! 1. it opens a first window, and calls [`Handler::opened`] once the platform sized it, with the
//!    window's raw handles, on which the host makes what draws into it; each window that the host
//!    opens after ([`Layer::open`]) the same way, at a later turn;
//! 2. at each turn of its loop, it calls [`Handler::turn`] with what came since the last
//!    ([`Happened`]); the host steps, draws, makes its requests of the [`Layer`], and says when to
//!    call it again ([`Control`]);
//! 3. as a window closes, the host's request ([`Layer::close`]) or the run's end, it calls
//!    [`Handler::closing`] for it, where the host lets go of what it made on its handles; at the
//!    run's end, it then hands the host back; but as the session ends on Windows and macOS, which
//!    may end the process at once, it calls [`Handler::session_ends`] instead, and ends the process
//!    (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`);
//! 4. on Windows, as the pointer moves over the bar that the host draws, it asks the host what a
//!    point of it is ([`Handler::point`]), and Windows acts on the caption and edges that the host
//!    tells
//!    (`docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md`).
//!
//! Its *core*, which knows no platform, is tested without a window on every platform: the run that
//! calls the handler back on a platform's window and lets go of both in order (`running`), the
//! anchor of the events' times (`anchor`), a touch screen's fingers each a pointer, cancelled all
//! at once or one by one (`fingers`), the clipboard's text (`clipboard`), what screen readers ask
//! (`readers`), the wakes of other threads
//! and the termination signals (`wake`), and the host lent to the system's calls on Windows and
//! macOS, a panic held meanwhile (`lent`). Linux has two layers, Wayland's (`wayland`) and X11's
//! (`x11`), which share the loop's wait (`wait`), the host's clock (`clock`) and the keyboard's code
//! of libxkbcommon (`xkb`); the clipboard's text goes from program to program within that wait,
//! under one set of limits (`transfer`).
//! Windows has its own, on Win32 (`windows`), which shares the clock; its keyboard's translation
//! (`win32_keys`) knows Win32 by its numbers alone, and its copy of the field that an input method
//! writes in (`win32_text`) knows nothing of it, so that every platform tests both
//! (`docs/adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md`).
//! macOS has its own, on AppKit (`macos`), which shares the clock; its mouse's translation
//! (`appkit_pointer`) knows AppKit by its numbers alone, tested on every platform too
//! (`docs/adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md`).
//!
//! Its name is provisional, until M6d.10a names uwui's crates. It is public nowhere but to
//! `uwui-desktop`, which `scripts/check.sh` checks, with its other rule: it depends on neither
//! `uwui`, `uwui-render` nor wgpu. No type of a platform's library appears in its API; AccessKit's
//! tree, which is no platform's, does. Its
//! enumerations are open to new cases, as uwui's are
//! (`docs/adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md`).

// A public enumeration may gain cases without breaking its host (ADR-0282).
#![warn(clippy::exhaustive_enums)]

// The core, which every layer drives, but for the anchor of the events' times and a touch screen's
// fingers, which macOS has no use for: compiled and tested there, used by no layer.
#[cfg_attr(
    target_os = "macos",
    allow(dead_code, reason = "AppKit's times need no anchor")
)]
mod anchor;
// The mouse of macOS' layer, a translation that knows AppKit by its numbers: compiled and tested on
// every platform, used by macOS' layer alone.
#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "macOS' layer alone gives AppKit's events")
)]
mod appkit_pointer;
// The clipboard's text between the program and each platform.
#[cfg_attr(
    target_os = "macos",
    allow(dead_code, reason = "macOS' layer has no clipboard before M6d.7d3")
)]
mod clipboard;
#[cfg_attr(
    target_os = "macos",
    allow(dead_code, reason = "no Mac has a touch screen")
)]
mod fingers;
// The host lent to the system's own calls: compiled and tested on every platform.
#[cfg_attr(
    target_os = "linux",
    allow(
        dead_code,
        reason = "Win32 and AppKit alone call the layer back from within its wait"
    )
)]
mod lent;
// What screen readers ask of a window, and the tree that they read.
#[cfg_attr(
    target_os = "macos",
    allow(dead_code, reason = "macOS' layer has no screen readers yet")
)]
mod readers;
pub use readers::{ReaderAsked, Reads};
mod running;
// The field that an input method writes in, and its edits.
mod text;
pub use text::{TextCause, TextEdit, TextField, TextPurpose, TextStart};
mod wake;
// Whether other windows cover a window on Windows, by their rectangles: compiled and tested on
// every platform, used by Windows' layer alone.
#[cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "Windows' layer alone reads the windows' rectangles"
    )
)]
mod win32_cover;
// Windows' keyboard, a translation that knows Win32 by its numbers: compiled and tested on every
// platform, used by Windows' layer alone.
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "Windows' layer alone gives its messages")
)]
mod win32_keys;
// The field that Windows' Text Services Framework reads and edits, in its units: compiled and
// tested on every platform, used by Windows' layer alone.
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "Windows' layer alone gives it to TSF")
)]
mod win32_text;

mod clock;
#[cfg(windows)]
pub use clock::performance_count;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod transfer;
#[cfg(target_os = "linux")]
mod wait;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(windows)]
mod windows;
#[cfg(target_os = "linux")]
mod x11;
#[cfg(target_os = "linux")]
mod xkb;

use std::fmt;
use std::task::Waker;
use std::time::Duration;

use accesskit::{Affine, TreeUpdate};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use slime_input::{
    ButtonState, CursorShape, KeyEvent, Modifiers, MouseButton, NamedKey, Pointer, ScrollDelta,
};
use uwui_time::{EventTime, Instant};

/// The text of a named key's press, the same on every platform ([`KeyEvent::text`]): Space's own,
/// which `space` gives, as a dead key before it changes it; Enter's, Tab's, Backspace's and
/// Escape's control characters; none for the others.
#[cfg_attr(
    target_os = "macos",
    allow(dead_code, reason = "macOS' layer gives no key before M6d.7d3")
)]
fn named_text(named: NamedKey, space: impl FnOnce() -> Option<String>) -> Option<String> {
    match named {
        NamedKey::Space => space(),
        NamedKey::Enter => Some("\r".to_owned()),
        NamedKey::Tab => Some("\t".to_owned()),
        NamedKey::Backspace => Some("\u{8}".to_owned()),
        NamedKey::Escape => Some("\u{1b}".to_owned()),
        _ => None,
    }
}

/// How the window opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// Its title.
    pub title: String,
    /// The application's identity, which the system groups its windows by: on Wayland and X11;
    /// Windows groups them by their program and macOS by their bundle, and take none.
    pub app_id: String,
    /// Its size in logical pixels, until the platform chooses one.
    pub size: [u32; 2],
    /// The smallest that the person may make it, in logical pixels.
    pub min_size: Option<[u32; 2]>,
    /// Whether it opens filling the screen, without borders: on macOS, once its first image shows.
    pub fullscreen: bool,
    /// The height, in logical pixels, of the bar that the host draws itself where the platform
    /// draws none, which the layer adds to `size` and `min_size` there, so that they stay the
    /// content's on every platform: 0 for a host that draws none. On Windows, a height above 0
    /// takes Windows' caption out of the window's frame, the host telling where its own bar's
    /// caption lies ([`Handler::point`])
    /// (`docs/adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md`).
    pub bar: u32,
}

/// A person's input, in the window's physical pixels, from its image's top left: a frame's margins
/// included ([`Layer::set_shape`]).
///
/// A pen is the mouse's pointer, its contact the primary button, its pressure and tilt not read: on
/// Windows, from its pointer messages; on Wayland and X11, where the system gives it as a mouse.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Input {
    /// A pointer moved to `x` and `y`, from the window's image's top left.
    PointerMoved {
        /// Which pointer.
        pointer: Pointer,
        /// Across.
        x: f32,
        /// Down.
        y: f32,
    },
    /// A pointer left the window, or a finger lifted. A finger, or on Windows the pen, that the
    /// platform cancels or that another window takes leaves without a release. On Windows, the
    /// mouse that another window takes while a button is held leaves, then its buttons are
    /// released: nothing is clicked, and what was dragged drops nowhere. On macOS, a drag past the
    /// window's edge leaves once its button is let go of outside.
    PointerLeft {
        /// Which pointer.
        pointer: Pointer,
    },
    /// A button went down or up; a finger touching or lifting is the primary button's.
    PointerButton {
        /// Which pointer.
        pointer: Pointer,
        /// Which button.
        button: MouseButton,
        /// Down or up.
        state: ButtonState,
    },
    /// The wheel scrolled, in the window's physical pixels where it gives pixels, as on macOS a
    /// trackpad and a wheel that scrolls smoothly do, the system's own momentum among them.
    Wheel(ScrollDelta),
    /// A key went down, up or repeated.
    Key(KeyEvent),
    /// The modifier keys held changed.
    Modifiers(Modifiers),
    /// The window took the keyboard's focus, or lost it.
    Focus(bool),
    /// The input method edits the field that takes text in the window ([`Layer::start_text`]), in
    /// its order among the keys: a key that it took is given by its edit alone. Where the method
    /// leaves the field while it composes, as the window loses the focus or the method itself goes,
    /// an edit writes what it composed. A field that takes text has its method again once it comes
    /// back, without a word of the host's.
    Text {
        /// The start of the field that it edits: the host leaves an edit that names another start
        /// than the window's last, asked while the edit was on its way.
        start: TextStart,
        /// The edit.
        edit: TextEdit,
    },
}

/// The platform's choice of the window's size and states, which the next image shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Configured {
    /// The window's size, in logical pixels: the host's bar included where it draws one
    /// ([`Configured::host_bar`]).
    pub size: [u32; 2],
    /// Whether it fills the screen.
    pub fullscreen: bool,
    /// Whether it fills its display's work area.
    pub maximized: bool,
    /// The sides that touch another window or the display's side, by a tiling of the compositor's.
    pub tiled: Tiled,
    /// Whether it holds the system's focus, as the platform draws it.
    pub active: bool,
    /// Whether the host draws the window's bar, the platform drawing none: on Wayland, where the
    /// compositor gives no xdg-decoration or leaves the window its own; on Windows, where the
    /// window opened with a bar ([`Opening::bar`]).
    pub host_bar: bool,
    /// What the platform does of the host's requests.
    pub allows: Allows,
    /// Whether the platform keeps a frame of its own around the host's bar: its shadow, and its
    /// borders, which resize the window on its sides and bottom; it moves the window by the bar's
    /// caption and resizes it by its top edge itself, as the host answers where they lie
    /// ([`Handler::point`]). Windows', where the host draws the bar
    /// (`docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md`).
    pub platform_frame: bool,
}

impl Configured {
    /// The size and the state of fullscreen of a window whose bar the platform draws, X11's,
    /// Windows' and macOS': the platform tells nothing else that the host's bar would read.
    pub(crate) fn drawn_by_platform(size: [u32; 2], fullscreen: bool) -> Self {
        Self {
            size,
            fullscreen,
            maximized: false,
            tiled: Tiled::default(),
            active: true,
            host_bar: false,
            allows: Allows::ALL,
            platform_frame: false,
        }
    }
}

/// The sides of a window that touch another window or the display's side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(clippy::exhaustive_structs, reason = "a window has four sides")]
pub struct Tiled {
    /// The top side.
    pub top: bool,
    /// The bottom side.
    pub bottom: bool,
    /// The left side.
    pub left: bool,
    /// The right side.
    pub right: bool,
}

/// What the platform does of the host's requests on a window: a platform that tells nothing does
/// them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(
    clippy::exhaustive_structs,
    reason = "the requests that a platform may refuse"
)]
pub struct Allows {
    /// [`Layer::minimize`].
    pub minimize: bool,
    /// [`Layer::set_maximized`].
    pub maximize: bool,
    /// [`Layer::show_menu`].
    pub menu: bool,
}

impl Allows {
    /// Every request.
    pub const ALL: Self = Self {
        minimize: true,
        maximize: true,
        menu: true,
    };
}

/// An edge of a window, a side or a corner, by which [`Layer::start_resize`] resizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(
    clippy::exhaustive_enums,
    reason = "a rectangle has four sides and four corners"
)]
pub enum Edge {
    /// The top side.
    Top,
    /// The bottom side.
    Bottom,
    /// The left side.
    Left,
    /// The right side.
    Right,
    /// The top left corner.
    TopLeft,
    /// The top right corner.
    TopRight,
    /// The bottom left corner.
    BottomLeft,
    /// The bottom right corner.
    BottomRight,
}

/// What a point of a window's bar that the host draws is, for the platform, which acts on its
/// caption and edges itself where it keeps a frame of its own ([`Handler::point`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Region {
    /// The host's: the platform gives the pointer to the window's input.
    Client,
    /// The bar's caption: a drag moves the window.
    Caption,
    /// A button of the bar: the host's, as [`Region::Client`], which draws it and asks what it does,
    /// but named to the platform, which shows its own help there, as Windows its Snap Layouts on
    /// the button of maximizing.
    Button(BarButton),
    /// An edge, which resizes the window.
    Edge(Edge),
}

/// A button of the bar that the host draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BarButton {
    /// Minimizes the window.
    Minimize,
    /// Maximizes the window, or restores it while it is maximized.
    Maximize,
    /// Asks the window closed.
    Close,
}

/// How the window's images are drawn: their size in physical pixels, a frame's margins included
/// ([`Layer::set_shape`]), and the physical pixels per logical one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    /// The image's size, one pixel at least on each side.
    pub pixels: [u32; 2],
    /// The scale, above zero.
    pub scale: f64,
}

/// The whole logical pixels on each side of a window, between its edge and its image's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(clippy::exhaustive_structs, reason = "a window has four sides")]
pub struct Margins {
    /// Above the window.
    pub top: u32,
    /// Below it.
    pub bottom: u32,
    /// On its left.
    pub left: u32,
    /// On its right.
    pub right: u32,
}

/// The shape of a window whose frame the host draws, which the layer gives the platform as it is
/// and decides nothing of
/// (`docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md`):
/// its image holds the window and margins around it, where the host draws the window's shadow.
/// The default is a window that fills its image, square.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(
    clippy::exhaustive_structs,
    reason = "the shape that xdg-shell and wl_surface carry"
)]
pub struct Shape {
    /// The margins around the window within its image.
    pub margins: Margins,
    /// How far into each margin, from the window, the pointer reaches the window: its margin at
    /// most. Beyond, the pointer passes through to what lies behind the window.
    pub reach: Margins,
    /// The radii of the window's corners, in whole logical pixels, rounded up: top left, top
    /// right, bottom right, bottom left. The window's image is opaque within the window but at
    /// its corners.
    pub radii: [u32; 4],
}

/// When an image that the host presented showed, as the platform told it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Presentation {
    /// The image's number, which [`Layer::ask_signal`] gave as it was presented.
    pub image: u64,
    /// When its light left the screen, on the host's clock; none where the platform says that it
    /// never showed: a later image replaced it, or the compositor discarded it. A hidden window's
    /// image may be told much later, as the window shows again.
    pub shown: Option<Instant>,
    /// The display's period then, where the platform gives it: a display of variable refresh
    /// gives its shortest.
    pub refresh: Option<Duration>,
}

/// A window of the layer, named as the host asks it open ([`Layer::open`]), or as the run opens the
/// first; a number never given again during the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(u64);

impl WindowId {
    /// The window that [`run`] opens.
    pub const FIRST: Self = Self(0);

    /// The name that follows this one: the layer names the windows that it opens in this order. A
    /// host's tests, which open no window, name a second one so.
    #[must_use]
    pub fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// The window's number, counted from 0 in the order that the layer names them.
    #[cfg_attr(
        not(windows),
        allow(
            dead_code,
            reason = "Windows' layer carries a window's number in its messages"
        )
    )]
    pub(crate) fn number(self) -> u64 {
        self.0
    }
}

/// What came since the host's last turn.
#[derive(Debug, Default)]
pub struct Happened {
    /// The person's input, in order, each with its time and the window that it came to.
    pub inputs: Vec<(EventTime, WindowId, Input)>,
    /// What came to each window, for those to which something came, each once.
    pub windows: Vec<(WindowId, WindowHappened)>,
    /// A termination signal came: SIGTERM, SIGINT or SIGHUP, or on Windows the console's Ctrl+C or
    /// Ctrl+Break; the first alone, a second that insists ending the process
    /// ([`EXIT_TERMINATED`]); on macOS, the application's Quit too, its menu bar's or the Dock's, each time that it is
    /// asked. Closing the console is not asked reliably: Windows ends the process as
    /// soon as the handler returns, without a clean end (`crates/slime-app/src/signal.rs`, ADR-0012).
    pub terminated: bool,
    /// Another thread woke the loop through [`Layer::waker`].
    pub woken: bool,
    /// The system resumed since the last turn, after this long suspended, a second at least: told
    /// once, at the first turn after it. The system's notice of a resume turns the loop at once,
    /// the windows at rest too, but on macOS, where the notice is not read yet; the time suspended is measured from the host's clock against
    /// one that stops while the machine sleeps. On Linux, a suspend to idle whose timekeeping keeps
    /// running, as without a driver of the processor's idle states, stops neither and is not told
    /// (`docs/adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md`);
    /// on Windows, where the clocks part by less than a second once Windows told the resume, the
    /// time since Windows told the suspend is told instead, if it is a second or more, as perhaps
    /// on Modern Standby
    /// (`docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md`).
    pub resumed: Option<Duration>,
    /// The person opened the application again while it had no window, by its icon in macOS' Dock:
    /// never told elsewhere.
    pub reopened: bool,
    /// The answers of the clipboard's reads that ended ([`Layer::read_clipboard`]), each once: its
    /// text, or none where it holds none, or the program that holds it did not give it.
    pub clipboard: Vec<(ClipboardRead, Option<String>)>,
    /// More of the person's input waits already, and another turn follows at once, with it: a host
    /// draws this turn's then, rather than an image for each key where its images take longer than
    /// the keys. Told on Windows alone, where a field that takes text has a turn for each key; for a
    /// twentieth of a second at most, after which an image is due.
    pub more: bool,
}

/// A read of the clipboard that the host asked ([`Layer::read_clipboard`]), which its answer
/// names ([`Happened::clipboard`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClipboardRead(pub(crate) u64);

/// What came to one window since the host's last turn.
#[derive(Debug, Default)]
pub struct WindowHappened {
    /// The platform sized the window or changed its states: the next image must show it.
    pub configured: Option<Configured>,
    /// The window's images are drawn at another size or scale from now on.
    pub drawn: Option<Drawn>,
    /// The person asked the window to close.
    pub close_asked: bool,
    /// When the platform's signal of frames last came, if it came: the image before may be
    /// followed by the next.
    pub signal: Option<Instant>,
    /// When the images presented showed, in the order that they were presented, where the
    /// platform tells it (on Wayland, `wp_presentation`, which every compositor of the series
    /// gives). A platform may tell none for some images: the host never waits for one.
    pub presentations: Vec<Presentation>,
    /// The platform lost what the window showed, as X11 does where nothing keeps a covered
    /// window's image, or takes with the next one what the layer told it since, as Wayland the
    /// place of an input method's window: the next image must be drawn and presented again.
    pub exposed: bool,
    /// What screen readers asked of the window, if anything: its tree, or an action. It comes with
    /// [`Happened::woken`]. Never on macOS yet.
    pub reader: Option<ReaderAsked>,
}

/// What the layer does after a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Control {
    /// Waits for the platform, a wake, or the time given, then turns again.
    Wait(Option<Instant>),
    /// Ends the run: every window closes.
    Exit,
}

/// What the application asks of the system for its window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Activation {
    /// Brought to the front, given the focus.
    Front,
    /// Shown as asking for the person's attention, its focus left where it is.
    Attention,
}

/// The process's exit status when a second termination signal, SIGTERM, SIGINT or SIGHUP, or on
/// Windows the console's Ctrl+C or Ctrl+Break, half a second or more after the first, ends it at
/// once, without a call of the host: the status that a shell gives a process ended by Ctrl+C.
/// The first is the host's, as [`Happened::terminated`].
pub const EXIT_TERMINATED: i32 = 130;

/// The host above the layer, which it calls back.
///
/// The layer calls it in this order around each turn: [`opened`](Self::opened) for each window
/// that the platform sized since, then [`turn`](Self::turn), then [`closing`](Self::closing) for
/// each window that the host closed in those calls ([`Layer::close`]), each window destroyed once
/// it returns. A platform whose own loop holds the thread, as Win32's while the person moves or
/// sizes a window and AppKit's for the whole run, calls it in the same order from within its wait
/// (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`).
pub trait Handler {
    /// `window` is open and sized, its images drawn at `drawn`. The host makes what draws into it
    /// on [`Layer::raw_handles`]. The first window's comes before the first turn; another's, at a
    /// later turn than the one that asked it open, so that no window waits for another's round
    /// trip with the platform. An error ends the run: the layer calls
    /// [`closing`](Self::closing) for each window opened, then closes them.
    ///
    /// # Errors
    ///
    /// The host's own, which [`run`] does not see.
    fn opened(
        &mut self,
        layer: &mut Layer<'_>,
        window: WindowId,
        drawn: Drawn,
    ) -> Result<(), Stopped>;

    /// A turn of the loop, with what came since the last; the first follows the first window's
    /// [`opened`](Self::opened) at once.
    fn turn(&mut self, layer: &mut Layer<'_>, happened: Happened) -> Control;

    /// `window` closes: the host lets go of what it made on its raw handles, which are destroyed
    /// once it returns. Called once for each window after its [`opened`](Self::opened), whatever it
    /// answered: after the call that closed it ([`Layer::close`]), or as the run ends, but by a
    /// panic or by the session's end that ends the process ([`session_ends`](Self::session_ends)).
    fn closing(&mut self, window: WindowId);

    /// The system's session ends, a restart, a shutdown or a log-off, and the system may end the
    /// process as soon as this returns: the host ends its application here, at once, and answers
    /// the process's exit status. On Windows, within `WM_ENDSESSION`, and on macOS, within the quit
    /// that the system asks as it restarts, shuts down or logs the person off, with the windows
    /// still open and no turn after it; the layer then ends the process at once with the status, without
    /// [`closing`](Self::closing) nor the run's return. An installer's end of the program (Windows'
    /// Restart Manager), which leaves the process to end itself, makes no such call: the run ends
    /// as after a turn that answers [`Control::Exit`]. Not called while the host's own turn runs,
    /// nor before the first wait: the system then ends the process without it
    /// (`docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md`).
    fn session_ends(&mut self) -> i32;

    /// What the point `at` of `window`, in its physical pixels from its image's top left, is: asked
    /// on Windows alone, of each point within the height of the bar that the host draws, as the
    /// pointer moves there (`WM_NCHITTEST`), from within the layer's wait, for a window told
    /// [`opened`](Self::opened) alone, never while the host's own turn runs, where the layer
    /// answers [`Region::Client`] itself. A host that draws the bar on Windows answers it: Windows
    /// moves the window by the caption that it tells, and by no other. The host answers from what
    /// it last laid out, at once, changing nothing. The default: [`Region::Client`]
    /// (`docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md`).
    fn point(&mut self, window: WindowId, at: [f32; 2]) -> Region {
        let _ = (window, at);
        Region::Client
    }
}

/// The host stopped the run from [`Handler::opened`]; it keeps why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stopped;

/// The layer, during a call of the [`Handler`]: its windows' handles, its clock, and the requests
/// that the host makes of its windows. A request for a window that is closed, or that the host
/// asked closed in this call, does nothing.
pub struct Layer<'a> {
    platform: &'a mut dyn running::Platform,
    /// The windows that the host asked closed in this call, which the layer closes after it.
    closes: &'a mut Vec<WindowId>,
}

impl Layer<'_> {
    /// Whether `window` is open and not asked closed.
    fn has(&self, window: WindowId) -> bool {
        !self.closes.contains(&window) && self.platform.has(window)
    }

    /// `window`'s raw handles, on which the host makes its surface; none for a window that is not
    /// open. They stay valid until [`Handler::closing`] returns for it, and until the layer drops
    /// the handler, whichever comes first: the layer drops the handler before the windows, a
    /// panic's unwinding included.
    pub fn raw_handles(&self, window: WindowId) -> Option<(RawDisplayHandle, RawWindowHandle)> {
        if !self.has(window) {
            return None;
        }
        self.platform.raw_handles(window)
    }

    /// The host's clock now: one that counts the time that the machine spends suspended, which
    /// every time that the layer gives is on.
    pub fn now(&self) -> Instant {
        self.platform.now()
    }

    /// A waker that turns the loop from any thread, without blocking: wakes that come before the
    /// next turn turn it once ([`Happened::woken`]).
    pub fn waker(&self) -> Waker {
        self.platform.waker()
    }

    /// Opens a window as `opening` says: its name at once, and [`Handler::opened`] once the
    /// platform sized it, at a later turn.
    ///
    /// # Errors
    ///
    /// When the platform refuses the window.
    pub fn open(&mut self, opening: Opening) -> Result<WindowId, Error> {
        self.platform.open(opening)
    }

    /// Closes `window` after the handler's call that asks it: [`Handler::closing`] first.
    pub fn close(&mut self, window: WindowId) {
        if self.has(window) {
            self.closes.push(window);
        }
    }

    /// Gives `window` `title`.
    pub fn set_title(&mut self, window: WindowId, title: &str) {
        if self.has(window) {
            self.platform.set_title(window, title);
        }
    }

    /// Sets the smallest that the person may make `window`, in logical pixels; none for no bound.
    /// Whether an image must follow to apply it: on Wayland, the next image's commit does;
    /// elsewhere, none needs to. On macOS, a window smaller than it keeps its size until the person
    /// resizes it.
    #[must_use = "an image must follow where it says so"]
    pub fn set_min_size(&mut self, window: WindowId, size: Option<[u32; 2]>) -> bool {
        self.has(window) && self.platform.set_min_size(window, size)
    }

    /// Asks the platform to fill the screen with `window`, without borders, or to stop. On macOS, in
    /// a space of the system's own, once the change that the system makes ends.
    pub fn set_fullscreen(&mut self, window: WindowId, fullscreen: bool) {
        if self.has(window) {
            self.platform.set_fullscreen(window, fullscreen);
        }
    }

    /// Asks the system to activate `window` as `activation` says; nothing where it gives no way.
    /// Windows may refuse the front to a program that the person did not last use: the window then
    /// asks for attention.
    pub fn activate(&mut self, window: WindowId, activation: Activation) {
        if self.has(window) {
            self.platform.activate(window, activation);
        }
    }

    /// Shows `shape` while a pointer lies in `window`, where the platform shows shapes: on macOS,
    /// while the window has the keyboard, the arrow otherwise.
    pub fn set_cursor(&mut self, window: WindowId, shape: CursorShape) {
        if self.has(window) {
            self.platform.set_cursor(window, shape);
        }
    }

    /// Moves `window` with `pointer`, whose button or finger holds it on the host's bar, until it
    /// is let go: the platform takes the press, whose release the host then never sees; a finger
    /// leaves at once ([`Input::PointerLeft`]). Nothing where the pointer holds nothing on the
    /// window, where the platform draws the bar, X11 and macOS, or on Windows, which moves the window by the
    /// host's bar's caption itself ([`Configured::platform_frame`]).
    pub fn start_move(&mut self, window: WindowId, pointer: Pointer) {
        if self.has(window) {
            self.platform.start_move(window, pointer);
        }
    }

    /// Resizes `window` by `edge` with `pointer`, as [`Layer::start_move`] moves it.
    pub fn start_resize(&mut self, window: WindowId, pointer: Pointer, edge: Edge) {
        if self.has(window) {
            self.platform.start_resize(window, pointer, edge);
        }
    }

    /// Shows the platform's menu of `window` at `at`, in its physical pixels, where `pointer`
    /// pressed; nothing where the platform gives none ([`Allows::menu`]), nor on Windows, which
    /// shows it by the host's bar's caption itself.
    pub fn show_menu(&mut self, window: WindowId, pointer: Pointer, at: [f32; 2]) {
        if self.has(window) {
            self.platform.show_menu(window, pointer, at);
        }
    }

    /// Maximizes `window`, or restores it: on Windows and macOS, whose zoom it is, after the
    /// host's turn, and nothing while the window fills the screen or is minimized.
    pub fn set_maximized(&mut self, window: WindowId, maximized: bool) {
        if self.has(window) {
            self.platform.set_maximized(window, maximized);
        }
    }

    /// Minimizes `window`, on Windows and macOS after the host's turn; the platform may not tell
    /// when it shows again. On macOS, nothing while the window fills the screen.
    pub fn minimize(&mut self, window: WindowId) {
        if self.has(window) {
            self.platform.minimize(window);
        }
    }

    /// Gives `window` the `shape` of the frame that the host draws, from its image presented next:
    /// how its images are drawn then, the margins included, rounded once at a fractional scale;
    /// none on X11, Windows and macOS, whose systems draw the windows' frames and whose images keep the
    /// window's size, or for a window that is not open. Called before each image is drawn, the
    /// shape unchanged changing nothing; a host that draws no frame gives the default shape, the
    /// window filling its image. On Wayland, the window's geometry, its image's size and
    /// scale, and its input and opaque regions go with the commit of the image presented next, as
    /// the signal does ([`Layer::ask_signal`]): each image shows the shape that it was drawn for.
    /// The person's input then counts from the image's top left, its margins included.
    pub fn set_shape(&mut self, window: WindowId, shape: Shape) -> Option<Drawn> {
        if !self.has(window) {
            return None;
        }
        self.platform.set_shape(window, shape)
    }

    /// Asks the platform's signal of frames for `window`'s image presented next, and when it shows
    /// ([`WindowHappened::presentations`]): called just before the present, so that both ride on
    /// the image that they follow. The image's number: 0 for the window's first, then one more at
    /// each call; none for a window that is not open.
    pub fn ask_signal(&mut self, window: WindowId) -> Option<u64> {
        if !self.has(window) {
            return None;
        }
        Some(self.platform.ask_signal(window))
    }

    /// Puts `text` on the clipboard, in place of what it held; on macOS, nothing yet. The system
    /// may refuse it, and does not always say so. On Linux, a program that never had a press of the
    /// person's copies nothing, nor one whose last is older than another program's copy. On Wayland,
    /// having the keyboard counts as a press, and some compositors refuse a program that has not
    /// the keyboard now, whose copy before then gives the new text if it still holds the clipboard.
    /// A read gives what the clipboard holds.
    ///
    /// On Linux, the clipboard's text lives with the program that copied it. A run that ends just
    /// after a copy waits a fifth of a second, its windows gone, so that a desktop whose clipboard
    /// manager keeps the copies reads it, and a second at most for a program that is reading it, or
    /// for the manager that X11 has the layer hand it to.
    pub fn write_clipboard(&mut self, text: String) {
        self.platform.write_clipboard(text);
    }

    /// `field` starts to take text in `window`: the window's input method, which writes there from
    /// then on ([`Input::Text`]), while the window has the keyboard. What it composed in the
    /// window before is over, and none of it that comes late reaches this field. A window has one
    /// field at most, the last started. Gives the start, which the edits name; none where the
    /// platform gives no input method, which the host then tells nothing more of the field: on
    /// Wayland, a compositor without `text-input-v3`; on Windows, a secret, or where its text
    /// services do not start; on X11 and macOS, always yet. On Windows, the first field that is no
    /// secret starts them.
    pub fn start_text(&mut self, window: WindowId, field: TextField) -> Option<TextStart> {
        if !self.platform.has(window) {
            return None;
        }
        self.platform.start_text(window, field)
    }

    /// The field that takes text in `window` changed, by `cause`: its text, its selection or its
    /// box; its purpose and its lines are those that it started with. The host tells it after the
    /// input method's edits too, which it may have cut or refused. Told often, it reaches a Wayland
    /// compositor once a turn, if anything differs; Windows' text services at each call, what
    /// differs alone. Nothing where no field takes text.
    pub fn update_text(&mut self, window: WindowId, field: TextField, cause: TextCause) {
        if self.platform.has(window) {
            self.platform.update_text(window, field, cause);
        }
    }

    /// `window` takes no more text: its input method is off there, the keys the host's alone. What
    /// it composed is over, as with [`Layer::start_text`].
    pub fn stop_text(&mut self, window: WindowId) {
        if self.platform.has(window) {
            self.platform.stop_text(window);
        }
    }

    /// Gives the screen readers that read `window` an `update` of its tree, whose root is the
    /// window's node: whole, with [`TreeUpdate::tree`], once they asked for it
    /// ([`Reads::Tree`](crate::Reads::Tree)), then what changed, each update once and in its order.
    /// Nothing while none reads, for a window that is not open, and on macOS yet. The layer tells
    /// them whether the window has the keyboard, and on X11 where it lies.
    ///
    /// # Panics
    ///
    /// On Windows, for an update that is not one, as one that names a node never given. On Linux,
    /// it is told as an error, and no screen reader reads the program any more.
    pub fn update_reader(&mut self, window: WindowId, update: TreeUpdate) {
        if self.has(window) {
            self.platform.update_reader(window, update);
        }
    }

    /// How a point of `window`'s image, in its physical pixels from its top left, is told to screen
    /// readers: the transform of the window's node. On Wayland, in logical pixels from the window's
    /// corner, its frame's margins left out, since compositors place the windows that way. As it is
    /// elsewhere, where the adapter adds the window's place on the screen. It changes with the
    /// window's scale and its shape ([`Layer::set_shape`]).
    pub fn reader_space(&self, window: WindowId) -> Affine {
        if self.has(window) {
            self.platform.reader_space(window)
        } else {
            Affine::IDENTITY
        }
    }

    /// Asks the clipboard's text, after what the host wrote before: answered once, at a later turn
    /// that the answer starts ([`Happened::clipboard`]), its lines ended by a line feed alone. None
    /// where the platform gives no clipboard, macOS yet among them, or while sixteen reads wait.
    ///
    /// The program that holds the text gives it at its own pace, the loop turning meanwhile. It is
    /// given up, and the read answered with no text, past 16 MiB, or as many units of Windows'
    /// UTF-16; on Linux, after 5 seconds of silence or 30 in all; on Windows, once the system gives
    /// it up, after 30 seconds, the reads asked meanwhile waiting their turn.
    pub fn read_clipboard(&mut self) -> Option<ClipboardRead> {
        self.platform.read_clipboard()
    }
}

/// Why the layer stopped: the window could not open, or the platform's connection broke.
#[derive(Debug)]
pub struct Error(String);

impl Error {
    fn new(what: &str, cause: impl fmt::Display) -> Self {
        Self(format!("{what}: {cause}"))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Opens a first window as `opening` says, [`WindowId::FIRST`], and runs the platform's loop,
/// calling `handler` back, until a turn ends it or the platform fails; hands `handler` back with
/// how the run ended. The first
/// termination signal reaches the handler as [`Happened::terminated`]; a second, half a second or
/// more later, ends the process with [`EXIT_TERMINATED`].
///
/// On Linux, it opens the window on the Wayland compositor that `WAYLAND_DISPLAY` or
/// `WAYLAND_SOCKET` names, and where none is named or the one named cannot open it, on the X server
/// that `DISPLAY` names (`docs/adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md`).
/// On Windows, it opens a window of Win32, and never returns when the session ends
/// ([`Handler::session_ends`])
/// (`docs/adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md`).
/// On macOS, it opens a window of AppKit's, on the program's main thread alone, from macOS 15, and
/// never returns when the session ends
/// (`docs/adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md`).
///
/// # Errors
///
/// When the first window cannot open, before [`Handler::opened`], or when the platform fails during
/// the run, after [`Handler::closing`].
pub fn run<H: Handler>(opening: Opening, handler: H) -> (H, Result<(), Error>) {
    #[cfg(target_os = "linux")]
    {
        let named = |variable| std::env::var_os(variable).is_some_and(|value| !value.is_empty());
        let mut failed: Option<Error> = None;
        if named("WAYLAND_DISPLAY") || named("WAYLAND_SOCKET") {
            match wayland::Platform::open(opening.clone()) {
                Ok(platform) => return running::run(Ok(platform), handler),
                Err(error) => {
                    tracing::warn!(%error, "the window could not open on Wayland");
                    failed = Some(error);
                }
            }
        }
        if named("DISPLAY") {
            match x11::Platform::open(opening) {
                Ok(platform) => return running::run(Ok(platform), handler),
                Err(error) => {
                    failed = Some(match failed {
                        Some(wayland) => Error(format!("{wayland}; then on X11, {error}")),
                        None => error,
                    });
                }
            }
        }
        let error = failed.unwrap_or_else(|| {
            Error(
                "no display: neither WAYLAND_DISPLAY, WAYLAND_SOCKET nor DISPLAY names one"
                    .to_owned(),
            )
        });
        (handler, Err(error))
    }
    #[cfg(windows)]
    {
        running::run(windows::Platform::open(opening), handler)
    }
    #[cfg(target_os = "macos")]
    {
        running::run(macos::Platform::open(opening), handler)
    }
}
