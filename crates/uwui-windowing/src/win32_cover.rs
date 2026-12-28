//! Whether other windows cover a window on Windows
//! (`docs/adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md`):
//! which windows cover, what Windows' events mean for it, and when the window is held, by Win32's
//! numbers alone, so that it is compiled and tested on every platform. Windows' layer
//! (`windows::cover`) reads the windows, their order and the events from Win32.
//!
//! - *Which windows cover* ([`covers`]): Chromium's rule, a window shown, opaque and rectangular,
//!   but no tool window, no layered window that is translucent or keyed, no window of an empty or
//!   complex region, no cloaked one, no acrylic one, and no popup, but the taskbar and a popup that
//!   fills its display: not topmost, without a layer, with its redirection bitmap, of no class of
//!   the shell's, in the foreground. Its rectangle is its frame's, without the invisible borders,
//!   within its region, a maximized window's within its display's work area.
//! - *What is seen of the window* ([`walk`]): its client area within the displays, each window
//!   above it that covers taking its rectangle away. A walk that cannot tell answers seen: no
//!   display, an empty client area, the window not found among the windows, too many holes.
//! - *Windows' events* ([`classify`]): those of windows of other programs that may cover or
//!   uncover; a popup's ignored but the taskbar's and a display's filler's, as are a child window's.
//! - *When the window is held* ([`Watch`]): once two walks a quarter of a second apart at least find
//!   it covered, so that a window fading in over it has drawn; released at once by what can only
//!   uncover it; walked again while held, a quarter, a half and a whole second after, then every
//!   two seconds, against an event that Windows did not tell. Its verdict lives only while the host
//!   draws, the events heard: once the host rests, the window is seen.

use std::time::Duration;

use uwui_types::time::Instant;

// Win32's numbers, which `windows-sys` declares only on Windows; a test there checks each.

// The events of `SetWinEventHook`.
pub(crate) const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
pub(crate) const EVENT_SYSTEM_CAPTUREEND: u32 = 0x0009;
pub(crate) const EVENT_SYSTEM_MOVESIZESTART: u32 = 0x000A;
pub(crate) const EVENT_SYSTEM_MOVESIZEEND: u32 = 0x000B;
pub(crate) const EVENT_SYSTEM_MINIMIZESTART: u32 = 0x0016;
pub(crate) const EVENT_SYSTEM_MINIMIZEEND: u32 = 0x0017;
pub(crate) const EVENT_OBJECT_DESTROY: u32 = 0x8001;
pub(crate) const EVENT_OBJECT_SHOW: u32 = 0x8002;
pub(crate) const EVENT_OBJECT_HIDE: u32 = 0x8003;
pub(crate) const EVENT_OBJECT_STATECHANGE: u32 = 0x800A;
pub(crate) const EVENT_OBJECT_LOCATIONCHANGE: u32 = 0x800B;
pub(crate) const EVENT_OBJECT_CLOAKED: u32 = 0x8017;
pub(crate) const EVENT_OBJECT_UNCLOAKED: u32 = 0x8018;

// The window's styles, `GWL_STYLE`'s and `GWL_EXSTYLE`'s.
pub(crate) const WS_POPUP: u32 = 0x8000_0000;
pub(crate) const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub(crate) const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
pub(crate) const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub(crate) const WS_EX_LAYERED: u32 = 0x0008_0000;
pub(crate) const WS_EX_NOREDIRECTIONBITMAP: u32 = 0x0020_0000;

// A layered window's attributes, `GetLayeredWindowAttributes`' flags.
pub(crate) const LWA_COLORKEY: u32 = 0x1;
pub(crate) const LWA_ALPHA: u32 = 0x2;

// The kinds of a window's region, as `GetWindowRgnBox` answers: none set, empty, a rectangle;
// any other, `COMPLEXREGION`, more than one.
pub(crate) const REGION_NONE: i32 = 0;
pub(crate) const NULLREGION: i32 = 1;
pub(crate) const SIMPLEREGION: i32 = 2;

// The system's backdrop drawn behind a window, `DWMWA_SYSTEMBACKDROP_TYPE`'s: acrylic, through
// which what lies behind shows blurred.
pub(crate) const DWMSBT_TRANSIENTWINDOW: u32 = 3;

/// A rectangle of the screen, in physical pixels: its left and top edges within it, its right and
/// bottom edges without, as Win32's `RECT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rect {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}

impl Rect {
    pub(crate) fn is_empty(self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    /// The part of this rectangle within `other`: none where they do not overlap.
    pub(crate) fn within(self, other: Self) -> Option<Self> {
        let common = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (!common.is_empty()).then_some(common)
    }

    /// This rectangle moved by `by`, its left and top.
    fn moved(self, by: [i32; 2]) -> Self {
        Self {
            left: self.left.saturating_add(by[0]),
            top: self.top.saturating_add(by[1]),
            right: self.right.saturating_add(by[0]),
            bottom: self.bottom.saturating_add(by[1]),
        }
    }
}

/// The classes of the windows in which the shell shows the other windows' live previews. In Windows
/// 11's shell and Windows Server 2025's, Alt+Tab's, the tasks' view, the taskbar's and Snap
/// Assist's are all `XamlExplorerHostIslandWindow`s; in Windows 10's, Alt+Tab's is
/// `MultitaskingViewFrame` and the taskbar's `TaskListThumbnailWnd`.
pub(crate) const PREVIEWS: [&str; 3] = [
    "XamlExplorerHostIslandWindow",
    "MultitaskingViewFrame",
    "TaskListThumbnailWnd",
];

/// A window's class, as far as the rule tells classes apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    /// The taskbar, `Shell_TrayWnd`, which covers though a tool window.
    Taskbar,
    /// A view of the windows' live previews, [`PREVIEWS`]: while one shows, no window is held.
    Previews,
    /// Another surface of the shell's that may fill a display and show what lies behind it: the
    /// start menu, search and the notifications (`Windows.UI.Core.CoreWindow`).
    Shell,
    Other,
}

impl Class {
    /// The class named `name`, as `GetClassNameW` gives it.
    pub(crate) fn named(name: &[u16]) -> Self {
        let is = |class: &str| name.iter().copied().eq(class.encode_utf16());
        if is("Shell_TrayWnd") {
            Self::Taskbar
        } else if PREVIEWS.into_iter().any(is) {
            Self::Previews
        } else if is("Windows.UI.Core.CoreWindow") {
            Self::Shell
        } else {
            Self::Other
        }
    }
}

