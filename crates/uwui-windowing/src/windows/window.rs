//! A window of the layer on Windows: its values, and its procedure's handling of its messages.
//!
//! Each window's state lives in an `Rc` that its procedure takes for each message
//! (`super::procedure`), and changes only through cells: the procedure runs within the layer's
//! calls of Win32 and within the host's own, so that no borrow is held across a call that may send
//! a message, of this window or of another. What belongs to the run, the inputs in their order,
//! the keyboard, the modal loops, the threads, lives in [`Run`].

#![expect(unsafe_code, reason = "Win32's calls, through windows-sys")]

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use uwui_types::input::{ButtonState, MouseButton, Pointer};
use uwui_types::time::{EventTime, Instant};
use windows_sys::Win32::Foundation::{
    E_NOINTERFACE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_VISIBLE_FRAME_BORDER_THICKNESS, DwmGetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect, MonitorFromWindow,
    ScreenToClient, ValidateRect,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Power::POWERBROADCAST_SETTING;
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    HKL, ReleaseCapture, SetCapture, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows_sys::Win32::UI::Input::Pointer::{GetPointerInfo, GetPointerType, POINTER_INFO};
use windows_sys::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETAUTOHIDEBAREX, ABM_GETSTATE, ABS_AUTOHIDE,
    APPBARDATA, SHAppBarMessage,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, EnableMenuItem, GWL_EXSTYLE, GWL_STYLE, GetClientRect, GetMessageExtraInfo,
    GetMessageTime, GetSystemMenu, GetWindowLongPtrW, GetWindowPlacement, GetWindowRect, HCURSOR,
    HTCAPTION, HTCLIENT, HWND_TOP, IsIconic, IsZoomed, MF_BYCOMMAND, MF_DISABLED, MF_ENABLED,
    MF_GRAYED, MINMAXINFO, NCCALCSIZE_PARAMS, OBJID_TITLEBAR, PBT_APMRESUMEAUTOMATIC,
    PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE, PT_POINTER, PostMessageW, SC_CLOSE, SC_MAXIMIZE,
    SC_MINIMIZE, SC_MOVE, SC_RESTORE, SC_SIZE, SET_WINDOW_POS_FLAGS, SIZE_MINIMIZED,
    SM_CXPADDEDBORDER, SM_CXSIZEFRAME, SM_CYSIZEFRAME, SWP_FRAMECHANGED, SWP_HIDEWINDOW,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW,
    SetCursor, SetMenuDefaultItem, SetWindowLongPtrW, SetWindowPlacement, SetWindowPos,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WA_INACTIVE, WINDOWPLACEMENT, WINDOWPOS,
    WM_ACTIVATE, WM_CAPTURECHANGED, WM_CLOSE, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_ENDSESSION,
    WM_ENTERMENULOOP, WM_ENTERSIZEMOVE, WM_ERASEBKGND, WM_EXITMENULOOP, WM_EXITSIZEMOVE,
    WM_GETDPISCALEDSIZE, WM_GETMINMAXINFO, WM_GETOBJECT, WM_INPUTLANGCHANGE, WM_KILLFOCUS,
    WM_NCACTIVATE, WM_NCCALCSIZE, WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN,
    WM_NCMOUSEMOVE, WM_NCPOINTERDOWN, WM_NCPOINTERUP, WM_NCPOINTERUPDATE, WM_NCRBUTTONDBLCLK,
    WM_NCRBUTTONDOWN, WM_NCRBUTTONUP, WM_PAINT, WM_POINTERCAPTURECHANGED, WM_POINTERDOWN,
    WM_POINTERENTER, WM_POINTERLEAVE, WM_POINTERUP, WM_POINTERUPDATE, WM_POWERBROADCAST,
    WM_QUERYENDSESSION, WM_SETCURSOR, WM_SETFOCUS, WM_SIZE, WM_SYSCOMMAND, WM_WINDOWPOSCHANGED,
    WM_WTSSESSION_CHANGE, WM_XBUTTONDOWN, WM_XBUTTONUP, WS_CAPTION, WS_OVERLAPPEDWINDOW, WS_POPUP,
    WS_VISIBLE, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};
use windows_sys::core::BOOL;

use super::frame::{self, AUTOHIDDEN_TASKBAR};
use super::life::{self, Hidden, Hiding, Notices};
use super::pointer::{self, Held};
use super::reader::Reader;
use super::touch::{self, Point, Pointers};
use super::{DPI_OF_ONE, Modal, Run, WM_MOUSELEAVE, WM_NCMOUSELEAVE, keyboard};
use crate::clock;
use crate::win32_cover as rules;
use crate::win32_keys::{
    Keystroke, WM_CHAR, WM_DEADCHAR, WM_KEYDOWN, WM_KEYUP, WM_SYSCHAR, WM_SYSDEADCHAR,
    WM_SYSKEYDOWN, WM_SYSKEYUP, keeps_the_menu_closed,
};
use crate::{Allows, Configured, Drawn, Input, Tiled, WindowHappened, WindowId};

/// How far a deadline may lie for the cover's watch to go on across a wait without a signal asked:
/// frames drawn just in time, again after a frame without an image, or on a timer of the
/// interface's, as a caret's blink, keep their window watched, so that a hold can be confirmed.
const WATCHED_ACROSS: Duration = Duration::from_secs(1);

/// The size in logical pixels, at `scale`, of the client area of a window `outer` physical pixels
/// wide and high, its frame `frame` of them.
pub(super) fn logical_size(outer: [i32; 2], frame: [i32; 2], scale: f64) -> [f64; 2] {
    [0, 1].map(|side| f64::from((outer[side] - frame[side]).max(0)) / scale)
}

/// `logical` pixels in physical ones, at `scale`, rounded.
pub(super) fn pixels_at(logical: [f64; 2], scale: f64) -> [u32; 2] {
    logical.map(|side| (side * scale).round() as u32)
}

/// Whether Windows holds the window `hwnd` at a place of its own beside others, snapped: its size is
/// that place's, as a maximized window's is. Asked by the function's name, as Microsoft gives it in
/// no library to link; false where Windows lacks it.
fn arranged(hwnd: HWND) -> bool {
    // SAFETY: names ended by a null; user32, which every window's program holds loaded until it
    // ends, so that the function found stays.
    let found = unsafe {
        let user32 = GetModuleHandleW(windows_sys::w!("user32.dll"));
        if user32.is_null() {
            return false;
        }
        GetProcAddress(user32, windows_sys::s!("IsWindowArranged"))
    };
    let Some(found) = found else {
        return false;
    };
    // SAFETY: the signature that Microsoft documents of this function: a window's handle, a `BOOL`.
    let is_arranged = unsafe {
        std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            unsafe extern "system" fn(HWND) -> BOOL,
        >(found)
    };
    // SAFETY: any window's handle, which the call only reads.
    unsafe { is_arranged(hwnd) != 0 }
}

/// A content's `size`, in logical pixels, with the host's bar `bar` pixels high above it.
pub(super) fn with_bar([width, height]: [u32; 2], bar: u32) -> [u32; 2] {
    [width, height.saturating_add(bar)]
}

/// The point of the screen that a message of the mouse's, `WM_NCHITTEST`'s or a non-client
/// button's, gives in `lparam`: its coordinates signed, as on a display left of or above the
/// primary one.
fn screen_point(lparam: LPARAM) -> POINT {
    POINT {
        x: i32::from(pointer::signed_low(lparam as usize)),
        y: i32::from(pointer::signed_high(lparam as usize)),
    }
}

