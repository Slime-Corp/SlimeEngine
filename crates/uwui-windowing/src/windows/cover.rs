//! Whether other windows cover each window of the layer, computed on one thread of the layer's
//! own for the process from Windows' events
//! (`docs/adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md`,
//! `docs/adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md`).
//!
//! Windows tells no window that others cover it. The thread hears the events of other programs'
//! windows through out-of-context WinEvent hooks, which Windows delivers within its calls that read
//! messages, then walks the windows above each one followed, from the topmost down, the windows'
//! order read once for all those due ([`crate::win32_cover`] holds the rules, without Win32). Each
//! window has its own watch: the windows above it count, the program's own among them, so that one
//! of its windows may cover another. The thread posts the layer's window of messages a message of
//! the layer's own, naming the window, as its verdict changes, and keeps the verdict where the
//! window reads it at each ask of the signal, so that a message lost to a full queue is healed.
//!
//! The hooks live only while the host draws a window that nothing else hides: while none draws,
//! the thread waits on its event alone and never wakes, and every window is seen. A window's own
//! changes, its activation, its moves and sizes, the pointer on it, a resume, its displays changed,
//! come from its procedure, not from the hooks, which skip the program's own events; the same
//! changes are told to the other windows' watches as the WinEvents that they stand for, which the
//! rules classify as another program's. Every rectangle is read in physical pixels, the thread aware
//! of each display's scale whatever the windows' own awareness. The table that the two threads
//! share is held only to copy or change a few values; the thread, as it ends, a panic's unwinding
//! included, leaves every window seen.
//!
//! `UWUI_COVERED_DRAWS`, set to a value neither empty nor `0`, starts no thread: a covered window
//! then draws.

#![expect(unsafe_code, reason = "Win32's calls, through windows-sys")]

use std::cell::{Cell, OnceCell, RefCell};
use std::io;
use std::os::windows::io::{AsRawHandle, OwnedHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use uwui_types::time::Instant;
use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WAIT_FAILED};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DWMWA_SYSTEMBACKDROP_TYPE};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, EnumDisplayMonitors, GetMonitorInfoW, GetWindowRgnBox, HDC, HMONITOR,
    MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, INFINITE};
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, DispatchMessageW, EnumWindows, FindWindowExW, GA_ROOT, GWL_EXSTYLE, GWL_STYLE,
    GetAncestor, GetClassNameW, GetClientRect, GetForegroundWindow, GetLayeredWindowAttributes,
    GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    IsZoomed, MSG, MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, OBJID_WINDOW, PM_REMOVE,
    PeekMessageW, QS_ALLINPUT, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};
use windows_sys::core::BOOL;

use super::life;
use super::timer::{self, Poster, Timer};
use crate::WindowId;
use crate::clock;
use crate::win32_cover::{
    self as rules, Class, Display, EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_SYSTEM_CAPTUREEND, Event, Handle, Rect, Region, Walked, Watch, Window as _,
};

/// The variable that, set to a value neither empty nor `0`, keeps a covered window drawing.
const COVERED_DRAWS: &str = "UWUI_COVERED_DRAWS";

/// The events heard while the host draws, of every program but this one: a window that takes the
/// foreground, a click that ends a capture as on the taskbar, a move or a resize by the person, a
/// window minimized or restored, one that goes, shows or hides, changes its state (maximized), is
/// cloaked or uncloaked.
const HEARD: [(u32, u32); 7] = [
    (
        rules::EVENT_SYSTEM_FOREGROUND,
        rules::EVENT_SYSTEM_FOREGROUND,
    ),
    (
        rules::EVENT_SYSTEM_CAPTUREEND,
        rules::EVENT_SYSTEM_CAPTUREEND,
    ),
    (
        rules::EVENT_SYSTEM_MOVESIZESTART,
        rules::EVENT_SYSTEM_MOVESIZEEND,
    ),
    (
        rules::EVENT_SYSTEM_MINIMIZESTART,
        rules::EVENT_SYSTEM_MINIMIZEEND,
    ),
    (rules::EVENT_OBJECT_DESTROY, rules::EVENT_OBJECT_HIDE),
    (
        rules::EVENT_OBJECT_STATECHANGE,
        rules::EVENT_OBJECT_STATECHANGE,
    ),
    (rules::EVENT_OBJECT_CLOAKED, rules::EVENT_OBJECT_UNCLOAKED),
];

/// The most processes whose windows' places are heard: those of the windows that covered at the
/// last walk. Beyond, a cover's move is found by the walks made while the window is held.
const MOST_PROCESSES: usize = 64;

/// The most events kept between two turns of the thread: beyond, they are taken as one change.
const MOST_EVENTS: usize = 1024;

/// The most windows above the one followed that a walk reads: beyond, the window is counted seen.
const MOST_WINDOWS: usize = 8192;

/// A window that the thread follows, as the windows' thread tells it.
struct Followed {
    id: WindowId,
    hwnd: Handle,
    /// Whether the host draws it and nothing else hides it.
    draws: bool,
    /// Whether the person moves or sizes it.
    own_moving: bool,
    /// Something of its own can only have uncovered it, since the thread's last turn.
    uncovered: bool,
    /// The verdict, which the window reads at each ask of the signal.
    covered: bool,
}

/// What the windows' thread tells the cover's, and the verdicts.
#[derive(Default)]
struct Table {
    followed: Vec<Followed>,
    /// Events of the program's own windows, which its hooks skip, each told to the other windows'
    /// watches: their kind, as a WinEvent's, and their window.
    own: Vec<(u32, Handle)>,
    /// Whether more came than were kept.
    own_overflowed: bool,
}