/// A window's region, which limits what of it is shown, as `GetWindowRgnBox` tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Region {
    /// None set: all of the window shows.
    Whole,
    /// Nothing of the window shows.
    Empty,
    /// One rectangle, from the window's top left corner.
    Simple(Rect),
    /// More than one rectangle.
    Complex,
}

impl Region {
    /// The region of `kind`, as `GetWindowRgnBox` answers, whose box is `bounds`.
    pub(crate) fn of(kind: i32, bounds: Rect) -> Self {
        match kind {
            REGION_NONE => Self::Whole,
            NULLREGION => Self::Empty,
            SIMPLEREGION => Self::Simple(bounds),
            _ => Self::Complex,
        }
    }
}

/// A display: all of it, and what windows that fill it without hiding the taskbar take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Display {
    pub(crate) whole: Rect,
    pub(crate) work: Rect,
}

/// What the rule reads of a top-level window, which Windows' layer reads from Win32 as it is asked,
/// the dearest last.
pub(crate) trait Window {
    /// Whether it and its owners are shown, `IsWindowVisible`.
    fn visible(&self) -> bool;
    fn minimized(&self) -> bool;
    fn maximized(&self) -> bool;
    fn style(&self) -> u32;
    fn ex_style(&self) -> u32;
    fn class(&self) -> Class;
    /// A layered window's alpha and flags, none where Windows does not say, as for a window that
    /// `UpdateLayeredWindow` draws.
    fn layered(&self) -> Option<(u8, u32)>;
    /// Its rectangle, its invisible borders included; none where Windows does not say.
    fn outer(&self) -> Option<Rect>;
    fn region(&self) -> Region;
    fn cloaked(&self) -> bool;
    fn backdrop(&self) -> u32;
    /// Its frame's rectangle, without its invisible borders, `DWMWA_EXTENDED_FRAME_BOUNDS`.
    fn frame(&self) -> Option<Rect>;
    /// The display that holds most of it.
    fn display(&self) -> Option<Display>;
    fn foreground(&self) -> bool;
}

/// The part of the screen that `window` hides, where it covers what lies behind it and meets
/// `area`, the window followed: none where it does not. The cheapest reads come first, and a
/// window that misses `area` reads no more.
pub(crate) fn covers(window: &impl Window, area: Rect) -> Option<Rect> {
    if !window.visible() || window.minimized() {
        return None;
    }
    let ex_style = window.ex_style();
    if ex_style & WS_EX_TRANSPARENT != 0 {
        return None;
    }
    if ex_style & WS_EX_TOOLWINDOW != 0 && window.class() != Class::Taskbar {
        return None;
    }
    if ex_style & WS_EX_LAYERED != 0 {
        let (alpha, flags) = window.layered()?;
        if (flags & LWA_ALPHA != 0 && alpha < u8::MAX) || flags & LWA_COLORKEY != 0 {
            return None;
        }
    }
    let outer = window.outer().filter(|outer| !outer.is_empty())?;
    outer.within(area)?;
    let shown = match window.region() {
        Region::Whole => None,
        Region::Simple(bounds) => Some(bounds.moved([outer.left, outer.top])),
        Region::Empty | Region::Complex => return None,
    };
    if window.cloaked() || window.backdrop() == DWMSBT_TRANSIENTWINDOW {
        return None;
    }
    let display = || window.display();
    if window.style() & WS_POPUP != 0 && window.class() != Class::Taskbar {
        // A menu, a tooltip, a dialog of the system's: passing, or showing what lies behind. Only a
        // borderless window that fills its display covers, as a game's or a video's.
        let hides = match shown {
            Some(shown) => outer.within(shown)?,
            None => outer,
        };
        return fills_its_display(window, ex_style, outer, display()?).then_some(hides);
    }
    let mut hides = window.frame().unwrap_or(outer);
    if window.maximized() {
        // Its borders lie beyond its display: within the work area, a window that fills the
        // display covers it.
        hides = hides.within(display()?.work)?;
    }
    if let Some(shown) = shown {
        hides = hides.within(shown)?;
    }
    Some(hides)
}

/// Whether a popup window, whose rectangle is `outer` on `display`, is a borderless window that
/// fills its display, which the person looks at.
fn fills_its_display(window: &impl Window, ex_style: u32, outer: Rect, display: Display) -> bool {
    ex_style & (WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_NOREDIRECTIONBITMAP) == 0
        && outer == display.whole
        && window.class() == Class::Other
        && window.foreground()
}

/// The most rectangles that what is seen of a window is kept as: a window seen through more holes
/// than that is counted as seen, and draws.
const MOST_PARTS: usize = 256;

/// What is still seen of a window: rectangles that do not overlap.
#[derive(Debug)]
pub(crate) struct Seen {
    parts: Vec<Rect>,
}

impl Seen {
    /// The part of `area` that `displays` show, displays that do not overlap.
    pub(crate) fn new(area: Rect, displays: impl IntoIterator<Item = Rect>) -> Self {
        Self {
            parts: displays
                .into_iter()
                .filter_map(|display| area.within(display))
                .collect(),
        }
    }

    /// Takes `cover` away from what is seen. False once what is left would be more than
    /// [`MOST_PARTS`] rectangles: what was seen is then kept as it was, and the window is to be
    /// counted as seen.
    pub(crate) fn take(&mut self, cover: Rect) -> bool {
        if cover.is_empty() || !self.parts.iter().any(|part| part.within(cover).is_some()) {
            return true;
        }
        let mut left = Vec::with_capacity(self.parts.len() + 4);
        for &part in &self.parts {
            match part.within(cover) {
                None => left.push(part),
                Some(common) => left.extend(
                    [
                        // Above the cover, across the part's width.
                        Rect {
                            bottom: common.top,
                            ..part
                        },
                        // Below it.
                        Rect {
                            top: common.bottom,
                            ..part
                        },
                        // Beside it, on its left, then on its right, between the two.
                        Rect {
                            top: common.top,
                            right: common.left,
                            bottom: common.bottom,
                            ..part
                        },
                        Rect {
                            left: common.right,
                            top: common.top,
                            bottom: common.bottom,
                            ..part
                        },
                    ]
                    .into_iter()
                    .filter(|rest| !rest.is_empty()),
                ),
            }
            if left.len() > MOST_PARTS {
                return false;
            }
        }
        self.parts = left;
        true
    }

