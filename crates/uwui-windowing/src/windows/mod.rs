//! uwui's platform layer on Windows, on Win32 through `windows-sys`
//! (`docs/adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md`,
//! `docs/adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md`,
//! `docs/adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md`,
//! `docs/adr/0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md`).
//!
//! - *The windows* (`window`): each a top-level window of the layer's class, aware of each display's
//!   scale (per-monitor awareness, its second version), opened at its logical size times its
//!   display's scale; the first where Windows places it, each later one a step below and right of
//!   the program's window in use, within its display's work area, back at its corner where it would
//!   leave it. A window opens activated, but while a move, a resize or a menu of the program's runs,
//!   which its activation would end. Its title, its smallest size (`WM_GETMINMAXINFO`), filling its
//!   display without borders, brought to the front or flashed for attention; its closing
//!   (`WM_CLOSE`) told to the host rather than done. Its scale follows the display that holds it
//!   (`WM_DPICHANGED`), its client area of the same size in logical pixels
//!   (`WM_GETDPISCALEDSIZE`), or still filling its display where it fills one. Leaving its display,
//!   it comes back at its place, at the size in logical pixels that it had there, at the scale of
//!   the display that then holds it: Windows' placement keeps a size in physical pixels, which a
//!   scale changed meanwhile would make another. The system groups the windows by their program:
//!   the application's identity is not used. Where the host draws the window's bar (`frame`),
//!   Windows' caption is taken out of the frame, its borders and DWM's shadow kept; the hit test on
//!   the bar asks the host, and Windows moves, resizes and maximizes the window by its caption and
//!   top edge itself.
//! - *The run* ([`Run`]): what is the run's and not a window's, the host lent by the layer's wait,
//!   Win32's modal loops, a panic held, the inputs in their order, the keyboard, the threads; a
//!   window of messages alone (`HWND_MESSAGE`), made before the first window and destroyed after
//!   the last, which every thread of the layer posts to, naming a display or a window by its number,
//!   so that its messages turn Win32's modal loops, which drop the messages of a thread, and outlive
//!   any window: a wake, the deadline, a display's refresh, a window's cover.
//! - *Their life* (`life`): a window hidden, minimized, cloaked, its session locked or its display
//!   off, holds its signal until it shows again; Windows' notice of a resume turns the loop at once.
//! - *Covered by others* (`cover`): one thread of the layer's own, whose hooks hear other programs'
//!   window events while the host draws, walks the windows above each window and tells it whether
//!   they cover all of it, which then holds its signal; each window tells it its own changes, which
//!   count for the other windows too
//!   (`docs/adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md`).
//!   The session's end is never held back: `WM_QUERYENDSESSION` is answered yes, and
//!   `WM_ENDSESSION` gives the host its last call, [`Turn::session_ends`], within the message, once
//!   for the run, then ends the process, but for an installer's Restart Manager, whose end ends the
//!   run
//!   (`docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md`).
//! - *The loop*: Win32's messages, waited for with `MsgWaitForMultipleObjectsEx`. From Win32's own
//!   modal loop, while the person moves or resizes a window, or opens its menu, the layer turns the
//!   host itself, through the core's [`Turn`], at any message of any of its windows: every window
//!   draws during a drag of one. A turn that a message of the layer's own threads asks waits, on a
//!   timer, while input waits: Windows reads posted messages first, and turns longer than a
//!   refresh would keep the modal loop from reading the mouse. A panic in a procedure is held, the
//!   modal loops ended, and the panic resumed once the layer's wait has it back; while it is held,
//!   no modal loop turns the host. A window that the host closes is destroyed at once, from within its own modal loop too,
//!   that loop ended first: each procedure holds its window's state for the call.
//! - *The frames' signal*: the vertical blank of the display that holds each window, one thread for
//!   each display in use (`signal`). Windows tells no image's time to this layer: the host
//!   measures the period from the signals, or reads both from its swap chain
//!   (`docs/adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md`).
//! - *The pointer*: the mouse's moves, buttons and wheel (`pointer`), each with its message's time,
//!   milliseconds of the system's tick, anchored on the host's clock (`crate::anchor`); its leaving
//!   told through `TrackMouseEvent`; its shapes, the system's cursors. Touch and the pen from their
//!   pointer messages (`touch`), each point at the performance counter's time that Windows gives
//!   it, on the host's clock: each finger a pointer, the pen as the mouse. The layer answers those
//!   messages, so that Windows makes no mouse message of them, and drops a mouse message that it
//!   still marks as made of them; a touchpad's pointer, and the pointer messages of the window's
//!   frame, the host's bar's caption and top edge among it, and of its activation, stay Windows'.
//! - *The keyboard*: the thread's, one for every window, its focus told to the window that holds
//!   it. Its messages and their characters, which `TranslateMessage` gives, turned into keys and
//!   modifiers by the translation that every platform tests (`crate::win32_keys`), from what
//!   `keyboard` reads of Win32: the next message, Windows' state of the modifier keys, the layout's
//!   table, built as the run starts and again as the layout changes (`WM_INPUTLANGCHANGE`). Each key
//!   is then handed to Windows' own handling, which keeps Alt+F4, Alt+Space's system menu,
//!   Shift+F10's context menu and the media keys' commands; Alt alone and F10 open no menu, their
//!   `SC_KEYMENU` answered by the layer. The focus, `WM_SETFOCUS` and `WM_KILLFOCUS`; the keys held
//!   forgotten as it goes, and at the end of a modal loop, which takes the keys meanwhile; at each
//!   turn, a Shift or Windows key found up told released.
//! - *The input methods* (`text`): the field that the host tells, given to Windows' Text Services
//!   Framework, whose edits come back whole, in their order among the keys.
//! - *The clipboard* (`clipboard`): its Unicode text, given whole at the copy, read on a thread that
//!   ends with the read.
//! - *The clock*: the performance counter, which counts sleep (`crate::clock`); a resume is told at
//!   the turn that Windows' notice of it starts, or at the first turn after it, measured against
//!   the unbiased interrupt time, else from Windows' notice of the suspend.
//!
//! The run and each window change only through cells: the procedures run within the layer's calls
//! of Win32, and within the host's own (a title set, a swap chain resized), which may send messages
//! to any window, so that no borrow is held across a call of Win32 that may send one.

#![expect(
    unsafe_code,
    reason = "Win32's calls, through windows-sys, and TSF's, through windows"
)]

mod clipboard;
mod cover;
mod frame;
mod keyboard;
mod life;
mod pointer;
mod reader;
mod signal;
mod text;
mod timer;
mod touch;
mod window;

use std::any::Any;
use std::cell::{Cell, OnceCell, RefCell};
use std::num::NonZeroIsize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::Waker;

use accesskit::TreeUpdate;
use raw_window_handle::{
    RawDisplayHandle, RawWindowHandle, Win32WindowHandle, WindowsDisplayHandle,
};
use uwui_types::input::{CursorShape, Pointer};
use uwui_types::time::{EventTime, Instant};
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Shutdown::{ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
use windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, GetSystemMetricsForDpi,
    SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, CREATESTRUCTW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, ENDSESSION_CLOSEAPP, EndMenu, FLASHW_TIMERNOFG, FLASHW_TRAY, FLASHWINFO,
    FlashWindowEx, GWLP_USERDATA, GetQueueStatus, GetWindowLongPtrW, GetWindowRect, HWND_MESSAGE,
    IDC_ARROW, IDC_IBEAM, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, KillTimer,
    LoadCursorW, MSG, MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, OBJID_WINDOW, PM_REMOVE,
    PeekMessageW, PostMessageW, QS_ALLINPUT, QS_INPUT, QS_POINTER, QS_TOUCH, RegisterClassExW,
    SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE, SM_CXPADDEDBORDER, SM_CYCAPTION, SM_CYSIZEFRAME,
    SW_SHOWDEFAULT, SW_SHOWNA, SW_SHOWNORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOZORDER, SendMessageW, SetCursor, SetForegroundWindow, SetTimer, SetWindowLongPtrW,
    SetWindowPos, SetWindowTextW, ShowWindow, TranslateMessage, USER_TIMER_MINIMUM,
    UnregisterClassW, WM_APP, WM_CANCELMODE, WM_GETOBJECT, WM_NCCREATE, WM_NCDESTROY,
    WM_SYSCOMMAND, WM_TIMER, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};

use self::clipboard::Clipboard;
use self::cover::Cover;
use self::life::{CloakHook, Hidden, Notices};
use self::signal::Signals;
use self::text::Texts;
use self::timer::{Deadlines, Poster};
use self::window::Window;
use crate::anchor::Anchor;
use crate::clock::{self, Suspends};
use crate::lent::Lent;
use crate::running::{self, Turn, Waited};
use crate::wake::{self, Asks};
use crate::win32_cover as rules;
use crate::win32_keys::{Keys, Layout, Stamp};
use crate::{
    Activation, ClipboardRead, Control, Drawn, Edge, Error, Happened, Input, Opening, Region,
    TextCause, TextField, TextStart, WindowId,
};

/// The layer's own messages, all posted to its window of messages: another thread woke the loop
/// (no parameter), a display's refresh came (the display's number, the refresh's count), the
/// deadline passed (none), other windows cover a window or no longer do (the window's number, 1
/// where covered), a read of the clipboard ended (none), an input method edited its text (none), the
/// input methods lose their text as the run ends (none).
const WAKE: u32 = WM_APP;
const SIGNAL: u32 = WM_APP + 1;
const DEADLINE: u32 = WM_APP + 2;
const COVERED: u32 = WM_APP + 3;
const CLIPBOARD: u32 = WM_APP + 4;
const TEXT: u32 = WM_APP + 5;
const TEXTS_END: u32 = WM_APP + 6;
/// The timer of the window of messages that a turn put off for input waits for.
const PUT_OFF: usize = 1;
/// Its timer that a copy refused by another program's open clipboard waits for.
const CLIPBOARD_AGAIN: usize = 2;

/// The mouse left the window, as `TrackMouseEvent` asked: `windows-sys` declares it among the
/// common controls, a feature the layer needs nothing else of.
const WM_MOUSELEAVE: u32 = 0x02A3;
/// The mouse left what of the window lies outside its client area, asked likewise.
const WM_NCMOUSELEAVE: u32 = 0x02A2;

/// The scale of a window at 96 dots an inch, Windows' scale of 1.
const DPI_OF_ONE: f64 = 96.0;

/// The classes' names, of the windows and of the window of messages, which the process registers
/// once.
const CLASS: &str = "uwui window";
const MESSAGES_CLASS: &str = "uwui messages";

/// `text` as Win32's wide string, ended by a null; a null within it ends it there.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16()
        .take_while(|unit| *unit != 0)
        .chain(std::iter::once(0))
        .collect()
}