/// `point`, of the client area, as a message of the mouse's gives one in its second parameter.
fn client_lparam(point: POINT) -> LPARAM {
    (usize::from(point.x as u16) | usize::from(point.y as u16) << 16) as LPARAM
}

/// The state of Windows' pointer `id` at the message that the thread handles; none where Windows
/// tells nothing more of it.
fn pointer_info(id: u32) -> Option<POINTER_INFO> {
    let mut info = POINTER_INFO::default();
    // SAFETY: a live structure, which the call fills.
    (unsafe { GetPointerInfo(id, &raw mut info) } != 0).then_some(info)
}

/// Where the mouse that the host is told of lies in the window: Windows tells its leaving each of
/// them by a message of its own, which may come after the other told it entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Area {
    /// The client area.
    Client,
    /// The buttons of the host's bar, outside the client area for Windows
    /// ([`frame::on_button`]).
    Buttons,
}

/// What came to the window since the host's last turn, which its procedure gathers.
#[derive(Default)]
struct Told {
    configured: Option<Configured>,
    drawn: Option<Drawn>,
    close: bool,
    signal: Option<Instant>,
}

/// What a window's filling its display without borders put aside, to bring it back.
#[derive(Clone, Copy)]
struct Restore {
    style: isize,
    placement: WINDOWPLACEMENT,
    /// The client's size in its place, in logical pixels.
    size: [f64; 2],
}

/// A window and all that its procedure reaches of its own.
pub(super) struct Window {
    pub(super) run: Rc<Run>,
    pub(super) id: WindowId,
    hwnd: Cell<HWND>,
    /// The display's dots an inch, 96 at a scale of 1.
    pub(super) dpi: Cell<u32>,
    /// How the window's images were last told drawn.
    drawn: Cell<Drawn>,
    /// Whether the host was told the window sized, which its first turn after it opened tells.
    pub(super) told_sized: Cell<bool>,
    told: RefCell<Told>,
    /// The reasons that hide the window, which then holds its signal.
    pub(super) hiding: Cell<Hiding>,
    /// The window's registrations for the system's notices, undone before it goes.
    pub(super) notices: RefCell<Option<Notices>>,
    /// The smallest size asked, in logical pixels, the host's bar included.
    pub(super) min_size: Cell<Option<[u32; 2]>>,
    /// The height of the bar that the host draws, in logical pixels: 0 where it draws none, and
    /// Windows its caption.
    bar: u32,
    /// Whether the window holds the system's focus, as `WM_NCACTIVATE` tells.
    active: Cell<bool>,
    /// Whether the secondary button went down on the host's bar's caption, whose release there
    /// shows the system menu.
    menu_pressed: Cell<bool>,
    /// Set while the window fills its display.
    restore: Cell<Option<Restore>>,
    /// The client area's size, in logical pixels, that the change of scale under way keeps, from
    /// `WM_GETDPISCALEDSIZE` to `WM_DPICHANGED`; none where the window's place gives its size.
    scaling: Cell<Option<[f64; 2]>>,
    pub(super) cursor: Cell<HCURSOR>,
    /// Where the mouse lies in the window, its leaving followed; none outside of it, and on its
    /// frame and its bar's caption, which are Windows'.
    pub(super) inside: Cell<Option<Area>>,
    held: RefCell<Held>,
    /// The fingers and the pen, from their pointer messages.
    pub(super) pointers: RefCell<Pointers>,
    /// The signal asked while the window is hidden, asked again as it shows.
    pub(super) signal_held: Cell<bool>,
    /// Whether the host waits for the signal that it asked, given or held: it draws.
    pub(super) awaiting: Cell<bool>,
    /// The display whose thread it last asked a refresh of, by its number.
    pub(super) display: Cell<Option<usize>>,
    /// The count of that thread's refreshes as it asked, none once given one or while it asks none:
    /// a later refresh is its.
    pub(super) asked_after: Cell<Option<u64>>,
    /// What the cover's thread was last told: whether the host draws and nothing but a cover hides
    /// the window.
    cover_draws: Cell<bool>,
    /// Whether the person moves or sizes the window, within Win32's modal loop.
    sizing: Cell<bool>,
    pub(super) images: Cell<u64>,
    /// What screen readers read of the window, from before it shows until it goes.
    pub(super) reader: RefCell<Option<Reader>>,
}

impl Window {
    /// The state of the window `id` of `run`, yet to be made, its smallest size asked `min_size`,
    /// its cursor `cursor`, the host's bar `bar` logical pixels high, 0 for none; hidden as the run
    /// knows the session to be locked.
    pub(super) fn new(
        run: Rc<Run>,
        id: WindowId,
        min_size: Option<[u32; 2]>,
        cursor: HCURSOR,
        bar: u32,
    ) -> Self {
        let hiding = Hiding::default().with(Hidden::Locked, run.locked.get());
        Self {
            run,
            id,
            hwnd: Cell::new(std::ptr::null_mut()),
            dpi: Cell::new(96),
            drawn: Cell::new(Drawn {
                pixels: [1, 1],
                scale: 1.0,
            }),
            told_sized: Cell::new(false),
            told: RefCell::default(),
            hiding: Cell::new(hiding),
            notices: RefCell::new(None),
            min_size: Cell::new(min_size.map(|size| with_bar(size, bar))),
            bar,
            active: Cell::new(false),
            menu_pressed: Cell::new(false),
            restore: Cell::new(None),
            scaling: Cell::new(None),
            cursor: Cell::new(cursor),
            inside: Cell::new(None),
            held: RefCell::default(),
            pointers: RefCell::default(),
            signal_held: Cell::new(false),
            awaiting: Cell::new(false),
            display: Cell::new(None),
            asked_after: Cell::new(None),
            cover_draws: Cell::new(false),
            sizing: Cell::new(false),
            images: Cell::new(0),
            reader: RefCell::new(None),
        }
    }

    pub(super) fn hwnd(&self) -> HWND {
        self.hwnd.get()
    }

    /// Set as Windows makes the window, at `WM_NCCREATE`.
    pub(super) fn made(&self, hwnd: HWND) {
        self.hwnd.set(hwnd);
    }

    pub(super) fn drawn(&self) -> Drawn {
        self.drawn.get()
    }

    fn scale(&self) -> f64 {
        f64::from(self.dpi.get()) / DPI_OF_ONE
    }

    /// What came to the window since the last turn, if anything did.
    pub(super) fn happened(&self) -> Option<WindowHappened> {
        let told = std::mem::take(&mut *self.told.borrow_mut());
        let window = WindowHappened {
            configured: told.configured,
            drawn: told.drawn,
            close_asked: told.close,
            signal: told.signal,
            presentations: Vec::new(),
            exposed: false,
            reader: self.reader_asked(),
        };
        (window.configured.is_some()
            || window.drawn.is_some()
            || window.close_asked
            || window.signal.is_some()
            || window.reader.is_some())
        .then_some(window)
    }

    /// The refresh that the window's display's thread told, at `at`, given: the host's wait ends.
    pub(super) fn signalled(&self, at: Instant) {
        self.asked_after.set(None);
        self.awaiting.set(false);
        self.told.borrow_mut().signal = Some(at);
        self.run.pending.set(true);
    }