    /// Whether nothing is seen.
    pub(crate) fn is_none(&self) -> bool {
        self.parts.is_empty()
    }

    /// How many pixels are seen.
    #[cfg(test)]
    fn pixels(&self) -> i64 {
        self.parts
            .iter()
            .map(|part| i64::from(part.right - part.left) * i64::from(part.bottom - part.top))
            .sum()
    }
}

/// A top-level window, by its handle's number.
pub(crate) type Handle = isize;

/// What a walk found: whether the window is covered, and the windows that cover it, each with what
/// it hides.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Walked {
    pub(crate) covered: bool,
    pub(crate) covers: Vec<(Handle, Rect)>,
}

/// Walks the windows `above` the one followed, from the topmost down, each taking away what it
/// covers of the client `area` within `displays`, but the window `moving` under the person's hand.
/// Seen where nothing is: no display, an empty area, or a walk that did not reach the window
/// followed (`reached`), which then lies nowhere among the windows; and where too many holes are
/// left.
pub(crate) fn walk<W: Window>(
    area: Rect,
    displays: &[Rect],
    above: impl IntoIterator<Item = (Handle, W)>,
    reached: bool,
    moving: Option<Handle>,
) -> Walked {
    let mut walked = Walked::default();
    let mut seen = Seen::new(area, displays.iter().copied());
    if !reached || seen.is_none() {
        return walked;
    }
    for (handle, window) in above {
        if Some(handle) == moving {
            continue;
        }
        let Some(hides) = covers(&window, area) else {
            continue;
        };
        walked.covers.push((handle, hides));
        if !seen.take(hides) {
            return walked;
        }
        if seen.is_none() {
            walked.covered = true;
            return walked;
        }
    }
    walked
}

/// What an event of Windows, or of the window's own, tells the watch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// Something changed that may cover or uncover the window: a walk soon.
    Changed,
    /// A window moved or changed its state, which does not count while another moves under the
    /// person's hand.
    Located,
    /// What can only uncover the window: a window that covered it went, hid, was minimized or
    /// cloaked; a view of the windows' live previews showed; the window itself raised, moved or
    /// sized, its display's state or the system resumed; the pointer found on it. Released at once,
    /// then a walk soon.
    Uncovered,
    /// The person began to move or size another window, which counts not until it ends; it covered
    /// the window, or not.
    MoveStarted {
        window: Handle,
        covered: bool,
    },
    MoveEnded,
    /// The person began to move or size the window itself, which is then seen until it ends.
    OwnMoveStarted,
    OwnMoveEnded,
}

/// What an event of Windows, of `kind` on a top-level `window`, means for the window followed,
/// whose client area is `area`, `covered` what the window hid of it at the last walk, none where it
/// did not cover: none where it means nothing. Each event comes from another program's window.
pub(crate) fn classify(
    kind: u32,
    handle: Handle,
    window: &impl Window,
    covered: Option<Rect>,
    area: Rect,
) -> Option<Event> {
    match kind {
        // A window that went reads nothing: its last walk tells.
        EVENT_OBJECT_DESTROY => return covered.map(|_| Event::Uncovered),
        EVENT_OBJECT_SHOW | EVENT_OBJECT_UNCLOAKED if window.class() == Class::Previews => {
            return Some(Event::Uncovered);
        }
        EVENT_OBJECT_HIDE | EVENT_OBJECT_CLOAKED if window.class() == Class::Previews => {
            return Some(Event::Changed);
        }
        EVENT_OBJECT_HIDE | EVENT_SYSTEM_MINIMIZESTART | EVENT_OBJECT_CLOAKED => {
            return covered.map(|_| Event::Uncovered);
        }
        EVENT_SYSTEM_MOVESIZESTART => {
            return Some(Event::MoveStarted {
                window: handle,
                covered: covered.is_some(),
            });
        }
        EVENT_SYSTEM_MOVESIZEEND => return Some(Event::MoveEnded),
        _ => {}
    }
    // A window that covered may stop covering, whatever its shape now.
    if covered.is_none() && !may_cover(window) {
        return None;
    }
    match kind {
        EVENT_OBJECT_LOCATIONCHANGE => {
            // A window's every repaint may tell its place, as a layered one's: only a change that
            // may cover or uncover counts.
            (covers(window, area) != covered).then_some(Event::Located)
        }
        EVENT_OBJECT_STATECHANGE => Some(Event::Located),
        EVENT_OBJECT_SHOW
        | EVENT_SYSTEM_FOREGROUND
        | EVENT_SYSTEM_CAPTUREEND
        | EVENT_SYSTEM_MINIMIZEEND
        | EVENT_OBJECT_UNCLOAKED => Some(Event::Changed),
        _ => None,
    }
}

/// Whether the events of `window` may tell a change that covers: not a popup's, a menu's or a
/// tooltip's, which come by the hundred, but the taskbar's and those of a borderless window that
/// fills its display.
fn may_cover(window: &impl Window) -> bool {
    if window.style() & WS_POPUP == 0 || window.class() == Class::Taskbar {
        return true;
    }
    let (Some(outer), Some(display)) = (window.outer(), window.display()) else {
        return false;
    };
    outer == display.whole
}

/// How long after an event the windows are walked: a frame at 60 a second, or ten frames while a
/// window moves under the person's hand, whose moves come by the hundred.
const AFTER_AN_EVENT: Duration = Duration::from_millis(16);
const WHILE_ONE_MOVES: Duration = Duration::from_millis(100);

/// How long apart two walks must find the window covered before it is held.
const CONFIRMED_AFTER: Duration = Duration::from_millis(250);

/// The gaps between the walks made while the window is held, the last repeated, against an event
/// that Windows did not tell: a quarter, a half and a whole second after the hold, then every two
/// seconds.
const NET: [Duration; 4] = [
    Duration::from_millis(250),
    Duration::from_millis(250),
    Duration::from_millis(500),
    Duration::from_secs(2),
];

/// How long after a walk that found the window previewed the windows are walked again, against a
/// view whose end Windows did not tell.
const WHILE_PREVIEWED: Duration = Duration::from_secs(2);