/// What remains of the wait for `deadline` at `now`, when its timer came: none once it passed, or
/// with no deadline.
fn still_to_wait(deadline: Option<Instant>, now: Instant) -> Option<std::time::Duration> {
    deadline
        .filter(|deadline| now < *deadline)
        .map(|deadline| deadline - now)
}

/// The last error of the calling thread, as the layer's error.
fn failed(what: &str) -> Error {
    Error::new(what, std::io::Error::last_os_error())
}

/// Where a window `size` physical pixels wide and high, its frame included, opens after the window
/// in use, whose top left corner is `reference`: `step` pixels lower and righter, within the work
/// area of that window's display, `work` as left, top, right and bottom; back at the work area's
/// edge along an axis where it would leave it.
fn cascade(reference: [i32; 2], step: i32, size: [i32; 2], work: [i32; 4]) -> [i32; 2] {
    [0, 1].map(|axis| {
        let (start, end) = (work[axis], work[axis + 2]);
        let at = reference[axis].saturating_add(step);
        if at < start || at.saturating_add(size[axis]) > end {
            start
        } else {
            at
        }
    })
}

/// Win32's modal loops: a move or a resize, a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Modal {
    SizeMove,
    Menu,
}

/// What belongs to the run, not to one window, which every procedure reaches.
struct Run {
    instance: HINSTANCE,
    /// The window of messages, which lives as long as the run.
    messages: Cell<HWND>,
    /// The windows open, in the order that they opened.
    windows: RefCell<Vec<Rc<Window>>>,
    /// The name of the window that opens next.
    next: Cell<WindowId>,
    /// The person's input, in order, each with its window.
    inputs: RefCell<Vec<(EventTime, WindowId, Input)>>,
    /// Whether something came that the host must be told: the wait ends.
    pending: Cell<bool>,
    anchor: RefCell<Anchor>,
    suspends: RefCell<Suspends>,
    asks: OnceCell<Arc<Asks>>,
    /// Where the waker posts: the window of messages, none once it goes, read under the lock, so
    /// that no waker that raced the run's end posts to a window that went.
    wakes: Arc<Mutex<Option<Poster>>>,
    deadlines: RefCell<Option<Deadlines>>,
    /// None where it did not start, or where `UWUI_COVERED_DRAWS` keeps a covered window drawing.
    cover: RefCell<Option<Cover>>,
    signals: RefCell<Option<Signals>>,
    clipboard: Clipboard,
    cloak: RefCell<Option<CloakHook>>,
    deadline: Cell<Option<Instant>>,
    /// The keyboard: the focus, the modifiers told, the keys held, what waits for its characters.
    keys: RefCell<Keys>,
    /// The table of the layout that the thread types with.
    layout: RefCell<Layout>,
    /// The window that holds the keyboard's focus.
    focused: Cell<Option<WindowId>>,
    /// The fields that take text, and the input methods.
    texts: Texts,
    /// The window whose message the layer's wait hands out now, until its procedure takes it.
    dispatched: Cell<HWND>,
    /// Whether the message in hand was read by a loop that is not the layer's.
    foreign: Cell<bool>,
    /// Whether a message was posted for the turn that a foreign loop owes.
    asked_turn: Cell<bool>,
    /// The window last activated, which a window opened next opens beside.
    last_active: Cell<Option<WindowId>>,
    /// Whether the session is locked, as a window was told last: a window opened then starts hidden.
    locked: Cell<bool>,
    /// Whether the session's end was handled, once for the process.
    session_ended: Cell<bool>,
    /// The host, lent by the layer's wait while it lasts, which a modal loop turns, and a panic in
    /// a procedure, resumed once the layer has its thread back.
    lent: Lent,
    /// Win32's modal loops running, each with its window, innermost last.
    modal: RefCell<Vec<(HWND, Modal)>>,
    /// Whether a turn within a modal loop waits for the timer that comes once input is read.
    put_off: Cell<bool>,
    /// A turn from within a modal loop ended the run.
    ended: Cell<bool>,
}

impl Run {
    /// The run of the program's `instance`, no window made yet, no thread started.
    fn new(instance: HINSTANCE) -> Self {
        Self {
            instance,
            messages: Cell::new(std::ptr::null_mut()),
            windows: RefCell::default(),
            next: Cell::new(WindowId::FIRST),
            inputs: RefCell::default(),
            pending: Cell::new(false),
            anchor: RefCell::default(),
            suspends: RefCell::new(Suspends::new()),
            asks: OnceCell::new(),
            wakes: Arc::default(),
            deadlines: RefCell::default(),
            cover: RefCell::default(),
            signals: RefCell::default(),
            clipboard: Clipboard::default(),
            cloak: RefCell::default(),
            deadline: Cell::new(None),
            keys: RefCell::default(),
            layout: RefCell::default(),
            focused: Cell::new(None),
            texts: Texts::default(),
            dispatched: Cell::new(std::ptr::null_mut()),
            foreign: Cell::new(false),
            asked_turn: Cell::new(false),
            last_active: Cell::new(None),
            locked: Cell::new(false),
            session_ended: Cell::new(false),
            lent: Lent::default(),
            modal: RefCell::default(),
            put_off: Cell::new(false),
            ended: Cell::new(false),
        }
    }

    /// The windows open, in their order: a copy, which no call of Win32 then borrows.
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

    fn window_of(&self, hwnd: HWND) -> Option<Rc<Window>> {
        self.windows
            .borrow()
            .iter()
            .find(|window| window.hwnd() == hwnd)
            .cloned()
    }

    /// The window that a message names by its number.
    fn window_numbered(&self, number: usize) -> Option<Rc<Window>> {
        self.windows
            .borrow()
            .iter()
            .find(|window| cover::window_number(window.id) == number)
            .cloned()
    }

    /// `act` on the cover's thread, where it runs: what it answers.
    fn with_cover<R>(&self, act: impl FnOnce(&Cover) -> R) -> Option<R> {
        self.cover.borrow().as_ref().map(act)
    }

    /// Asks the next refresh of `monitor`'s display: its thread's number and the count of its
    /// refreshes before the ask; none where no thread runs, or none could start.
    fn ask_refresh(&self, monitor: HMONITOR) -> Option<(usize, u64)> {
        self.signals
            .borrow_mut()
            .as_mut()?
            .ask(monitor, clock::now())
    }

    /// Gives the host `inputs` of `window`, each at `at`, after what an input method did before
    /// them.
    fn tell(&self, window: WindowId, at: EventTime, inputs: impl IntoIterator<Item = Input>) {
        self.fold_text();
        self.push(window, at, inputs);
    }

    fn push(&self, window: WindowId, at: EventTime, inputs: impl IntoIterator<Item = Input>) {
        let mut told = self.inputs.borrow_mut();
        let before = told.len();
        for input in inputs {
            self.note_for_text(&input);
            told.push((at, window, input));
        }
        if told.len() > before {
            self.pending.set(true);
        }
    }

    /// Gives the host what the keyboard told of `window`, each at its message's time, anchored, or
    /// as received.
    fn tell_keys(&self, window: WindowId, told: Vec<(Stamp, Input)>) {
        let received = clock::now();
        for (stamp, input) in told {
            let at = match stamp {
                Stamp::Message(millis) => {
                    EventTime::anchored(self.anchor.borrow_mut().time(millis, received))
                }
                Stamp::Received => EventTime::received(received),
            };
            self.tell(window, at, [input]);
        }
    }

    /// The layer's wait, the host lent meanwhile: the thread's messages handled, until something
    /// came or `deadline` passed, or a turn within a modal loop ended the run.
    fn wait(&self, deadline: Option<Instant>) -> Waited {
        let mut message = MSG::default();
        loop {
            // SAFETY: a live message, which the calls fill, then read, of this thread's queue.
            while unsafe { PeekMessageW(&raw mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) }
                != 0
            {
                // SAFETY: the message just taken.
                unsafe {
                    TranslateMessage(&raw const message);
                    self.dispatched.set(message.hwnd);
                    DispatchMessageW(&raw const message);
                }
                self.dispatched.set(std::ptr::null_mut());
                self.lent.resume();
                if self.ended.get() {
                    return Waited::Ended;
                }
                self.settle_text();
                if self.text_waits() {
                    return Waited::Ready;
                }
            }
            // A sent message, which `PeekMessageW` hands the procedure itself, may have ended the
            // run or panicked too.
            self.lent.resume();
            if self.ended.get() {
                return Waited::Ended;
            }
            if self.pending.get() || self.due() {
                return Waited::Ready;
            }
            self.waits(deadline);
            // SAFETY: no handle: the wait ends with a message in the queue, seen or not.
            unsafe {
                MsgWaitForMultipleObjectsEx(
                    0,
                    std::ptr::null(),
                    windows_sys::Win32::System::Threading::INFINITE,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                );
            }
        }
    }

    /// Holds a panic of a procedure, the first of them, and ends the modal loops, so that the
    /// layer's wait has its thread back to resume it.
    fn hold_panic(&self, payload: Box<dyn Any + Send>) {
        if self.lent.hold(payload) {
            self.end_modal();
        }
    }

    /// What came since the last turn.
    fn happened(&self) -> Happened {
        self.lent.resume();
        // Before what other threads ask is read: one that asks after it was read wakes the loop
        // again, where a wake taken later than what it brings would lose it.
        let asks = self.asks.get();
        let woken = asks.is_some_and(|asks| asks.take_woken());
        let terminated = asks.is_some_and(|asks| asks.take_terminated());
        // Before the events read from here on are timed: their anchor is made again after a
        // suspend.
        let resumed = self.suspends.borrow_mut().resumed();
        if resumed.is_some() {
            self.anchor.borrow_mut().reset();
        }
        // A Shift or Windows key whose release Windows merged with the other Shift's, or a hotkey
        // took: the keys held are those of the window that holds the focus.
        let mut found = Vec::new();
        self.keys
            .borrow_mut()
            .turn(keyboard::key_state(), &self.layout.borrow(), &mut found);
        if let Some(focused) = self.focused.get() {
            self.tell_keys(focused, found);
        }
        self.fold_text();
        self.pending.set(false);
        self.asked_turn.set(false);
        let more = self.text_taken(input_waits());
        if more {
            // Windows may count input that no message gives any more: the turn promised comes anyway.
            self.pending.set(true);
            self.ask_turn_within();
        }
        let inputs = std::mem::take(&mut *self.inputs.borrow_mut());
        let windows = self
            .windows()
            .iter()
            .filter_map(|window| Some((window.id, window.happened()?)))
            .collect();
        Happened {
            inputs,
            windows,
            terminated,
            woken,
            resumed,
            reopened: false,
            more,
            clipboard: self.clipboard.take_answers(),
        }
    }

    /// The host waits for `deadline`: each window that draws not is let go of by the cover's watch.
    fn waits(&self, deadline: Option<Instant>) {
        for window in self.windows() {
            window.waits(deadline);
        }
    }