/// What the windows' thread and the cover's share.
struct Shared {
    /// Set at each change of the table, and to end the thread.
    wake: OwnedHandle,
    stop: AtomicBool,
    /// Held only to copy or change a few values, never across a call of Win32.
    table: Mutex<Table>,
}

impl Shared {
    fn wake(&self) {
        timer::set(&self.wake);
    }

    /// The table, as a thread that panicked holding it left it: each value in it stays one of its
    /// own.
    fn table(&self) -> MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes `window`'s entry, if followed, then wakes the thread.
    fn change(&self, window: WindowId, change: impl FnOnce(&mut Followed)) {
        if let Some(followed) = self
            .table()
            .followed
            .iter_mut()
            .find(|each| each.id == window)
        {
            change(followed);
        }
        self.wake();
    }
}

/// The thread that tells each window of the layer whether others cover it, the program's own among
/// them.
pub(super) struct Cover {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Cover {
    /// Starts the thread, which posts `messages` `message` as a window's verdict changes, its
    /// parameters the window's number and 1 where it is covered: none where `UWUI_COVERED_DRAWS`
    /// asks a covered window to draw.
    pub(super) fn start(messages: Poster, message: u32) -> io::Result<Option<Self>> {
        if std::env::var_os(COVERED_DRAWS).is_some_and(|value| !value.is_empty() && value != "0") {
            tracing::info!("{COVERED_DRAWS} is set: a window covered by others keeps drawing");
            return Ok(None);
        }
        let shared = Arc::new(Shared {
            wake: timer::event()?,
            stop: AtomicBool::new(false),
            table: Mutex::default(),
        });
        let thread = std::thread::Builder::new()
            .name("uwui cover".to_owned())
            .spawn({
                let shared = Arc::clone(&shared);
                move || run(&shared, messages, message)
            })?;
        Ok(Some(Self {
            shared,
            thread: Some(thread),
        }))
    }

    /// Follows `window`, whose handle is `hwnd`: seen until the host draws it.
    pub(super) fn follow(&self, window: WindowId, hwnd: HWND) {
        self.shared.table().followed.push(Followed {
            id: window,
            hwnd: hwnd as Handle,
            draws: false,
            own_moving: false,
            uncovered: false,
            covered: false,
        });
    }

    /// Follows `window` no more, as it goes: the other windows' watches are told so.
    pub(super) fn forget(&self, window: WindowId, hwnd: HWND) {
        self.shared
            .table()
            .followed
            .retain(|each| each.id != window);
        self.own_event(rules::EVENT_OBJECT_DESTROY, hwnd);
    }

    /// The host draws `window` and nothing else hides it, or not: the thread hears Windows' events
    /// only while it draws one window at least. Called on a change alone.
    pub(super) fn draws(&self, window: WindowId, draws: bool) {
        self.shared
            .change(window, |followed| followed.draws = draws);
    }

    /// Something of `window`'s own can only have uncovered it: raised, moved or sized, the pointer
    /// on it, a resume, its displays changed.
    pub(super) fn uncovered(&self, window: WindowId) {
        self.shared
            .change(window, |followed| followed.uncovered = true);
    }

    /// The person begins to move or size `window`, or ends.
    pub(super) fn own_moving(&self, window: WindowId, moving: bool) {
        self.shared
            .change(window, |followed| followed.own_moving = moving);
    }

    /// An event of the program's own window `hwnd`, of `kind` as a WinEvent's, which the hooks
    /// skip: told to the watches of the other windows, while one draws. A move told again before
    /// the thread read the last counts once.
    pub(super) fn own_event(&self, kind: u32, hwnd: HWND) {
        let event = (kind, hwnd as Handle);
        {
            let mut table = self.shared.table();
            if !table.followed.iter().any(|followed| followed.draws) {
                return;
            }
            if table.own.last() == Some(&event) {
                return;
            }
            if table.own.len() < MOST_EVENTS {
                table.own.push(event);
            } else {
                table.own_overflowed = true;
            }
        }
        self.shared.wake();
    }