/// Whether the window followed is held as covered, and when to walk the windows: the rules of the
/// cover's thread, without Win32.
#[derive(Debug, Default)]
pub(crate) struct Watch {
    /// Whether the host draws, the events heard.
    watching: bool,
    /// The verdict told to the window.
    covered: bool,
    /// When the first of the walks in a row that found the window covered came.
    covered_since: Option<Instant>,
    walk_at: Option<Instant>,
    /// The walks made while held since the hold or the last event, which space the net's.
    net: usize,
    /// Another window that the person moves or sizes.
    moving: Option<Handle>,
    /// Whether the person moves or sizes the window itself.
    own_moving: bool,
}

impl Watch {
    /// The host draws, or rests: a change starts the watch, which hooks the events and walks at
    /// once, or ends it, which unhooks them, the window then seen. True where the watch started or
    /// ended.
    pub(crate) fn want(&mut self, draws: bool, now: Instant) -> bool {
        if draws == self.watching {
            return false;
        }
        *self = Self {
            watching: draws,
            walk_at: draws.then_some(now),
            ..Self::default()
        };
        true
    }

    pub(crate) fn watching(&self) -> bool {
        self.watching
    }

    /// Whether the window is held as covered.
    pub(crate) fn covered(&self) -> bool {
        self.covered
    }

    /// The window that the person moves or sizes, left out of the walk.
    pub(crate) fn moving(&self) -> Option<Handle> {
        self.moving
    }

    /// When to walk the windows next.
    pub(crate) fn walk_at(&self) -> Option<Instant> {
        self.walk_at
    }

    pub(crate) fn due(&self, now: Instant) -> bool {
        self.walk_at.is_some_and(|at| now >= at)
    }

    /// Takes `event` in: whether the window is now covered, where it changed.
    pub(crate) fn event(&mut self, event: Event, now: Instant) -> Option<bool> {
        if !self.watching {
            return None;
        }
        let was = self.covered;
        match event {
            Event::Located if self.moving.is_some() => return None,
            Event::Changed | Event::Located => self.walk_soon(now),
            Event::Uncovered => {
                self.release();
                self.walk_soon(now);
            }
            Event::MoveStarted { window, covered } => {
                self.moving = Some(window);
                if covered {
                    self.release();
                }
                self.walk_soon(now);
            }
            Event::MoveEnded => {
                self.moving = None;
                self.walk_soon(now);
            }
            Event::OwnMoveStarted => {
                self.own_moving = true;
                self.release();
            }
            Event::OwnMoveEnded => {
                self.own_moving = false;
                self.walk_soon(now);
            }
        }
        if !matches!(
            event,
            Event::Located | Event::MoveStarted { .. } | Event::MoveEnded
        ) {
            // Any other event: the move's end was missed, or came out of order.
            self.moving = None;
        }
        (self.covered != was).then_some(self.covered)
    }

    /// Takes in a walk that found the window `covered` or not, at `now`: whether the window is now
    /// covered, where it changed.
    pub(crate) fn walked(&mut self, covered: bool, now: Instant) -> Option<bool> {
        if !self.watching {
            return None;
        }
        self.walk_at = None;
        let was = self.covered;
        if !covered || self.own_moving {
            self.release();
        } else if self.covered {
            let gap = NET[self.net.min(NET.len() - 1)];
            self.net += 1;
            self.walk_at = Some(now + gap);
        } else {
            match self.covered_since {
                Some(since) if now - since >= CONFIRMED_AFTER => {
                    self.covered = true;
                    self.walk_at = Some(now + NET[0]);
                    self.net = 1;
                }
                Some(since) => self.walk_at = Some(since + CONFIRMED_AFTER),
                None => {
                    self.covered_since = Some(now);
                    self.walk_at = Some(now + CONFIRMED_AFTER);
                }
            }
        }
        (self.covered != was).then_some(self.covered)
    }

    /// Takes in a walk that found the window covered while a view of the windows' live previews
    /// shows it, at `now`: seen, then walked again until the view goes. Whether the window is now
    /// covered, where it changed.
    pub(crate) fn previewed(&mut self, now: Instant) -> Option<bool> {
        let told = self.walked(false, now);
        if self.watching && !self.own_moving {
            self.walk_at = Some(now + WHILE_PREVIEWED);
        }
        told
    }

    /// The window seen, a hold to be confirmed anew.
    fn release(&mut self) {
        self.covered = false;
        self.covered_since = None;
        self.net = 0;
    }