    /// Asks the thread of the display that holds the window for its next refresh, the one routine
    /// that does: the window then waits for a refresh that comes after this ask.
    pub(super) fn ask_refresh(&self) {
        // SAFETY: the live window; the call answers a display always.
        let monitor = unsafe { MonitorFromWindow(self.hwnd(), MONITOR_DEFAULTTONEAREST) };
        match self.run.ask_refresh(monitor) {
            Some((display, count)) => {
                self.display.set(Some(display));
                self.asked_after.set(Some(count));
            }
            // No thread: given at once, so that the window never waits for nothing.
            None => self.signalled(clock::now()),
        }
    }

    /// Tells the cover's thread whether the host draws and nothing but a cover hides the window,
    /// where that changed: its hooks live only while a window does.
    pub(super) fn tell_cover(&self, draws: bool) {
        if self.cover_draws.get() != draws {
            self.cover_draws.set(draws);
            self.run.with_cover(|cover| cover.draws(self.id, draws));
        }
    }

    /// The host waits for `deadline`, none for none: where the window awaits no signal and no
    /// deadline comes within [`WATCHED_ACROSS`], it rests, and the cover's thread forgets its watch,
    /// the window seen.
    pub(super) fn waits(&self, deadline: Option<Instant>) {
        let soon =
            deadline.is_some_and(|at| at.saturating_duration_since(clock::now()) <= WATCHED_ACROSS);
        if !self.awaiting.get() && !soon {
            self.tell_cover(false);
        }
    }

    /// Tells the cover's thread that something of the window's own can only have uncovered it,
    /// while it watches.
    fn uncovered(&self) {
        if self.cover_draws.get() {
            self.run.with_cover(|cover| cover.uncovered(self.id));
        }
    }

    /// Tells the cover's thread an event of this window, of `kind` as a WinEvent's, for the other
    /// windows' watches.
    pub(super) fn own_event(&self, kind: u32) {
        self.run
            .with_cover(|cover| cover.own_event(kind, self.hwnd()));
    }

    /// Tells that `reason` hides the window, or no longer does: the signal asked while it was hidden
    /// is asked again once nothing hides it.
    pub(super) fn hide(&self, reason: Hidden, hides: bool) {
        let was = self.hiding.get();
        let now = was.with(reason, hides);
        self.hiding.set(now);
        if !was.hides() && now.hides() && self.asked_after.take().is_some() {
            // A refresh asked before it hid is not given: held as one asked while hidden.
            self.signal_held.set(true);
        }
        if was.hides() && !now.hides() && self.signal_held.take() {
            self.ask_refresh();
        }
        if now.hides_but_covered() {
            self.tell_cover(false);
        } else if self.awaiting.get() {
            self.tell_cover(true);
        }
    }

    /// The host asks the signal for the window's image presented next: its number.
    pub(super) fn ask_signal(&self) -> u64 {
        let image = self.images.get();
        self.images.set(image + 1);
        // This ask takes the place of one held, which the verdict healed below would ask again.
        self.signal_held.set(false);
        // The cover's verdict, read again: a message of it that a full queue lost is healed here.
        if let Some(covered) = self.run.with_cover(|cover| cover.covered(self.id))
            && covered != self.hiding.get().has(Hidden::Covered)
        {
            self.hide(Hidden::Covered, covered);
        }
        self.awaiting.set(true);
        if self.hiding.get().hides() {
            // Held: no refresh is asked, and none is given.
            self.asked_after.set(None);
            self.signal_held.set(true);
        } else {
            self.ask_refresh();
        }
        self.tell_cover(!self.hiding.get().hides_but_covered());
        image
    }

    /// Whether the host draws the window's bar in its client area, Windows' caption taken out of
    /// its frame: where the host draws one, while the window does not fill its display.
    fn draws_bar(&self) -> bool {
        self.bar > 0 && self.restore.get().is_none()
    }

    /// `size`, a content's in logical pixels, with the host's bar.
    pub(super) fn with_bar(&self, size: [u32; 2]) -> [u32; 2] {
        with_bar(size, self.bar)
    }

    /// The thickness of Windows' frame across and down at the window's scale: its border and
    /// padding, which a maximized window overhangs its display by on each side.
    fn frame_thickness(&self) -> [i32; 2] {
        let dpi = self.dpi.get();
        // SAFETY: calls without pointers.
        unsafe {
            let padding = GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
            [
                GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + padding,
                GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + padding,
            ]
        }
    }

    /// The top of the frame of a window that is not maximized, the host drawing its bar: DWM's
    /// visible border, which Windows 11 draws above the window, in physical pixels; none where DWM
    /// tells none, as on Windows 10, which draws none there.
    fn restored_top(&self) -> i32 {
        let mut thickness = 0_u32;
        // SAFETY: the live window, and a live value whose size the call is told.
        let read = unsafe {
            DwmGetWindowAttribute(
                self.hwnd(),
                DWMWA_VISIBLE_FRAME_BORDER_THICKNESS as u32,
                (&raw mut thickness).cast(),
                u32::try_from(size_of::<u32>()).unwrap_or(4),
            )
        };
        if read == 0 {
            i32::try_from(thickness).unwrap_or(0)
        } else {
            0
        }
    }

    /// Whether Windows tells the window maximized.
    fn zoomed(&self) -> bool {
        // SAFETY: the live window.
        unsafe { IsZoomed(self.hwnd()) != 0 }
    }

    /// Takes Windows' caption out of the window's frame, as `WM_NCCALCSIZE` asks the client area
    /// within the window's rectangles that `params` gives: Windows' own frame computed first, its
    /// borders on the sides and bottom kept, then the client's top set to the window's, below DWM's
    /// visible border, or, maximized, below the frame that overhangs the display, and clear of an
    /// auto-hidden taskbar.
    fn calculate_client(&self, wparam: WPARAM, params: *mut NCCALCSIZE_PARAMS) {
        // SAFETY: Windows gives the window's rectangles, live during the message; read before
        // Windows' own handling writes them.
        let top = unsafe { (*params).rgrc[0].top };
        // SAFETY: Windows' own handling of the live window's message, with its own parameters.
        unsafe { DefWindowProcW(self.hwnd(), WM_NCCALCSIZE, wparam, params as LPARAM) };
        let maximized = self.zoomed();
        let inset = if maximized {
            self.frame_thickness()[1]
        } else {
            self.restored_top()
        };
        // SAFETY: as above, written once Windows' own handling returned.
        let client = unsafe { &mut (*params).rgrc[0] };
        client.top = top + inset;
        if maximized {
            self.clear_autohidden_taskbars(client);
        }
    }