    /// Whether `window` is covered, as the thread last said.
    pub(super) fn covered(&self, window: WindowId) -> bool {
        self.shared
            .table()
            .followed
            .iter()
            .any(|followed| followed.id == window && followed.covered)
    }
}

impl Drop for Cover {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        self.shared.wake();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

thread_local! {
    /// The events that the hooks heard on this thread, the cover's, since its last turn: each
    /// event's kind and window.
    static HEARD_EVENTS: RefCell<Vec<(u32, Handle)>> = const { RefCell::new(Vec::new()) };
    /// Whether more came than were kept, or one came that could not be kept.
    static OVERFLOWED: Cell<bool> = const { Cell::new(false) };
}

/// The hooks' callback, which Windows calls on the cover's thread, within its calls that read
/// messages: each event of a window itself kept for the thread's turn.
unsafe extern "system" fn heard(
    _: HWINEVENTHOOK,
    kind: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if hwnd.is_null() || object != OBJID_WINDOW || child != CHILDID_SELF as i32 {
        return;
    }
    let _ = HEARD_EVENTS.try_with(|events| match events.try_borrow_mut() {
        Ok(mut events) if events.len() < MOST_EVENTS => events.push((kind, hwnd as Handle)),
        // Full, or read by the thread's turn: taken as a change.
        _ => OVERFLOWED.set(true),
    });
}

/// The thread's body: never holds a window where it cannot read in physical pixels.
fn run(shared: &Shared, messages: Poster, message: u32) {
    // SAFETY: a constant context that Windows defines, for this thread alone.
    if unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }.is_null()
    {
        tracing::warn!(
            error = %io::Error::last_os_error(),
            "the cover's thread cannot read in physical pixels: a covered window keeps drawing"
        );
        return;
    }
    let timer = match Timer::new() {
        Ok(timer) => timer,
        Err(error) => {
            tracing::warn!(%error, "the cover's timer: a covered window keeps drawing");
            return;
        }
    };
    let mut thread = Thread {
        shared,
        messages,
        message,
        process: {
            // SAFETY: a call without arguments.
            unsafe { GetCurrentProcessId() }
        },
        watched: Vec::new(),
        hooks: Hooks::default(),
    };
    let handles = [shared.wake.as_raw_handle(), timer.handle().as_raw_handle()];
    let mut message = MSG::default();
    loop {
        // SAFETY: two live handles, which this thread holds until it ends.
        let woke = unsafe {
            MsgWaitForMultipleObjectsEx(
                2,
                handles.as_ptr(),
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            )
        };
        // A wait that fails, which only a handle closed under it would make: the thread ends, the
        // windows seen, rather than spin.
        if shared.stop.load(Ordering::Acquire) || woke == WAIT_FAILED {
            return;
        }
        // The hooks' events, which Windows hands their callback within these calls.
        // SAFETY: a live message, which the calls fill, then read, of this thread's queue.
        while unsafe { PeekMessageW(&raw mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0
        {
            // SAFETY: the message just taken.
            unsafe { DispatchMessageW(&raw const message) };
        }
        thread.turn(clock::now());
        timer.arm(
            thread
                .watched
                .iter()
                .filter_map(|watched| watched.watch.walk_at())
                .min()
                .map(|at| at.saturating_duration_since(clock::now())),
        );
    }
}

/// A window that the thread watches, and what its last walk found.
struct Watched {
    id: WindowId,
    hwnd: Handle,
    watch: Watch,
    /// The windows that covered it at the last walk, with what each hid.
    covers: Vec<(Handle, Rect)>,
    /// Its client area at the last walk.
    area: Option<Rect>,
    own_moving: bool,
}

/// What the cover's thread holds.
struct Thread<'a> {
    shared: &'a Shared,
    messages: Poster,
    message: u32,
    process: u32,
    /// Each window followed, in the order that it was followed.
    watched: Vec<Watched>,
    hooks: Hooks,
}

impl Thread<'_> {
    /// Takes in what came since the last turn, then walks the windows where it is due.
    fn turn(&mut self, now: Instant) {
        let (followed, own, own_overflowed) = {
            let mut table = self.shared.table();
            let table = &mut *table;
            let followed: Vec<(WindowId, Handle, bool, bool, bool)> = table
                .followed
                .iter_mut()
                .map(|each| {
                    let uncovered = std::mem::take(&mut each.uncovered);
                    (each.id, each.hwnd, each.draws, each.own_moving, uncovered)
                })
                .collect();
            (
                followed,
                std::mem::take(&mut table.own),
                std::mem::take(&mut table.own_overflowed),
            )
        };
        self.watched
            .retain(|watched| followed.iter().any(|(id, ..)| *id == watched.id));
        for &(id, hwnd, ..) in &followed {
            if !self.watched.iter().any(|watched| watched.id == id) {
                self.watched.push(Watched {
                    id,
                    hwnd,
                    watch: Watch::default(),
                    covers: Vec::new(),
                    area: None,
                    own_moving: false,
                });
            }
        }
        for &(id, _, draws, own_moving, uncovered) in &followed {
            let Some(watched) = self.watched.iter_mut().find(|watched| watched.id == id) else {
                continue;
            };
            let was = watched.watch.covered();
            if watched.watch.want(draws, now) {
                // A new watch learns the window's own move, begun before it or not, from the flag.
                watched.own_moving = false;
                if !draws {
                    watched.covers.clear();
                }
            }
            let mut told = Vec::new();
            if was != watched.watch.covered() {
                told.push(Some(watched.watch.covered()));
            }
            if own_moving != watched.own_moving {
                watched.own_moving = own_moving;
                let event = if own_moving {
                    Event::OwnMoveStarted
                } else {
                    Event::OwnMoveEnded
                };
                told.push(watched.watch.event(event, now));
            }
            if uncovered {
                told.push(watched.watch.event(Event::Uncovered, now));
            }
            for told in told {
                self.tell(id, told);
            }
        }
        let watching = self.watched.iter().any(|watched| watched.watch.watching());
        if watching && !self.hooks.hearing {
            self.hooks.hear();
            // Events heard before the hooks went tell nothing.
            HEARD_EVENTS.with_borrow_mut(Vec::clear);
            OVERFLOWED.set(false);
        } else if !watching && self.hooks.hearing {
            self.hooks.forget();
        }
        let heard = HEARD_EVENTS.with_borrow_mut(std::mem::take);
        if OVERFLOWED.replace(false) || own_overflowed {
            self.give_each(None, |_| Some(Event::Changed), now);
        }
        if !heard.is_empty() || !own.is_empty() {
            // SAFETY: a call without arguments.
            let foreground = unsafe { GetForegroundWindow() };
            let heard = heard.into_iter().filter(|&(kind, handle)| {
                let hwnd = handle as HWND;
                // A child window moves within its top-level one; a window that went has none. A
                // capture's end is a child's, as the taskbar's list of buttons', clicked.
                matches!(kind, EVENT_OBJECT_DESTROY | EVENT_SYSTEM_CAPTUREEND)
                    // SAFETY: any window's handle, which Windows checks.
                    || unsafe { GetAncestor(hwnd, GA_ROOT) } == hwnd
            });
            for (kind, handle) in heard.chain(own) {
                let window = Read::new(handle as HWND, foreground);
                self.give_each(
                    Some(handle),
                    |watched| {
                        let covered = watched
                            .covers
                            .iter()
                            .find(|(cover, _)| *cover == handle)
                            .map(|(_, hid)| *hid);
                        let area = watched.area.unwrap_or(Rect {
                            left: 0,
                            top: 0,
                            right: 0,
                            bottom: 0,
                        });
                        rules::classify(kind, handle, &window, covered, area)
                    },
                    now,
                );
            }
        }
        if self.watched.iter().any(|watched| watched.watch.due(now)) {
            self.walk(now);
        }
    }