    /// A walk after an event, unless one comes sooner; the net's series starts again.
    fn walk_soon(&mut self, now: Instant) {
        if self.own_moving {
            return;
        }
        let delay = if self.moving.is_some() {
            WHILE_ONE_MOVES
        } else {
            AFTER_AN_EVENT
        };
        let at = now + delay;
        self.walk_at = Some(self.walk_at.map_or(at, |soon| soon.min(at)));
        self.net = 0;
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    const DISPLAY: Rect = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    const WORK: Rect = Rect {
        bottom: 1032,
        ..DISPLAY
    };

    /// A window as a test writes it: an ordinary one, framed, shown, opaque, its invisible borders
    /// 7 pixels wide, at `frame`.
    #[derive(Clone)]
    struct Fake {
        visible: bool,
        minimized: bool,
        maximized: bool,
        style: u32,
        ex_style: u32,
        class: Class,
        layered: Option<(u8, u32)>,
        outer: Option<Rect>,
        region: Region,
        cloaked: bool,
        backdrop: u32,
        frame: Option<Rect>,
        foreground: bool,
        /// How many of the dear reads were made: the frame, the cloak, the backdrop.
        dear_reads: Cell<u32>,
    }

    fn framed(frame: Rect) -> Fake {
        Fake {
            visible: true,
            minimized: false,
            maximized: false,
            style: 0,
            ex_style: 0,
            class: Class::Other,
            layered: None,
            outer: Some(rect(
                frame.left - 7,
                frame.top,
                frame.right + 7,
                frame.bottom + 7,
            )),
            region: Region::Whole,
            cloaked: false,
            backdrop: 0,
            frame: Some(frame),
            foreground: false,
            dear_reads: Cell::new(0),
        }
    }

    /// A borderless popup at `outer`, in the foreground.
    fn popup(outer: Rect) -> Fake {
        Fake {
            style: WS_POPUP,
            outer: Some(outer),
            frame: Some(outer),
            foreground: true,
            ..framed(outer)
        }
    }

    impl Window for Fake {
        fn visible(&self) -> bool {
            self.visible
        }
        fn minimized(&self) -> bool {
            self.minimized
        }
        fn maximized(&self) -> bool {
            self.maximized
        }
        fn style(&self) -> u32 {
            self.style
        }
        fn ex_style(&self) -> u32 {
            self.ex_style
        }
        fn class(&self) -> Class {
            self.class
        }
        fn layered(&self) -> Option<(u8, u32)> {
            self.layered
        }
        fn outer(&self) -> Option<Rect> {
            self.outer
        }
        fn region(&self) -> Region {
            self.region
        }
        fn cloaked(&self) -> bool {
            self.dear_reads.set(self.dear_reads.get() + 1);
            self.cloaked
        }
        fn backdrop(&self) -> u32 {
            self.dear_reads.set(self.dear_reads.get() + 1);
            self.backdrop
        }
        fn frame(&self) -> Option<Rect> {
            self.dear_reads.set(self.dear_reads.get() + 1);
            self.frame
        }
        fn display(&self) -> Option<Display> {
            Some(Display {
                whole: DISPLAY,
                work: WORK,
            })
        }
        fn foreground(&self) -> bool {
            self.foreground
        }
    }

    const AREA: Rect = Rect {
        left: 100,
        top: 100,
        right: 500,
        bottom: 400,
    };

    #[test]
    fn an_ordinary_window_hides_its_frame_without_its_invisible_borders() {
        let frame = rect(50, 50, 600, 450);
        assert_eq!(covers(&framed(frame), AREA), Some(frame));
        // Where Windows tells no frame: its rectangle, borders and all.
        let bare = Fake {
            frame: None,
            ..framed(frame)
        };
        assert_eq!(covers(&bare, AREA), bare.outer);
        // Topmost: as any other.
        let topmost = Fake {
            ex_style: WS_EX_TOPMOST,
            ..framed(frame)
        };
        assert_eq!(covers(&topmost, AREA), Some(frame));
    }

    #[test]
    fn hidden_minimized_cloaked_clicked_through_and_tool_windows_cover_nothing() {
        let frame = rect(50, 50, 600, 450);
        let none = [
            Fake {
                visible: false,
                ..framed(frame)
            },
            Fake {
                minimized: true,
                ..framed(frame)
            },
            Fake {
                cloaked: true,
                ..framed(frame)
            },
            Fake {
                ex_style: WS_EX_TRANSPARENT,
                ..framed(frame)
            },
            Fake {
                ex_style: WS_EX_TOOLWINDOW,
                ..framed(frame)
            },
            Fake {
                outer: Some(rect(50, 50, 50, 450)),
                ..framed(frame)
            },
            Fake {
                outer: None,
                ..framed(frame)
            },
        ];
        for window in none {
            assert_eq!(covers(&window, AREA), None);
        }
        // The taskbar, a tool window and a popup, covers.
        let taskbar = Fake {
            ex_style: WS_EX_TOOLWINDOW,
            style: WS_POPUP,
            class: Class::Taskbar,
            ..framed(rect(0, 1032, 1920, 1080))
        };
        let area = rect(0, 900, 1920, 1080);
        assert_eq!(covers(&taskbar, area), Some(rect(0, 1032, 1920, 1080)));
    }

    #[test]
    fn a_layered_window_covers_only_where_it_says_that_it_is_opaque() {
        let frame = rect(50, 50, 600, 450);
        let layered = |attributes| Fake {
            ex_style: WS_EX_LAYERED,
            layered: attributes,
            ..framed(frame)
        };
        assert_eq!(covers(&layered(Some((255, LWA_ALPHA))), AREA), Some(frame));
        assert_eq!(covers(&layered(Some((0, 0))), AREA), Some(frame));
        assert_eq!(covers(&layered(Some((254, LWA_ALPHA))), AREA), None);
        assert_eq!(covers(&layered(Some((255, LWA_COLORKEY))), AREA), None);
        // Drawn by `UpdateLayeredWindow`, whose alpha may be any pixel's.
        assert_eq!(covers(&layered(None), AREA), None);
    }

    #[test]
    fn a_windows_region_and_its_backdrop_limit_what_it_hides() {
        let frame = rect(50, 50, 600, 450);
        let with = |region| Fake {
            region,
            ..framed(frame)
        };
        assert_eq!(covers(&with(Region::Empty), AREA), None);
        assert_eq!(covers(&with(Region::Complex), AREA), None);
        // A rectangle of its own, from its rectangle's top left corner, 43 across and 50 down:
        // 93 to 293 across, 50 to 250 down.
        let region = Region::Simple(rect(50, 0, 250, 200));
        assert_eq!(covers(&with(region), AREA), Some(rect(93, 50, 293, 250)));
        // Acrylic, through which what lies behind shows.
        let acrylic = Fake {
            backdrop: DWMSBT_TRANSIENTWINDOW,
            ..framed(frame)
        };
        assert_eq!(covers(&acrylic, AREA), None);
        assert_eq!(
            covers(
                &Fake {
                    backdrop: 2,
                    ..framed(frame)
                },
                AREA
            ),
            Some(frame)
        );
    }

    #[test]
    fn a_maximized_window_hides_its_displays_work_area_alone() {
        let maximized = Fake {
            maximized: true,
            ..framed(rect(-8, -8, 1928, 1040))
        };
        assert_eq!(covers(&maximized, AREA), Some(WORK));
    }

    #[test]
    fn a_window_away_from_the_area_reads_nothing_dear() {
        let away = framed(rect(1000, 600, 1200, 800));
        assert_eq!(covers(&away, AREA), None);
        assert_eq!(away.dear_reads.get(), 0);
    }

    #[test]
    fn a_popup_covers_only_as_a_borderless_window_that_fills_its_display() {
        assert_eq!(covers(&popup(DISPLAY), AREA), Some(DISPLAY));
        // Within its region.
        let shaped = Fake {
            region: Region::Simple(rect(0, 0, 960, 1080)),
            ..popup(DISPLAY)
        };
        assert_eq!(covers(&shaped, AREA), Some(rect(0, 0, 960, 1080)));
        let none = [
            // A menu, a dialog of the system's.
            popup(rect(50, 50, 600, 450)),
            Fake {
                foreground: false,
                ..popup(DISPLAY)
            },
            Fake {
                ex_style: WS_EX_TOPMOST,
                ..popup(DISPLAY)
            },
            Fake {
                ex_style: WS_EX_LAYERED,
                layered: Some((255, LWA_ALPHA)),
                ..popup(DISPLAY)
            },
            Fake {
                ex_style: WS_EX_NOREDIRECTIONBITMAP,
                ..popup(DISPLAY)
            },
            Fake {
                class: Class::Shell,
                ..popup(DISPLAY)
            },
            Fake {
                class: Class::Previews,
                ..popup(DISPLAY)
            },
        ];
        for window in none {
            assert_eq!(covers(&window, AREA), None, "{:?}", window.class);
        }
    }

    #[test]
    fn classes_are_told_by_their_names() {
        let name = |text: &str| text.encode_utf16().collect::<Vec<_>>();
        assert_eq!(Class::named(&name("Shell_TrayWnd")), Class::Taskbar);
        for previews in PREVIEWS {
            assert_eq!(Class::named(&name(previews)), Class::Previews, "{previews}");
        }
        assert_eq!(
            Class::named(&name("Windows.UI.Core.CoreWindow")),
            Class::Shell
        );
        assert_eq!(Class::named(&name("Shell_TrayWndX")), Class::Other);
        assert_eq!(Class::named(&name("")), Class::Other);
    }

    #[test]
    fn regions_are_read_from_their_kinds() {
        let bounds = rect(1, 2, 3, 4);
        assert_eq!(Region::of(REGION_NONE, bounds), Region::Whole);
        assert_eq!(Region::of(NULLREGION, bounds), Region::Empty);
        assert_eq!(Region::of(SIMPLEREGION, bounds), Region::Simple(bounds));
        assert_eq!(Region::of(3, bounds), Region::Complex);
    }

    #[test]
    fn only_what_the_displays_show_is_seen() {
        // Half off the display's right edge.
        let seen = Seen::new(rect(1820, 100, 2020, 200), [DISPLAY]);
        assert_eq!(seen.pixels(), 100 * 100);
        // Across two displays side by side, a gap of none between them.
        let right = rect(1920, 0, 3840, 1080);
        let seen = Seen::new(rect(1820, 100, 2020, 200), [DISPLAY, right]);
        assert_eq!(seen.pixels(), 200 * 100);
        // Off every display.
        assert!(Seen::new(rect(-300, 0, -100, 100), [DISPLAY]).is_none());
    }

    #[test]
    fn a_window_is_covered_once_its_covers_together_leave_nothing() {
        let area = rect(100, 100, 500, 400);
        let mut seen = Seen::new(area, [DISPLAY]);
        // Elsewhere: nothing changes.
        assert!(seen.take(rect(600, 600, 700, 700)));
        assert_eq!(seen.pixels(), 400 * 300);
        // Its middle: a ring is left.
        assert!(seen.take(rect(200, 200, 400, 300)));
        assert_eq!(seen.pixels(), 400 * 300 - 200 * 100);
        assert!(!seen.is_none());
        // Its left half, then its right half, each larger than the window.
        assert!(seen.take(rect(0, 0, 300, 1000)));
        assert!(!seen.is_none());
        assert!(seen.take(rect(300, 50, 900, 450)));
        assert!(seen.is_none());
    }

    #[test]
    fn a_strip_of_one_pixel_left_is_seen() {
        let mut seen = Seen::new(rect(100, 100, 500, 400), [DISPLAY]);
        assert!(seen.take(rect(100, 100, 499, 400)));
        assert_eq!(seen.pixels(), 300);
        assert!(seen.take(rect(499, 399, 500, 400)));
        assert_eq!(seen.pixels(), 299);
        assert!(seen.take(rect(499, 100, 500, 399)));
        assert!(seen.is_none());
    }

    #[test]
    fn empty_covers_and_areas_change_nothing() {
        let mut seen = Seen::new(rect(100, 100, 500, 400), [DISPLAY]);
        assert!(seen.take(rect(300, 300, 300, 500)));
        assert!(seen.take(rect(500, 100, 100, 400)));
        assert_eq!(seen.pixels(), 400 * 300);
        assert!(Seen::new(rect(100, 100, 100, 400), [DISPLAY]).is_none());
    }

    #[test]
    fn a_window_seen_through_too_many_holes_is_counted_as_seen() {
        let mut seen = Seen::new(rect(0, 0, 1000, 1000), [DISPLAY]);
        // Holes of one pixel on a grid, each splitting the parts around it.
        let mut refused = false;
        'grid: for row in 0..40 {
            for column in 0..40 {
                let [x, y] = [column * 20 + 5, row * 20 + 5];
                if !seen.take(rect(x, y, x + 1, y + 1)) {
                    refused = true;
                    break 'grid;
                }
            }
        }
        assert!(refused, "the parts grew without bound");
        assert!(seen.parts.len() <= MOST_PARTS);
        assert!(!seen.is_none());
    }