    /// Win32's modal loop of `kind` began on `hwnd`.
    fn modal_entered(&self, hwnd: HWND, kind: Modal) {
        self.modal.borrow_mut().push((hwnd, kind));
    }

    /// Win32's modal loop of `kind` on `hwnd` ended: its last of that kind, if any, is forgotten.
    fn modal_exited(&self, hwnd: HWND, kind: Modal) {
        let mut modal = self.modal.borrow_mut();
        if let Some(at) = modal.iter().rposition(|&entry| entry == (hwnd, kind)) {
            modal.remove(at);
        }
    }

    fn in_modal(&self) -> bool {
        !self.modal.borrow().is_empty()
    }

    /// Ends every modal loop that runs, for good: a menu, a move, a resize, and an input method's
    /// own, which its text gone ends. By a message, as this may be called within a call of the text
    /// services', which hold the text locked.
    fn end_modal(&self) {
        if self.text_is_open() {
            // SAFETY: the run's window of messages; no pointer is passed.
            unsafe { PostMessageW(self.messages.get(), TEXTS_END, 0, 0) };
        }
        let mut windows: Vec<HWND> = self.modal.borrow().iter().map(|&(hwnd, _)| hwnd).collect();
        windows.dedup();
        // SAFETY: calls of the windows' own thread; `EndMenu` ends the thread's menu, if any.
        unsafe { EndMenu() };
        for hwnd in windows {
            // SAFETY: a window of this thread, whose modal loop runs, live while it does.
            unsafe { SendMessageW(hwnd, WM_CANCELMODE, 0, 0) };
        }
    }

    /// Forgets the modal loops of `hwnd`, which goes, after asking them to end.
    fn leave_modal(&self, hwnd: HWND) {
        let kinds: Vec<Modal> = {
            let mut modal = self.modal.borrow_mut();
            let kinds = modal
                .iter()
                .filter(|&&(of, _)| of == hwnd)
                .map(|&(_, kind)| kind)
                .collect();
            modal.retain(|&(of, _)| of != hwnd);
            kinds
        };
        if kinds.is_empty() {
            return;
        }
        // SAFETY: calls of the window's own thread, on the window that still lives.
        unsafe {
            if kinds.contains(&Modal::Menu) {
                EndMenu();
            }
            SendMessageW(hwnd, WM_CANCELMODE, 0, 0);
        }
    }

    /// The session ends, as `WM_ENDSESSION` tells `hwnd`, ending it or not, with its `flags`, once
    /// for the process. At an installer's end of the program (Windows' Restart Manager), which
    /// leaves the process to end itself, the run ends, as after a turn that answers
    /// [`Control::Exit`]. Else Windows may end the process as soon as the message returns: the
    /// host's last call, then the process ended at once with the host's status, as Chromium ends
    /// it, without the libraries' handlers of a process's exit, which may wait for threads that
    /// Windows already stopped.
    fn session_ends(&self, hwnd: HWND, ending: bool, flags: LPARAM) -> LRESULT {
        if !ending || self.session_ended.replace(true) {
            return 0;
        }
        if flags as u32 & ENDSESSION_CLOSEAPP != 0 {
            self.ended.set(true);
            self.end_modal();
            return 0;
        }
        if let Some(status) = self.end_host(hwnd) {
            // The application's last lines, which a buffer may still hold.
            let _ = std::io::Write::flush(&mut std::io::stdout());
            // SAFETY: the program's own process, which this call ends at once.
            unsafe { TerminateProcess(GetCurrentProcess(), status as u32) };
        }
        0
    }

    /// The host's last call as the session ends, a reason shown meanwhile on Windows' screen of the
    /// programs that hold the end back, by `hwnd`: the process's exit status that it answers. None
    /// while the host's own turn runs, while no wait lends it, as before the first, or while the
    /// layer holds a panic, which a clean end would hide: the end is then left to Windows, with a
    /// warning, the run's marker kept.
    fn end_host(&self, hwnd: HWND) -> Option<i32> {
        if self.lent.panicked() {
            tracing::warn!(
                "the session ends on a panic of the layer: the application is not stopped"
            );
            return None;
        }
        if !self.lent.ready() {
            tracing::warn!(
                "the session ends while the host is not waiting: the application is not stopped"
            );
            return None;
        }
        let reason = wide("Saving its work");
        // SAFETY: a live window of this thread, and a reason ended by a null that lives during the
        // call.
        unsafe { ShutdownBlockReasonCreate(hwnd, reason.as_ptr()) };
        let status = self.lent.call(|host| host.session_ends());
        // SAFETY: as above.
        unsafe { ShutdownBlockReasonDestroy(hwnd) };
        status
    }

    /// What the host tells of the point `at` of `window`'s bar ([`crate::Handler::point`]): the
    /// client's while the host's own turn runs, no wait lends it, the run ended, or a panic is held.
    fn point(&self, window: WindowId, at: [f32; 2]) -> Region {
        if self.ended.get() {
            return Region::Client;
        }
        self.lent
            .call(|host| host.point(window, at))
            .unwrap_or(Region::Client)
    }

    /// Arms the deadline, none to disarm it.
    fn arm(&self, deadline: Option<Instant>) {
        if self.deadline.get() == deadline {
            return;
        }
        self.deadline.set(deadline);
        if let Some(deadlines) = self.deadlines.borrow().as_ref() {
            deadlines.arm(deadline.map(|deadline| deadline - clock::now()));
        }
    }

    fn due(&self) -> bool {
        self.deadline
            .get()
            .is_some_and(|deadline| clock::now() >= deadline)
    }

    /// The displays changed, as a window was told: the signals read their periods again, and the
    /// windows that waited for a display that went ask the display that now holds them.
    fn displays_changed(&self) {
        let ended = self
            .signals
            .borrow_mut()
            .as_mut()
            .map(Signals::displays_changed)
            .unwrap_or_default();
        for window in self.windows() {
            if window.asked_after.get().is_some()
                && window
                    .display
                    .get()
                    .is_some_and(|display| ended.contains(&display))
            {
                window.ask_refresh();
            }
        }
    }

    /// The refresh counted `count` of the display numbered `display` came at `at`: given to each
    /// window that asked one of that display before it.
    fn refreshed(&self, display: usize, count: u64, at: Instant) {
        for window in self.windows() {
            if window.display.get() == Some(display)
                && signal::answers(window.asked_after.get(), count)
            {
                window.signalled(at);
            }
        }
    }

    /// Handles a message of the window of messages; none to leave it to Windows' own handling.
    fn message(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        match message {
            WAKE => {
                self.pending.set(true);
                Some(0)
            }
            SIGNAL => {
                let display = wparam;
                let count = u64::try_from(lparam).unwrap_or(0);
                let at = self
                    .signals
                    .borrow()
                    .as_ref()
                    .and_then(|signals| signals.last(display));
                if let Some(at) = at {
                    self.refreshed(display, count, at);
                }
                Some(0)
            }
            DEADLINE => {
                // The timer counts on the system's interrupt time, the deadline on the host's
                // clock: one that signals a little early is armed again for what remains, which
                // the wait, or the modal loop's turn, reads.
                if let Some(remains) = still_to_wait(self.deadline.get(), clock::now())
                    && let Some(deadlines) = self.deadlines.borrow().as_ref()
                {
                    deadlines.arm(Some(remains));
                }
                Some(0)
            }
            COVERED => {
                // A window that went meanwhile is told nothing.
                if let Some(window) = self.window_numbered(wparam) {
                    window.hide(Hidden::Covered, lparam != 0);
                }
                Some(0)
            }
            CLIPBOARD => {
                self.pending.set(true);
                Some(0)
            }
            TEXT => {
                self.settle_text();
                self.gather_text_focus();
                Some(0)
            }
            TEXTS_END => {
                self.stop_texts();
                Some(0)
            }
            WM_TIMER if wparam == CLIPBOARD_AGAIN => {
                self.clipboard.again(self.messages.get(), &self.wakes);
                Some(0)
            }
            _ => None,
        }
    }

    /// Handles by `handle` a message that `hwnd`'s procedure is given, knowing whether a loop that
    /// is not the layer's read it: Win32's modal loop, or one that an input method runs of its own,
    /// as Microsoft's Korean one does while its list of Chinese characters is open. Only a message
    /// `posted` tells so: any call of Win32's hands out those that are sent.
    fn within<R>(&self, hwnd: HWND, posted: bool, handle: impl FnOnce() -> R) -> R {
        let own = self.dispatched.get() == hwnd;
        if own {
            self.dispatched.set(std::ptr::null_mut());
        }
        let before = self.foreign.replace(posted && !own);
        let handled = handle();
        self.foreign.set(before);
        handled
    }

    /// Asks for a turn by a message, which a foreign loop hands out, where something came by a
    /// message that the layer's wait did not hand out itself: only while a field is open to the
    /// input methods, whose loops tell nothing of themselves.
    fn ask_turn_within(&self) {
        let waits = self.pending.get() && self.text_is_open() && self.lent.ready();
        if waits && !self.ended.get() && !self.asked_turn.replace(true) {
            // SAFETY: the run's window of messages; no pointer is passed.
            unsafe { PostMessageW(self.messages.get(), TEXT, 0, 0) };
        }
    }

    /// Whether a loop that is not the layer's reads the messages.
    fn in_foreign_loop(&self) -> bool {
        self.in_modal() || self.foreign.get()
    }

    /// Turns the host from within a loop that is not the layer's, where something came or the
    /// deadline passed; never while a panic is held, which the layer's wait resumes. Resumed here,
    /// it would unwind to the procedure, which would hold it and end the modal loop again, by a
    /// message that would come back here, and so on until the stack ran out.
    fn turn_within(self: &Rc<Self>) {
        if !self.in_foreign_loop() || self.ended.get() || !self.lent.ready() {
            return;
        }
        if !self.pending.get() && !self.due() {
            return;
        }
        let happened = self.happened();
        let turned = self.lent.call(|host| host.turn(&mut View(self), happened));
        let Some(control) = turned else {
            return;
        };
        match control {
            Control::Wait(deadline) => {
                self.arm(deadline);
                self.waits(deadline);
            }
            Control::Exit => {
                self.ended.set(true);
                self.end_modal();
            }
        }
    }