    /// Gives each window watched, but the one whose handle is `but`, the event that `event` finds
    /// for it, if any.
    fn give_each(
        &mut self,
        but: Option<Handle>,
        mut event: impl FnMut(&Watched) -> Option<Event>,
        now: Instant,
    ) {
        let mut told = Vec::new();
        for watched in &mut self.watched {
            if !watched.watch.watching() || Some(watched.hwnd) == but {
                continue;
            }
            if let Some(event) = event(watched) {
                told.push((watched.id, watched.watch.event(event, now)));
            }
        }
        for (id, told) in told {
            self.tell(id, told);
        }
    }

    /// Walks the windows above each window whose walk is due, the windows' order read once: what
    /// covers each now.
    fn walk(&mut self, now: Instant) {
        let due: Vec<HWND> = self
            .watched
            .iter()
            .filter(|watched| watched.watch.due(now))
            .map(|watched| watched.hwnd as HWND)
            .collect();
        let displays = displays();
        let order = top_level(&due);
        // SAFETY: a call without arguments.
        let foreground = unsafe { GetForegroundWindow() };
        // Asked once, and only where a window is covered.
        let previewed = OnceCell::new();
        let mut told = Vec::new();
        for watched in &mut self.watched {
            if !watched.watch.due(now) {
                continue;
            }
            let walked = walk_above(watched, &order, &displays, foreground);
            let change = if walked.covered && *previewed.get_or_init(|| previews_show(foreground)) {
                watched.watch.previewed(now)
            } else {
                watched.watch.walked(walked.covered, now)
            };
            told.push((watched.id, change));
            watched.covers = walked.covers;
        }
        for (id, told) in told {
            self.tell(id, told);
        }
        let process = self.process;
        let covers: Vec<Handle> = self
            .watched
            .iter()
            .filter(|watched| watched.watch.watching())
            .flat_map(|watched| watched.covers.iter().map(|&(cover, _)| cover))
            .collect();
        self.hooks.follow(covers.into_iter().filter_map(|cover| {
            let mut owner = 0;
            // SAFETY: any window's handle, which Windows checks, and a live number.
            unsafe { GetWindowThreadProcessId(cover as HWND, &raw mut owner) };
            (owner != 0 && owner != process).then_some(owner)
        }));
    }

    /// Tells `window` its verdict, where it changed.
    fn tell(&self, window: WindowId, told: Option<bool>) {
        let Some(covered) = told else {
            return;
        };
        {
            let mut table = self.shared.table();
            match table.followed.iter_mut().find(|each| each.id == window) {
                Some(followed) => followed.covered = covered,
                // Gone meanwhile: nothing to tell.
                None => return,
            }
        }
        self.messages
            .post(self.message, window_number(window), isize::from(covered));
    }
}

impl Drop for Thread<'_> {
    /// Every window seen as the thread ends, a panic's unwinding included: no verdict outlives it.
    fn drop(&mut self) {
        let covered: Vec<WindowId> = self
            .shared
            .table()
            .followed
            .iter_mut()
            .filter_map(|followed| std::mem::take(&mut followed.covered).then_some(followed.id))
            .collect();
        for window in covered {
            self.messages.post(self.message, window_number(window), 0);
        }
    }
}

/// `window`'s number as a message's parameter: the layer numbers no more windows than that holds.
pub(super) fn window_number(window: WindowId) -> usize {
    usize::try_from(window.number()).unwrap_or(usize::MAX)
}

/// Walks the windows above `watched` in `order`, the windows from the topmost down: what covers it.
fn walk_above(watched: &mut Watched, order: &Order, displays: &[Rect], foreground: HWND) -> Walked {
    let Some(area) = client_area(watched.hwnd as HWND) else {
        watched.area = None;
        return Walked::default();
    };
    watched.area = Some(area);
    let found = order
        .windows
        .iter()
        .position(|&hwnd| hwnd == watched.hwnd as HWND);
    let above = &order.windows[..found.unwrap_or(0)];
    let walked = rules::walk(
        area,
        displays,
        above
            .iter()
            .map(|&hwnd| (hwnd as Handle, Read::new(hwnd, foreground))),
        found.is_some(),
        watched.watch.moving(),
    );
    tracing::debug!(
        window = watched.id.number(),
        covered = walked.covered,
        covers = walked.covers.len(),
        above = above.len(),
        "the windows walked"
    );
    walked
}

/// The hooks of the cover's thread, undone on it as they drop.
#[derive(Default)]
struct Hooks {
    /// Whether the events of every program but this one are hooked.
    hearing: bool,
    /// Those of every program but this one, while heard.
    heard: Vec<HWINEVENTHOOK>,
    /// Each process's whose windows' places are heard, by its id.
    places: Vec<(u32, HWINEVENTHOOK)>,
    /// Whether a hook that Windows refused was told.
    refusal_told: bool,
}