    #[test]
    fn a_walk_finds_the_window_covered_by_the_windows_above_it_together() {
        let left = framed(rect(0, 0, 300, 1080));
        let right = framed(rect(300, 0, 1920, 1080));
        let walked = walk(
            AREA,
            &[DISPLAY],
            [(1, left.clone()), (2, right.clone())],
            true,
            None,
        );
        assert!(walked.covered);
        assert_eq!(
            walked.covers,
            [(1, rect(0, 0, 300, 1080)), (2, rect(300, 0, 1920, 1080))]
        );
        // One of them left out: seen.
        let walked = walk(AREA, &[DISPLAY], [(1, left.clone())], true, None);
        assert!(!walked.covered);
        assert_eq!(walked.covers.len(), 1);
        // The one that the person moves, left out.
        let walked = walk(
            AREA,
            &[DISPLAY],
            [(1, left.clone()), (2, right.clone())],
            true,
            Some(2),
        );
        assert!(!walked.covered);
        // Windows that cover nothing of it are not kept.
        let away = framed(rect(1000, 600, 1200, 800));
        let walked = walk(AREA, &[DISPLAY], [(3, away)], true, None);
        assert_eq!(walked, Walked::default());
    }

    #[test]
    fn a_walk_that_cannot_tell_answers_seen() {
        let all = framed(DISPLAY);
        // No display.
        assert!(!walk(AREA, &[], [(1, all.clone())], true, None).covered);
        // An empty client area.
        let empty = rect(100, 100, 100, 400);
        assert!(!walk(empty, &[DISPLAY], [(1, all.clone())], true, None).covered);
        // The window not found among the windows.
        assert!(!walk(AREA, &[DISPLAY], [(1, all.clone())], false, None).covered);
        // Covered as it should be.
        assert!(walk(AREA, &[DISPLAY], [(1, all)], true, None).covered);
    }