    /// Turns the host from within Win32's modal loop, after a message of the window of messages,
    /// `hwnd`, unless input waits in the thread's queue. Windows reads posted messages before
    /// input: a turn longer than a display's refresh, which finds the next refresh's message
    /// posted as it ends, would keep a modal loop from ever reading the mouse, a window dragged by
    /// its title never moving. The turn is then put off to a timer, whose message Windows makes
    /// only once the queue holds no input; the modal loop's moves of a window, which Windows sends
    /// as it reads the input, turn the host meanwhile. A timer already armed is left to come, as
    /// one armed again would start its wait over; where none can be armed, the turn comes now.
    fn turn_within_after_input(self: &Rc<Self>, hwnd: HWND, message: u32, wparam: WPARAM) {
        if message == WM_TIMER && wparam == PUT_OFF {
            // SAFETY: the timer that this function set on the live window of messages.
            unsafe { KillTimer(hwnd, PUT_OFF) };
            self.put_off.set(false);
        }
        if self.in_foreign_loop() && (self.pending.get() || self.due()) && input_waits() {
            if self.put_off.get() {
                return;
            }
            // SAFETY: the live window of messages, of this thread, whose procedure kills the timer
            // as it comes; its destruction destroys it too.
            if unsafe { SetTimer(hwnd, PUT_OFF, USER_TIMER_MINIMUM, None) } != 0 {
                self.put_off.set(true);
                return;
            }
        }
        self.turn_within();
    }

    /// Opens a window as `opening` says, the run's `first` where Windows places it, a later one
    /// beside the window in use: its name. A panic held as it is made is resumed for the first,
    /// which no host's turn runs around; for a later one, it waits for the layer's wait, which
    /// tells it as the layer's own.
    fn open_window(self: &Rc<Self>, opening: &Opening, first: bool) -> Result<WindowId, Error> {
        let id = self.next.get();
        // SAFETY: the system's arrow, loaded once and shared.
        let arrow = unsafe { LoadCursorW(std::ptr::null_mut(), IDC_ARROW) };
        let window = Rc::new(Window::new(
            Rc::clone(self),
            id,
            opening.min_size,
            arrow,
            opening.bar,
        ));
        let beside = if first { None } else { self.beside() };
        // A later window made small at its first place, so that it is made on that display, at
        // its scale, then placed and sized.
        let (start, made) = beside.map_or(([CW_USEDEFAULT; 2], [CW_USEDEFAULT; 2]), |beside| {
            (beside.start, [1, 1])
        });
        let class = wide(CLASS);
        let title = wide(&opening.title);
        // SAFETY: the class registered by `Platform::open`, a title ended by a null, and the
        // window's state, borrowed: the procedure takes a count of its own at `WM_NCCREATE`, which
        // it gives back at `WM_NCDESTROY`, and this call keeps its own until it returns.
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                start[0],
                start[1],
                made[0],
                made[1],
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                self.instance,
                Rc::as_ptr(&window).cast(),
            )
        };
        if hwnd.is_null() {
            let error = failed("the window could not open");
            if first {
                self.lent.resume();
            }
            return Err(error);
        }
        self.next.set(id.next());
        self.text_window_opens(hwnd);
        // In the run's windows first, so that a panic held during the creation destroys it as the
        // run ends.
        self.windows.borrow_mut().push(Rc::clone(&window));
        if first {
            self.lent.resume();
        }
        // SAFETY: the live window.
        window.dpi.set(unsafe { GetDpiForWindow(hwnd) }.max(1));
        let [width, height] = window.outer(window.physical(window.with_bar(opening.size)));
        let (at, mut flags) = match beside {
            Some(beside) => (
                cascade(beside.corner, beside.step, [width, height], beside.work),
                SWP_NOZORDER | SWP_NOACTIVATE,
            ),
            None => ([0, 0], SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE),
        };
        // Its frame computed again at its scale, Windows' caption taken out where the host draws
        // the bar.
        if opening.bar > 0 {
            flags |= SWP_FRAMECHANGED;
        }
        // SAFETY: the live window, which the call places and sizes, sending its messages.
        unsafe {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                at[0],
                at[1],
                width,
                height,
                flags,
            )
        };
        self.with_cover(|cover| cover.follow(id, hwnd));
        // Before the window shows, and as it is in the run, where a client that asks finds it; before
        // it fills its display too, which may activate it: the adapter hears every focus told.
        window.reader_opens(running::Platform::waker(&View(self)));
        if opening.fullscreen {
            window.set_fullscreen(true);
        }
        // Before the window shows: Windows tells its display's state at once.
        *window.notices.borrow_mut() = Some(Notices::register(hwnd));
        // The first as the program's start asks; a later one activated, but while a modal loop of
        // the program's runs, which its activation would end.
        let show = if first {
            SW_SHOWDEFAULT
        } else if self.in_modal() {
            SW_SHOWNA
        } else {
            SW_SHOWNORMAL
        };
        // SAFETY: the live window.
        unsafe { ShowWindow(hwnd, show) };
        if first {
            self.lent.resume();
        }
        window.tell_size();
        Ok(id)
    }

    /// Where a later window opens: beside the window last activated, or else the last opened, on
    /// its display; none where no window lives, or Windows does not tell.
    fn beside(&self) -> Option<Beside> {
        // A minimized window lies nowhere on a display.
        let shown = |window: &Rc<Window>| !window.hiding.get().has(Hidden::Minimized);
        let reference = self
            .last_active
            .get()
            .and_then(|id| self.window(id))
            .filter(shown)
            .or_else(|| {
                self.windows
                    .borrow()
                    .iter()
                    .rev()
                    .find(|w| shown(w))
                    .cloned()
            })?;
        let hwnd = reference.hwnd();
        let mut outer = RECT::default();
        let mut monitor = MONITORINFO {
            cbSize: u32::try_from(size_of::<MONITORINFO>()).unwrap_or(u32::MAX),
            ..Default::default()
        };
        // SAFETY: a live window of the run, and live structures, the second's size in its field.
        let read = unsafe {
            GetWindowRect(hwnd, &raw mut outer) != 0
                && GetMonitorInfoW(
                    MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST),
                    &raw mut monitor,
                ) != 0
        };
        if !read {
            return None;
        }
        let dpi = reference.dpi.get();
        // SAFETY: metrics of the system, at a window's dots an inch.
        let step = unsafe {
            GetSystemMetricsForDpi(SM_CYCAPTION, dpi)
                + GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi)
                + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
        };
        let work = monitor.rcWork;
        let work = [work.left, work.top, work.right, work.bottom];
        let corner = [outer.left, outer.top];
        Some(Beside {
            // Made on that display, at its scale, before its size is known.
            start: cascade(corner, step, [1, 1], work),
            corner,
            step,
            work,
        })
    }

    /// Destroys the window `id`, which the host let go of: it leaves the run, the cover's thread and
    /// its notices first, its modal loop ended, then Windows destroys it, from within that loop
    /// too, its procedure holding its state for the call.
    fn destroy_window(&self, id: WindowId) {
        let window = {
            let mut windows = self.windows.borrow_mut();
            let Some(at) = windows.iter().position(|window| window.id == id) else {
                return;
            };
            windows.remove(at)
        };
        let hwnd = window.hwnd();
        self.stop_text(id);
        self.with_cover(|cover| cover.forget(id, hwnd));
        window.reader_closes();
        drop(window.notices.take());
        if self.last_active.get() == Some(id) {
            self.last_active.set(None);
        }
        self.leave_modal(hwnd);
        // SAFETY: the live window of this thread, which the call destroys, sending its messages.
        unsafe { DestroyWindow(hwnd) };
    }
}

/// Where a later window opens: its first place, on the display of the window in use, then that
/// window's corner, the step between them, and the display's work area.
#[derive(Clone, Copy)]
struct Beside {
    start: [i32; 2],
    corner: [i32; 2],
    step: i32,
    work: [i32; 4],
}

thread_local! {
    /// The run whose windows' cloaks the hook follows on this thread: set while the hook lives,
    /// which `Platform`'s drop undoes before the run goes.
    static CLOAK_FOLLOWED: RefCell<Weak<Run>> = const { RefCell::new(Weak::new()) };
}

/// The hook of the cloak's events of the program's own windows, which Windows calls on the windows'
/// thread within its calls that read messages, a window's own procedure's included: the window's
/// cloak read again, its signal held or asked again, and the other windows' watches told. A panic
/// is held as a procedure holds one.
unsafe extern "system" fn cloak_changed(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if object != OBJID_WINDOW || child != CHILDID_SELF as i32 {
        return;
    }
    let Some(run) = CLOAK_FOLLOWED.with_borrow(Weak::upgrade) else {
        return;
    };
    let Some(window) = run.window_of(hwnd) else {
        return;
    };
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| {
        let cloaked = life::cloaked(hwnd);
        window.hide(Hidden::Cloaked, cloaked);
        window.own_event(if cloaked {
            rules::EVENT_OBJECT_CLOAKED
        } else {
            rules::EVENT_OBJECT_UNCLOAKED
        });
    })) {
        run.hold_panic(payload);
    }
}

/// At `WM_NCCREATE`: the state that `CreateWindowExW` was given, borrowed, kept in the window's
/// data with a count of its own, which [`release`] gives back at `WM_NCDESTROY`.
///
/// # Safety
///
/// `lparam` is `WM_NCCREATE`'s, of a window whose creation was given a pointer of `Rc::as_ptr` of
/// a `T` that lives during the call.
unsafe fn adopt<T>(hwnd: HWND, lparam: LPARAM) {
    // SAFETY: Windows gives the window's creation, live during the message, whose parameter is
    // the state, live as the caller says; the count taken is the window's own.
    unsafe {
        let creation = &*(lparam as *const CREATESTRUCTW);
        let state = creation.lpCreateParams.cast::<T>().cast_const();
        Rc::increment_strong_count(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);
    }
}

/// The window's state, a count taken for the caller: none before `WM_NCCREATE`, or after
/// `WM_NCDESTROY`.
///
/// # Safety
///
/// The window's data is null, or a `T` that [`adopt`] kept there.
unsafe fn borrowed<T>(hwnd: HWND) -> Option<Rc<T>> {
    // SAFETY: as the caller says; the window's own count keeps the state live, and the count taken
    // here is the caller's.
    unsafe {
        let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const T;
        if state.is_null() {
            return None;
        }
        Rc::increment_strong_count(state);
        Some(Rc::from_raw(state))
    }
}

/// At `WM_NCDESTROY`: the window's own count of its state given back, its data emptied.
///
/// # Safety
///
/// As [`borrowed`].
unsafe fn release<T>(hwnd: HWND) {
    // SAFETY: as the caller says; the count given back is the one that `adopt` took, once: the
    // window's data no longer holds it.
    unsafe {
        let state = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *const T;
        if !state.is_null() {
            drop(Rc::from_raw(state));
        }
    }
}