impl Hooks {
    /// Hooks the events of every program's windows but this program's.
    fn hear(&mut self) {
        self.hearing = true;
        for (first, last) in HEARD {
            // SAFETY: a callback of this program, out of context, which Windows calls on this
            // thread, for the events of other processes.
            let hook = unsafe {
                SetWinEventHook(
                    first,
                    last,
                    std::ptr::null_mut(),
                    Some(heard),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                )
            };
            if hook.is_null() {
                self.refused(first);
            } else {
                self.heard.push(hook);
            }
        }
    }

    /// Hears the places of the windows of `processes`, and no other's.
    fn follow(&mut self, processes: impl Iterator<Item = u32>) {
        let mut wanted: Vec<u32> = processes.collect();
        wanted.sort_unstable();
        wanted.dedup();
        wanted.truncate(MOST_PROCESSES);
        self.places.retain(|&(process, hook)| {
            let kept = wanted.binary_search(&process).is_ok();
            if !kept {
                // SAFETY: a hook that this thread made, undone once.
                unsafe { UnhookWinEvent(hook) };
            }
            kept
        });
        for process in wanted {
            if self.places.iter().any(|&(followed, _)| followed == process) {
                continue;
            }
            // SAFETY: as in `hear`, for one process's events.
            let hook = unsafe {
                SetWinEventHook(
                    EVENT_OBJECT_LOCATIONCHANGE,
                    EVENT_OBJECT_LOCATIONCHANGE,
                    std::ptr::null_mut(),
                    Some(heard),
                    process,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                )
            };
            if hook.is_null() {
                self.refused(EVENT_OBJECT_LOCATIONCHANGE);
            } else {
                self.places.push((process, hook));
            }
        }
    }

    /// Undoes every hook.
    fn forget(&mut self) {
        self.hearing = false;
        for hook in self
            .heard
            .drain(..)
            .chain(self.places.drain(..).map(|(_, hook)| hook))
        {
            // SAFETY: a hook that this thread made, undone once.
            unsafe { UnhookWinEvent(hook) };
        }
    }

    fn refused(&mut self, event: u32) {
        if !self.refusal_told {
            self.refusal_told = true;
            tracing::warn!(
                event,
                error = %io::Error::last_os_error(),
                "a WinEvent hook was refused: a cover's change may be found late"
            );
        }
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        self.forget();
    }
}

fn rect(from: RECT) -> Rect {
    Rect {
        left: from.left,
        top: from.top,
        right: from.right,
        bottom: from.bottom,
    }
}

/// The client area of `hwnd`, on the screen: none where Windows does not say.
fn client_area(hwnd: HWND) -> Option<Rect> {
    let mut client = RECT::default();
    let mut corner = POINT::default();
    // SAFETY: the live window, which the thread reads before the window goes, and live values that
    // the calls fill.
    let read = unsafe {
        GetClientRect(hwnd, &raw mut client) != 0 && ClientToScreen(hwnd, &raw mut corner) != 0
    };
    read.then(|| Rect {
        left: client.left + corner.x,
        top: client.top + corner.y,
        right: client.right + corner.x,
        bottom: client.bottom + corner.y,
    })
}

/// Each display's rectangle.
fn displays() -> Vec<Rect> {
    unsafe extern "system" fn each(_: HMONITOR, _: HDC, whole: *mut RECT, found: LPARAM) -> BOOL {
        // SAFETY: Windows gives the display's rectangle, live during the call, and the list that
        // `displays` passed, which no one else reaches meanwhile.
        unsafe {
            if let Some(whole) = whole.as_ref() {
                (*(found as *mut Vec<Rect>)).push(rect(*whole));
            }
        }
        1
    }
    let mut found: Vec<Rect> = Vec::new();
    // SAFETY: every display of the desktop, the callback above, and a list that lives during the
    // call.
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(each),
            (&raw mut found) as LPARAM,
        );
    }
    found
}

/// The top-level windows, from the topmost down, read as far as the last of some windows.
struct Order {
    windows: Vec<HWND>,
}