    #[test]
    fn events_that_can_only_uncover_count_for_a_window_that_covered() {
        let window = framed(rect(50, 50, 600, 450));
        let covered = Some(rect(50, 50, 600, 450));
        for kind in [
            EVENT_OBJECT_DESTROY,
            EVENT_OBJECT_HIDE,
            EVENT_SYSTEM_MINIMIZESTART,
            EVENT_OBJECT_CLOAKED,
        ] {
            assert_eq!(
                classify(kind, 1, &window, covered, AREA),
                Some(Event::Uncovered)
            );
            assert_eq!(classify(kind, 1, &window, None, AREA), None);
        }
        assert_eq!(
            classify(EVENT_SYSTEM_MOVESIZESTART, 1, &window, covered, AREA),
            Some(Event::MoveStarted {
                window: 1,
                covered: true
            })
        );
    }

    #[test]
    fn events_that_may_cover_count_but_a_popups() {
        let window = framed(rect(50, 50, 600, 450));
        for kind in [
            EVENT_OBJECT_SHOW,
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_CAPTUREEND,
            EVENT_SYSTEM_MINIMIZEEND,
            EVENT_OBJECT_UNCLOAKED,
        ] {
            assert_eq!(classify(kind, 1, &window, None, AREA), Some(Event::Changed));
            // A menu's, a tooltip's.
            let menu = popup(rect(50, 50, 200, 300));
            assert_eq!(classify(kind, 1, &menu, None, AREA), None);
            // A borderless window that fills its display, and the taskbar.
            assert_eq!(
                classify(kind, 1, &popup(DISPLAY), None, AREA),
                Some(Event::Changed)
            );
            let taskbar = Fake {
                class: Class::Taskbar,
                ..popup(rect(0, 1032, 1920, 1080))
            };
            assert_eq!(
                classify(kind, 1, &taskbar, None, AREA),
                Some(Event::Changed)
            );
        }
        assert_eq!(
            classify(EVENT_OBJECT_STATECHANGE, 1, &window, None, AREA),
            Some(Event::Located)
        );
    }

    #[test]
    fn the_previews_views_shown_and_gone_are_told_whatever_their_style() {
        let previews = Fake {
            class: Class::Previews,
            ..popup(rect(200, 200, 1700, 800))
        };
        for (kind, told) in [
            (EVENT_OBJECT_SHOW, Event::Uncovered),
            (EVENT_OBJECT_UNCLOAKED, Event::Uncovered),
            (EVENT_OBJECT_HIDE, Event::Changed),
            (EVENT_OBJECT_CLOAKED, Event::Changed),
        ] {
            assert_eq!(classify(kind, 1, &previews, None, AREA), Some(told));
        }
    }

    #[test]
    fn a_location_counts_only_where_it_may_change_what_covers() {
        let frame = rect(50, 50, 600, 450);
        let window = framed(frame);
        // Still where it covered: a repaint.
        assert_eq!(
            classify(EVENT_OBJECT_LOCATIONCHANGE, 1, &window, Some(frame), AREA),
            None
        );
        // It moved.
        let moved = framed(rect(60, 50, 610, 450));
        assert_eq!(
            classify(EVENT_OBJECT_LOCATIONCHANGE, 1, &moved, Some(frame), AREA),
            Some(Event::Located)
        );
        // It did not cover, and comes over the area.
        assert_eq!(
            classify(EVENT_OBJECT_LOCATIONCHANGE, 1, &window, None, AREA),
            Some(Event::Located)
        );
        // It did not cover, and lies away.
        let away = framed(rect(1000, 600, 1200, 800));
        assert_eq!(
            classify(EVENT_OBJECT_LOCATIONCHANGE, 1, &away, None, AREA),
            None
        );
        // It lies over the area but covers nothing, translucent: its repaints count not.
        let translucent = Fake {
            ex_style: WS_EX_LAYERED,
            layered: Some((128, LWA_ALPHA)),
            ..framed(frame)
        };
        assert_eq!(
            classify(EVENT_OBJECT_LOCATIONCHANGE, 1, &translucent, None, AREA),
            None
        );
        // A borderless window that covered as it filled its display, now smaller: it no longer
        // covers, which counts, though a popup's events else count not.
        let shrunk = popup(rect(0, 0, 800, 600));
        assert_eq!(
            classify(EVENT_OBJECT_LOCATIONCHANGE, 1, &shrunk, Some(DISPLAY), AREA),
            Some(Event::Located)
        );
        assert_eq!(
            classify(EVENT_SYSTEM_FOREGROUND, 1, &shrunk, Some(DISPLAY), AREA),
            Some(Event::Changed)
        );
        assert_eq!(
            classify(EVENT_SYSTEM_FOREGROUND, 1, &shrunk, None, AREA),
            None
        );
    }

    fn at(millis: u64) -> Instant {
        Instant::from_nanos(millis * 1_000_000)
    }

    /// A watch started at 0 ms, whose first walk found the window covered.
    fn watching() -> Watch {
        let mut watch = Watch::default();
        assert!(watch.want(true, at(0)));
        assert!(watch.due(at(0)));
        assert_eq!(watch.walked(true, at(0)), None);
        watch
    }

    #[test]
    fn a_window_is_held_once_two_walks_a_quarter_second_apart_find_it_covered() {
        let mut watch = watching();
        assert!(!watch.covered());
        assert_eq!(watch.walk_at(), Some(at(250)));
        // An event's walk in between: not yet.
        assert_eq!(watch.event(Event::Changed, at(100)), None);
        assert_eq!(watch.walk_at(), Some(at(116)));
        assert_eq!(watch.walked(true, at(116)), None);
        assert_eq!(watch.walk_at(), Some(at(250)));
        assert_eq!(watch.walked(true, at(250)), Some(true));
        assert!(watch.covered());
        // A walk that finds it seen in between starts the count again.
        let mut watch = watching();
        assert_eq!(watch.walked(false, at(100)), None);
        assert_eq!(watch.walk_at(), None);
        assert_eq!(watch.walked(true, at(200)), None);
        assert_eq!(watch.walked(true, at(400)), None);
        assert_eq!(watch.walked(true, at(450)), Some(true));
    }