/// A window's procedure: each message handled by the window's state, held for the call, a panic
/// held for the layer to resume, the host turned from within a modal loop.
unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        // SAFETY: `open_window` gave the window's creation its state's pointer, which it keeps
        // live during the creation.
        unsafe { adopt::<Window>(hwnd, lparam) };
    }
    // SAFETY: the window's data is null, or the state that `adopt` kept.
    let Some(window) = (unsafe { borrowed::<Window>(hwnd) }) else {
        // SAFETY: Windows' own handling of a message of the live window.
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    if message == WM_NCCREATE {
        window.made(hwnd);
    }
    let handled = catch_unwind(AssertUnwindSafe(|| {
        let own = window.run.dispatched.get() == hwnd;
        window.run.within(hwnd, false, || {
            let answer = window.message(message, wparam, lparam);
            // A client of UI Automation waits on this one, within its own call: what it asks turns
            // the host by a message posted.
            if message != WM_GETOBJECT {
                window.run.turn_within();
                if !own {
                    window.run.ask_turn_within();
                }
            }
            answer
        })
    }));
    if message == WM_NCDESTROY {
        // SAFETY: as above; the window's last message.
        unsafe { release::<Window>(hwnd) };
    }
    match handled {
        Ok(Some(answer)) => answer,
        // SAFETY: Windows' own handling of a message of the live window.
        Ok(None) => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
        Err(payload) => {
            window.run.hold_panic(payload);
            0
        }
    }
}

/// Whether input waits in the thread's queue: the mouse's, the keyboard's, a touch's or a pen's.
fn input_waits() -> bool {
    // SAFETY: a call without pointers on this thread's queue. It marks the input there as seen,
    // which keeps no wait from ending: the layer's waits ask `MWMO_INPUTAVAILABLE`, which ends on
    // input seen too, and Win32's modal loops read their queue before they wait.
    let status = unsafe { GetQueueStatus(QS_INPUT | QS_POINTER | QS_TOUCH) };
    status >> 16 != 0
}

/// The window of messages' procedure: the layer's own messages handled by the run, held for the
/// call, the host turned from within a modal loop, after the input that waits.
unsafe extern "system" fn messages_procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        // SAFETY: `Platform::open` gave the window's creation the run's pointer, which it keeps
        // live during the creation.
        unsafe { adopt::<Run>(hwnd, lparam) };
    }
    // SAFETY: the window's data is null, or the run that `adopt` kept.
    let Some(run) = (unsafe { borrowed::<Run>(hwnd) }) else {
        // SAFETY: Windows' own handling of a message of the live window.
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    let handled = catch_unwind(AssertUnwindSafe(|| {
        // The layer's own messages and its timers, all posted.
        let posted = message >= WM_APP || message == WM_TIMER;
        run.within(hwnd, posted, || {
            let answer = run.message(message, wparam, lparam);
            run.turn_within_after_input(hwnd, message, wparam);
            answer
        })
    }));
    if message == WM_NCDESTROY {
        // SAFETY: as above; the window's last message.
        unsafe { release::<Run>(hwnd) };
    }
    match handled {
        Ok(Some(answer)) => answer,
        // SAFETY: Windows' own handling of a message of the live window.
        Ok(None) => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
        Err(payload) => {
            run.hold_panic(payload);
            0
        }
    }
}

/// The run's requests and reads: the platform's own, and the view that a turn from within a modal
/// loop is given.
struct View<'a>(&'a Rc<Run>);

impl View<'_> {
    /// Posts `window` the system menu's `command`, which Windows then acts on as its own buttons'
    /// commands, after the host's turn: a maximize, a restore or a minimize.
    fn command(&self, window: WindowId, command: u32) {
        if let Some(window) = self.0.window(window) {
            // SAFETY: the live window, of this thread; a message without pointers.
            unsafe { PostMessageW(window.hwnd(), WM_SYSCOMMAND, command as WPARAM, 0) };
        }
    }
}