/// The top-level windows from the topmost down, until every window of `wanted` is found among
/// them, or `MOST_WINDOWS` are read: a window not found then lies nowhere among them.
fn top_level(wanted: &[HWND]) -> Order {
    struct Search<'a> {
        wanted: &'a [HWND],
        left: usize,
        windows: Vec<HWND>,
    }
    unsafe extern "system" fn each(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY: the search that `top_level` passed, which no one else reaches meanwhile.
        let search = unsafe { &mut *(search as *mut Search<'_>) };
        if search.windows.len() >= MOST_WINDOWS {
            return 0;
        }
        search.windows.push(window);
        if search.wanted.contains(&window) {
            search.left -= 1;
        }
        BOOL::from(search.left > 0)
    }
    let mut search = Search {
        wanted,
        left: wanted.len(),
        windows: Vec::new(),
    };
    if search.left == 0 {
        return Order {
            windows: Vec::new(),
        };
    }
    // SAFETY: the callback above, and a search that lives during the call.
    unsafe { EnumWindows(Some(each), (&raw mut search) as LPARAM) };
    Order {
        windows: search.windows,
    }
}

/// The most windows of one class of the previews' that [`previews_show`] reads.
const MOST_PREVIEWS: usize = 64;

/// Whether a view of the windows' live previews shows, asked of Windows rather than kept from its
/// events, which tell no view already open as the hooks go, and may be lost. `EnumWindows` passes
/// over these windows, which are found by their classes.
fn previews_show(foreground: HWND) -> bool {
    rules::PREVIEWS.into_iter().any(|class| {
        let class: Vec<u16> = class.encode_utf16().chain([0]).collect();
        let mut last: HWND = std::ptr::null_mut();
        for _ in 0..MOST_PREVIEWS {
            // SAFETY: a class's name ended by a null, live during the call; the window before is
            // one that the call gave, and one gone since ends the search.
            last = unsafe {
                FindWindowExW(std::ptr::null_mut(), last, class.as_ptr(), std::ptr::null())
            };
            if last.is_null() {
                return false;
            }
            let view = Read::new(last, foreground);
            if view.visible()
                && view.outer().is_some_and(|outer| !outer.is_empty())
                && !view.cloaked()
            {
                return true;
            }
        }
        false
    })
}

/// A top-level window, read from Win32 as the rule asks: its class, its rectangle and its display
/// once.
struct Read {
    hwnd: HWND,
    foreground: HWND,
    class: OnceCell<Class>,
    outer: OnceCell<Option<Rect>>,
    display: OnceCell<Option<Display>>,
}

impl Read {
    fn new(hwnd: HWND, foreground: HWND) -> Self {
        Self {
            hwnd,
            foreground,
            class: OnceCell::new(),
            outer: OnceCell::new(),
            display: OnceCell::new(),
        }
    }
}

// Each call reads a window by its handle, which Windows checks: one that went answers as nothing.
impl rules::Window for Read {
    fn visible(&self) -> bool {
        // SAFETY: any window's handle, which the call only reads.
        unsafe { IsWindowVisible(self.hwnd) != 0 }
    }

    fn minimized(&self) -> bool {
        // SAFETY: any window's handle, which the call only reads.
        unsafe { IsIconic(self.hwnd) != 0 }
    }

    fn maximized(&self) -> bool {
        // SAFETY: any window's handle, which the call only reads.
        unsafe { IsZoomed(self.hwnd) != 0 }
    }

    fn style(&self) -> u32 {
        // SAFETY: any window's handle, which the call only reads.
        unsafe { GetWindowLongPtrW(self.hwnd, GWL_STYLE) as u32 }
    }

    fn ex_style(&self) -> u32 {
        // SAFETY: any window's handle, which the call only reads.
        unsafe { GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32 }
    }

    fn class(&self) -> Class {
        *self.class.get_or_init(|| {
            // The longest name that the rule tells apart, and one more.
            let mut name = [0u16; 32];
            // SAFETY: any window's handle, and live values that the call fills.
            let length = unsafe { GetClassNameW(self.hwnd, name.as_mut_ptr(), name.len() as i32) };
            usize::try_from(length)
                .ok()
                .and_then(|length| name.get(..length))
                .map_or(Class::Other, Class::named)
        })
    }

    fn layered(&self) -> Option<(u8, u32)> {
        let mut alpha = 0;
        let mut flags = 0;
        // SAFETY: any window's handle, and live values that the call fills.
        let read = unsafe {
            GetLayeredWindowAttributes(
                self.hwnd,
                std::ptr::null_mut(),
                &raw mut alpha,
                &raw mut flags,
            )
        };
        (read != 0).then_some((alpha, flags))
    }

    fn outer(&self) -> Option<Rect> {
        *self.outer.get_or_init(|| {
            let mut outer = RECT::default();
            // SAFETY: any window's handle, and live values that the call fills.
            (unsafe { GetWindowRect(self.hwnd, &raw mut outer) } != 0).then(|| rect(outer))
        })
    }

    fn region(&self) -> Region {
        let mut bounds = RECT::default();
        // SAFETY: any window's handle, and live values that the call fills.
        let kind = unsafe { GetWindowRgnBox(self.hwnd, &raw mut bounds) };
        Region::of(kind, rect(bounds))
    }

    fn cloaked(&self) -> bool {
        life::cloaked(self.hwnd)
    }

    fn backdrop(&self) -> u32 {
        life::dwm_attribute::<i32>(self.hwnd, DWMWA_SYSTEMBACKDROP_TYPE)
            .map_or(0, |backdrop| backdrop as u32)
    }

    fn frame(&self) -> Option<Rect> {
        life::dwm_attribute::<RECT>(self.hwnd, DWMWA_EXTENDED_FRAME_BOUNDS).map(rect)
    }

    fn display(&self) -> Option<Display> {
        *self.display.get_or_init(|| {
            // SAFETY: any window's handle, which the call only reads.
            let monitor = unsafe { MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONULL) };
            if monitor.is_null() {
                return None;
            }
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            // SAFETY: any window's handle, and live values that the call fills.
            (unsafe { GetMonitorInfoW(monitor, &raw mut info) } != 0).then(|| Display {
                whole: rect(info.rcMonitor),
                work: rect(info.rcWork),
            })
        })
    }

    fn foreground(&self) -> bool {
        self.hwnd == self.foreground
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    use windows_sys::Win32::Graphics::Gdi::{
        COMPLEXREGION, CombineRgn, CreateRectRgn, NULLREGION, RGN_OR, SIMPLEREGION, SetWindowRgn,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        self as messaging, CreateWindowExW, DestroyWindow, HWND_TOPMOST, LWA_ALPHA,
        SW_SHOWMINNOACTIVE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetLayeredWindowAttributes,
        SetWindowPos, ShowWindow, WINDOW_EX_STYLE, WINDOW_STYLE, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
        WS_EX_TRANSPARENT, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_VISIBLE,
    };

    use super::*;
    use crate::win32_cover as ours;

    /// The top-level windows above `ours`, from the topmost down, and whether `ours` was found.
    fn windows_above(ours: HWND) -> (Vec<HWND>, bool) {
        let mut order = top_level(&[ours]).windows;
        let found = order.iter().position(|&hwnd| hwnd == ours);
        order.truncate(found.unwrap_or(0));
        (order, found.is_some())
    }

    #[test]
    fn the_rules_numbers_are_win32s() {
        for (ours, win32) in [
            (
                ours::EVENT_SYSTEM_FOREGROUND,
                messaging::EVENT_SYSTEM_FOREGROUND,
            ),
            (
                ours::EVENT_SYSTEM_CAPTUREEND,
                messaging::EVENT_SYSTEM_CAPTUREEND,
            ),
            (
                ours::EVENT_SYSTEM_MOVESIZESTART,
                messaging::EVENT_SYSTEM_MOVESIZESTART,
            ),
            (
                ours::EVENT_SYSTEM_MOVESIZEEND,
                messaging::EVENT_SYSTEM_MOVESIZEEND,
            ),
            (
                ours::EVENT_SYSTEM_MINIMIZESTART,
                messaging::EVENT_SYSTEM_MINIMIZESTART,
            ),
            (
                ours::EVENT_SYSTEM_MINIMIZEEND,
                messaging::EVENT_SYSTEM_MINIMIZEEND,
            ),
            (ours::EVENT_OBJECT_DESTROY, messaging::EVENT_OBJECT_DESTROY),
            (ours::EVENT_OBJECT_SHOW, messaging::EVENT_OBJECT_SHOW),
            (ours::EVENT_OBJECT_HIDE, messaging::EVENT_OBJECT_HIDE),
            (
                ours::EVENT_OBJECT_STATECHANGE,
                messaging::EVENT_OBJECT_STATECHANGE,
            ),
            (
                ours::EVENT_OBJECT_LOCATIONCHANGE,
                messaging::EVENT_OBJECT_LOCATIONCHANGE,
            ),
            (ours::EVENT_OBJECT_CLOAKED, messaging::EVENT_OBJECT_CLOAKED),
            (
                ours::EVENT_OBJECT_UNCLOAKED,
                messaging::EVENT_OBJECT_UNCLOAKED,
            ),
            (ours::WS_POPUP, messaging::WS_POPUP),
            (ours::WS_EX_TOPMOST, messaging::WS_EX_TOPMOST),
            (ours::WS_EX_TRANSPARENT, messaging::WS_EX_TRANSPARENT),
            (ours::WS_EX_TOOLWINDOW, messaging::WS_EX_TOOLWINDOW),
            (ours::WS_EX_LAYERED, messaging::WS_EX_LAYERED),
            (
                ours::WS_EX_NOREDIRECTIONBITMAP,
                messaging::WS_EX_NOREDIRECTIONBITMAP,
            ),
            (ours::LWA_COLORKEY, messaging::LWA_COLORKEY),
            (ours::LWA_ALPHA, messaging::LWA_ALPHA),
            (
                ours::DWMSBT_TRANSIENTWINDOW,
                windows_sys::Win32::Graphics::Dwm::DWMSBT_TRANSIENTWINDOW as u32,
            ),
        ] {
            assert_eq!(ours, win32);
        }
        for (ours, win32) in [
            (
                ours::REGION_NONE,
                windows_sys::Win32::Graphics::Gdi::RGN_ERROR,
            ),
            (ours::NULLREGION, NULLREGION),
            (ours::SIMPLEREGION, SIMPLEREGION),
        ] {
            assert_eq!(ours, win32);
        }
        assert_eq!(
            Region::of(COMPLEXREGION, rect(RECT::default())),
            Region::Complex
        );
    }

    /// A window of the test's own, of the system's static class, shown, destroyed as it drops.
    struct Made(HWND);

    impl Made {
        fn new(style: WINDOW_STYLE, ex_style: WINDOW_EX_STYLE, at: [i32; 4]) -> Self {
            let class: Vec<u16> = "Static\0".encode_utf16().collect();
            // SAFETY: a class of the system's, a name ended by a null, no parent nor menu.
            let hwnd = unsafe {
                CreateWindowExW(
                    ex_style,
                    class.as_ptr(),
                    std::ptr::null(),
                    style | WS_VISIBLE,
                    at[0],
                    at[1],
                    at[2],
                    at[3],
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                )
            };
            assert!(!hwnd.is_null(), "{}", io::Error::last_os_error());
            Self(hwnd)
        }

        fn read(&self) -> Read {
            Read::new(self.0, std::ptr::null_mut())
        }

        /// What the rule reads of it, for a failure's message.
        fn facts(&self) -> String {
            let read = self.read();
            format!(
                "visible {}, minimized {}, style {:#x}, ex_style {:#x}, class {:?}, layered {:?}, \
                 outer {:?}, region {:?}, cloaked {}, backdrop {}, frame {:?}",
                read.visible(),
                read.minimized(),
                read.style(),
                read.ex_style(),
                read.class(),
                read.layered(),
                read.outer(),
                read.region(),
                read.cloaked(),
                read.backdrop(),
                read.frame(),
            )
        }
    }

    impl Drop for Made {
        fn drop(&mut self) {
            // SAFETY: the window that this value made, on its thread.
            unsafe { DestroyWindow(self.0) };
        }
    }

    const ALL: Rect = Rect {
        left: -100_000,
        top: -100_000,
        right: 100_000,
        bottom: 100_000,
    };

    const AT: [i32; 4] = [100, 100, 400, 300];

    #[test]
    fn windows_of_the_tests_own_are_read_as_the_rule_reads_them() {
        let framed = Made::new(WS_OVERLAPPEDWINDOW, 0, AT);
        let hid = rules::covers(&framed.read(), ALL).expect("a framed window covers");
        // Its frame, without the invisible borders that its rectangle holds.
        let outer = framed.read().outer().expect("its rectangle");
        assert!(
            hid.within(outer) == Some(hid) && hid != outer,
            "{hid:?} {outer:?}"
        );

        let minimized = Made::new(WS_OVERLAPPEDWINDOW, 0, AT);
        // SAFETY: the test's own window.
        unsafe { ShowWindow(minimized.0, SW_SHOWMINNOACTIVE) };
        assert_eq!(rules::covers(&minimized.read(), ALL), None);

        for ex_style in [WS_EX_TRANSPARENT, WS_EX_TOOLWINDOW, WS_EX_LAYERED] {
            let window = Made::new(WS_OVERLAPPEDWINDOW, ex_style, AT);
            assert_eq!(rules::covers(&window.read(), ALL), None, "{ex_style:#x}");
        }
        let layered = |alpha| {
            let window = Made::new(WS_OVERLAPPEDWINDOW, WS_EX_LAYERED, AT);
            // SAFETY: the test's own layered window.
            let set = unsafe { SetLayeredWindowAttributes(window.0, 0, alpha, LWA_ALPHA) };
            assert_ne!(set, 0, "{}", io::Error::last_os_error());
            (rules::covers(&window.read(), ALL), window.facts())
        };
        let (hid, facts) = layered(128);
        assert_eq!(hid, None, "{facts}");
        // Opaque, its attributes read as set; but Windows gives a layered window the region of
        // many rectangles, as CI's runner shows, which no rule takes for a cover.
        let opaque = Made::new(WS_OVERLAPPEDWINDOW, WS_EX_LAYERED, AT);
        // SAFETY: the test's own layered window.
        unsafe { SetLayeredWindowAttributes(opaque.0, 0, 255, LWA_ALPHA) };
        assert_eq!(
            opaque.read().layered(),
            Some((255, LWA_ALPHA)),
            "{}",
            opaque.facts()
        );

        // A small popup, as a menu.
        let popup = Made::new(WS_POPUP, 0, AT);
        assert_eq!(rules::covers(&popup.read(), ALL), None);

        let cloaked = Made::new(WS_OVERLAPPEDWINDOW, 0, AT);
        let cloak: BOOL = 1;
        // SAFETY: the test's own window, and a value of the attribute's size.
        unsafe {
            DwmSetWindowAttribute(
                cloaked.0,
                DWMWA_CLOAK as u32,
                (&raw const cloak).cast(),
                size_of::<BOOL>() as u32,
            );
        }
        assert_eq!(rules::covers(&cloaked.read(), ALL), None);
    }

    #[test]
    fn a_windows_region_is_read_as_the_rule_reads_it() {
        let with = |region: Option<[i32; 4]>, second: Option<[i32; 4]>| {
            let window = Made::new(WS_POPUP, 0, AT);
            // SAFETY: regions that the window takes as its own, made here.
            unsafe {
                let made = region.map_or(std::ptr::null_mut(), |[l, t, r, b]| {
                    CreateRectRgn(l, t, r, b)
                });
                if let Some([l, t, r, b]) = second {
                    let other = CreateRectRgn(l, t, r, b);
                    CombineRgn(made, made, other, RGN_OR);
                    windows_sys::Win32::Graphics::Gdi::DeleteObject(other);
                }
                SetWindowRgn(window.0, made, 0);
            }
            window.read().region()
        };
        assert_eq!(with(None, None), Region::Whole);
        assert_eq!(with(Some([0, 0, 0, 0]), None), Region::Empty);
        assert_eq!(
            with(Some([10, 20, 110, 220]), None),
            Region::Simple(Rect {
                left: 10,
                top: 20,
                right: 110,
                bottom: 220
            })
        );
        assert_eq!(
            with(Some([0, 0, 10, 10]), Some([50, 50, 60, 60])),
            Region::Complex
        );
    }

    #[test]
    fn a_window_under_a_topmost_one_of_its_size_is_covered() {
        let under = Made::new(WS_OVERLAPPEDWINDOW, 0, [300, 200, 400, 300]);
        let over = Made::new(WS_OVERLAPPEDWINDOW, 0, [250, 150, 500, 400]);
        // SAFETY: the test's own window, made topmost without its activation.
        unsafe {
            SetWindowPos(
                over.0,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        let area = client_area(under.0).expect("its client area");
        let (above, reached) = windows_above(under.0);
        assert!(reached && above.contains(&over.0));
        let walked = rules::walk(
            area,
            &displays(),
            above
                .iter()
                .map(|&hwnd| (hwnd as Handle, Read::new(hwnd, std::ptr::null_mut()))),
            reached,
            None,
        );
        assert!(walked.covered, "{walked:?}");
        assert!(
            walked
                .covers
                .iter()
                .any(|&(cover, _)| cover == over.0 as Handle)
        );
        // Moved away: seen.
        // SAFETY: the test's own window.
        unsafe {
            SetWindowPos(
                over.0,
                std::ptr::null_mut(),
                1000,
                700,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            )
        };
        let (above, reached) = windows_above(under.0);
        let walked = rules::walk(
            area,
            &displays(),
            above
                .iter()
                .map(|&hwnd| (hwnd as Handle, Read::new(hwnd, std::ptr::null_mut()))),
            reached,
            None,
        );
        assert!(!walked.covered, "{walked:?}");
    }
}