    /// A watch that holds the window since 250 ms.
    fn holding() -> Watch {
        let mut watch = watching();
        assert_eq!(watch.walked(true, at(250)), Some(true));
        watch
    }

    #[test]
    fn a_held_window_is_walked_again_a_quarter_a_half_a_whole_second_after_then_every_two() {
        let mut watch = holding();
        let mut now = 250;
        let mut walks = Vec::new();
        for _ in 0..6 {
            let next = watch.walk_at().expect("a walk while held");
            walks.push(next.as_nanos() / 1_000_000 - 250);
            now = next.as_nanos() / 1_000_000;
            assert_eq!(watch.walked(true, at(now)), None);
        }
        assert_eq!(walks, [250, 500, 1000, 3000, 5000, 7000]);
        // An event's walk starts the series again.
        assert_eq!(watch.event(Event::Changed, at(now + 100)), None);
        assert_eq!(watch.walk_at(), Some(at(now + 116)));
        assert_eq!(watch.walked(true, at(now + 116)), None);
        assert_eq!(watch.walk_at(), Some(at(now + 366)));
        // Found seen: released, no more walks.
        assert_eq!(watch.walked(false, at(now + 366)), Some(false));
        assert_eq!(watch.walk_at(), None);
    }

    #[test]
    fn what_can_only_uncover_releases_at_once_then_walks() {
        for event in [
            Event::Uncovered,
            Event::OwnMoveStarted,
            Event::MoveStarted {
                window: 1,
                covered: true,
            },
        ] {
            let mut watch = holding();
            assert_eq!(watch.event(event, at(300)), Some(false), "{event:?}");
            assert!(!watch.covered());
        }
        // Another window moved that did not cover: still held.
        let mut watch = holding();
        let moved = Event::MoveStarted {
            window: 1,
            covered: false,
        };
        assert_eq!(watch.event(moved, at(300)), None);
        assert!(watch.covered());
        assert_eq!(watch.walk_at(), Some(at(400)));
    }

    #[test]
    fn while_the_window_moves_it_is_never_held() {
        // No walk until its move ends.
        let mut watch = holding();
        watch.event(Event::OwnMoveStarted, at(300));
        assert_eq!(watch.event(Event::Changed, at(320)), None);
        assert_eq!(watch.walk_at(), Some(at(500)));
        assert_eq!(watch.walked(true, at(500)), None);
        assert_eq!(watch.walk_at(), None);
        assert_eq!(watch.event(Event::OwnMoveEnded, at(900)), None);
        assert_eq!(watch.walk_at(), Some(at(916)));
        // Nor where the walk finds it previewed.
        let mut watch = holding();
        watch.event(Event::OwnMoveStarted, at(300));
        assert_eq!(watch.previewed(at(500)), None);
        assert_eq!(watch.walk_at(), None);
    }

    #[test]
    fn while_a_view_previews_the_window_it_is_never_held() {
        // The view found by a walk, its showing not told.
        let mut watch = holding();
        assert_eq!(watch.previewed(at(500)), Some(false));
        assert_eq!(watch.walk_at(), Some(at(2500)));
        assert_eq!(watch.previewed(at(2500)), None);
        assert!(!watch.covered());
        // Its end told: walked soon, held once confirmed.
        assert_eq!(watch.event(Event::Changed, at(3000)), None);
        assert_eq!(watch.walk_at(), Some(at(3016)));
        assert_eq!(watch.walked(true, at(3016)), None);
        assert_eq!(watch.walked(true, at(3266)), Some(true));
        // Its end not told: found by the walk that comes, two seconds after the last.
        let mut watch = holding();
        watch.previewed(at(500));
        assert_eq!(watch.walked(true, at(2500)), None);
        assert_eq!(watch.walked(true, at(2750)), Some(true));
    }

    #[test]
    fn a_window_that_starts_to_draw_under_a_view_of_the_previews_is_not_held() {
        let mut watch = Watch::default();
        assert!(watch.want(true, at(0)));
        for walk in [0, 2000, 4000] {
            assert!(watch.due(at(walk)));
            assert_eq!(watch.previewed(at(walk)), None);
        }
        assert!(!watch.covered());
    }

    #[test]
    fn while_another_window_moves_its_locations_are_ignored_and_walks_wait_longer() {
        let mut watch = watching();
        watch.walked(false, at(10));
        let moved = Event::MoveStarted {
            window: 7,
            covered: false,
        };
        watch.event(moved, at(20));
        assert_eq!(watch.moving(), Some(7));
        assert_eq!(watch.walk_at(), Some(at(120)));
        assert_eq!(watch.walked(false, at(120)), None);
        assert_eq!(watch.event(Event::Located, at(130)), None);
        assert_eq!(watch.walk_at(), None);
        watch.event(Event::MoveEnded, at(500));
        assert_eq!(watch.moving(), None);
        assert_eq!(watch.walk_at(), Some(at(516)));
        // Another event while it moves: its end was missed.
        watch.event(moved, at(600));
        watch.event(Event::Changed, at(610));
        assert_eq!(watch.moving(), None);
    }

    #[test]
    fn the_verdict_lives_only_while_the_host_draws() {
        let mut watch = holding();
        // The host rests: unwatched, seen.
        assert!(watch.want(false, at(400)));
        assert!(!watch.covered());
        assert_eq!(watch.walk_at(), None);
        assert_eq!(watch.event(Event::Changed, at(410)), None);
        assert_eq!(watch.walked(true, at(420)), None);
        assert!(!watch.covered());
        // Told twice: nothing changes.
        assert!(!watch.want(false, at(430)));
        // It draws again: a walk at once, the hold confirmed anew.
        assert!(watch.want(true, at(500)));
        assert!(watch.due(at(500)));
        assert_eq!(watch.walked(true, at(500)), None);
        assert_eq!(watch.walked(true, at(750)), Some(true));
    }
}