    /// Leaves the maximized `client` short of each side of its display that holds a taskbar
    /// hidden until the pointer reaches it.
    fn clear_autohidden_taskbars(&self, client: &mut RECT) {
        let mut monitor = MONITORINFO {
            cbSize: u32::try_from(size_of::<MONITORINFO>()).unwrap_or(u32::MAX),
            ..Default::default()
        };
        // SAFETY: the live window, and a live structure whose size its field says.
        let read = unsafe {
            GetMonitorInfoW(
                MonitorFromWindow(self.hwnd(), MONITOR_DEFAULTTONEAREST),
                &raw mut monitor,
            )
        };
        if read == 0 {
            return;
        }
        let mut state = APPBARDATA {
            cbSize: u32::try_from(size_of::<APPBARDATA>()).unwrap_or(u32::MAX),
            ..Default::default()
        };
        // SAFETY: a live structure whose size its field says. One question of the shell's at most
        // where no taskbar hides, as at most sessions: the edges are asked only where one does.
        if unsafe { SHAppBarMessage(ABM_GETSTATE, &raw mut state) } as u32 & ABS_AUTOHIDE == 0 {
            return;
        }
        for edge in [ABE_LEFT, ABE_TOP, ABE_RIGHT, ABE_BOTTOM] {
            let mut bar = APPBARDATA {
                cbSize: u32::try_from(size_of::<APPBARDATA>()).unwrap_or(u32::MAX),
                uEdge: edge,
                rc: monitor.rcMonitor,
                ..Default::default()
            };
            // SAFETY: a live structure whose size its field says; the answer is a window or none.
            if unsafe { SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &raw mut bar) } == 0 {
                continue;
            }
            match edge {
                ABE_LEFT => client.left += AUTOHIDDEN_TASKBAR,
                ABE_TOP => client.top += AUTOHIDDEN_TASKBAR,
                ABE_RIGHT => client.right -= AUTOHIDDEN_TASKBAR,
                _ => client.bottom -= AUTOHIDDEN_TASKBAR,
            }
        }
    }

    /// Answers `WM_NCHITTEST` at the point of the screen in `lparam`: Windows' own answer on its
    /// borders; on the bar's height from the client's top, what the host tells
    /// ([`crate::Handler::point`]); below, the client's.
    fn hit_test(&self, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        // SAFETY: Windows' own handling of the live window's message, with its own parameters.
        let own = unsafe { DefWindowProcW(self.hwnd(), WM_NCHITTEST, wparam, lparam) };
        if own != HTCLIENT as LRESULT {
            return own;
        }
        let mut at = screen_point(lparam);
        // SAFETY: the live window, and a live point that the call moves into its client area.
        unsafe { ScreenToClient(self.hwnd(), &raw mut at) };
        if f64::from(at.y) >= f64::from(self.bar) * self.scale() {
            return own;
        }
        let region = self.run.point(self.id, [at.x as f32, at.y as f32]);
        frame::hit_code(region) as LRESULT
    }

    /// A press of the non-client button `message` at the point of the screen in `lparam`, on the
    /// host's bar, told to the host before Windows moves the window, resizes it or shows its menu:
    /// the pointer there, its button pressed and released, then gone, so that the host's rules of
    /// a press apply, closing a menu, and nothing waits for a release that Windows takes.
    fn pressed_on_bar(&self, message: u32, lparam: LPARAM) {
        let button = if matches!(message, WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK) {
            MouseButton::Left
        } else {
            MouseButton::Right
        };
        let mut at = screen_point(lparam);
        // SAFETY: the live window, and a live point that the call moves into its client area.
        unsafe { ScreenToClient(self.hwnd(), &raw mut at) };
        let pointer = Pointer::MOUSE;
        let press = |state| Input::PointerButton {
            pointer,
            button,
            state,
        };
        for input in [
            Input::PointerMoved {
                pointer,
                x: at.x as f32,
                y: at.y as f32,
            },
            press(ButtonState::Pressed),
            press(ButtonState::Released),
            Input::PointerLeft { pointer },
        ] {
            self.input(input);
        }
    }

    /// Shows the window's system menu at the point of the screen in `lparam`, its commands enabled
    /// as the window's state allows, which `TrackPopupMenu` does not do as Alt+Space does, and
    /// posts the command chosen, which Windows then acts on. Within the window's procedure, from
    /// the layer's wait: the menu's modal loop turns the host as a move's does.
    fn show_system_menu(&self, lparam: LPARAM) {
        let hwnd = self.hwnd();
        // SAFETY: the live window; its own menu, which Windows keeps.
        let menu = unsafe { GetSystemMenu(hwnd, 0) };
        if menu.is_null() {
            return;
        }
        let maximized = self.zoomed();
        for (command, enabled) in [
            (SC_RESTORE, maximized),
            (SC_MOVE, !maximized),
            (SC_SIZE, !maximized),
            (SC_MINIMIZE, true),
            (SC_MAXIMIZE, !maximized),
        ] {
            let state = if enabled {
                MF_ENABLED
            } else {
                MF_GRAYED | MF_DISABLED
            };
            // SAFETY: the window's menu, live; a command of its own.
            unsafe { EnableMenuItem(menu, command, MF_BYCOMMAND | state) };
        }
        let at = screen_point(lparam);
        // SAFETY: the window's menu and the live window; no rectangle.
        let command = unsafe {
            SetMenuDefaultItem(menu, SC_CLOSE, 0);
            TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                at.x,
                at.y,
                0,
                hwnd,
                std::ptr::null(),
            )
        };
        // The host may have closed the window meanwhile, from within the menu's loop.
        if command > 0 && self.run.window(self.id).is_some() {
            // SAFETY: the live window, of this thread; a message without pointers.
            unsafe { PostMessageW(hwnd, WM_SYSCOMMAND, command as WPARAM, 0) };
        }
    }

    /// The rectangle of a maximized window on the display that holds `suggested`, at the window's
    /// scale: its work area, overhung by Windows' frame on each side; none where Windows tells no
    /// display.
    fn maximized_within(&self, suggested: &RECT) -> Option<RECT> {
        let mut monitor = MONITORINFO {
            cbSize: u32::try_from(size_of::<MONITORINFO>()).unwrap_or(u32::MAX),
            ..Default::default()
        };
        // SAFETY: a live rectangle, and a live structure whose size its field says.
        let read = unsafe {
            GetMonitorInfoW(
                MonitorFromRect(suggested, MONITOR_DEFAULTTONEAREST),
                &raw mut monitor,
            )
        };
        if read == 0 {
            return None;
        }
        let [across, down] = self.frame_thickness();
        let work = monitor.rcWork;
        Some(RECT {
            left: work.left - across,
            top: work.top - down,
            right: work.right + across,
            bottom: work.bottom + down,
        })
    }

    /// The window's client area, in physical pixels.
    pub(super) fn client_pixels(&self) -> [u32; 2] {
        let mut rect = RECT::default();
        // SAFETY: the window is live while its state is reached, and the rectangle a live one.
        unsafe { GetClientRect(self.hwnd(), &raw mut rect) };
        [rect.right - rect.left, rect.bottom - rect.top]
            .map(|side| u32::try_from(side).unwrap_or(0))
    }

    /// The window's outer size that gives a client area of `pixels`, at its display's scale.
    pub(super) fn outer(&self, pixels: [u32; 2]) -> [i32; 2] {
        self.outer_at(pixels, self.dpi.get())
    }

    /// The size in logical pixels of the client area that an outer size of `pending`, in physical
    /// pixels, gives at the window's scale; none where the window's place gives its size: filling
    /// its display, maximized, snapped beside another or minimized.
    fn logical_within(&self, pending: SIZE) -> Option<[f64; 2]> {
        if self.restore.get().is_some()
            || self.zoomed()
            || self.hiding.get().has(Hidden::Minimized)
            || arranged(self.hwnd())
        {
            return None;
        }
        let mut outer = RECT::default();
        // SAFETY: the window is live while its state is reached, and the rectangle a live one.
        if unsafe { GetWindowRect(self.hwnd(), &raw mut outer) } == 0 {
            return None;
        }
        let [width, height] = self
            .client_pixels()
            .map(|side| i32::try_from(side).unwrap_or(i32::MAX));
        let frame = [
            outer.right - outer.left - width,
            outer.bottom - outer.top - height,
        ];
        Some(logical_size([pending.cx, pending.cy], frame, self.scale()))
    }

    /// The window's outer size that gives a client area of `logical` pixels on a display of `dpi`
    /// dots an inch.
    fn outer_scaled(&self, logical: [f64; 2], dpi: u32) -> [i32; 2] {
        self.outer_at(pixels_at(logical, f64::from(dpi) / DPI_OF_ONE), dpi)
    }

    /// The window's outer size that gives a client area of `pixels`, its frame drawn for a display
    /// of `dpi` dots an inch.
    fn outer_at(&self, pixels: [u32; 2], dpi: u32) -> [i32; 2] {
        let [width, height] = pixels.map(|side| i32::try_from(side).unwrap_or(i32::MAX));
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        // SAFETY: the window is live; the rectangle a live one, which the call grows.
        unsafe {
            let style = GetWindowLongPtrW(self.hwnd(), GWL_STYLE) as u32;
            let extended = GetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE) as u32;
            AdjustWindowRectExForDpi(&raw mut rect, style, 0, extended, dpi);
            // Windows' caption taken out: a frame of the window's style keeps its top alone, as
            // the window is not maximized, so that a size kept for its place is that place's.
            if self.bar > 0 && style & WS_CAPTION == WS_CAPTION {
                rect.top = -self.restored_top();
            }
        }
        [rect.right - rect.left, rect.bottom - rect.top]
    }

    /// Logical pixels at the window's scale, in physical ones.
    pub(super) fn physical(&self, logical: [u32; 2]) -> [u32; 2] {
        pixels_at(logical.map(f64::from), self.scale())
    }

    /// Tells the host the window's size, and how its images are drawn where that changed.
    pub(super) fn tell_size(&self) {
        if self.hiding.get().has(Hidden::Minimized) {
            return;
        }
        let pixels = self.client_pixels().map(|side| side.max(1));
        let scale = self.scale();
        let size = pixels.map(|side| ((f64::from(side) / scale).round() as u32).max(1));
        let drawn = Drawn { pixels, scale };
        let fullscreen = self.restore.get().is_some();
        let configured = if self.bar > 0 {
            Configured {
                size,
                fullscreen,
                maximized: !fullscreen && self.zoomed(),
                // Not read: the frame is Windows', which shapes a snapped window's itself.
                tiled: Tiled::default(),
                active: self.active.get(),
                host_bar: true,
                allows: Allows::ALL,
                platform_frame: true,
            }
        } else {
            Configured::drawn_by_platform(size, fullscreen)
        };
        let mut told = self.told.borrow_mut();
        told.configured = Some(configured);
        if self.drawn.get() != drawn {
            self.drawn.set(drawn);
            told.drawn = Some(drawn);
        }
        self.run.pending.set(true);
    }

    /// Gives the host `input`, timed by its message.
    fn input(&self, input: Input) {
        // SAFETY: the call reads the calling thread's last message, the one handled.
        let millis = unsafe { GetMessageTime() } as u32;
        let at = self.run.anchor.borrow_mut().time(millis, clock::now());
        self.run.tell(self.id, EventTime::anchored(at), [input]);
    }

    /// Gives the keyboard's message `message` to its translation, with what it reads of Win32:
    /// Windows' state of the keys and the message's time before the next message is read, which
    /// may run a message that another thread sent, so that no borrow is held across it.
    fn keystroke(&self, message: u32, wparam: WPARAM, lparam: LPARAM) {
        // SAFETY: the call reads the calling thread's last message, the one handled.
        let time = unsafe { GetMessageTime() } as u32;
        let state = keyboard::key_state();
        let next = keyboard::next(self.hwnd());
        let stroke = Keystroke {
            message,
            wparam: wparam as u32,
            lparam: lparam as u32,
            time,
        };
        let mut told = Vec::new();
        self.run.keys.borrow_mut().message(
            stroke,
            next,
            state,
            &self.run.layout.borrow(),
            keyboard::scan_of,
            &mut told,
        );
        self.run.tell_keys(self.id, told);
    }

    /// The window took the keyboard's focus, or lost it.
    fn focus(&self, focused: bool) {
        if !focused {
            // Before the host hears that the focus goes, which ends what a field composes.
            self.run.leave_text();
        }
        let mut told = Vec::new();
        self.run.keys.borrow_mut().focus(
            focused,
            keyboard::key_state(),
            &self.run.layout.borrow(),
            &mut told,
        );
        self.run.focused.set(focused.then_some(self.id));
        self.run.tell_keys(self.id, told);
        if focused {
            self.run.open_text(self.id);
        }
    }

    /// The mouse lies in `area`, its leaving it followed: told at once where it lies outside
    /// already.
    fn track_leaving(&self, area: Area) {
        self.inside.set(Some(area));
        let mut track = TRACKMOUSEEVENT {
            cbSize: u32::try_from(size_of::<TRACKMOUSEEVENT>()).unwrap_or(u32::MAX),
            dwFlags: match area {
                Area::Client => TME_LEAVE,
                Area::Buttons => TME_LEAVE | TME_NONCLIENT,
            },
            hwndTrack: self.hwnd(),
            dwHoverTime: 0,
        };
        // SAFETY: a live structure whose size its field says, of the live window.
        unsafe { TrackMouseEvent(&raw mut track) };
    }

    /// A point of the pointer that `wparam` names, which the message `message` gives: told where it
    /// is touch's or the pen's, and answered, so that Windows makes no mouse message of it; left to
    /// Windows for another pointer, or one that Windows tells nothing more of.
    fn pointer_point(&self, message: u32, wparam: WPARAM) -> Option<LRESULT> {
        let received = clock::now();
        let id = touch::pointer_id(wparam);
        let info = pointer_info(id)?;
        let device = touch::device(info.pointerType)?;
        // Where it was at its time, not where Windows predicts a finger to be.
        let mut at = info.ptPixelLocationRaw;
        // SAFETY: the live window, and a live point that the call moves into its client area.
        unsafe { ScreenToClient(self.hwnd(), &raw mut at) };
        let inputs = self.pointers.borrow_mut().point(
            message,
            &Point {
                device,
                id,
                flags: info.pointerFlags,
                at: [at.x as f32, at.y as f32],
            },
        );
        let counted =
            (info.PerformanceCount != 0).then(|| clock::performance_count(info.PerformanceCount));
        self.run
            .tell(self.id, EventTime::received(received), inputs.received);
        self.run
            .tell(self.id, touch::stamped(counted, received), inputs.timed);
        Some(0)
    }

    /// The pointer that `wparam` names taken by the window that `lparam` names, as the system's
    /// gestures take one: a finger cancelled, or the pen letting the mouse leave, stamped as
    /// received, the message being sent; nothing where the window keeps it. Left to Windows for a
    /// pointer that is neither followed nor touch's nor the pen's.
    fn pointer_lost(&self, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        let id = touch::pointer_id(wparam);
        let lost = if lparam as HWND == self.hwnd() {
            None
        } else {
            self.pointers.borrow_mut().lost(id)
        };
        if let Some(input) = lost {
            self.run
                .tell(self.id, EventTime::received(clock::now()), [input]);
            return Some(0);
        }
        let mut kind = PT_POINTER;
        // SAFETY: a live value, which the call writes.
        let read = unsafe { GetPointerType(id, &raw mut kind) } != 0;
        (read && touch::device(kind).is_some()).then_some(0)
    }

    /// Tells the host the mouse's message `message` of the client area, with its parameters, the
    /// mouse lying in `area`: a message of a button of the host's bar comes as the client area's
    /// ([`Self::mouse_on_button`]). Answered; none for another message.
    fn mouse(&self, area: Area, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        let input = pointer::translate(message, wparam, lparam)?;
        // The side buttons' messages ask for TRUE, the others for zero.
        let answer = LRESULT::from(matches!(message, WM_XBUTTONDOWN | WM_XBUTTONUP));
        // Made by Windows of touch or the pen, whose own messages the layer reads: dropped.
        // SAFETY: the call reads the calling thread's last message, the one handled.
        if pointer::made_of_touch_or_pen(unsafe { GetMessageExtraInfo() }) {
            return Some(answer);
        }
        if matches!(input, Input::PointerMoved { .. }) {
            let held = self.held.borrow().any();
            // Held, its messages are the client area's wherever it lies: followed once let go of.
            if self.inside.replace(Some(area)) != Some(area) && !held {
                self.track_leaving(area);
            }
            // The pointer on the window, not held by it: some of it is seen.
            if self.hiding.get().has(Hidden::Covered) && !held {
                self.uncovered();
            }
        }
        let capture = self.held.borrow_mut().follow(&input);
        self.input(input);
        match capture {
            // SAFETY: the live window, on its own thread.
            Some(true) => unsafe {
                SetCapture(self.hwnd());
            },
            Some(false) => {
                // SAFETY: a call of the window's own thread.
                unsafe { ReleaseCapture() };
                // Let go of outside the client area, it is told to have left it; over a button of
                // the bar, its next move, which Windows makes itself, tells it there.
                self.track_leaving(area);
            }
            None => {}
        }
        Some(answer)
    }

    /// Tells the host the mouse's non-client message `message` on a button of its bar, as the
    /// client area's: a press takes the capture, so that Windows gives what follows it, wherever
    /// the pointer goes, as the client area's until it is let go of. Answered, so that Windows
    /// neither presses a button of its own there nor waits for its release. None for another
    /// message, or one elsewhere.
    fn mouse_on_button(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        let inside = pointer::in_client(message)?;
        if !self.draws_bar() || !frame::on_button(u32::from((wparam & 0xFFFF) as u16)) {
            return None;
        }
        // A secondary button that went down on the caption comes up elsewhere: no menu.
        if message == WM_NCRBUTTONUP {
            self.menu_pressed.set(false);
        }
        let mut at = screen_point(lparam);
        // SAFETY: the live window, and a live point that the call moves into its client area.
        unsafe { ScreenToClient(self.hwnd(), &raw mut at) };
        self.mouse(Area::Buttons, inside, wparam, client_lparam(at))
    }

    /// The mouse left `area`, as Windows tells once for each time it was followed there: told to
    /// the host unless the mouse lies there no more for it, gone already or in the other one now,
    /// a button is held, whose release follows it again, or the pen, which moves the same pointer,
    /// lies near the window.
    fn mouse_left(&self, area: Area) {
        if self.inside.get() != Some(area) {
            return;
        }
        self.inside.set(None);
        if !self.held.borrow().any() && !self.pointers.borrow().pen_near() {
            self.input(Input::PointerLeft {
                pointer: Pointer::MOUSE,
            });
        }
    }

    /// A finger's or the pen's non-client message `message`: a contact that starts on a button of
    /// the host's bar, wherever it goes since, and the pen that hovers one, are told as the client
    /// area's. Elsewhere, on the caption and the frame, it is Windows', which makes the mouse's
    /// messages of it, and stays Windows' where it crosses a button; the pen that hovered the
    /// window leaves it there.
    fn pointer_outside_client(&self, message: u32, wparam: WPARAM) -> Option<LRESULT> {
        let inside = touch::in_client(message)?;
        let id = touch::pointer_id(wparam);
        let begins = frame::on_button(touch::hit_code(wparam))
            && pointer_info(id).is_some_and(|info| touch::begins(inside, info.pointerFlags));
        if begins || self.pointers.borrow().touching(id) {
            return self.pointer_point(inside, wparam);
        }
        let left = self.pointers.borrow_mut().lost(id);
        if let Some(input) = left {
            self.run
                .tell(self.id, EventTime::received(clock::now()), [input]);
        }
        None
    }

    /// Handles `message`; none to leave it to Windows' own handling.
    pub(super) fn message(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        if let Some(answer) = self
            .mouse(Area::Client, message, wparam, lparam)
            .or_else(|| self.mouse_on_button(message, wparam, lparam))
        {
            return Some(answer);
        }
        match message {
            // Windows' caption out of the frame where the host draws the bar.
            WM_NCCALCSIZE if wparam != 0 && self.draws_bar() => {
                self.calculate_client(wparam, lparam as *mut NCCALCSIZE_PARAMS);
                Some(0)
            }
            WM_NCHITTEST if self.draws_bar() => Some(self.hit_test(wparam, lparam)),
            // Windows moves the window, resizes it, maximizes it or shows its menu after.
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK | WM_NCRBUTTONDOWN | WM_NCRBUTTONDBLCLK
                if self.draws_bar() && frame::on_bar(wparam as u32) =>
            {
                let caption = wparam as u32 == HTCAPTION;
                self.menu_pressed
                    .set(caption && matches!(message, WM_NCRBUTTONDOWN | WM_NCRBUTTONDBLCLK));
                self.pressed_on_bar(message, lparam);
                None
            }
            // Windows' own handling shows no system menu on a caption that it does not draw: shown
            // where the secondary button went down and up on the caption, as Chromium does.
            WM_NCRBUTTONUP if self.draws_bar() && self.menu_pressed.take() => {
                if wparam as u32 == HTCAPTION {
                    self.show_system_menu(lparam);
                }
                Some(0)
            }
            WM_NCACTIVATE => {
                if self.bar > 0 && self.active.replace(wparam != 0) != (wparam != 0) {
                    self.tell_size();
                }
                None
            }
            // No hidden bar of Windows' for a screen reader, beside the host's.
            WM_GETOBJECT if self.bar > 0 && lparam as i32 == OBJID_TITLEBAR => {
                Some(E_NOINTERFACE as LRESULT)
            }
            WM_GETOBJECT => self.reader_object(wparam, lparam),
            // Gone from the buttons of the host's bar: a move elsewhere outside the client area,
            // onto the caption or the frame, is no leaving for Windows, which tells none.
            WM_NCMOUSEMOVE | WM_NCMOUSELEAVE => {
                self.mouse_left(Area::Buttons);
                None
            }
            WM_MOUSELEAVE => {
                self.mouse_left(Area::Client);
                Some(0)
            }
            WM_CAPTURECHANGED => {
                // Another window took the capture, as a dialog of the system: what was held is
                // let go of, the pointer gone first, so that no button is clicked by it.
                if lparam as HWND != self.hwnd() {
                    let mut released = self.held.borrow_mut().release_all();
                    if !released.is_empty() {
                        let pointer = Pointer::MOUSE;
                        released.insert(0, Input::PointerLeft { pointer });
                        // Followed again from its next move, if it comes back.
                        self.inside.set(None);
                    }
                    // Sent, not posted: no message's time is its own; stamped as received.
                    self.run
                        .tell(self.id, EventTime::received(clock::now()), released);
                }
                Some(0)
            }
            WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP | WM_POINTERENTER
            | WM_POINTERLEAVE => self.pointer_point(message, wparam),
            // A contact that the host follows is its own still where its bar went meanwhile, the
            // window filling its display.
            WM_NCPOINTERDOWN | WM_NCPOINTERUPDATE | WM_NCPOINTERUP
                if self.draws_bar()
                    || self.pointers.borrow().touching(touch::pointer_id(wparam)) =>
            {
                self.pointer_outside_client(message, wparam)
            }
            WM_POINTERCAPTURECHANGED => self.pointer_lost(wparam, lparam),
            WM_SETCURSOR => {
                let code = u32::from((lparam & 0xFFFF) as u16);
                if code == HTCLIENT || self.draws_bar() && frame::on_button(code) {
                    // SAFETY: a cursor that the system loaded, which lives as the process does.
                    unsafe { SetCursor(self.cursor.get()) };
                    return Some(1);
                }
                None
            }
            WM_CLOSE => {
                self.told.borrow_mut().close = true;
                self.run.pending.set(true);
                Some(0)
            }
            WM_SIZE => {
                let minimized = wparam == SIZE_MINIMIZED as usize;
                let was = self.hiding.get().has(Hidden::Minimized);
                self.hide(Hidden::Minimized, minimized);
                if minimized != was {
                    self.own_event(if minimized {
                        rules::EVENT_SYSTEM_MINIMIZESTART
                    } else {
                        rules::EVENT_SYSTEM_MINIMIZEEND
                    });
                }
                if !minimized {
                    self.tell_size();
                }
                Some(0)
            }
            // The size that `WM_DPICHANGED` then suggests: Windows' own scales the frame with the
            // rest, whose borders are not proportional to the scale, and each change of scale would
            // take a pixel or two from the client area, or give them.
            WM_GETDPISCALEDSIZE => {
                // SAFETY: Windows gives the size that the window is about to take, to scale in
                // place, live during the message.
                let size = unsafe { &mut *(lparam as *mut SIZE) };
                let logical = self.logical_within(*size);
                self.scaling.set(logical);
                let [cx, cy] = self.outer_scaled(logical?, u32::try_from(wparam).ok()?);
                *size = SIZE { cx, cy };
                Some(1)
            }
            WM_DPICHANGED => {
                let dpi = u32::from((wparam >> 16) as u16);
                self.dpi.set(dpi);
                // Computed again: DWM's visible border, a part of the height, is now the new
                // scale's.
                let scaled = self
                    .scaling
                    .take()
                    .map(|logical| self.outer_scaled(logical, dpi));
                if self.restore.get().is_some() {
                    // Filling its display, the window keeps filling it, whatever Windows suggests:
                    // neither raised nor activated by Windows' notice, nor moved while minimized.
                    if !self.hiding.get().has(Hidden::Minimized) {
                        self.fill_monitor(SWP_NOZORDER | SWP_NOACTIVATE);
                    }
                    self.tell_size();
                    return Some(0);
                }
                // SAFETY: Windows gives the rectangle that it suggests, live during the message.
                let mut suggested = unsafe { *(lparam as *const RECT) };
                // Maximized, Windows suggests the rectangle that the old scale's frame overhung
                // the display by: the bar's top would be cut off, or a strip left along the sides.
                if self.draws_bar()
                    && self.zoomed()
                    && let Some(within) = self.maximized_within(&suggested)
                {
                    suggested = within;
                }
                if let Some([width, height]) = scaled {
                    suggested.right = suggested.left + width;
                    suggested.bottom = suggested.top + height;
                }
                // SAFETY: the live window, which the call moves and sizes, sending its messages.
                unsafe {
                    SetWindowPos(
                        self.hwnd(),
                        std::ptr::null_mut(),
                        suggested.left,
                        suggested.top,
                        suggested.right - suggested.left,
                        suggested.bottom - suggested.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                // Told even where the size in pixels stays the same.
                self.tell_size();
                Some(0)
            }
            WM_GETMINMAXINFO => {
                if let Some(min) = self.min_size.get() {
                    let [width, height] = self.outer(self.physical(min));
                    // SAFETY: Windows gives the structure to fill, live during the message.
                    let info = unsafe { &mut *(lparam as *mut MINMAXINFO) };
                    info.ptMinTrackSize = POINT {
                        x: width,
                        y: height,
                    };
                }
                Some(0)
            }
            WM_ENTERSIZEMOVE | WM_ENTERMENULOOP => {
                let kind = if message == WM_ENTERSIZEMOVE {
                    Modal::SizeMove
                } else {
                    Modal::Menu
                };
                self.run.modal_entered(self.hwnd(), kind);
                // The keys are the loop's: a menu's item is read, not what the window holds.
                self.reader_focus(false);
                if kind == Modal::SizeMove {
                    // Seen while the person moves it: nothing is walked until it ends; for the
                    // other windows, another window that the person moves.
                    self.sizing.set(true);
                    self.run.with_cover(|cover| cover.own_moving(self.id, true));
                    self.own_event(rules::EVENT_SYSTEM_MOVESIZESTART);
                }
                None
            }
            WM_EXITSIZEMOVE | WM_EXITMENULOOP => {
                let kind = if message == WM_EXITSIZEMOVE {
                    Modal::SizeMove
                } else {
                    Modal::Menu
                };
                self.run.modal_exited(self.hwnd(), kind);
                if kind == Modal::SizeMove {
                    self.sizing.set(false);
                    self.run
                        .with_cover(|cover| cover.own_moving(self.id, false));
                    self.own_event(rules::EVENT_SYSTEM_MOVESIZEEND);
                }
                // The loop took the keys meanwhile, their releases among them.
                let mut told = Vec::new();
                self.run.keys.borrow_mut().modal_ended(
                    keyboard::key_state(),
                    &self.run.layout.borrow(),
                    &mut told,
                );
                self.run.tell_keys(self.id, told);
                // Another program may have taken the keyboard meanwhile.
                self.reader_focus(self.run.focused.get() == Some(self.id));
                None
            }
            // Each key is handed to Windows' own handling too: Alt+F4, Alt+Space, Shift+F10's
            // context menu, the media keys' commands, Alt+Tab's switch.
            WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP | WM_CHAR | WM_DEADCHAR
            | WM_SYSCHAR | WM_SYSDEADCHAR => {
                self.keystroke(message, wparam, lparam);
                None
            }
            // Alt alone and F10 reach the program and open no menu, Alt with a letter does not
            // beep; Alt+Space opens the system's menu still.
            WM_SYSCOMMAND if keeps_the_menu_closed(wparam as u32, lparam as u32) => Some(0),
            WM_SETFOCUS => {
                self.focus(true);
                self.reader_focus(true);
                None
            }
            WM_KILLFOCUS => {
                self.focus(false);
                self.reader_focus(false);
                None
            }
            WM_INPUTLANGCHANGE => {
                // Its parameter is the new layout, the thread's, which every window types with.
                *self.run.layout.borrow_mut() = keyboard::table(lparam as HKL);
                None
            }
            // The swap chain draws all of the window: nothing to erase or paint.
            WM_ERASEBKGND => Some(1),
            WM_PAINT => {
                // SAFETY: the live window, all of which is drawn.
                unsafe { ValidateRect(self.hwnd(), std::ptr::null()) };
                Some(0)
            }
            // Raised by the person or by a program: it lies above what covered it, and may now
            // cover the other windows.
            WM_ACTIVATE => {
                if u32::from((wparam & 0xFFFF) as u16) != WA_INACTIVE {
                    self.run.last_active.set(Some(self.id));
                    self.uncovered();
                    self.own_event(rules::EVENT_SYSTEM_FOREGROUND);
                }
                None
            }
            WM_WINDOWPOSCHANGED => {
                // SAFETY: Windows gives the window's new place, live during the message.
                let placed = unsafe { &*(lparam as *const WINDOWPOS) };
                let unchanged = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER;
                let changed = placed.flags & unchanged != unchanged;
                // Moved or sized, or brought before others: what covered it may not now.
                if !self.sizing.get() && changed {
                    self.uncovered();
                }
                // For the other windows, during a drag too: a move that the hooks would have told
                // of another program's window.
                if placed.flags & SWP_SHOWWINDOW != 0 {
                    self.own_event(rules::EVENT_OBJECT_SHOW);
                } else if placed.flags & SWP_HIDEWINDOW != 0 {
                    self.own_event(rules::EVENT_OBJECT_HIDE);
                }
                if changed {
                    self.own_event(rules::EVENT_OBJECT_LOCATIONCHANGE);
                    self.run.text_moved(self.id);
                }
                // Windows' own handling sends `WM_SIZE` and `WM_MOVE`.
                None
            }
            WM_POWERBROADCAST => {
                // Each window is told: the run's suspends take it once.
                match wparam as u32 {
                    PBT_APMSUSPEND => self.run.suspends.borrow_mut().suspending(),
                    PBT_APMRESUMEAUTOMATIC => {
                        self.run.suspends.borrow_mut().notified();
                        self.run.pending.set(true);
                        self.uncovered();
                    }
                    PBT_POWERSETTINGCHANGE if lparam != 0 => {
                        // SAFETY: Windows gives the setting that changed, live during the message.
                        let setting = unsafe { &*(lparam as *const POWERBROADCAST_SETTING) };
                        if let Some(shown) = life::display_shown(setting) {
                            self.hide(Hidden::DisplayOff, !shown);
                        }
                    }
                    _ => {}
                }
                Some(1)
            }
            WM_WTSSESSION_CHANGE => {
                match wparam as u32 {
                    WTS_SESSION_LOCK => {
                        self.run.locked.set(true);
                        self.hide(Hidden::Locked, true);
                    }
                    WTS_SESSION_UNLOCK => {
                        self.run.locked.set(false);
                        self.hide(Hidden::Locked, false);
                    }
                    _ => {}
                }
                Some(0)
            }
            // Never held back: the application's `stop` comes at the end itself.
            WM_QUERYENDSESSION => Some(1),
            WM_ENDSESSION => Some(self.run.session_ends(self.hwnd(), wparam != 0, lparam)),
            WM_DISPLAYCHANGE => {
                // A display's mode or the displays changed: the signals read their periods again,
                // and what covers the window is walked again.
                self.run.displays_changed();
                self.uncovered();
                None
            }
            _ => None,
        }
    }

    /// Puts the window over the whole of the display that holds most of it, raised and activated
    /// unless `flags` say otherwise; nothing where Windows tells no display.
    fn fill_monitor(&self, flags: SET_WINDOW_POS_FLAGS) {
        let hwnd = self.hwnd();
        let mut monitor = MONITORINFO {
            cbSize: u32::try_from(size_of::<MONITORINFO>()).unwrap_or(u32::MAX),
            ..Default::default()
        };
        // SAFETY: the live window, and a live structure whose size its field says.
        let read = unsafe {
            GetMonitorInfoW(
                MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST),
                &raw mut monitor,
            )
        };
        if read == 0 {
            return;
        }
        let area = monitor.rcMonitor;
        // SAFETY: the live window, which the call moves and sizes, sending its messages.
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOP,
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                SWP_FRAMECHANGED | SWP_NOOWNERZORDER | flags,
            );
        }
    }

    /// Whether Windows is to maximize the window, or to restore it, as `maximized` asks: not where it
    /// is so already, for a restore would activate it and move one snapped to a side; nor while it
    /// fills its display or is minimized, for Windows would break its place or bring it back.
    pub(super) fn to_maximize(&self, maximized: bool) -> bool {
        let rests = self.restore.get().is_some()
            // SAFETY: the live window.
            || unsafe { IsIconic(self.hwnd()) } != 0;
        !rests && self.zoomed() != maximized
    }

    /// Fills or leaves the window's display.
    pub(super) fn set_fullscreen(&self, fullscreen: bool) {
        let hwnd = self.hwnd();
        match (fullscreen, self.restore.get()) {
            (true, None) => {
                let mut placement = WINDOWPLACEMENT {
                    length: u32::try_from(size_of::<WINDOWPLACEMENT>()).unwrap_or(u32::MAX),
                    ..Default::default()
                };
                // SAFETY: the live window, and a live structure whose size its field says.
                let style = unsafe {
                    GetWindowPlacement(hwnd, &raw mut placement);
                    GetWindowLongPtrW(hwnd, GWL_STYLE)
                };
                // Its place's own size, maximized or not, at its scale; its frame, of its style.
                let place = placement.rcNormalPosition;
                let size = logical_size(
                    [place.right - place.left, place.bottom - place.top],
                    self.outer([0, 0]),
                    self.scale(),
                );
                // Set before the window moves, whose size it then tells filling.
                self.restore.set(Some(Restore {
                    style,
                    placement,
                    size,
                }));
                // SAFETY: the live window, whose style the call changes.
                unsafe {
                    SetWindowLongPtrW(
                        hwnd,
                        GWL_STYLE,
                        (style & !(WS_OVERLAPPEDWINDOW as isize)) | WS_POPUP as isize,
                    );
                }
                // Not activated during a modal loop of the program's, which it would end.
                self.fill_monitor(if self.run.in_modal() {
                    SWP_NOACTIVATE
                } else {
                    0
                });
            }
            (false, Some(restore)) => {
                self.restore.set(None);
                // SAFETY: the live window, given back its style and place; shown or not as it is
                // now, a window that filled its display as it opened having been put aside hidden.
                unsafe {
                    let visible = GetWindowLongPtrW(hwnd, GWL_STYLE) & WS_VISIBLE as isize;
                    SetWindowLongPtrW(
                        hwnd,
                        GWL_STYLE,
                        (restore.style & !(WS_VISIBLE as isize)) | visible,
                    );
                    SetWindowPlacement(hwnd, &raw const restore.placement);
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE
                            | SWP_NOSIZE
                            | SWP_NOZORDER
                            | SWP_NOOWNERZORDER
                            | SWP_FRAMECHANGED,
                    );
                }
                self.back_at(restore.size);
            }
            _ => return,
        }
        // Told even where the size stays the same.
        self.tell_size();
    }

    /// Gives the window back in its place, maximized or not, the size of `logical` pixels at the
    /// scale of the display that holds it now, as `WM_DPICHANGED` told it, a change that its
    /// placement's return may have sent: Windows' placement keeps a size in physical pixels.
    fn back_at(&self, logical: [f64; 2]) {
        let hwnd = self.hwnd();
        let mut placement = WINDOWPLACEMENT {
            length: u32::try_from(size_of::<WINDOWPLACEMENT>()).unwrap_or(u32::MAX),
            ..Default::default()
        };
        // SAFETY: the live window, and a live structure whose size its field says.
        if unsafe { GetWindowPlacement(hwnd, &raw mut placement) } == 0 {
            return;
        }
        let [width, height] = self.outer(pixels_at(logical, self.scale()));
        let place = &mut placement.rcNormalPosition;
        if place.right - place.left == width && place.bottom - place.top == height {
            return;
        }
        place.right = place.left + width;
        place.bottom = place.top + height;
        // SAFETY: the live window, given its own placement but for its size in its place.
        unsafe { SetWindowPlacement(hwnd, &raw const placement) };
    }
}