impl running::Platform for View<'_> {
    fn happened(&mut self) -> Result<Happened, Error> {
        Ok(self.0.happened())
    }

    /// Never called: the layer's own wait serves the loop, which a turn from within it never
    /// reaches.
    fn wait(&mut self, _: Option<Instant>, _: &mut dyn Turn) -> Result<Waited, Error> {
        Ok(Waited::Ready)
    }

    /// Each window opened since, once, in the order that they opened.
    fn sized(&mut self) -> Vec<(WindowId, Drawn)> {
        self.0
            .windows()
            .iter()
            .filter(|window| !window.told_sized.replace(true))
            .map(|window| (window.id, window.drawn()))
            .collect()
    }

    fn open(&mut self, opening: Opening) -> Result<WindowId, Error> {
        self.0.open_window(&opening, false)
    }

    fn has(&self, window: WindowId) -> bool {
        self.0.window(window).is_some()
    }

    fn destroy(&mut self, window: WindowId) {
        self.0.destroy_window(window);
    }

    fn raw_handles(&self, window: WindowId) -> Option<(RawDisplayHandle, RawWindowHandle)> {
        let window = self.0.window(window)?;
        let mut handle = Win32WindowHandle::new(
            NonZeroIsize::new(window.hwnd() as isize)
                .expect("a window is made before it joins the run"),
        );
        handle.hinstance = NonZeroIsize::new(self.0.instance as isize);
        Some((
            RawDisplayHandle::Windows(WindowsDisplayHandle::new()),
            RawWindowHandle::Win32(handle),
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

    fn update_reader(&mut self, window: WindowId, update: TreeUpdate) {
        if let Some(window) = self.0.window(window) {
            window.update_reader(update);
        }
    }

    fn set_title(&mut self, window: WindowId, title: &str) {
        let Some(window) = self.0.window(window) else {
            return;
        };
        let title = wide(title);
        // SAFETY: the live window, and a wide string ended by a null, read during the call.
        unsafe { SetWindowTextW(window.hwnd(), title.as_ptr()) };
    }

    fn set_min_size(&mut self, window: WindowId, size: Option<[u32; 2]>) -> bool {
        let Some(window) = self.0.window(window) else {
            return false;
        };
        let size = size.map(|size| window.with_bar(size));
        window.min_size.set(size);
        if let Some(min) = size {
            let [width, height] = window.client_pixels();
            let [least_width, least_height] = window.physical(min);
            if width < least_width || height < least_height {
                let [outer_width, outer_height] =
                    window.outer([width.max(least_width), height.max(least_height)]);
                // SAFETY: the live window, which the call sizes, sending its messages.
                unsafe {
                    SetWindowPos(
                        window.hwnd(),
                        std::ptr::null_mut(),
                        0,
                        0,
                        outer_width,
                        outer_height,
                        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
        }
        false
    }

    fn set_fullscreen(&mut self, window: WindowId, fullscreen: bool) {
        if let Some(window) = self.0.window(window) {
            window.set_fullscreen(fullscreen);
        }
    }

    fn activate(&mut self, window: WindowId, activation: Activation) {
        let Some(window) = self.0.window(window) else {
            return;
        };
        let hwnd = window.hwnd();
        // Windows may refuse the front to a program that the person did not last use: it asks
        // for attention then.
        // SAFETY: the live window.
        if activation == Activation::Front && unsafe { SetForegroundWindow(hwnd) } != 0 {
            return;
        }
        let flash = FLASHWINFO {
            cbSize: u32::try_from(size_of::<FLASHWINFO>()).unwrap_or(u32::MAX),
            hwnd,
            dwFlags: FLASHW_TRAY | FLASHW_TIMERNOFG,
            uCount: 0,
            dwTimeout: 0,
        };
        // SAFETY: a live structure whose size its field says, of the live window.
        unsafe { FlashWindowEx(&raw const flash) };
    }

    fn set_cursor(&mut self, window: WindowId, shape: CursorShape) {
        let Some(window) = self.0.window(window) else {
            return;
        };
        let name = match shape {
            CursorShape::Text => IDC_IBEAM,
            CursorShape::ResizeHorizontal => IDC_SIZEWE,
            CursorShape::ResizeVertical => IDC_SIZENS,
            CursorShape::ResizeDiagonalDown => IDC_SIZENWSE,
            CursorShape::ResizeDiagonalUp => IDC_SIZENESW,
            _ => IDC_ARROW,
        };
        // SAFETY: one of the system's cursors, which the call loads once and shares.
        let cursor = unsafe { LoadCursorW(std::ptr::null_mut(), name) };
        if cursor.is_null() {
            return;
        }
        window.cursor.set(cursor);
        if window.inside.get().is_some() {
            // SAFETY: a cursor of the system's, which lives as the process does.
            unsafe { SetCursor(cursor) };
        }
    }

    // Windows moves, resizes and shows the menu of a window by its own caption, borders and the
    // host's bar's caption and top edge, which the host's answers to `WM_NCHITTEST` give it.
    fn start_move(&mut self, _: WindowId, _: Pointer) {}
    fn start_resize(&mut self, _: WindowId, _: Pointer, _: Edge) {}
    fn show_menu(&mut self, _: WindowId, _: Pointer, _: [f32; 2]) {}

    fn set_maximized(&mut self, window: WindowId, maximized: bool) {
        if self
            .0
            .window(window)
            .is_some_and(|window| window.to_maximize(maximized))
        {
            self.command(window, if maximized { SC_MAXIMIZE } else { SC_RESTORE });
        }
    }

    fn minimize(&mut self, window: WindowId) {
        self.command(window, SC_MINIMIZE);
    }

    fn write_clipboard(&mut self, text: String) {
        let run = self.0;
        run.clipboard.write(run.messages.get(), &run.wakes, &text);
    }

    fn read_clipboard(&mut self) -> Option<ClipboardRead> {
        self.0.clipboard.read(&self.0.wakes)
    }

    fn start_text(&mut self, window: WindowId, field: TextField) -> Option<TextStart> {
        self.0.start_text(window, field)
    }

    fn update_text(&mut self, window: WindowId, field: TextField, _: TextCause) {
        self.0.update_text(window, field);
    }

    fn stop_text(&mut self, window: WindowId) {
        self.0.stop_text(window);
    }

    fn ask_signal(&mut self, window: WindowId) -> u64 {
        self.0
            .window(window)
            .map_or(0, |window| window.ask_signal())
    }
}

/// The platform: the run, where every procedure finds it.
pub(crate) struct Platform {
    run: Rc<Run>,
}

impl Platform {
    /// Starts the run, its window of messages and its threads, and opens its first window as
    /// `opening` says.
    pub(crate) fn open(opening: Opening) -> Result<Self, Error> {
        // Each display's scale, its second version; a manifest or the host may have set it first,
        // which the call then refuses, harmlessly.
        // SAFETY: a constant context that Windows defines.
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        // SAFETY: null names the program's own module, which lives as the process does.
        let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
        for (name, procedure) in [
            (
                CLASS,
                procedure as unsafe extern "system" fn(_, _, _, _) -> _,
            ),
            (MESSAGES_CLASS, messages_procedure),
        ] {
            let class = wide(name);
            let description = WNDCLASSEXW {
                cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).unwrap_or(u32::MAX),
                lpfnWndProc: Some(procedure),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..Default::default()
            };
            // SAFETY: a live description whose class name lives during the call. A class
            // registered already by an earlier run in the process answers zero, and serves.
            unsafe { RegisterClassExW(&raw const description) };
        }
        let run = Rc::new(Run::new(instance));
        // Owned first, so that what follows is undone however it ends.
        let platform = Self {
            run: Rc::clone(&run),
        };
        let class = wide(MESSAGES_CLASS);
        // SAFETY: the class registered above, and the run, borrowed, as `open_window` gives a
        // window's state.
        let messages = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                instance,
                Rc::as_ptr(&run).cast(),
            )
        };
        if messages.is_null() {
            let error = failed("the layer's window of messages could not open");
            run.lent.resume();
            return Err(error);
        }
        run.messages.set(messages);
        let poster = Poster(messages as isize);
        *run.wakes.lock().unwrap_or_else(PoisonError::into_inner) = Some(poster);
        let wakes = Arc::clone(&run.wakes);
        // The waker outlives the run, in the interface's tasks and in the termination's handler:
        // it posts nothing once the window of messages goes.
        let asks = Asks::new(move || {
            if let Some(poster) = *wakes.lock().unwrap_or_else(PoisonError::into_inner) {
                poster.post(WAKE, 0, 0);
            }
        });
        wake::on_termination(&asks);
        let _ = run.asks.set(asks);
        *run.deadlines.borrow_mut() = Some(
            Deadlines::start(poster, DEADLINE)
                .map_err(|cause| Error::new("the deadlines' thread", cause))?,
        );
        *run.cover.borrow_mut() = Cover::start(poster, COVERED).unwrap_or_else(|error| {
            tracing::warn!(%error, "the cover's thread: a covered window keeps drawing");
            None
        });
        *run.signals.borrow_mut() = Some(Signals::new(poster, SIGNAL));
        // Each window opens shown, never cloaked: a cloak read as it opens whose end the hook
        // missed would hold its frames for good.
        *run.cloak.borrow_mut() = Some(CloakHook::hook(Some(cloak_changed)));
        CLOAK_FOLLOWED.set(Rc::downgrade(&run));
        // Before the first window shows, which gives it the focus and the keys.
        *run.layout.borrow_mut() = keyboard::table(keyboard::current());
        run.open_window(&opening, true)?;
        Ok(platform)
    }
}

impl running::Platform for Platform {
    fn happened(&mut self) -> Result<Happened, Error> {
        Ok(self.run.happened())
    }

    fn wait(&mut self, deadline: Option<Instant>, host: &mut dyn Turn) -> Result<Waited, Error> {
        let run = &*self.run;
        run.arm(deadline);
        Ok(run.lent.during(host, || run.wait(deadline)))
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
        clock::now()
    }

    fn waker(&self) -> Waker {
        View(&self.run).waker()
    }

    fn update_reader(&mut self, window: WindowId, update: TreeUpdate) {
        View(&self.run).update_reader(window, update);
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

    fn write_clipboard(&mut self, text: String) {
        View(&self.run).write_clipboard(text);
    }

    fn read_clipboard(&mut self) -> Option<ClipboardRead> {
        View(&self.run).read_clipboard()
    }

    fn start_text(&mut self, window: WindowId, field: TextField) -> Option<TextStart> {
        View(&self.run).start_text(window, field)
    }

    fn update_text(&mut self, window: WindowId, field: TextField, cause: TextCause) {
        View(&self.run).update_text(window, field, cause);
    }

    fn stop_text(&mut self, window: WindowId) {
        View(&self.run).stop_text(window);
    }

    /// What the program copied is Windows' already, unless another program holds the clipboard.
    fn end(&mut self) {
        let run = &self.run;
        if run.clipboard.waits() {
            // As in `drop`: every window's before one is destroyed.
            for window in run.windows() {
                window.reader_closes();
            }
            for window in run.windows() {
                run.destroy_window(window.id);
            }
            run.clipboard.end(run.messages.get());
        }
    }

    fn ask_signal(&mut self, window: WindowId) -> u64 {
        View(&self.run).ask_signal(window)
    }
}

impl Drop for Platform {
    fn drop(&mut self) {
        let run = &*self.run;
        // The threads end first, and the waker posts no more: nothing posts to the window of
        // messages once it goes.
        drop(run.deadlines.take());
        drop(run.cover.take());
        drop(run.signals.take());
        *run.wakes.lock().unwrap_or_else(PoisonError::into_inner) = None;
        run.stop_texts();
        // Each window's registrations undone while it lives, then the window; the windows taken
        // out first, so that no borrow of the run is held while Windows sends their messages.
        let windows = std::mem::take(&mut *run.windows.borrow_mut());
        // Of all, before the first window goes, which gives the keyboard to another.
        for window in &windows {
            window.reader_closes();
        }
        for window in windows {
            drop(window.notices.take());
            // SAFETY: a live window of this thread, which the call destroys; its procedure holds
            // its state for each message.
            unsafe { DestroyWindow(window.hwnd()) };
        }
        drop(run.cloak.take());
        CLOAK_FOLLOWED.set(Weak::new());
        // SAFETY: the window of messages, which no thread posts to any more; then the classes,
        // registered by `open`.
        unsafe {
            DestroyWindow(run.messages.get());
            UnregisterClassW(wide(CLASS).as_ptr(), run.instance);
            UnregisterClassW(wide(MESSAGES_CLASS).as_ptr(), run.instance);
        }
        // A panic in a procedure during the windows' end is dropped: the layer is closing.
        drop(run.lent.take());
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use uwui_types::input::{ButtonState, MouseButton, Pointer};
    use windows_sys::Win32::System::Power::POWERBROADCAST_SETTING;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HTCAPTION, HTMAXBUTTON, HTMINBUTTON, PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND,
        PBT_POWERSETTINGCHANGE, SIZE_MINIMIZED, WM_CAPTURECHANGED, WM_ENDSESSION, WM_LBUTTONUP,
        WM_MOUSEMOVE, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN, WM_NCMOUSEMOVE, WM_POINTERENTER,
        WM_POINTERLEAVE, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_SIZE, WM_WTSSESSION_CHANGE,
        WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
    };

    use super::touch::{self, Point};
    use super::window::{Area, logical_size, pixels_at};
    use super::*;

    /// A run without a window of messages, a thread or a window made, and a window of it, none
    /// made either, in its windows.
    fn a_run() -> (Rc<Run>, Rc<Window>) {
        a_run_with_bar(0)
    }

    /// As [`a_run`], the host's bar `bar` logical pixels high.
    fn a_run_with_bar(bar: u32) -> (Rc<Run>, Rc<Window>) {
        let run = Rc::new(Run::new(std::ptr::null_mut()));
        let window = Rc::new(Window::new(
            Rc::clone(&run),
            WindowId::FIRST,
            None,
            std::ptr::null_mut(),
            bar,
        ));
        run.windows.borrow_mut().push(Rc::clone(&window));
        (run, window)
    }

    #[test]
    fn a_timer_that_comes_before_its_deadline_is_armed_again_for_what_remains() {
        let at = |micros: u64| Instant::from_nanos(micros * 1_000);
        // Early by 300 µs, as a timer on the interrupt time may come.
        assert_eq!(
            still_to_wait(Some(at(10_000)), at(9_700)),
            Some(Duration::from_micros(300))
        );
        // On time, or late, or with no deadline: nothing to wait for.
        assert_eq!(still_to_wait(Some(at(10_000)), at(10_000)), None);
        assert_eq!(still_to_wait(Some(at(10_000)), at(12_000)), None);
        assert_eq!(still_to_wait(None, at(12_000)), None);
    }

    #[test]
    fn a_window_leaving_its_display_comes_back_at_its_logical_size_at_the_scale_then() {
        // 800 by 600 at a scale of 1, a frame of 16 by 39 around it.
        let size = logical_size([816, 639], [16, 39], 1.0);
        assert_eq!(size, [800.0, 600.0]);
        // Its display's scale changed while it filled it, or it comes back on another display.
        assert_eq!(pixels_at(size, 1.5), [1200, 900]);
        assert_eq!(pixels_at(size, 1.25), [1000, 750]);
        // At the scale that it left: the same pixels, odd ones included, never one more or less.
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 3.5] {
            for client in [[801, 601], [1003, 517], [333, 1]] {
                let frame = [14, 31];
                let outer = [client[0] + frame[0], client[1] + frame[1]];
                let size = logical_size(outer, frame, scale);
                assert_eq!(
                    pixels_at(size, scale),
                    client.map(|side| side as u32),
                    "{client:?} at {scale}"
                );
            }
        }
        // 801 pixels at 1.5 are 534 logical ones: 534 at 1.
        assert_eq!(
            pixels_at(logical_size([801 + 14, 601 + 31], [14, 31], 1.5), 1.0),
            [534, 401]
        );
        // A frame larger than the window, as Windows never gives: no size below nothing.
        assert_eq!(logical_size([10, 10], [16, 39], 1.0), [0.0, 0.0]);
    }

    #[test]
    fn a_later_window_opens_a_step_below_and_right_of_the_one_in_use_within_its_display() {
        // A display's work area of 1920 by 1040 at 1920 across, its taskbar below: the second.
        let work = [1920, 0, 3840, 1040];
        // A step down and right of the window in use.
        assert_eq!(cascade([2000, 100], 30, [800, 600], work), [2030, 130]);
        // It would cross the right edge: back at the left one, still a step down.
        assert_eq!(cascade([3100, 100], 30, [800, 600], work), [1920, 130]);
        // It would cross the bottom: back at the top.
        assert_eq!(cascade([2000, 500], 30, [800, 600], work), [2030, 0]);
        // The window in use partly off the display, to its left: at the display's edge.
        assert_eq!(cascade([1000, 100], 30, [800, 600], work), [1920, 130]);
        // A window larger than the work area: at its corner.
        assert_eq!(cascade([2000, 100], 30, [4000, 2000], work), [1920, 0]);
    }

    #[test]
    fn the_mouse_is_not_told_left_while_the_pen_that_moves_it_is_near() {
        let (run, window) = a_run();
        let leaves = || {
            run.inputs
                .borrow()
                .iter()
                .filter(|(_, _, input)| matches!(input, Input::PointerLeft { .. }))
                .count()
        };
        let pen = |message| {
            window.pointers.borrow_mut().point(
                message,
                &Point {
                    device: touch::Device::Pen,
                    id: 3,
                    flags: 0,
                    at: [1.0, 2.0],
                },
            )
        };
        // The pen comes near, moving the system's cursor: the mouse's leaving that Windows tells
        // then tells nothing, the pen's pointer being the mouse's.
        pen(WM_POINTERENTER);
        window.inside.set(Some(Area::Client));
        assert_eq!(window.message(WM_MOUSELEAVE, 0, 0), Some(0));
        assert!(
            window.inside.get().is_none(),
            "the mouse's leaving is followed again"
        );
        assert_eq!(leaves(), 0);
        // The pen gone, the mouse alone: its leaving is told, of its window.
        pen(WM_POINTERLEAVE);
        window.inside.set(Some(Area::Client));
        assert_eq!(window.message(WM_MOUSELEAVE, 0, 0), Some(0));
        assert_eq!(leaves(), 1);
        assert_eq!(run.inputs.borrow()[0].1, WindowId::FIRST);
        assert!(run.pending.get());
    }

    #[test]
    fn a_button_of_the_hosts_bar_gives_the_mouse_to_the_host_and_its_leaving_once() {
        let (run, window) = a_run_with_bar(36);
        let told = || -> Vec<Input> {
            std::mem::take(&mut *run.inputs.borrow_mut())
                .into_iter()
                .map(|(_, _, input)| input)
                .collect()
        };
        let pointer = Pointer::MOUSE;
        let left = || Input::PointerLeft { pointer };
        let moved = |x, y| Input::PointerMoved { pointer, x, y };
        let button = |state| Input::PointerButton {
            pointer,
            button: MouseButton::Left,
            state,
        };
        // No window made: the screen's pixels are the client's.
        let at = |x: usize, y: usize| (x | y << 16) as LPARAM;
        let [minimize, maximize, caption] =
            [HTMINBUTTON, HTMAXBUTTON, HTCAPTION].map(|code| code as WPARAM);
        // From the client area onto a button: the client's leaving, told late, tells nothing.
        window.inside.set(Some(Area::Client));
        assert_eq!(
            window.message(WM_NCMOUSEMOVE, maximize, at(700, 10)),
            Some(0)
        );
        assert_eq!(window.message(WM_MOUSELEAVE, 0, 0), Some(0));
        assert_eq!(told(), [moved(700.0, 10.0)]);
        // Onto the caption, Windows': left once, whatever Windows tells after.
        assert_eq!(window.message(WM_NCMOUSEMOVE, caption, at(300, 10)), None);
        assert_eq!(window.message(WM_NCMOUSELEAVE, 0, 0), None);
        assert_eq!(told(), [left()]);
        // A press, then a second one, which Windows calls a double click; dragged off the button,
        // its messages the client area's, it is held until it is let go of.
        for message in [WM_NCLBUTTONDOWN, WM_NCLBUTTONDBLCLK] {
            assert_eq!(window.message(message, minimize, at(650, 10)), Some(0));
            assert_eq!(window.message(WM_NCMOUSELEAVE, 0, 0), None);
            assert_eq!(window.message(WM_MOUSEMOVE, 0, at(300, 200)), Some(0));
            assert_eq!(window.message(WM_LBUTTONUP, 0, at(300, 200)), Some(0));
            assert_eq!(
                told(),
                [
                    button(ButtonState::Pressed),
                    moved(300.0, 200.0),
                    button(ButtonState::Released)
                ]
            );
        }
        assert_eq!(window.message(WM_MOUSELEAVE, 0, 0), Some(0));
        assert_eq!(told(), [left()]);
        // Another window takes the capture from a press held on the button, then dragged into the
        // content: it is released with the pointer gone, so that it presses nothing, and the
        // pointer that comes back is followed again, its leaving told once.
        assert_eq!(
            window.message(WM_NCLBUTTONDOWN, minimize, at(650, 10)),
            Some(0)
        );
        assert_eq!(window.message(WM_MOUSEMOVE, 0, at(300, 200)), Some(0));
        assert_eq!(window.message(WM_CAPTURECHANGED, 0, 1), Some(0));
        assert_eq!(window.inside.get(), None);
        assert_eq!(window.message(WM_MOUSELEAVE, 0, 0), Some(0));
        assert_eq!(
            told(),
            [
                button(ButtonState::Pressed),
                moved(300.0, 200.0),
                left(),
                button(ButtonState::Released)
            ]
        );
        // The capture that the window gives back itself: nothing held, nothing told.
        assert_eq!(window.message(WM_CAPTURECHANGED, 0, 0), Some(0));
        assert_eq!(told(), []);
        // A window whose bar Windows draws keeps its buttons Windows'.
        let (run, window) = a_run();
        assert_eq!(window.message(WM_NCMOUSEMOVE, maximize, at(700, 10)), None);
        assert_eq!(
            window.message(WM_NCLBUTTONDOWN, maximize, at(700, 10)),
            None
        );
        assert!(run.inputs.borrow().is_empty());
    }

    /// A host that counts its turns and its session's ends, and panics in each turn where
    /// `panics` says.
    struct Host {
        turns: Rc<Cell<u32>>,
        panics: bool,
        ends: Rc<Cell<u32>>,
    }

    impl Turn for Host {
        fn turn(&mut self, _: &mut dyn running::Platform, _: Happened) -> Control {
            self.turns.set(self.turns.get() + 1);
            assert!(!self.panics, "the host's turn panics");
            Control::Wait(None)
        }

        fn session_ends(&mut self) -> i32 {
            self.ends.set(self.ends.get() + 1);
            0
        }

        fn point(&mut self, _: WindowId, at: [f32; 2]) -> Region {
            assert!(!self.panics, "the host's answer panics");
            if at[0] < 10.0 {
                Region::Edge(Edge::TopLeft)
            } else {
                Region::Caption
            }
        }
    }

    #[test]
    fn the_host_tells_a_point_of_its_bar_from_within_the_wait_alone() {
        let mut host = Host {
            turns: Rc::new(Cell::new(0)),
            panics: false,
            ends: Rc::new(Cell::new(0)),
        };
        let (run, _window) = a_run();
        // No wait lends the host: the client's.
        assert_eq!(run.point(WindowId::FIRST, [50.0, 5.0]), Region::Client);
        run.lent.during(&mut host, || {
            assert_eq!(run.point(WindowId::FIRST, [50.0, 5.0]), Region::Caption);
            assert_eq!(
                run.point(WindowId::FIRST, [5.0, 5.0]),
                Region::Edge(Edge::TopLeft)
            );
            // The host's own turn runs: never asked again within it.
            let within = run.lent.call(|_| run.point(WindowId::FIRST, [50.0, 5.0]));
            assert_eq!(within, Some(Region::Client));
            // A panic held: the host is asked nothing more.
            run.hold_panic(Box::new("held"));
            assert_eq!(run.point(WindowId::FIRST, [50.0, 5.0]), Region::Client);
        });
    }

    #[test]
    fn the_sessions_end_is_never_held_back_and_ends_the_application_once() {
        let ends = Rc::new(Cell::new(0));
        let mut host = Host {
            turns: Rc::new(Cell::new(0)),
            panics: false,
            ends: Rc::clone(&ends),
        };
        let (run, window) = a_run();
        // Asked: yes at once, the host not called.
        assert_eq!(window.message(WM_QUERYENDSESSION, 0, 0), Some(1));
        // Another program held it back: the session goes on.
        assert_eq!(window.message(WM_ENDSESSION, 0, 0), Some(0));
        assert!(!run.ended.get());
        // No wait lends the host: nothing to call.
        let none = std::ptr::null_mut();
        assert_eq!(run.end_host(none), None);
        run.lent.during(&mut host, || {
            // Within the host's own turn: not called again within it.
            assert_eq!(run.lent.call(|_| run.end_host(none)), Some(None));
            assert_eq!(ends.get(), 0);
            // A panic held by the layer: a clean end would hide it.
            run.lent.hold(Box::new("held"));
            assert_eq!(run.end_host(none), None);
            drop(run.lent.take());
            // Lent: its last call, its status answered.
            assert_eq!(run.end_host(none), Some(0));
            assert_eq!(ends.get(), 1);
        });
        // An installer's Restart Manager: the run ends, the host not called; once for the
        // process, as each window is told.
        assert_eq!(
            window.message(WM_ENDSESSION, 1, ENDSESSION_CLOSEAPP as LPARAM),
            Some(0)
        );
        assert!(run.ended.get(), "the run ends");
        assert_eq!(ends.get(), 1);
        run.ended.set(false);
        assert_eq!(
            window.message(WM_ENDSESSION, 1, ENDSESSION_CLOSEAPP as LPARAM),
            Some(0)
        );
        assert!(!run.ended.get(), "told once for the process");
    }

    #[test]
    fn the_signal_asked_while_hidden_waits_until_nothing_hides_the_window() {
        let (run, window) = a_run();
        let display = |value: u32| {
            #[repr(C)]
            struct Told {
                setting: POWERBROADCAST_SETTING,
                rest: [u8; 4],
            }
            let mut told = Told {
                setting: POWERBROADCAST_SETTING {
                    PowerSetting:
                        windows_sys::Win32::System::SystemServices::GUID_SESSION_DISPLAY_STATUS,
                    DataLength: 4,
                    Data: [0],
                },
                rest: [0; 4],
            };
            // SAFETY: the setting's data and the bytes after it, four in all.
            unsafe {
                std::ptr::addr_of_mut!(told.setting.Data)
                    .cast::<u32>()
                    .write_unaligned(value);
            }
            window.message(
                WM_POWERBROADCAST,
                PBT_POWERSETTINGCHANGE as WPARAM,
                std::ptr::addr_of!(told) as LPARAM,
            )
        };
        let lock = |locked: bool| {
            let change = if locked {
                WTS_SESSION_LOCK
            } else {
                WTS_SESSION_UNLOCK
            };
            window.message(WM_WTSSESSION_CHANGE, change as WPARAM, 0)
        };
        // Shown: the signal is asked at once; with no thread in this run, given at once.
        running::Platform::ask_signal(&mut View(&run), WindowId::FIRST);
        assert!(!window.signal_held.get());
        // Locked: held, no refresh asked.
        assert_eq!(lock(true), Some(0));
        running::Platform::ask_signal(&mut View(&run), WindowId::FIRST);
        assert!(window.signal_held.get());
        assert_eq!(
            window.asked_after.get(),
            None,
            "a held window asks no refresh"
        );
        // The run remembers the lock: a window opened now starts hidden.
        let later = Window::new(
            Rc::clone(&run),
            WindowId::FIRST.next(),
            None,
            std::ptr::null_mut(),
            0,
        );
        assert!(later.hiding.get().has(Hidden::Locked));
        // The display off too, then the session unlocked: still hidden, still held.
        assert_eq!(display(0), Some(1));
        assert_eq!(lock(false), Some(0));
        assert!(window.signal_held.get());
        // Dimmed, the display shows: nothing hides the window, the signal is asked again.
        display(2);
        assert!(!window.signal_held.get());
        assert!(!window.hiding.get().hides());
    }

    #[test]
    fn a_refresh_is_given_to_the_windows_that_asked_it_alone() {
        let (run, first) = a_run();
        let second = Rc::new(Window::new(
            Rc::clone(&run),
            WindowId::FIRST.next(),
            None,
            std::ptr::null_mut(),
            0,
        ));
        run.windows.borrow_mut().push(Rc::clone(&second));
        // The first asked after the display's 4th refresh; the second, hidden, asked none.
        first.display.set(Some(0));
        first.asked_after.set(Some(4));
        first.awaiting.set(true);
        second.display.set(Some(0));
        second.awaiting.set(true);
        second.signal_held.set(true);
        // No display's thread in this run tells a time: nothing is given.
        assert_eq!(run.message(SIGNAL, 0, 5), Some(0));
        assert!(first.happened().is_none());
        // A refresh of another display, or one that came before the ask: nothing.
        run.refreshed(1, 5, Instant::from_nanos(1));
        run.refreshed(0, 4, Instant::from_nanos(1));
        assert!(first.happened().is_none());
        // The 5th: the first alone.
        run.refreshed(0, 5, Instant::from_nanos(1));
        assert!(first.happened().is_some_and(|told| told.signal.is_some()));
        assert!(
            second.happened().is_none(),
            "a held window was given a refresh"
        );
        assert_eq!(first.asked_after.get(), None, "given once");
        assert!(!signal::answers(first.asked_after.get(), 6));
        // Asked again, then minimized before the refresh came: held, not given.
        first.asked_after.set(Some(5));
        first.awaiting.set(true);
        assert_eq!(first.message(WM_SIZE, SIZE_MINIMIZED as WPARAM, 0), Some(0));
        assert!(first.signal_held.get(), "the ask is not held");
        run.refreshed(0, 6, Instant::from_nanos(2));
        assert!(
            first.happened().is_none(),
            "a minimized window was given a refresh"
        );
    }

    #[test]
    fn windows_notice_of_a_resume_turns_the_loop() {
        let (run, window) = a_run();
        assert_eq!(
            window.message(WM_POWERBROADCAST, PBT_APMSUSPEND as WPARAM, 0),
            Some(1)
        );
        assert!(!run.pending.get());
        assert_eq!(
            window.message(WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC as WPARAM, 0),
            Some(1)
        );
        assert!(run.pending.get(), "the wait ends");
        // Under a second since the suspend's notice, the clocks alike: no resume told.
        assert_eq!(run.happened().resumed, None);
    }

    /// `act` on a run whose window runs Win32's modal loop, none made, something come for `host`,
    /// whom the layer's wait lends: a procedure's next message turns it.
    fn in_a_modal_loop(host: &mut Host, act: impl FnOnce(&Rc<Run>, &Rc<Window>)) {
        let (run, window) = a_run();
        run.modal_entered(window.hwnd(), Modal::SizeMove);
        run.pending.set(true);
        run.lent.during(host, || act(&run, &window));
    }

    #[test]
    fn a_turn_within_a_modal_loop_comes_at_once_where_no_input_waits() {
        let turns = Rc::new(Cell::new(0));
        let mut host = Host {
            turns: Rc::clone(&turns),
            ends: Rc::new(Cell::new(0)),
            panics: false,
        };
        in_a_modal_loop(&mut host, |run, _| {
            // The test's thread holds no input: a wake, as the layer's threads post it, turns the
            // host at once, as the timer of a turn put off does, which it then forgets.
            assert!(!input_waits());
            run.turn_within_after_input(std::ptr::null_mut(), WAKE, 0);
            assert_eq!(turns.get(), 1);
            run.pending.set(true);
            run.put_off.set(true);
            run.turn_within_after_input(std::ptr::null_mut(), WM_TIMER, PUT_OFF);
            assert_eq!(turns.get(), 2);
            assert!(!run.put_off.get());
        });
    }

    #[test]
    fn a_modal_loop_turns_nothing_while_a_panic_is_held() {
        let turns = Rc::new(Cell::new(0));
        let mut host = Host {
            turns: Rc::clone(&turns),
            ends: Rc::new(Cell::new(0)),
            panics: false,
        };
        in_a_modal_loop(&mut host, |run, _| {
            // A panic of the layer's own handling of a message, which the procedure holds.
            run.lent.hold(Box::new("held"));
            // The modal loop's next message, the procedure's own `WM_CANCELMODE` that ends it among
            // them, neither turns the host nor resumes the panic: the layer's wait does.
            let turned = catch_unwind(AssertUnwindSafe(|| run.turn_within()));
            assert!(turned.is_ok(), "the panic was resumed in the modal loop");
            assert_eq!(turns.get(), 0);
            assert!(run.lent.take().is_some(), "the panic is held no more");
            // Once it is resumed, the modal loop turns the host again.
            run.turn_within();
            assert_eq!(turns.get(), 1);
        });
    }

    #[test]
    fn a_host_that_panics_in_a_modal_loop_is_turned_no_more_while_its_panic_is_held() {
        let turns = Rc::new(Cell::new(0));
        let mut host = Host {
            turns: Rc::clone(&turns),
            panics: true,
            ends: Rc::new(Cell::new(0)),
        };
        in_a_modal_loop(&mut host, |run, _| {
            let payload = catch_unwind(AssertUnwindSafe(|| run.turn_within()))
                .expect_err("the host's turn panics");
            // The turn ended with its unwinding.
            assert!(!run.lent.called(), "the turn is still marked as running");
            // Held as the procedure holds it, which ends the modal loop: the message that ends it
            // neither turns the host nor resumes the panic.
            run.lent.hold(payload);
            run.pending.set(true);
            let turned = catch_unwind(AssertUnwindSafe(|| run.turn_within()));
            assert!(turned.is_ok(), "the panic was resumed in the modal loop");
            assert_eq!(turns.get(), 1);
        });
    }

    #[test]
    fn a_window_closed_within_its_own_modal_loop_leaves_none_counted() {
        let turns = Rc::new(Cell::new(0));
        let mut host = Host {
            turns: Rc::clone(&turns),
            panics: false,
            ends: Rc::new(Cell::new(0)),
        };
        in_a_modal_loop(&mut host, |run, window| {
            // Its menu open within its move, as Alt+Space during a drag would.
            run.modal_entered(window.hwnd(), Modal::Menu);
            // The host closes it from a turn within that loop: its loops end with it, though Windows
            // tells no `WM_EXITSIZEMOVE` of a window that went.
            run.destroy_window(WindowId::FIRST);
            assert!(
                !run.in_modal(),
                "the closed window's modal loops are still counted"
            );
            assert!(run.windows().is_empty());
            // A message of the layer's own wait no longer turns the host from within a procedure.
            run.turn_within();
            assert_eq!(turns.get(), 0);
            // A loop's end told after all, of a window that went: nothing to forget, nothing broken.
            run.modal_exited(window.hwnd(), Modal::SizeMove);
            assert!(!run.in_modal());
        });
    }

    /// A host that copies "newer" in its first turn.
    struct Copies {
        copied: bool,
    }

    impl Turn for Copies {
        fn turn(&mut self, platform: &mut dyn running::Platform, _: Happened) -> Control {
            if !std::mem::replace(&mut self.copied, true) {
                platform.write_clipboard("newer".to_owned());
            }
            Control::Wait(None)
        }

        fn session_ends(&mut self) -> i32 {
            0
        }

        fn point(&mut self, _: WindowId, _: [f32; 2]) -> Region {
            Region::Client
        }
    }

    /// A copy refused, tried again within a modal loop, tells the window of messages that the
    /// clipboard changes, which turns the host: what it copies then is the last.
    #[test]
    #[ignore = "writes the user's clipboard: CI's Windows job alone runs it, by its name"]
    fn the_last_copy_stays_though_an_older_one_is_tried_again_in_a_modal_loop() {
        use windows_sys::Win32::System::DataExchange::{CloseClipboard, OpenClipboard};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, HWND_MESSAGE, MSG, PM_REMOVE, PeekMessageW, SendMessageW,
        };
        let (run, window) = a_run();
        let class = wide("uwui test messages");
        let description = WNDCLASSEXW {
            cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).unwrap_or(u32::MAX),
            lpfnWndProc: Some(messages_procedure),
            lpszClassName: class.as_ptr(),
            // SAFETY: a structure of numbers and pointers, null and zero being values of theirs.
            ..unsafe { std::mem::zeroed() }
        };
        // SAFETY: a description whose name lives during the calls, and the run's pointer.
        let hwnd = unsafe {
            RegisterClassExW(&raw const description);
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                Rc::as_ptr(&run).cast(),
            )
        };
        assert!(!hwnd.is_null());
        run.messages.set(hwnd);
        // The program's own copy, so that its window of messages owns the clipboard.
        run.clipboard.write(hwnd, &run.wakes, "oldest");
        assert!(!run.clipboard.waits());
        // Another program holds the clipboard while the person copies.
        let (held, holds) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        let other = std::thread::spawn(move || {
            // SAFETY: calls without pointers, on this thread.
            unsafe { assert_ne!(OpenClipboard(std::ptr::null_mut()), 0) };
            held.send(()).expect("told");
            let _ = released.recv();
            // SAFETY: as above.
            unsafe { CloseClipboard() };
        });
        holds.recv().expect("held");
        run.clipboard.write(hwnd, &run.wakes, "older");
        assert!(run.clipboard.waits(), "the copy is refused");
        release.send(()).expect("told");
        other.join().expect("ended");
        // The window is dragged; something is to be told to the host as the retry comes.
        run.modal_entered(window.hwnd(), Modal::SizeMove);
        run.pending.set(true);
        let mut host = Copies { copied: false };
        run.lent.during(&mut host, || {
            // SAFETY: the timer's message, as the modal loop dispatches it, to the live window.
            unsafe { SendMessageW(hwnd, WM_TIMER, CLIPBOARD_AGAIN, 0) };
        });
        assert!(host.copied, "the host was turned within the retry");
        run.modal_exited(window.hwnd(), Modal::SizeMove);
        let until = std::time::Instant::now() + Duration::from_millis(300);
        while std::time::Instant::now() < until {
            // SAFETY: a message's structure, filled then read; this thread's messages.
            unsafe {
                let mut message: MSG = std::mem::zeroed();
                while PeekMessageW(&raw mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&raw const message);
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let read = clipboard::taken();
        assert_eq!(read.as_deref(), Some("newer"));
    }

    #[test]
    fn a_modal_loop_ends_with_its_own_exit_alone() {
        let (run, window) = a_run();
        let other = std::ptr::without_provenance_mut(1);
        run.modal_entered(window.hwnd(), Modal::SizeMove);
        run.modal_entered(window.hwnd(), Modal::Menu);
        // Another window's exit, or a kind that does not run: nothing forgotten.
        run.modal_exited(other, Modal::Menu);
        run.modal_exited(window.hwnd(), Modal::SizeMove);
        assert_eq!(*run.modal.borrow(), [(window.hwnd(), Modal::Menu)]);
        run.modal_exited(window.hwnd(), Modal::Menu);
        assert!(!run.in_modal());
    }
}
