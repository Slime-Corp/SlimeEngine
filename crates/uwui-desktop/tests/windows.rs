//! The `application` example on Windows, on the desktop that the session shows: it starts, draws
//! and rests, none of its threads running in 10 s (`docs/adr/0185-rest-checked-in-ci.md`); the
//! mouse put on its button *Add*, through `SendInput`, hovers it, which draws frames, and it rests
//! again once the hover's transition ends, its cursor the arrow there and the I-beam over its
//! field, its title its own; resized by its border, it draws while the button is held, within
//! Win32's modal loop of the resize, down to its smallest size and no smaller, and Ctrl+Break then
//! ends the run, the button still held; asked to close by the message that the window's close
//! button sends, `WM_CLOSE`, it ends cleanly, as it does on Ctrl+Break, Windows' termination signal
//! of a console's program. Another clicks its field, waits for the window to hold the foreground,
//! types `s` and `a` through `SendInput`'s scan codes, lets every key go however the test ends, and
//! finds the row `sa` that *Add* then makes, which the example writes. A tap on *Add* through
//! Windows' touch injection finds one row alone; where the runner refuses injection, the test
//! writes `touch: not run, <the error>` and passes, but fails where `UWUI_TEST_EXPECTS_TOUCH=1`
//! asks for touch, as CI does. The touch tests run last, apart, as CI runs them: Windows starts its touch
//! keyboard, `TabTip.exe`, a second after a first touch, which then asks the window in the
//! foreground through UI Automation, loading Windows' modules of accessibility into the example,
//! a wake of the next test's example at its rest. F11, pressed by its scan code once the window
//! holds the foreground, makes the window cover its display without a frame; pressed again, it
//! brings the window back, framed, at its place and size.
//!
//! Another gives the session Microsoft's Japanese input method, where `UWUI_TEST_SETS_INPUT_METHOD`
//! is set, as in CI, then types in the application's fields as a person does: what is composed,
//! converted and accepted, what a click elsewhere in the program leaves, a secret that takes the
//! keys as they are, and the method back after it.
//!
//! Another sets the display's resolution, then changes its scale, three times there and back, where
//! `UWUI_TEST_SETS_SCALE` is set, as in CI: the window's client area keeps its size in logical
//! pixels, and snapped to a side, its half of the display.
//!
//! Another reads uwui's bar in Windows' frame
//! (`docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md`):
//! the client's top at the window's, Windows' caption taken out; the hit test answering Windows'
//! border, the bar's top edge, its corner and its caption, and the content's; three buttons found
//! along the bar. A double click on the caption maximizes the window, its client area its
//! display's work area and its top no edge, and another restores it at its place; a secondary
//! click opens the system's menu, which Escape closes; the bar's buttons maximize, restore and
//! minimize it; a drag of the caption moves it; its button of closing asks the application, which
//! ends. The blank window, without a bar of uwui's, keeps Windows' caption.
//!
//! Another watches the bar's buttons, which answer Windows' own codes though uwui draws them and
//! acts on them
//! (`docs/adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md`):
//! the pointer that comes over one draws frames, as does its going to the caption or the content; a
//! press dragged off one and a secondary click do nothing. The pointer resting on the button of
//! maximizing brings Windows' Snap Layouts below it, a window of the shell's found by its class;
//! they go as it leaves, and a click with them open maximizes the window. Where the shell shows
//! none, it writes `snap layouts: not shown` and passes, but fails where
//! `UWUI_TEST_EXPECTS_SNAP_LAYOUTS` is set, as in CI. A test run with the touch one taps the button
//! of maximizing with an injected finger, which acts once, and not where it lifts elsewhere; drags
//! the maximized caption across the buttons, which brings the window and presses none; and lifts
//! from a button once F11 took the bar away, the mouse heard after. It then hovers and taps the
//! button with an injected pen, whose tap on the button of closing ends the example.
//!
//! Another shows the example's endless bar of progress, which draws as fast as the runner lets it, then
//! tells its window that its session is locked, as Windows' `WM_WTSSESSION_CHANGE` does, then has
//! the example cloak its own window, as Windows cloaks one on another virtual desktop: its frames
//! stop while either hides it, once those already on their way are drawn, and run again once it
//! shows. A suspend and a resume told a second
//! and a half apart, as Windows' `WM_POWERBROADCAST` tells them, write `resumed after 1 s`. The
//! session's end, `WM_QUERYENDSESSION` answered yes, then `WM_ENDSESSION`, writes `stopped` and
//! ends the process with success, the application never dropped, its crash record ended cleanly;
//! with a `stop` that panics, the process ends with `EXIT_PANICKED`, its report written and its
//! marker left. Told as an installer's Restart Manager tells it, the end ends the run as a close
//! does, without asking the application.
//!
//! Another first shows and hides a window of the test's own beside the example at rest, which wakes
//! none of its threads; then lays a window of the test's own, opaque and topmost, over the
//! spinning example: its
//! frames stop; with a strip of it seen, they run, sooner than the walks made while it is held would
//! find it; covered whole again, they stop; Alt+Tab held, whose view previews it, they run, and stop
//! once the view goes; the cover made translucent, which Windows tells by no
//! event, those walks find it seen; opaque again, hidden then shown, the cover stops its frames;
//! hidden, it lets them run, as soon; shown, it stops them; closed, it lets them run, as soon.
//!
//! Another reads when the bar's images showed, which DXGI's statistics tell in the trace
//! (`docs/adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md`):
//! each image once, in order, after its present; still so once the surface is made again. Where DXGI
//! tells no time, as on Windows Server 2025 without a graphics card, it writes `the images' times: not
//! told by DXGI` and passes, but fails where `UWUI_TEST_EXPECTS_SHOWN` is set, as in CI on
//! `windows-2022`.
//!
//! Another has the example maximize, restore, minimize and fill the display with its window: each
//! holds, and neither a maximize nor a restore moves a window that fills its display, nor brings
//! back one that is minimized.
//!
//! Another test loses the example's GPU device on purpose, then its surface, through its commands
//! on its standard input, and finds frames drawn after each, then the example at rest; it writes how
//! long each took, `lose device: drawn again in 120 ms`. Another loses them while the window changes
//! its size, one at a time, then both, in each order: it draws again each time, and rests in the end.
//! A third has the first two attempts to replace the device fail, as while a driver is updated: the
//! example answers and draws nothing until the next, 3 s after the loss, then draws again and rests.
//!
//! Where Direct3D's debug layer is installed, by Windows' optional feature "Graphics Tools", as on
//! CI's machines, it checks every call of the application built for debug, as DXGI's does: any
//! message of theirs, which it writes on its standard error, fails its test. One test finds that the
//! layer is heard.
//!
//! Three open a second window
//! (`docs/adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md`):
//! both rest, the pointer away from them; the first closed, the second rests, a command still
//! reaches the program through its waker, which opens a third, and Ctrl+Break asks it once to
//! close. Both spinning, each turn longer than a refresh, the second is dragged by its title, which
//! moves it: while the button is held still, both draw; closed from within its own drag, the first
//! draws on. Both spinning, a window of the test's own over both holds both, the process running
//! one cover's thread and one signal's thread; the second moved over the first holds the first
//! alone, moved away lets it draw; the second minimized draws nothing while the first does.
//!
//! Another copies and pastes between the example and the test, which reads and writes Windows'
//! clipboard as another program does
//! (`docs/adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md`):
//! by the field's keys and by the program's calls, a text of over a megabyte each way, the lines
//! ended as Windows' programs end them; a clipboard held open by the test for a while, two copies
//! in a row, a program that promised its text and gives it late, the example answering meanwhile;
//! nothing on the clipboard; the example at rest after; then a copy made as the example ends, which
//! outlives it. It leaves its text on the machine's clipboard.
//!
//! Others read and use the example through UI Automation, as Narrator does
//! (`docs/adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md`):
//! they are in `windows/screen_readers.rs`.
//!
//! The last two run the blank window,
//! `examples/blank.rs`, which presents its first image, writes it in its trace, and ends with
//! status 0 when asked to close; with `--fullscreen`, its window covers its display, without a
//! frame.
//!
//! Where the example is built with the feature `agents`, as this test then is, as CI builds both, an
//! agent attaches to it as the person allows it, by the mouse: a click on its button *Agents* has
//! it listen, one on the prompt's *Allow this time* lets the agent in, which finds the example's
//! elements, presses *Add*, waits for a dialog and is refused a capture; one on the mark's *Detach*
//! ends the connection. It writes `agents: allowed, attached, detached`.
//!
//! The examples are built first, `cargo build -p uwui-desktop --features agents --example
//! application --example blank`. Each run keeps its state, its crash reports and its marker, in a
//! directory of the test's own, which `LOCALAPPDATA` names. Its trace (`UWUI_TRACE`) is read for
//! its frames and for an input to present; its standard error, kept in a file, is written on the
//! test's once it ends.
//!
//! A program at rest leaves its waits for nothing: Windows counts each thread's cycles on the
//! processor (`QueryThreadCycleTime`), which reading does not wake. Every thread of the process
//! counts, the drivers' and the system's with the program's own. Windows' thread pool ends a worker
//! that stayed idle for a while, by itself: a watch where nothing ran but such workers that ended
//! is made again, a whole watch where nothing runs still asked
//! (`docs/adr/0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md`).
//! A test that fails names what lay around: each thread that ran or ended by its name and the
//! module where it started, the modules loaded meanwhile and the foreground; the cursor shown and
//! the window under it; the window under a dragged title and its thread's state.

#![cfg(windows)]
#![expect(unsafe_code, reason = "Win32's calls, through windows-sys")]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_InputProcessorProfiles, GUID_TFCAT_TIP_KEYBOARD, ITfInputProcessorProfileMgr,
    TF_INPUTPROCESSORPROFILE, TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE, TF_IPPMF_ENABLEPROFILE,
    TF_IPPMF_FORSESSION, TF_PROFILETYPE_INPUTPROCESSOR,
};
use windows::core::GUID;
use windows_sys::Wdk::System::Threading::{
    NtQueryInformationThread, ThreadQuerySetWin32StartAddress,
};
use windows_sys::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
    DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo, QDC_ONLY_ACTIVE_PATHS,
    QueryDisplayConfig,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_NOT_READY, GetLastError, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM,
    LRESULT, LocalFree, POINT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_WINDOW, ChangeDisplaySettingsW, ClientToScreen, DEVMODEW, DISP_CHANGE_SUCCESSFUL,
    DM_PELSHEIGHT, DM_PELSWIDTH, GetMonitorInfoW, HBRUSH, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromWindow,
};
use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, TH32CS_SNAPMODULE,
    TH32CS_SNAPMODULE32, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::System::Threading::{
    CREATE_NEW_PROCESS_GROUP, GetCurrentThread, GetThreadDescription, OpenProcess, OpenThread,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PTP_CALLBACK_INSTANCE,
    QueryFullProcessImageNameW, THREAD_QUERY_INFORMATION, THREAD_QUERY_LIMITED_INFORMATION,
    TrySubmitThreadpoolCallback,
};
use windows_sys::Win32::System::WindowsProgramming::QueryThreadCycleTime;
use windows_sys::Win32::UI::Controls::{
    CreateSyntheticPointerDevice, DestroySyntheticPointerDevice, HSYNTHETICPOINTERDEVICE,
    POINTER_FEEDBACK_NONE, POINTER_TYPE_INFO, POINTER_TYPE_INFO_0,
};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEINPUT, SendInput,
};
use windows_sys::Win32::UI::Input::Pointer::{
    InitializeTouchInjection, InjectSyntheticPointerInput, InjectTouchInput, POINTER_FLAG_DOWN,
    POINTER_FLAG_INCONTACT, POINTER_FLAG_INRANGE, POINTER_FLAG_UP, POINTER_FLAG_UPDATE,
    POINTER_FLAGS, POINTER_INFO, POINTER_PEN_INFO, POINTER_TOUCH_INFO, TOUCH_FEEDBACK_NONE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CURSORINFO, EnumWindows, GWL_STYLE, GetClientRect, GetCursorInfo, GetForegroundWindow,
    GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
    IDC_ARROW, IDC_IBEAM, IsWindowVisible, LoadCursorW, PT_TOUCH, PostMessageW, SM_CXSCREEN,
    SM_CYSCREEN, SPI_GETDRAGFULLWINDOWS, SPI_SETDRAGFULLWINDOWS, SWP_NOACTIVATE, SWP_NOSIZE,
    SWP_NOZORDER, SetForegroundWindow, SetWindowPos, SystemParametersInfoW, TOUCH_FLAG_NONE,
    TOUCH_MASK_CONTACTAREA, TOUCH_MASK_ORIENTATION, TOUCH_MASK_PRESSURE, WM_CLOSE, WS_CAPTION,
    WS_POPUP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GWL_EXSTYLE, GetMessageW, HWND_TOPMOST,
    LWA_ALPHA, MSG, PostQuitMessage, RegisterClassExW, SW_HIDE, SW_SHOWMINNOACTIVE,
    SW_SHOWNOACTIVATE, SetLayeredWindowAttributes, SetWindowLongPtrW, ShowWindow, WM_DESTROY,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOPMOST, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ENDSESSION_CLOSEAPP, PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND, SMTO_ABORTIFHUNG,
    SendMessageTimeoutW, WM_ENDSESSION, WM_POWERBROADCAST, WM_QUERYENDSESSION,
    WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GUI_INMENUMODE, GUI_POPUPMENUMODE, GUI_SYSTEMMENUMODE, HTCAPTION, HTCLIENT,
    HTCLOSE, HTMAXBUTTON, HTMINBUTTON, HTRIGHT, HTTOP, HTTOPLEFT, HWND_MESSAGE, IsIconic, IsZoomed,
    PT_PEN, SW_RESTORE, WM_NCHITTEST, WM_RENDERFORMAT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GA_ROOT, GUI_INMOVESIZE, GUITHREADINFO, GetAncestor, GetClassNameW, GetGUIThreadInfo,
    IDC_APPSTARTING, IDC_HAND, IDC_NO, IDC_SIZEALL, IDC_SIZEWE, IDC_WAIT, WindowFromPoint,
};
use windows_sys::core::{BOOL, PCWSTR, PWSTR};

mod common;
#[path = "windows/screen_readers.rs"]
mod screen_readers;

use common::{ADD, example, traced};
use uwui::host::BAR_HEIGHT;

/// How long the program is watched: the quality bar's window of rest.
const REST: Duration = Duration::from_secs(10);
/// How many times a watch at rest is made again where Windows' thread pool released idle workers
/// and nothing else ran: the pool keeps a worker idle for a while after its work, then ends it.
const POOL_RELEASES: usize = 3;

/// The most that a worker of Windows' thread pool runs in a watch without being told as a wake, in
/// cycles, some 0.3 ms: COM's own, once a window was read, takes 0.05 to 0.13 million.
const POOL_WAKE: u64 = 1_000_000;
/// How long it must stay still before it is watched.
const STILL: Duration = Duration::from_secs(1);
/// How long it may take to come to rest: its first frames, on WARP, a GPU of the CPU.
const SETTLE: Duration = Duration::from_secs(60);

/// Where the field's middle lies: past *Add* and *Remove* and their gaps, then half the field.
const FIELD: [f64; 2] = [12.0 + 88.0 + 8.0 + 88.0 + 8.0 + 100.0, 8.0 + 14.0];

/// Each thread's cycles on the processor, by its id.
type Threads = BTreeMap<u32, u64>;

/// Reads the threads of the process `pid`.
fn threads(pid: u32) -> Threads {
    // SAFETY: a snapshot of every thread of the system, closed below.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    assert!(
        snapshot != INVALID_HANDLE_VALUE,
        "the threads cannot be read"
    );
    let mut entry = THREADENTRY32 {
        dwSize: u32::try_from(size_of::<THREADENTRY32>()).expect("a small structure"),
        ..Default::default()
    };
    let mut threads = Threads::new();
    // SAFETY: the live snapshot, and a live entry whose size its field says.
    let mut more = unsafe { Thread32First(snapshot, &raw mut entry) } != 0;
    while more {
        if entry.th32OwnerProcessID == pid {
            // SAFETY: a thread's id; the handle, if any, is closed below.
            let thread =
                unsafe { OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, entry.th32ThreadID) };
            // A thread that ends as it is read is left out, as one that ended before.
            if !thread.is_null() {
                let mut cycles = 0_u64;
                // SAFETY: the live thread's handle, and a live count that the call writes.
                if unsafe { QueryThreadCycleTime(thread, &raw mut cycles) } != 0 {
                    threads.insert(entry.th32ThreadID, cycles);
                }
                // SAFETY: the handle opened above.
                unsafe { CloseHandle(thread) };
            }
        }
        // SAFETY: as above.
        more = unsafe { Thread32Next(snapshot, &raw mut entry) } != 0;
    }
    // SAFETY: the snapshot made above.
    unsafe { CloseHandle(snapshot) };
    // A process that runs has a thread at least: none read is a read that failed, which would let
    // any two reads match.
    assert!(!threads.is_empty(), "no thread of the process {pid} read");
    threads
}

/// The name of the thread `tid`, as `SetThreadDescription` gave it; `?` for one without.
fn thread_name(tid: u32) -> String {
    // SAFETY: a thread's id; the handle, if any, is closed below.
    let thread = unsafe { OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, tid) };
    if thread.is_null() {
        return "?".to_owned();
    }
    let mut description: PWSTR = std::ptr::null_mut();
    // SAFETY: the live thread's handle, and a live pointer that the call sets to a string of its
    // own, freed below.
    let read = unsafe { GetThreadDescription(thread, &raw mut description) };
    let mut name = String::new();
    if read >= 0 && !description.is_null() {
        // SAFETY: the call's string, ended by a null.
        let length = (0..)
            .take_while(|&at| unsafe { *description.add(at) } != 0)
            .count();
        // SAFETY: as above, `length` units before its null.
        name = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(description, length) });
        // SAFETY: the string that the call allocated.
        unsafe { LocalFree(description.cast()) };
    }
    // SAFETY: the handle opened above.
    unsafe { CloseHandle(thread) };
    if name.is_empty() {
        "?".to_owned()
    } else {
        name
    }
}

/// The modules of a process, by their base address: each one's end and file name.
type Modules = BTreeMap<usize, (usize, String)>;

/// Reads the modules loaded in the process `pid`; none where Windows refused every snapshot.
fn modules(pid: u32) -> Modules {
    let mut modules = Modules::new();
    // A snapshot taken while the process loads a module may fail: taken again, a few times.
    for _ in 0..5 {
        // SAFETY: a snapshot of the process's modules, closed below.
        let snapshot =
            unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) };
        if snapshot == INVALID_HANDLE_VALUE {
            continue;
        }
        let mut entry = MODULEENTRY32W {
            dwSize: u32::try_from(size_of::<MODULEENTRY32W>()).expect("a small structure"),
            ..Default::default()
        };
        // SAFETY: the live snapshot, and a live entry whose size its field says.
        let mut more = unsafe { Module32FirstW(snapshot, &raw mut entry) } != 0;
        while more {
            let base = entry.modBaseAddr as usize;
            let end = base + entry.modBaseSize as usize;
            modules.insert(base, (end, wide_string(&entry.szModule)));
            // SAFETY: as above.
            more = unsafe { Module32NextW(snapshot, &raw mut entry) } != 0;
        }
        // SAFETY: the snapshot made above.
        unsafe { CloseHandle(snapshot) };
        break;
    }
    modules
}

/// The text of a buffer of UTF-16 ended by a null, or by its end.
fn wide_string(buffer: &[u16]) -> String {
    let length = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..length])
}

/// Where the thread of `thread`, a handle that may query it, started; none where it cannot be read.
fn start_address(thread: HANDLE) -> Option<usize> {
    let mut start = 0_usize;
    // SAFETY: a live thread's handle, and a live address of the size given, which the call writes.
    let status = unsafe {
        NtQueryInformationThread(
            thread,
            ThreadQuerySetWin32StartAddress,
            (&raw mut start).cast(),
            u32::try_from(size_of::<usize>()).expect("a small size"),
            std::ptr::null_mut(),
        )
    };
    (status >= 0).then_some(start)
}

/// Where Windows' thread pool starts its workers, read on a worker that runs a callback of the
/// test's own: the same address in every process of the session, as `ntdll.dll` lies at one.
fn pool_worker_start() -> Option<usize> {
    unsafe extern "system" fn read(_: PTP_CALLBACK_INSTANCE, sender: *mut std::ffi::c_void) {
        // SAFETY: the sender that `pool_worker_start` boxed for this one call.
        let sender = unsafe { Box::from_raw(sender.cast::<mpsc::Sender<Option<usize>>>()) };
        // SAFETY: the calling thread's own pseudo-handle, which may query it.
        let _ = sender.send(start_address(unsafe { GetCurrentThread() }));
    }
    static START: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *START.get_or_init(|| {
        let (send, start) = mpsc::channel();
        let sender = Box::into_raw(Box::new(send));
        // SAFETY: a callback that takes the boxed sender once.
        if unsafe { TrySubmitThreadpoolCallback(Some(read), sender.cast(), std::ptr::null()) } == 0
        {
            // SAFETY: the box made above, which no callback took.
            drop(unsafe { Box::from_raw(sender) });
            return None;
        }
        let start = start.recv_timeout(Duration::from_secs(10)).ok().flatten();
        if start.is_none() {
            // Strict, not silent: no worker is then told apart, and a pool's release fails a rest.
            println!("Windows' pool: its workers' start was not read");
        }
        start
    })
}

/// Where the thread `tid` started; none where it cannot be read.
fn thread_start_address(tid: u32) -> Option<usize> {
    // SAFETY: a thread's id; the handle, if any, is closed below.
    let thread = unsafe { OpenThread(THREAD_QUERY_INFORMATION, 0, tid) };
    if thread.is_null() {
        return None;
    }
    let start = start_address(thread);
    // SAFETY: the handle opened above.
    unsafe { CloseHandle(thread) };
    start
}

/// Whether the thread `tid` is a worker of Windows' thread pool.
fn pool_worker(tid: u32) -> bool {
    thread_start_address(tid).is_some_and(|start| Some(start) == pool_worker_start())
}

/// Where the thread `tid` started, as the module of `modules` that holds its start and the
/// offset there, `d3d10warp.dll+0x1a2b0`, or as a worker of Windows' thread pool; `?` where it
/// cannot be read.
fn thread_start(tid: u32, modules: &Modules) -> String {
    let Some(start) = thread_start_address(tid) else {
        return "?".to_owned();
    };
    if Some(start) == pool_worker_start() {
        return "Windows' pool".to_owned();
    }
    match modules.range(..=start).next_back() {
        Some((base, (end, name))) if start < *end => format!("{name}+{:#x}", start - base),
        _ => format!("{start:#x}"),
    }
}

/// The thread `tid` as a failure names it: its name and where it started.
fn thread_described(tid: u32, modules: &Modules) -> String {
    format!(
        "{tid} {:?} from {}",
        thread_name(tid),
        thread_start(tid, modules)
    )
}

/// The file name of the program of the process `pid`, `?` where it cannot be read.
fn program(pid: u32) -> String {
    // SAFETY: a process's id; the handle, if any, is closed below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return "?".to_owned();
    }
    let mut path = [0_u16; 1024];
    let mut length = u32::try_from(path.len()).expect("a small buffer");
    // SAFETY: the live process's handle, and a live buffer of the length given.
    let read = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            path.as_mut_ptr(),
            &raw mut length,
        )
    };
    // SAFETY: the handle opened above.
    unsafe { CloseHandle(process) };
    if read == 0 {
        return "?".to_owned();
    }
    let path = String::from_utf16_lossy(&path[..length as usize]);
    path.rsplit('\\').next().unwrap_or(&path).to_owned()
}

/// A window as a failure tells it: its class, its title, its program and process; `none` for none.
fn described(window: HWND) -> String {
    if window.is_null() {
        return "none".to_owned();
    }
    let mut class = [0_u16; 256];
    // SAFETY: a window, and a live buffer of the length given.
    unsafe { GetClassNameW(window, class.as_mut_ptr(), 256) };
    let mut pid = 0;
    // SAFETY: a window, and a live id that the call writes.
    unsafe { GetWindowThreadProcessId(window, &raw mut pid) };
    format!(
        "{} {:?} of {} {pid}",
        wide_string(&class),
        window_title(window),
        program(pid)
    )
}

/// The top-level window under the point `at` of the screen.
fn window_at(at: [i32; 2]) -> HWND {
    // SAFETY: a plain read of the windows on the screen; a null window has a null ancestor.
    unsafe { GetAncestor(WindowFromPoint(POINT { x: at[0], y: at[1] }), GA_ROOT) }
}

/// The window in the foreground, as [`described`] tells it.
fn foreground() -> String {
    // SAFETY: a plain read of the session's state.
    described(unsafe { GetForegroundWindow() })
}

/// The state of the thread of `window` as a failure tells it: whether it runs Windows' modal loop
/// of a move or a resize, its active window and the window that holds the mouse's capture.
fn gui_thread(window: HWND) -> String {
    // SAFETY: a window; no process id asked.
    let tid = unsafe { GetWindowThreadProcessId(window, std::ptr::null_mut()) };
    // A window that went has no thread, and thread 0 would read the foreground's.
    if tid == 0 {
        return "gone".to_owned();
    }
    let mut info = GUITHREADINFO {
        cbSize: u32::try_from(size_of::<GUITHREADINFO>()).expect("a small structure"),
        ..Default::default()
    };
    // SAFETY: a thread's id, and a live structure whose size its field says.
    if unsafe { GetGUIThreadInfo(tid, &raw mut info) } == 0 {
        return "unread".to_owned();
    }
    format!(
        "{} a move or a resize, its active window {}, the capture {}",
        if info.flags & GUI_INMOVESIZE != 0 {
            "in"
        } else {
            "not in"
        },
        described(info.hwndActive),
        described(info.hwndCapture)
    )
}

/// The cursor that the screen shows, by the system's name where it is one of its own, where the
/// pointer lies and the window under it: what a failure on the cursor tells.
fn cursor_shown() -> String {
    let mut info = CURSORINFO {
        cbSize: u32::try_from(size_of::<CURSORINFO>()).expect("a small structure"),
        ..Default::default()
    };
    // SAFETY: a live structure whose size its field says.
    if unsafe { GetCursorInfo(&raw mut info) } == 0 {
        return "unread".to_owned();
    }
    let names = [
        (IDC_ARROW, "the arrow"),
        (IDC_IBEAM, "the I-beam"),
        (IDC_WAIT, "the wait"),
        (IDC_APPSTARTING, "the start of a program"),
        (IDC_HAND, "the hand"),
        (IDC_SIZEWE, "the size west to east"),
        (IDC_SIZEALL, "the move"),
        (IDC_NO, "the no"),
    ];
    let name = names
        .iter()
        // SAFETY: the system's own cursors, shared.
        .find(|(id, _)| info.hCursor == unsafe { LoadCursorW(std::ptr::null_mut(), *id) })
        .map_or_else(
            || format!("{:?}", info.hCursor),
            |(_, name)| (*name).to_owned(),
        );
    let at = [info.ptScreenPos.x, info.ptScreenPos.y];
    format!(
        "{name}, flags {:#x}, at {at:?} over {}",
        info.flags,
        described(window_at(at))
    )
}

/// The example's window: the first visible window of the process `pid`, waited for 60 s at most.
fn window_of(pid: u32) -> HWND {
    struct Search {
        pid: u32,
        found: HWND,
    }
    unsafe extern "system" fn each(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY: the search given below, live during the enumeration.
        let search = unsafe { &mut *(search as *mut Search) };
        let mut pid = 0;
        // SAFETY: a window that the system enumerates, and a live id that the call writes.
        unsafe { GetWindowThreadProcessId(window, &raw mut pid) };
        // SAFETY: as above.
        if pid == search.pid && unsafe { IsWindowVisible(window) } != 0 {
            search.found = window;
            return 0;
        }
        1
    }
    let deadline = Instant::now() + SETTLE;
    loop {
        let mut search = Search {
            pid,
            found: std::ptr::null_mut(),
        };
        // SAFETY: the callback above, given the live search.
        unsafe { EnumWindows(Some(each), (&raw mut search) as LPARAM) };
        if !search.found.is_null() {
            return search.found;
        }
        assert!(
            Instant::now() < deadline,
            "the example shows no window within {SETTLE:?}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Moves the mouse to `point` of the primary screen, in pixels, as a person's hand would.
fn move_mouse(point: [i32; 2]) {
    // SAFETY: plain reads of the screen's size.
    let size = unsafe { [GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)] };
    // Absolute moves count the primary screen from 0 to 65535 on each side.
    let [dx, dy] = [0, 1].map(|side| point[side] * 65_535 / (size[side] - 1).max(1));
    send_mouse(dx, dy, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE);
}

/// Presses the mouse's left button where it lies, or releases it.
fn left_button(pressed: bool) {
    let flags = if pressed {
        MOUSEEVENTF_LEFTDOWN
    } else {
        MOUSEEVENTF_LEFTUP
    };
    send_mouse(0, 0, flags);
}

/// Presses the mouse's left button where it lies, then releases it.
fn click() {
    left_button(true);
    left_button(false);
}

/// Sends one input of the mouse, as its driver would.
fn send_mouse(dx: i32, dy: i32, flags: MOUSE_EVENT_FLAGS) {
    assert!(mouse_input(dx, dy, flags), "the mouse's input was not sent");
}

/// Sends one input of the mouse: whether Windows took it.
fn mouse_input(dx: i32, dy: i32, flags: MOUSE_EVENT_FLAGS) -> bool {
    send_input(INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    })
}

/// The scan codes of the keys labelled `S`, `A`, `C` and `V`, and of the left Ctrl, in the first set
/// that keyboards give: the physical keys, whatever the layout, which a US layout, the runner's,
/// types as their letters.
const SCAN_S: u16 = 0x1F;
const SCAN_A: u16 = 0x1E;
const SCAN_C: u16 = 0x2E;
const SCAN_V: u16 = 0x2F;
const SCAN_CTRL: u16 = 0x1D;
const SCAN_F11: u16 = 0x57;

/// Keys pressed by their scan codes, as a keyboard's driver gives them: each still down when this
/// drops goes up, however the test ends, so that none stays down for the tests after it, or for
/// the person at the machine.
#[derive(Default)]
struct Keys {
    down: Vec<u16>,
}

impl Keys {
    /// Presses the key with the scan code `scan`.
    fn press(&mut self, scan: u16) {
        assert!(scan_input(scan, 0), "the key {scan:#x} was not pressed");
        self.down.push(scan);
    }

    /// Releases the key with the scan code `scan`.
    fn release(&mut self, scan: u16) {
        assert!(
            scan_input(scan, KEYEVENTF_KEYUP),
            "the key {scan:#x} was not released"
        );
        self.down.retain(|&down| down != scan);
    }

    /// Presses the key and releases it.
    fn tap(&mut self, scan: u16) {
        self.press(scan);
        self.release(scan);
    }

    /// Taps each of `scans` in turn.
    fn type_in(&mut self, scans: &[u16]) {
        for &scan in scans {
            self.tap(scan);
        }
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        // Checked but while a panic unwinds, where a second panic would abort the run.
        for scan in self.down.drain(..).rev() {
            if !scan_input(scan, KEYEVENTF_KEYUP) && !std::thread::panicking() {
                panic!("the key {scan:#x} was not released: it stays down");
            }
        }
    }
}

/// Sends one input of the keyboard, the key `scan` pressed, or released with `KEYEVENTF_KEYUP`:
/// whether Windows took it. A scan code that begins by `0xE0` is an extended key's.
fn scan_input(scan: u16, flags: u32) -> bool {
    let extended = if scan >> 8 == 0xE0 {
        KEYEVENTF_EXTENDEDKEY
    } else {
        0
    };
    send_input(INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: scan & 0xFF,
                dwFlags: flags | KEYEVENTF_SCANCODE | extended,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    })
}

/// Presses and releases the key that Windows numbers `key`, which no keyboard need have.
fn key_input(key: u16) -> bool {
    [0, KEYEVENTF_KEYUP].into_iter().all(|flags| {
        send_input(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        })
    })
}

/// Sends one input: whether Windows took it.
fn send_input(input: INPUT) -> bool {
    let size = i32::try_from(size_of::<INPUT>()).expect("a small structure");
    // SAFETY: one live input, of its size.
    let sent = unsafe { SendInput(1, &raw const input, size) };
    sent == 1
}

/// The window's rectangle on the screen, its invisible borders of resizing included.
fn window_rect(window: HWND) -> RECT {
    let mut rect = RECT::default();
    // SAFETY: the live window, and a live rectangle that the call fills.
    unsafe { GetWindowRect(window, &raw mut rect) };
    rect
}

/// The window's rectangle on the screen as left, top, right and bottom, in pixels.
fn bounds(window: HWND) -> [i32; 4] {
    let rect = window_rect(window);
    [rect.left, rect.top, rect.right, rect.bottom]
}

/// The rectangle of the display that holds most of the window, as `bounds` gives it.
fn display_bounds(window: HWND) -> [i32; 4] {
    let mut monitor = MONITORINFO {
        cbSize: u32::try_from(size_of::<MONITORINFO>()).expect("a small structure"),
        ..Default::default()
    };
    // SAFETY: the live window's monitor, and a live structure whose size its field says.
    unsafe {
        GetMonitorInfoW(
            MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
            &raw mut monitor,
        )
    };
    let area = monitor.rcMonitor;
    [area.left, area.top, area.right, area.bottom]
}

/// The window's style.
fn style(window: HWND) -> u32 {
    // SAFETY: the live window's style.
    unsafe { GetWindowLongPtrW(window, GWL_STYLE) as u32 }
}

/// The width of the window's client area, in pixels.
fn client_width(window: HWND) -> i32 {
    let mut rect = RECT::default();
    // SAFETY: the live window, and a live rectangle that the call fills.
    unsafe { GetClientRect(window, &raw mut rect) };
    rect.right - rect.left
}

/// The window's title.
fn window_title(window: HWND) -> String {
    let mut title = [0_u16; 256];
    // SAFETY: the live window, and a live buffer of the length given.
    let length = unsafe { GetWindowTextW(window, title.as_mut_ptr(), 256) };
    String::from_utf16_lossy(&title[..usize::try_from(length).unwrap_or(0)])
}

/// Whether the cursor that the screen shows is the system's `name`.
fn cursor_is(name: PCWSTR) -> bool {
    let mut info = CURSORINFO {
        cbSize: u32::try_from(size_of::<CURSORINFO>()).expect("a small structure"),
        ..Default::default()
    };
    // SAFETY: a live structure whose size its field says; the system's cursor, shared.
    unsafe {
        GetCursorInfo(&raw mut info) != 0 && info.hCursor == LoadCursorW(std::ptr::null_mut(), name)
    }
}

/// Where the point `at` of `window`, in its logical pixels, lies on the screen, in pixels.
fn on_screen(window: HWND, at: [f64; 2]) -> [i32; 2] {
    // SAFETY: the example's live window.
    let scale = f64::from(unsafe { GetDpiForWindow(window) }.max(1)) / 96.0;
    let mut origin = POINT { x: 0, y: 0 };
    // SAFETY: the live window, and a live point that the call moves.
    unsafe { ClientToScreen(window, &raw mut origin) };
    [
        origin.x + (at[0] * scale).round() as i32,
        origin.y + (at[1] * scale).round() as i32,
    ]
}

/// Where the point `at` of the example's content, in its logical pixels, lies on the screen: below
/// the bar that uwui draws in the window.
fn in_content(window: HWND, at: [f64; 2]) -> [i32; 2] {
    on_screen(window, [at[0], at[1] + f64::from(BAR_HEIGHT)])
}

/// What the window answers Windows' hit test at the point `at` of the screen, waited for 10 s at
/// most; none where it did not answer.
fn hit_at(window: HWND, at: [i32; 2]) -> Option<u32> {
    let lparam = ((at[1] as u16 as u32) << 16 | at[0] as u16 as u32) as i32 as isize;
    let mut answer = 0;
    // SAFETY: the example's window, given a message without pointers, and an answer to fill.
    let sent = unsafe {
        SendMessageTimeoutW(
            window,
            WM_NCHITTEST,
            0,
            lparam,
            SMTO_ABORTIFHUNG,
            10_000,
            &raw mut answer,
        )
    };
    (sent != 0).then_some(answer as u32)
}

/// The middles on the screen of the buttons of uwui's bar, from its start to its end, as the hit
/// test finds them along the bar's middle: the runs of a button's code between the caption's.
fn bar_buttons(window: HWND) -> Vec<[i32; 2]> {
    let [left, y] = on_screen(window, [0.0, f64::from(BAR_HEIGHT) / 2.0]);
    let right = left + client_width(window);
    let mut buttons = Vec::new();
    let mut run: Option<i32> = None;
    for x in left..right {
        let button = matches!(
            hit_at(window, [x, y]),
            Some(HTMINBUTTON | HTMAXBUTTON | HTCLOSE)
        );
        match (button, run) {
            (true, None) => run = Some(x),
            (false, Some(start)) => {
                buttons.push([(start + x - 1) / 2, y]);
                run = None;
            }
            _ => {}
        }
    }
    if let Some(start) = run {
        buttons.push([(start + right - 1) / 2, y]);
    }
    buttons
}

/// The bar's buttons once the window's layout follows its size, waited for 2 s at most: as many,
/// and each as far from the client area's right side, as `from_right` says; a scan of the layout
/// before, as the window maximized or moved but not drawn yet, answers the buttons where they lay.
/// The last scan where they never settled, for the failure.
fn buttons_laid_out(window: HWND, from_right: &[i32]) -> Result<Vec<[i32; 2]>, Vec<[i32; 2]>> {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let buttons = bar_buttons(window);
        let right = client_bounds(window)[2];
        if buttons
            .iter()
            .map(|at| right - at[0])
            .eq(from_right.iter().copied())
        {
            return Ok(buttons);
        }
        if Instant::now() >= deadline {
            return Err(buttons);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The rectangle of the window's client area on the screen as left, top, right and bottom.
fn client_bounds(window: HWND) -> [i32; 4] {
    let mut rect = RECT::default();
    // SAFETY: the live window, and a live rectangle that the call fills.
    unsafe { GetClientRect(window, &raw mut rect) };
    let [left, top] = on_screen(window, [0.0, 0.0]);
    [left, top, left + rect.right, top + rect.bottom]
}

/// The work area of the display that holds most of the window, as `bounds` gives it.
fn work_area(window: HWND) -> [i32; 4] {
    let mut monitor = MONITORINFO {
        cbSize: u32::try_from(size_of::<MONITORINFO>()).expect("a small structure"),
        ..Default::default()
    };
    // SAFETY: the live window's monitor, and a live structure whose size its field says.
    unsafe {
        GetMonitorInfoW(
            MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
            &raw mut monitor,
        )
    };
    let area = monitor.rcWork;
    [area.left, area.top, area.right, area.bottom]
}

/// Whether Windows shows the window maximized.
fn zoomed(window: HWND) -> bool {
    // SAFETY: a plain read of the window's state.
    unsafe { IsZoomed(window) != 0 }
}

/// The flags of the thread of `window` as `GetGUIThreadInfo` tells them: its menu's modes among
/// them; none where they cannot be read.
fn thread_flags(window: HWND) -> Option<u32> {
    // SAFETY: a window; no process id asked.
    let tid = unsafe { GetWindowThreadProcessId(window, std::ptr::null_mut()) };
    let mut info = GUITHREADINFO {
        cbSize: u32::try_from(size_of::<GUITHREADINFO>()).expect("a small structure"),
        ..Default::default()
    };
    // SAFETY: a thread's id, and a live structure whose size its field says.
    (tid != 0 && unsafe { GetGUIThreadInfo(tid, &raw mut info) } != 0).then_some(info.flags)
}

/// Whether the thread of `window` runs a menu: the system menu that the layer shows with
/// `TrackPopupMenu` is a popup menu's, which Windows marks `GUI_POPUPMENUMODE`, not its own system
/// menu's mode.
fn in_menu(window: HWND) -> bool {
    thread_flags(window)
        .is_some_and(|flags| flags & (GUI_INMENUMODE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE) != 0)
}

/// What a watch at rest found.
enum Watched {
    /// Nothing ran.
    Still,
    /// Nothing ran but workers of Windows' thread pool that ended: the threads left.
    PoolReleased(Threads),
    /// Something ran: what, and what lay around.
    Woke(String),
    /// Workers of Windows' thread pool alone ran, each briefly, and the program drew nothing: which.
    PoolRan(String),
}

/// An example running, its output's lines as they come.
struct Example {
    child: Child,
    lines: mpsc::Receiver<String>,
    trace: PathBuf,
    /// Its standard error, in a file.
    log: PathBuf,
    commands: Option<ChildStdin>,
    /// Its crash directory, in the state directory of its own.
    crashes: PathBuf,
}

impl Example {
    /// Starts the example `name` with `arguments`, in a process group of its own, which Ctrl+Break
    /// reaches alone, its state and trace named after `run`.
    fn spawn(name: &str, run: &str, arguments: &[&str]) -> Self {
        // The test's own process counts in physical pixels, as the example's window does, so that
        // a display scaled above 100 % moves no point.
        // SAFETY: a constant context that Windows defines; a second call is refused, harmlessly.
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        let state = directory.join(format!("state-{run}"));
        let _ = std::fs::remove_dir_all(&state);
        std::fs::create_dir_all(&state).expect("the state's directory");
        let trace = directory.join(format!("{run}.trace.json"));
        let _ = std::fs::remove_file(&trace);
        let log = directory.join(format!("{run}.log"));
        let errors = std::fs::File::create(&log).expect("the file of its errors");
        let mut command = Command::new(example(name));
        command.args(arguments);
        if arguments.contains(&"--commands") {
            command.stdin(Stdio::piped());
        }
        let mut child = command
            .env("UWUI_TRACE", &trace)
            .env("LOCALAPPDATA", &state)
            .creation_flags(CREATE_NEW_PROCESS_GROUP)
            .stdout(Stdio::piped())
            .stderr(errors)
            .spawn()
            .expect("the example starts");
        let output = BufReader::new(child.stdout.take().expect("its output"));
        let (send, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        let commands = child.stdin.take();
        Self {
            child,
            lines,
            trace,
            log,
            commands,
            crashes: state.join("dev.uwui.Application").join("crashes"),
        }
    }

    /// Starts the application with `arguments` and waits for its first line.
    fn start(run: &str, arguments: &[&str]) -> Self {
        let example = Self::spawn("application", run, arguments);
        let started = example
            .lines
            .recv_timeout(SETTLE)
            .expect("the example writes its first line");
        assert_eq!(started, "started", "the example did not start");
        example
    }

    fn pid(&self) -> u32 {
        self.child.id()
    }

    fn read_trace(&self) -> String {
        std::fs::read_to_string(&self.trace).unwrap_or_default()
    }

    fn frames(&self) -> usize {
        traced(&self.read_trace(), "frame")
    }

    fn read_log(&self) -> String {
        String::from_utf8_lossy(&std::fs::read(&self.log).unwrap_or_default()).into_owned()
    }

    /// The frames of the window of the target numbered `target`, the first's 0; of every window
    /// for none.
    fn frames_of(&self, target: Option<u32>) -> usize {
        let Some(target) = target else {
            return self.frames();
        };
        let of = format!("\"target\":{target}}}");
        self.read_trace()
            .lines()
            .filter(|line| {
                line.starts_with("{\"name\":\"frame\",")
                    && line.contains("\"ph\":\"X\"")
                    && line.contains(&of)
            })
            .count()
    }

    /// Waits until it stays still for a second, for at most `SETTLE`: its threads as they are then.
    fn settled(&self) -> Result<Threads, String> {
        let deadline = Instant::now() + SETTLE;
        let mut before = threads(self.pid());
        loop {
            std::thread::sleep(STILL);
            let after = threads(self.pid());
            if after == before {
                return Ok(before);
            }
            if Instant::now() >= deadline {
                let woke: Vec<String> = after
                    .iter()
                    .filter(|(tid, cycles)| before.get(tid) != Some(cycles))
                    .map(|(tid, _)| format!("{tid} {:?}", thread_name(*tid)))
                    .collect();
                return Err(format!(
                    "never still for {STILL:?} within {SETTLE:?}, the last woken: {woke:?}"
                ));
            }
            before = after;
        }
    }

    /// Waits until it settles, then watches it for `REST`: what woke, if anything did.
    ///
    /// A watch where nothing ran but workers of Windows' thread pool that ended, released after
    /// their idle time by the pool itself, is made again, [`POOL_RELEASES`] times at most: a whole
    /// watch where nothing at all runs is still asked.
    fn at_rest(&self) -> Result<(), String> {
        let mut before = self.settled()?;
        println!("at rest: {} threads watched", before.len());
        for watch in 0..=POOL_RELEASES {
            match self.watched(&before) {
                Watched::Still => return Ok(()),
                Watched::PoolReleased(after) if watch < POOL_RELEASES => {
                    println!(
                        "at rest: Windows' pool released {} idle workers, watched again",
                        before.len() - after.len()
                    );
                    before = after;
                }
                Watched::PoolReleased(after) => {
                    let ended: Vec<&u32> = before
                        .keys()
                        .filter(|tid| !after.contains_key(tid))
                        .collect();
                    return Err(format!(
                        "Windows' pool released workers within each of {} watches, the last {ended:?}",
                        POOL_RELEASES + 1
                    ));
                }
                Watched::Woke(error) | Watched::PoolRan(error) => return Err(error),
            }
        }
        unreachable!("the last watch returns")
    }

    /// Waits until it settles, then watches it for `REST`: what of the program's own woke, if anything
    /// did. Workers of Windows' thread pool may run briefly: once a client of UI Automation read the
    /// window, COM keeps its house there, at times of its own.
    fn at_rest_once_read(&self) -> Result<(), String> {
        let before = self.settled()?;
        match self.watched(&before) {
            Watched::Still | Watched::PoolReleased(_) => Ok(()),
            Watched::PoolRan(which) => {
                println!("at rest once read, but for Windows' pool: {which}");
                Ok(())
            }
            Watched::Woke(error) => Err(error),
        }
    }

    /// Watches it for `REST` from `before`, its threads as they were: what woke, if anything did.
    fn watched(&self, before: &Threads) -> Watched {
        // Read before the watch, so that a thread that ends during it is named.
        let modules_before = modules(self.pid());
        let names: BTreeMap<u32, String> = before
            .keys()
            .map(|&tid| (tid, thread_described(tid, &modules_before)))
            .collect();
        let pool: Vec<u32> = before
            .keys()
            .copied()
            .filter(|&tid| pool_worker(tid))
            .collect();
        let foreground_before = foreground();
        let traced_before = self.read_trace().lines().count();
        std::thread::sleep(REST);
        let after = threads(self.pid());
        if after == *before {
            return Watched::Still;
        }
        // Only ended, each a worker of the pool, every other thread still.
        let pool_released = after
            .iter()
            .all(|(tid, cycles)| before.get(tid) == Some(cycles))
            && before
                .keys()
                .filter(|tid| !after.contains_key(tid))
                .all(|tid| pool.contains(tid));
        if pool_released {
            return Watched::PoolReleased(after);
        }
        // The modules loaded and unloaded meanwhile, the foreground before and after: what came
        // from outside the program.
        let modules_after = modules(self.pid());
        let names_of = |modules: &Modules| modules.values().map(|(_, name)| name.clone()).collect();
        let [was, is]: [std::collections::BTreeSet<String>; 2] =
            [&modules_before, &modules_after].map(names_of);
        let loaded: Vec<&String> = is.difference(&was).collect();
        let unloaded: Vec<&String> = was.difference(&is).collect();
        let foreground_after = foreground();
        // What the host traced meanwhile, frames and inputs, each by its name and arguments: what
        // woke it, where it drew.
        let traced: Vec<String> = self
            .read_trace()
            .lines()
            .skip(traced_before)
            .take(12)
            .map(|line| {
                let field = |key: &str, end: char| {
                    line.split_once(key)
                        .and_then(|(_, rest)| rest.split(end).next())
                        .unwrap_or("")
                        .to_owned()
                };
                format!(
                    "{} {{{}}}",
                    field("\"name\":\"", '"'),
                    field("\"args\":{", '}')
                )
            })
            .collect();
        let woke: Vec<String> = after
            .iter()
            .filter(|(tid, cycles)| before.get(tid) != Some(cycles))
            .map(|(tid, cycles)| {
                let was = before.get(tid).copied().unwrap_or_default();
                let name = names.get(tid).map_or_else(
                    || format!("new {}", thread_described(*tid, &modules_after)),
                    Clone::clone,
                );
                format!("{name}: {} cycles", cycles.saturating_sub(was))
            })
            .collect();
        let gone: Vec<&String> = before
            .keys()
            .filter(|tid| !after.contains_key(tid))
            .map(|tid| &names[tid])
            .collect();
        let told = format!(
            "it woke in {REST:?}: {woke:?}, threads ended {gone:?}, traced meanwhile {traced:?}, \
             modules loaded {loaded:?} and unloaded {unloaded:?}, the foreground \
             {foreground_before} then {foreground_after}"
        );
        let pool_alone = after
            .iter()
            .filter(|(tid, cycles)| before.get(tid) != Some(cycles))
            .all(|(tid, cycles)| {
                let was = before.get(tid).copied().unwrap_or_default();
                (pool.contains(tid) || pool_worker(*tid)) && cycles.saturating_sub(was) < POOL_WAKE
            })
            && before
                .keys()
                .filter(|tid| !after.contains_key(tid))
                .all(|tid| pool.contains(tid));
        if pool_alone && traced.is_empty() {
            Watched::PoolRan(told)
        } else {
            Watched::Woke(told)
        }
    }

    /// Waits until its trace holds more frames than `before`, for at most 10 s: how long it took.
    fn drawn_after(&self, before: usize, what: &str) -> Duration {
        self.drawn_after_of(None, before, what)
    }

    /// [`Self::drawn_after`], of the window of `target`.
    fn drawn_after_of(&self, target: Option<u32>, before: usize, what: &str) -> Duration {
        let start = Instant::now();
        while self.frames_of(target) <= before {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "{what} drew no frame"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        start.elapsed()
    }

    /// Gives it `command` on its input, then waits for the line that it writes as it takes it.
    fn command(&mut self, command: &str, taken: &str) {
        assert_eq!(
            self.asked(command),
            taken,
            "the example did not take {command:?}"
        );
    }

    /// Gives it `command` on its input, without waiting for its answer.
    fn tell(&mut self, command: &str) {
        let input = self.commands.as_mut().expect("its commands");
        writeln!(input, "{command}").expect("the command is sent");
    }

    /// Gives it `command` on its input: the line that it writes as it takes it.
    fn asked(&mut self, command: &str) -> String {
        let input = self.commands.as_mut().expect("started with its commands");
        writeln!(input, "{command}").expect("the command is written");
        input.flush().expect("the command is sent");
        self.lines
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("the example did not take {command:?}"))
    }

    /// Where the element at `path` lies in its window's client area, in pixels, and whether it
    /// takes input.
    #[cfg(feature = "agents")]
    fn place(&mut self, path: &str) -> Option<([f64; 2], bool)> {
        common::agents::placed(&self.asked(&format!("where {path}")))
    }

    /// Waits for it to end, for at most 10 s: whether it ended with success, and its last lines.
    fn ended(self) -> (bool, Vec<String>) {
        let (code, rest) = self.ended_with();
        (code == Some(0), rest)
    }

    /// Waits for it to end, for at most 10 s: its exit code, and its last lines.
    fn ended_with(mut self) -> (Option<i32>, Vec<String>) {
        let deadline = Instant::now() + Duration::from_secs(10);
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("the example's status") {
                break status;
            }
            assert!(Instant::now() < deadline, "the example did not end");
            std::thread::sleep(Duration::from_millis(50));
        };
        // Its output ended with it: the thread sends what is left, then stops.
        let rest = self.lines.iter().collect();
        (status.code(), rest)
    }

    /// Waits until it draws no frame for a second, for at most 10 s: whether it did.
    fn stopped_drawing(&self) -> bool {
        self.stopped_drawing_of(None)
    }

    /// [`Self::stopped_drawing`], of the window of `target`.
    fn stopped_drawing_of(&self, target: Option<u32>) -> bool {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let before = self.frames_of(target);
            std::thread::sleep(STILL);
            if self.frames_of(target) == before {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
        }
    }

    /// Waits for a line that ends with `end`, for at most 10 s, skipping the others; fails with
    /// `failure` if none comes.
    fn told_within_ten_seconds(&self, end: &str, failure: &str) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let told = self
                .lines
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap_or_else(|_| panic!("{failure} within 10 s"));
            if told.ends_with(end) {
                return;
            }
        }
    }

    /// Posts its window `message`, with parameters that hold no pointer.
    fn post(&self, message: u32, wparam: usize, lparam: isize) {
        let window = window_of(self.pid());
        // SAFETY: the example's window, given a message without pointers.
        let posted = unsafe { PostMessageW(window, message, wparam, lparam) };
        assert_ne!(posted, 0, "the message {message:#x} was not posted");
    }

    /// Sends its window `message`, with parameters that hold no pointer, as Windows sends the
    /// session's: its answer, none where the window did not answer within 10 s, as when its process
    /// ended while it handled the message.
    fn send(&self, message: u32, wparam: usize, lparam: isize) -> Option<isize> {
        let window = window_of(self.pid());
        let mut answer = 0;
        // SAFETY: the example's window, given a message without pointers, and an answer to fill.
        let sent = unsafe {
            SendMessageTimeoutW(
                window,
                message,
                wparam,
                lparam,
                SMTO_ABORTIFHUNG,
                10_000,
                &raw mut answer,
            )
        };
        (sent != 0).then_some(answer as isize)
    }

    /// How many frames it draws in `span`, once `settle` passed.
    fn frames_in(&self, settle: Duration, span: Duration) -> usize {
        self.frames_in_of(None, settle, span)
    }

    /// [`Self::frames_in`], of the window of `target`.
    fn frames_in_of(&self, target: Option<u32>, settle: Duration, span: Duration) -> usize {
        std::thread::sleep(settle);
        let before = self.frames_of(target);
        std::thread::sleep(span);
        self.frames_of(target) - before
    }

    /// Asks its window to close, as its close button does.
    fn close(&self) {
        let window = window_of(self.pid());
        // SAFETY: the example's window, given a message without pointers.
        let posted = unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
        assert_ne!(posted, 0, "WM_CLOSE was not posted");
    }
}

impl Drop for Example {
    /// Ends the example if the test fails before it does; a test that passed fails if Direct3D's debug
    /// layer or DXGI's, where they are installed, found something wrong in the run.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let log = self.read_log();
        eprint!("{log}");
        if std::thread::panicking() {
            return;
        }
        let said: Vec<&str> = log
            .lines()
            .filter(|line| line.contains("debug layer says"))
            .collect();
        assert!(said.is_empty(), "{}", said.join("\n"));
    }
}

/// Where Direct3D's debug layer is installed, it checks the example: a layer that nobody hears would
/// pass for one that has nothing to say.
#[test]
fn the_debug_layer_checks_the_application_where_it_is_installed() {
    let system = PathBuf::from(std::env::var_os("SystemRoot").expect("Windows' folder"));
    if !cfg!(debug_assertions) || !system.join("System32/d3d12SDKLayers.dll").exists() {
        println!("debug layer: not run, not installed, or the example built without it");
        return;
    }
    let example = Example::start("debug-layer", &[]);
    // Its device is open once its window is.
    window_of(example.pid());
    let log = example.read_log();
    assert!(
        log.contains("debug layer checks every call"),
        "no debug layer checks the example: {log}"
    );
    println!("debug layer: it checks every call");
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

#[test]
fn the_application_rests_wakes_for_the_mouse_and_closes_when_asked() {
    let example = Example::start("rest-application", &[]);
    let window = window_of(example.pid());
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest after its start: {error}");
    }
    assert!(example.frames() > 0, "the example's trace holds no frame");

    assert_eq!(
        window_title(window),
        "uwui application",
        "the window's title"
    );

    let before = example.frames();
    move_mouse(in_content(window, ADD));
    let hovered = example.drawn_after(before, "the mouse on the button");
    assert!(
        within_two_seconds(|| cursor_is(IDC_ARROW)),
        "the cursor over the button is not the arrow: {}",
        cursor_shown()
    );
    println!("hover: drawn in {} ms", hovered.as_millis());
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest after the mouse hovered its button: {error}");
    }
    assert!(
        traced(&example.read_trace(), "input to present") > 0,
        "the hover's frames are in no input to present of the trace"
    );
    move_mouse(in_content(window, FIELD));
    assert!(
        within_two_seconds(|| cursor_is(IDC_IBEAM)),
        "the cursor over the field is not the I-beam: {}",
        cursor_shown()
    );
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest with the mouse over its field: {error}");
    }

    example.close();
    assert_eq!(
        example.ended(),
        (
            true,
            ["closing asked", "stopped", "dropped"]
                .map(str::to_owned)
                .to_vec()
        ),
        "the example was not asked to close, then stopped, with success"
    );
}

/// How long the window may take to hold the foreground after a click on it.
const FOREGROUND: Duration = Duration::from_secs(10);

#[test]
fn a_name_typed_into_the_field_is_the_row_that_add_makes() {
    let example = Example::start("typed", &[]);
    let window = window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }

    // The click on the field gives the window the foreground and the field the focus; the keys go
    // to the foreground window, so they are sent once it holds it. The click on *Add* moves the
    // focus away, which commits the field.
    let mut keys = Keys::default();
    move_mouse(in_content(window, FIELD));
    click();
    // SAFETY: a plain read of the system's foreground window.
    let foreground = within(FOREGROUND, || unsafe { GetForegroundWindow() } == window);
    assert!(
        foreground,
        "the example's window does not hold the foreground {FOREGROUND:?} after the click on its \
         field: the keys would reach another window"
    );
    keys.tap(SCAN_S);
    keys.tap(SCAN_A);
    move_mouse(in_content(window, ADD));
    click();
    let added = example
        .lines
        .recv_timeout(Duration::from_secs(10))
        .expect("Add made no row within 10 s");
    assert_eq!(added, "added sa", "the field did not take the keys typed");
    println!("keys: typed");

    example.close();
    assert_eq!(
        example.ended(),
        (
            true,
            ["closing asked", "stopped", "dropped"]
                .map(str::to_owned)
                .to_vec()
        ),
        "the example was not asked to close, then stopped, with success"
    );
}

/// Microsoft's Japanese input method given to the session's programs, the one before given back
/// when this drops: it stays among those that the person may choose.
struct Japanese {
    profiles: ITfInputProcessorProfileMgr,
    before: TF_INPUTPROCESSORPROFILE,
}

impl Japanese {
    /// Its language, and what names it among Windows' text services.
    const LANGUAGE: u16 = 0x0411;
    const SERVICE: GUID = GUID::from_u128(0x03B5835F_F03C_411B_9CE2_AA23E1171E36);
    const PROFILE: GUID = GUID::from_u128(0xA76C93D9_5523_4E90_AAFA_4DB112F9AC76);
    /// Windows' key that turns an input method on, whatever its state.
    const ON: u16 = 0x16;

    fn given() -> Self {
        // SAFETY: COM started on the test's thread, which keeps it until it ends; every pointer is
        // to a value that outlives its call.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .expect("COM starts");
            let profiles: ITfInputProcessorProfileMgr =
                CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)
                    .expect("Windows' input profiles");
            let mut before = TF_INPUTPROCESSORPROFILE::default();
            profiles
                .GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &raw mut before)
                .expect("the session's input method");
            let given = Self { profiles, before };
            given.give();
            given
        }
    }

    /// Gives it to the programs that run: the first time on a machine, one that starts just after
    /// may keep the method before. Windows refuses at times, just after the session's languages
    /// changed.
    fn give(&self) {
        let mut given = Ok(());
        within(Duration::from_secs(5), || {
            // SAFETY: as in `given`.
            given = unsafe {
                self.profiles.ActivateProfile(
                    TF_PROFILETYPE_INPUTPROCESSOR,
                    Self::LANGUAGE,
                    &Self::SERVICE,
                    &Self::PROFILE,
                    HKL::default(),
                    TF_IPPMF_FORSESSION
                        | TF_IPPMF_ENABLEPROFILE
                        | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
                )
            };
            given.is_ok()
        });
        given.expect("the machine has Microsoft's Japanese input method");
    }
}

impl Drop for Japanese {
    fn drop(&mut self) {
        let before = &self.before;
        // SAFETY: as in `given`.
        let back = unsafe {
            self.profiles.ActivateProfile(
                before.dwProfileType,
                before.langid,
                &before.clsid,
                &before.guidProfile,
                before.hkl,
                TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
            )
        };
        if let Err(error) = back {
            println!("the input method before was not given back: {error}");
        }
    }
}

#[test]
fn microsofts_japanese_method_writes_in_the_fields() {
    if std::env::var_os("UWUI_TEST_SETS_INPUT_METHOD").is_none_or(|value| value != "1") {
        println!("input method: not changed, UWUI_TEST_SETS_INPUT_METHOD is not set");
        return;
    }
    const NAME: &str = "main/window/bar/name";
    const SECRET: &str = "main/window/fields/secret";
    const NOTES: &str = "main/window/fields/notes";
    const SPACE: u16 = 0x39;
    const ENTER: u16 = 0x1C;
    const BACKSPACE: u16 = 0x0E;
    /// The keys labelled K and A, which compose one syllable.
    const KA: [u16; 2] = [0x25, SCAN_A];
    /// N, I, H, O, N, G and O.
    const NIHONGO: [u16; 7] = [0x31, 0x17, 0x23, 0x18, 0x31, 0x22, 0x18];

    let japanese = Japanese::given();
    let mut example = Example::start("method", &["--commands"]);
    let window = window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    move_mouse(in_content(window, FIELD));
    click();
    // SAFETY: a plain read of the system's foreground window.
    let front = within(FOREGROUND, || unsafe { GetForegroundWindow() } == window);
    assert!(front, "the example's window does not hold the foreground");
    let mut keys = Keys::default();
    let holds = |example: &mut Example, field: &str, text: &str| {
        let wanted = format!("holds {text}");
        let mut last = String::new();
        let held = within(Duration::from_secs(10), || {
            last = example.asked(&format!("holds {field}"));
            last == wanted
        });
        assert!(held, "{field}: {last:?}, not {wanted:?}");
    };
    example.command("fields", "showing the fields");
    // The method starts with its Latin letters, turned on by the key that does no more; loaded for
    // the first time, it lets the keys pass until it is there.
    let mut last = String::new();
    let writes = (0..5).any(|_| {
        assert!(key_input(Japanese::ON), "the key is sent");
        keys.type_in(&KA);
        let written = within(Duration::from_secs(2), || {
            last = example.asked(&format!("holds {NAME}"));
            last == "holds か"
        });
        if !written {
            // One letter or two were written, composed or not.
            keys.tap(BACKSPACE);
            keys.tap(BACKSPACE);
            japanese.give();
        }
        written
    });
    assert!(writes, "the method composes nothing in {NAME}: {last:?}");

    // Windows' text services hear a moment after they start that the keyboard is this program's; a
    // key pressed in another field before then, faster than a person, passes them by.
    std::thread::sleep(Duration::from_secs(1));
    // Another field: what was composed stays in the first.
    example.command(&format!("focus {NOTES}"), "focusing");
    keys.type_in(&NIHONGO);
    holds(&mut example, NOTES, "にほんご");
    holds(&mut example, NAME, "か");
    // The next conversion at each press: the method offers first what it saw chosen before.
    let mut last = String::new();
    let converts = (0..5).any(|_| {
        keys.tap(SPACE);
        within(Duration::from_secs(2), || {
            last = example.asked(&format!("holds {NOTES}"));
            last == "holds 日本語"
        })
    });
    assert!(converts, "the method converts nothing in {NOTES}: {last:?}");
    keys.tap(ENTER);
    keys.type_in(&KA);
    holds(&mut example, NOTES, "日本語か");

    // A secret takes the keys as they are, and the method is back after it.
    example.command(&format!("focus {SECRET}"), "focusing");
    keys.type_in(&KA);
    holds(&mut example, SECRET, "ka");
    example.command(&format!("focus {NOTES}"), "focusing");
    keys.type_in(&KA);
    holds(&mut example, NOTES, "日本語かか");
    println!("input method: typed");

    example.close();
    let (success, _) = example.ended();
    assert!(success, "it ends while a method composes");
}

/// Windows' clipboard, held open by this thread as another program holds it, until it drops.
struct Clipboard;

impl Clipboard {
    /// Opens it for `owner`, null for none, which another program may delay for a while.
    fn open(owner: HWND) -> Self {
        assert!(
            // SAFETY: a window of this thread, or null.
            within_two_seconds(|| unsafe { OpenClipboard(owner) } != 0),
            "the clipboard stays held by another program"
        );
        Self
    }

    /// Its text, if it holds one, its lines as they are.
    fn text(&self) -> Option<String> {
        // SAFETY: the clipboard open; its memory lives until it closes, read within its size.
        unsafe {
            let memory = GetClipboardData(u32::from(CF_UNICODETEXT));
            if memory.is_null() {
                return None;
            }
            let units = GlobalLock(memory).cast::<u16>();
            let units = std::slice::from_raw_parts(units, GlobalSize(memory) / 2);
            let end = units.iter().position(|&unit| unit == 0);
            let text = String::from_utf16(&units[..end.expect("a null ends it")]);
            GlobalUnlock(memory);
            Some(text.expect("a text in UTF-16"))
        }
    }

    /// Gives it `text`, in place of what it held where it was emptied before.
    fn give(&self, text: &str) {
        let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
        // SAFETY: the clipboard open; memory of the units' size, which the clipboard then owns.
        unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2);
            GlobalLock(memory)
                .cast::<u16>()
                .copy_from_nonoverlapping(units.as_ptr(), units.len());
            GlobalUnlock(memory);
            let given = SetClipboardData(u32::from(CF_UNICODETEXT), memory);
            assert!(!given.is_null(), "the clipboard refused the test's text");
        }
    }

    fn empty(&self) {
        // SAFETY: the clipboard open.
        assert_ne!(unsafe { EmptyClipboard() }, 0, "the clipboard not emptied");
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        // SAFETY: this thread opened it.
        unsafe { CloseClipboard() };
    }
}

/// Puts `text` on the clipboard as another program does.
fn put_on_clipboard(text: &str) {
    let clipboard = Clipboard::open(std::ptr::null_mut());
    clipboard.empty();
    clipboard.give(text);
}

/// Waits until the clipboard holds `text`, given by the example `after` something.
fn clipboard_holds(text: &str, after: &str) {
    let mut held = None;
    let holds = within_two_seconds(|| {
        held = Clipboard::open(std::ptr::null_mut()).text();
        held.as_deref() == Some(text)
    });
    let shown = held.map(|held| held.chars().take(60).collect::<String>());
    assert!(holds, "after {after}, the clipboard holds {shown:?}");
}

/// Promises a text without giving it, from a window of a thread of its own that sleeps for `late`
/// before it answers Windows, which then asks for it: the thread, which ends once it gave it.
fn promise_a_late_text(late: Duration) -> std::thread::JoinHandle<()> {
    unsafe extern "system" fn procedure(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message == WM_RENDERFORMAT {
            // The program that asks holds the clipboard open: the owner gives without opening it.
            std::mem::ManuallyDrop::new(Clipboard).give("late");
            // SAFETY: a call of the window's own thread, which ends its loop.
            unsafe { PostQuitMessage(0) };
            return 0;
        }
        // SAFETY: Windows' own handling of a message of the live window.
        unsafe { DefWindowProcW(window, message, wparam, lparam) }
    }
    let (send, promised) = mpsc::channel();
    let thread = std::thread::spawn(move || {
        let class: Vec<u16> = "uwui test promise\0".encode_utf16().collect();
        let description = WNDCLASSEXW {
            cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).expect("a small structure"),
            lpfnWndProc: Some(procedure),
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        // SAFETY: a live description whose class name lives during the call; then the class
        // registered, a window of messages alone, no menu.
        let window = unsafe {
            RegisterClassExW(&raw const description);
            CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!window.is_null(), "the promise's window did not open");
        let clipboard = Clipboard::open(window);
        clipboard.empty();
        // SAFETY: the clipboard open by the window's thread: no data promises it for later.
        unsafe { SetClipboardData(u32::from(CF_UNICODETEXT), std::ptr::null_mut()) };
        drop(clipboard);
        send.send(()).expect("the test waits for the promise");
        std::thread::sleep(late);
        let mut message = MSG::default();
        // SAFETY: a live message, which the calls fill, then read, of this thread's queue.
        while unsafe { GetMessageW(&raw mut message, std::ptr::null_mut(), 0, 0) } > 0 {
            // SAFETY: the message just taken.
            unsafe { DispatchMessageW(&raw const message) };
        }
    });
    promised.recv().expect("the promise's thread");
    thread
}

#[test]
fn a_text_is_copied_and_pasted_with_another_program() {
    let mut example = Example::start("clipboard", &["--commands"]);
    let window = window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }

    // Read from another program, its lines as Windows' programs end them.
    put_on_clipboard("d'un autre\r\nprogramme \u{1f98e}");
    assert_eq!(
        example.asked("paste"),
        "pasted 25 d'un autre\\nprogramme \u{1f98e}"
    );
    // Given to another.
    example.command("copy café", "copying");
    clipboard_holds("café", "a copy");
    assert_eq!(example.asked("paste"), "pasted 5 café");
    example.command("copy lines 3", "copying");
    clipboard_holds("0\r\n1\r\n2\r\n", "a copy of lines");
    // Two in a row: the last.
    example.command("copy first", "copying");
    example.command("copy second", "copying");
    clipboard_holds("second", "two copies");

    // Over a megabyte each way.
    example.command("copy lines 200000", "copying");
    let lines: String = (0..200_000).map(|at| format!("{at}\r\n")).collect();
    clipboard_holds(&lines, "a copy of 200,000 lines");
    let pasted = example.asked("paste");
    let bytes = lines.len() - 200_000;
    assert!(
        pasted.starts_with(&format!("pasted {bytes} 0\\n1\\n")),
        "{pasted}"
    );

    // By the keys, in the field.
    let mut keys = Keys::default();
    move_mouse(in_content(window, FIELD));
    click();
    // SAFETY: a plain read of the system's foreground window.
    let foreground = within(FOREGROUND, || unsafe { GetForegroundWindow() } == window);
    assert!(foreground, "the example's window has not the foreground");
    keys.tap(SCAN_S);
    keys.tap(SCAN_A);
    keys.press(SCAN_CTRL);
    keys.tap(SCAN_A);
    keys.tap(SCAN_C);
    keys.release(SCAN_CTRL);
    clipboard_holds("sa", "the field's copy");
    put_on_clipboard("pasted\r\nin");
    keys.press(SCAN_CTRL);
    keys.tap(SCAN_V);
    keys.release(SCAN_CTRL);
    std::thread::sleep(Duration::from_millis(500));
    move_mouse(in_content(window, ADD));
    click();
    let added = example.lines.recv_timeout(Duration::from_secs(10));
    assert_eq!(added.as_deref(), Ok("added pasted in"), "the field's paste");

    // Held open by the test: the copy waits, and the paste asked after it reads it.
    let held = Clipboard::open(std::ptr::null_mut());
    example.command("copy held back", "copying");
    std::thread::sleep(Duration::from_millis(200));
    let asked = Instant::now();
    example.tell("paste");
    assert!(
        example
            .lines
            .recv_timeout(Duration::from_millis(200))
            .is_err(),
        "the paste was answered while the clipboard was held"
    );
    drop(held);
    let pasted = example.lines.recv_timeout(Duration::from_secs(5));
    assert_eq!(pasted.as_deref(), Ok("pasted 9 held back"));
    println!("held: pasted after {} ms", asked.elapsed().as_millis());

    // Read while a program that names no window holds it, emptied, before it puts its text.
    let held = Clipboard::open(std::ptr::null_mut());
    held.empty();
    example.tell("paste");
    std::thread::sleep(Duration::from_millis(200));
    held.give("taken in time");
    drop(held);
    let pasted = example.lines.recv_timeout(Duration::from_secs(5));
    assert_eq!(pasted.as_deref(), Ok("pasted 13 taken in time"));
    // As many reads at once as are taken: each is answered.
    for _ in 0..16 {
        example.tell("paste");
    }
    for at in 0..16 {
        let pasted = example.lines.recv_timeout(Duration::from_secs(10));
        assert_eq!(
            pasted.as_deref(),
            Ok("pasted 13 taken in time"),
            "read {at}"
        );
    }

    // Promised by a program that is late: the example goes on meanwhile.
    let promise = promise_a_late_text(Duration::from_millis(1500));
    let asked = Instant::now();
    example.tell("paste");
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        example
            .asked("where main/window/bar/add")
            .starts_with("at "),
        "the example does not answer while it waits for a text"
    );
    assert!(asked.elapsed() < Duration::from_millis(1400), "it hung");
    let pasted = example.lines.recv_timeout(Duration::from_secs(10));
    assert_eq!(pasted.as_deref(), Ok("pasted 4 late"));
    promise.join().expect("the promise kept");

    // Nothing to paste.
    Clipboard::open(std::ptr::null_mut()).empty();
    assert_eq!(example.asked("paste"), "pasted nothing");
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest after its copies: {error}");
    }

    example.command("quit with last words", "copying and closing");
    let (success, rest) = example.ended();
    assert!(success, "the run did not end with success");
    assert_eq!(rest, ["stopped", "dropped"]);
    clipboard_holds("last words", "the example's end");
    println!("clipboard: copied and pasted");
}

/// An agent attaches to the example once the person clicked its button *Agents* and answered the
/// prompt, drives it, and is let go by the person's click on the mark
/// (`docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`).
#[cfg(feature = "agents")]
#[test]
fn an_agent_attaches_as_the_person_allows_it() {
    use common::agents::{self, ACT, ALLOW_ONCE, DETACH, LISTEN};

    let mut example = Example::start("agents", &["--commands"]);
    let window = window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    // The window's image fills its client area, both in pixels of the screen.
    let click_at = |at: [f64; 2]| {
        let mut origin = POINT { x: 0, y: 0 };
        // SAFETY: the example's live window, and a live point that the call moves.
        unsafe { ClientToScreen(window, &raw mut origin) };
        move_mouse([origin.x + at[0] as i32, origin.y + at[1] as i32]);
        std::thread::sleep(Duration::from_millis(100));
        click();
    };

    click_at(agents::enabled("the button Agents", || {
        example.place(LISTEN)
    }));
    let told = example.lines.recv_timeout(Duration::from_secs(10));
    assert_eq!(told.as_deref(), Ok("listening for agents"));
    let attaching = agents::attaching(example.pid());
    click_at(agents::enabled("the prompt's choice", || {
        example.place(ACT)
    }));
    let allow = agents::enabled("the prompt", || example.place(ALLOW_ONCE));
    assert!(
        !attaching.is_finished(),
        "let in before the person answered"
    );
    click_at(allow);
    let (client, grant) = attaching
        .join()
        .expect("joined")
        .expect("let in by the person");
    assert!(grant.is_none(), "this time alone");
    assert_eq!(example.place(ALLOW_ONCE), None, "the prompt is answered");

    agents::drives(&client, &example.lines);
    click_at(agents::enabled("the mark", || example.place(DETACH)));
    agents::detached(&client);
    assert!(
        within_two_seconds(|| example.place(DETACH).is_none()),
        "the mark stayed"
    );
    println!("agents: allowed, attached, detached");

    example.close();
    assert_eq!(
        example.ended(),
        (
            true,
            ["closing asked", "stopped", "dropped"]
                .map(str::to_owned)
                .to_vec()
        ),
        "the example was not asked to close, then stopped, with success"
    );
}

#[test]
fn f11_fills_the_display_then_brings_the_window_back_at_its_place_and_size() {
    let example = Example::start("filled", &[]);
    let window = window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    let before = bounds(window);

    // F11 goes to the foreground window; the field that the click focuses takes no function key.
    let mut keys = Keys::default();
    move_mouse(in_content(window, FIELD));
    click();
    // SAFETY: a plain read of the system's foreground window.
    let foreground = within(FOREGROUND, || unsafe { GetForegroundWindow() } == window);
    assert!(
        foreground,
        "the example's window does not hold the foreground {FOREGROUND:?} after the click on its \
         field: F11 would reach another window"
    );
    keys.tap(SCAN_F11);
    example.told_within_ten_seconds(" filling the display", "F11 did not fill the display");
    assert!(
        within_two_seconds(
            || bounds(window) == display_bounds(window) && style(window) & WS_CAPTION == 0
        ),
        "the window filling its display does not cover it without a frame: {:?} on {:?}, its \
         style {:#x}",
        bounds(window),
        display_bounds(window),
        style(window)
    );

    keys.tap(SCAN_F11);
    // The example writes the window's state at its next turn, which may come after Windows moved
    // the window: the line is waited for before the close that would end the run first.
    example.told_within_ten_seconds(" windowed", "F11 again did not bring the window back");
    assert!(
        within_two_seconds(|| bounds(window) == before && style(window) & WS_CAPTION != 0),
        "the window does not come back framed at its place and size {before:?}: {:?}, its style \
         {:#x}",
        bounds(window),
        style(window)
    );
    println!("fullscreen: left");

    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

#[test]
fn the_program_maximizes_minimizes_and_fills_the_display_with_its_window() {
    let mut example = Example::start("asked", &["--commands"]);
    let window = window_of(example.pid());
    let opened = bounds(window);
    let is = |what: &str, wanted: &dyn Fn() -> bool| {
        assert!(within_two_seconds(wanted), "{what}: {:?}", bounds(window));
        // Then stays so.
        std::thread::sleep(Duration::from_millis(500));
        assert!(wanted(), "{what}, then not: {:?}", bounds(window));
    };
    // SAFETY: the example's live window.
    let minimized = || unsafe { IsIconic(window) } != 0;
    let fills = || bounds(window) == display_bounds(window) && !zoomed(window);
    let back = || bounds(window) == opened && !zoomed(window) && !minimized();

    example.command("maximize", "maximizing");
    is("not maximized", &|| zoomed(window));
    example.command("restore", "restoring");
    is("not restored", &back);
    example.command("restore", "restoring");
    is("restored twice", &back);
    // Neither breaks the place of a window that fills its display.
    example.command("fill", "filling");
    is("not filling its display", &fills);
    example.command("maximize", "maximizing");
    is("maximized as it fills its display", &fills);
    example.command("restore", "restoring");
    is("restored as it fills its display", &fills);
    example.command("unfill", "unfilling");
    is("not back from its display", &back);
    // Nor brings back one that is minimized.
    example.command("minimize", "minimizing");
    is("not minimized", &minimized);
    example.command("maximize", "maximizing");
    example.command("restore", "restoring");
    is("brought back", &minimized);

    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

/// The display's scale, changed as Windows' own settings change it, by a call that Windows does not
/// document, steps from the scale that it advises; put back as it drops. A test changes it only
/// where it is asked to, `UWUI_TEST_SETS_SCALE=1`, as on CI's throwaway runner.
struct DisplayScale {
    source: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    /// The step found.
    before: i32,
    /// The largest step that the display takes.
    most: i32,
}

/// What `DisplayConfigGetDeviceInfo` answers of a display's scale, asked by the kind -3.
#[repr(C)]
struct ScaleRead {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    least: i32,
    now: i32,
    most: i32,
}

/// What `DisplayConfigSetDeviceInfo` takes to change it, by the kind -4.
#[repr(C)]
struct ScaleSet {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    step: i32,
}

impl DisplayScale {
    /// The scale of the first display.
    fn read() -> Self {
        let mut paths = [DISPLAYCONFIG_PATH_INFO::default(); 16];
        let mut modes = [DISPLAYCONFIG_MODE_INFO::default(); 32];
        let (mut path_count, mut mode_count) = (16, 32);
        // SAFETY: live arrays, whose lengths the call is told and writes back.
        let asked = unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &raw mut path_count,
                paths.as_mut_ptr(),
                &raw mut mode_count,
                modes.as_mut_ptr(),
                std::ptr::null_mut(),
            )
        };
        assert!(asked == 0 && path_count > 0, "no display is told: {asked}");
        let mut read = ScaleRead {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: -3,
                size: u32::try_from(size_of::<ScaleRead>()).expect("a small structure"),
                adapterId: paths[0].sourceInfo.adapterId,
                id: paths[0].sourceInfo.id,
            },
            least: 0,
            now: 0,
            most: 0,
        };
        // SAFETY: a live structure, whose size its header says.
        let told = unsafe { DisplayConfigGetDeviceInfo((&raw mut read).cast()) };
        assert_eq!(told, 0, "Windows does not tell the display's scale");
        Self {
            source: read.header,
            before: read.now,
            most: read.most,
        }
    }

    /// Changes the scale to `step`: whether Windows took it.
    fn set(&self, step: i32) -> bool {
        let set = ScaleSet {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: -4,
                size: u32::try_from(size_of::<ScaleSet>()).expect("a small structure"),
                ..self.source
            },
            step,
        };
        // SAFETY: a live structure, whose size its header says.
        unsafe { DisplayConfigSetDeviceInfo((&raw const set).cast()) == 0 }
    }
}

impl Drop for DisplayScale {
    fn drop(&mut self) {
        if !self.set(self.before) && !std::thread::panicking() {
            panic!("the display's scale was not put back");
        }
    }
}

/// The first display's resolution, changed for the life of this value: Windows gives a small display
/// one step of scale above the least, a larger one more.
struct Resolution;

impl Resolution {
    fn set(width: u32, height: u32) -> Self {
        let mode = DEVMODEW {
            dmSize: u16::try_from(size_of::<DEVMODEW>()).expect("a small structure"),
            dmFields: DM_PELSWIDTH | DM_PELSHEIGHT,
            dmPelsWidth: width,
            dmPelsHeight: height,
            ..Default::default()
        };
        // SAFETY: a live structure, whose size its field says; the mode kept in no registry.
        let set = unsafe { ChangeDisplaySettingsW(&raw const mode, 0) };
        assert_eq!(
            set, DISP_CHANGE_SUCCESSFUL,
            "the display does not take {width}x{height}"
        );
        Self
    }
}

impl Drop for Resolution {
    fn drop(&mut self) {
        // SAFETY: no mode, which brings back the registry's.
        let back = unsafe { ChangeDisplaySettingsW(std::ptr::null(), 0) };
        if back != DISP_CHANGE_SUCCESSFUL && !std::thread::panicking() {
            panic!("the display's resolution was not put back: {back}");
        }
    }
}

#[test]
fn a_change_of_the_displays_scale_keeps_the_windows_size_in_logical_pixels() {
    if std::env::var_os("UWUI_TEST_SETS_SCALE").is_none_or(|value| value != "1") {
        println!("scale: not changed, UWUI_TEST_SETS_SCALE is not set");
        return;
    }
    let _resolution = Resolution::set(1920, 1080);
    let example = Example::start("scale", &[]);
    let window = window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    let scale = DisplayScale::read();
    assert!(
        scale.most >= scale.before + 2,
        "the display takes no two steps above {}: {} at most",
        scale.before,
        scale.most
    );
    // SAFETY: the example's live window.
    let dpi = || unsafe { GetDpiForWindow(window) };
    let client = || {
        let [left, top, right, bottom] = client_bounds(window);
        [right - left, bottom - top]
    };
    let (first_dpi, first) = (dpi(), client());
    // Up by one step, then by two, where Windows' own size and DWM's border each differ by a pixel,
    // then back, three times: a pixel lost at each change would add up.
    let steps = scale.before + 1..=scale.before + 2;
    for step in std::iter::repeat_n(steps.chain([scale.before]), 3).flatten() {
        let from = dpi();
        assert!(scale.set(step), "the scale was not changed to step {step}");
        assert!(
            within(FOREGROUND, || dpi() != from),
            "the window did not follow the display's scale to step {step}"
        );
        std::thread::sleep(DISPLAY_CALM);
        let expected = first
            .map(|side| (f64::from(side) * f64::from(dpi()) / f64::from(first_dpi)).round() as i32);
        assert_eq!(
            client(),
            expected,
            "{first:?} at {first_dpi} dpi became the first at {} dpi, not the second",
            dpi()
        );
        println!("scale: {:?} at {} dpi", client(), dpi());
    }

    // Snapped to the left, its place gives its size: half of the display at every scale, but for a
    // few pixels of its frame, where its size in logical pixels kept would make it three quarters.
    let mut keys = Keys::default();
    // SAFETY: the example's live window.
    unsafe { SetForegroundWindow(window) };
    keys.press(SCAN_WINDOWS);
    keys.tap(SCAN_LEFT);
    keys.release(SCAN_WINDOWS);
    let half = |client: [i32; 2]| (client[0] - 1920 / 2).abs() <= SNAPPED_WITHIN;
    assert!(
        within(FOREGROUND, || half(client())),
        "the window was not snapped to half of the display: {:?}",
        client()
    );
    // Windows offers the other windows for the other half: turned down.
    keys.tap(SCAN_ESCAPE);
    for step in [scale.before + 2, scale.before] {
        let from = dpi();
        assert!(scale.set(step), "the scale was not changed to step {step}");
        assert!(
            within(FOREGROUND, || dpi() != from),
            "the snapped window did not follow the display's scale to step {step}"
        );
        std::thread::sleep(DISPLAY_CALM);
        assert!(
            half(client()),
            "the window snapped to half of the display takes {:?} at {} dpi",
            client(),
            dpi()
        );
        println!("scale: snapped, {:?} at {} dpi", client(), dpi());
    }
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

/// The scan code of Escape, which closes a menu, and Alt+Tab's view.
const SCAN_ESCAPE: u16 = 0x01;

/// The scan codes of the Windows key and of the left arrow, extended keys.
const SCAN_WINDOWS: u16 = 0xE05B;
const SCAN_LEFT: u16 = 0xE04B;

/// How long after a change of the display's scale the window's size is read, and the next change
/// asked. Where a change comes before Windows is done with the one before, Windows sizes the window
/// once more by itself, by the ratio of both scales, without a word to it: a pixel lost, or a third
/// of a snapped window's size. Seen on a hosted machine after a third of the changes 0.3 s apart,
/// and after none of those 1 s apart or more; a busier one did so after a second.
const DISPLAY_CALM: Duration = Duration::from_secs(3);

/// How far from half of the display a snapped window's client area may be wide, in pixels: its
/// frame's borders, which Windows lays outside of the half, and what it rounds.
const SNAPPED_WITHIN: i32 = 8;

/// The scan codes of Alt and Tab.
const SCAN_ALT: u16 = 0x38;
const SCAN_TAB: u16 = 0x0F;

#[test]
fn uwuis_bar_moves_maximizes_restores_minimizes_and_closes_the_window() {
    assert!(
        drag_full_windows(),
        "Windows moves an outline, not the window, while its caption is dragged: turn on \"Show \
         window contents while dragging\", or set UWUI_TEST_SETS_DRAG_FULL_WINDOWS=1 on a \
         throwaway machine"
    );
    let example = Example::start("bar", &[]);
    let window = window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    // Windows' frame kept, its caption taken out: the client's top at the window's, but for DWM's
    // visible border, a pixel or two.
    // SAFETY: the example's live window.
    let scale = f64::from(unsafe { GetDpiForWindow(window) }.max(1)) / 96.0;
    let [_, top, right, _] = bounds(window);
    let client = client_bounds(window);
    assert!(
        style(window) & WS_CAPTION == WS_CAPTION && client[1] - top <= (2.0 * scale).ceil() as i32,
        "the window's client area starts {} pixels below its top, its style {:#x}",
        client[1] - top,
        style(window)
    );
    // The hit test: Windows' border, the bar's top edge and its caption, the content's.
    let probes = [
        (
            "the right border",
            [right - 3, (client[1] + client[3]) / 2],
            HTRIGHT,
        ),
        ("the top edge", on_screen(window, [200.0, 1.0]), HTTOP),
        (
            "the top left corner",
            on_screen(window, [2.0, 1.0]),
            HTTOPLEFT,
        ),
        (
            "the caption",
            on_screen(window, [200.0, f64::from(BAR_HEIGHT) / 2.0]),
            HTCAPTION,
        ),
        ("the content", in_content(window, [200.0, 100.0]), HTCLIENT),
    ];
    for (what, at, code) in probes {
        assert_eq!(hit_at(window, at), Some(code), "{what} at {at:?}");
    }
    let buttons = bar_buttons(window);
    let [_, maximize, _] = buttons[..] else {
        panic!(
            "the bar holds {} buttons, not three: {buttons:?}",
            buttons.len()
        );
    };
    assert_eq!(
        buttons
            .iter()
            .map(|&at| hit_at(window, at))
            .collect::<Vec<_>>(),
        [HTMINBUTTON, HTMAXBUTTON, HTCLOSE].map(Some),
        "the bar's buttons are not Windows' own, in its order"
    );
    let from_right: Vec<i32> = buttons.iter().map(|at| client[2] - at[0]).collect();
    let laid_out = |what: &str| {
        buttons_laid_out(window, &from_right).unwrap_or_else(|found| {
            panic!("{what}: the bar's buttons lie at {found:?}, not {from_right:?} from its right")
        })
    };
    let placed = bounds(window);

    // A double click on the caption maximizes the window, its client the display's work area;
    // another restores it at its place.
    let caption = on_screen(window, [200.0, f64::from(BAR_HEIGHT) / 2.0]);
    move_mouse(caption);
    std::thread::sleep(Duration::from_millis(300));
    click();
    click();
    assert!(
        within_two_seconds(|| zoomed(window)),
        "a double click on the caption at {caption:?} did not maximize the window"
    );
    assert!(
        within_two_seconds(|| client_bounds(window) == work_area(window)),
        "the maximized window's client area {:?} is not its display's work area {:?}",
        client_bounds(window),
        work_area(window)
    );
    laid_out("maximized by a double click");
    let caption = on_screen(window, [200.0, f64::from(BAR_HEIGHT) / 2.0]);
    assert_eq!(
        hit_at(window, on_screen(window, [200.0, 1.0])),
        Some(HTCAPTION),
        "a maximized window resizes by no top edge"
    );
    move_mouse(caption);
    std::thread::sleep(Duration::from_millis(600));
    click();
    click();
    assert!(
        within_two_seconds(|| !zoomed(window) && bounds(window) == placed),
        "a double click on the maximized caption did not restore the window at {placed:?}: {:?}",
        bounds(window)
    );
    println!("bar: double click maximized and restored");

    // A secondary click on the caption opens the system's menu, which Escape closes; the caption
    // where the restored window lies, not where the maximized one did.
    let caption = on_screen(window, [200.0, f64::from(BAR_HEIGHT) / 2.0]);
    move_mouse(caption);
    std::thread::sleep(Duration::from_millis(600));
    send_mouse(0, 0, MOUSEEVENTF_RIGHTDOWN);
    send_mouse(0, 0, MOUSEEVENTF_RIGHTUP);
    let menu = within_two_seconds(|| in_menu(window));
    let flags = thread_flags(window);
    let mut keys = Keys::default();
    keys.tap(SCAN_ESCAPE);
    assert!(
        menu,
        "a secondary click on the caption at {caption:?} opened no menu: the thread's flags \
         {flags:x?}, under the caption {}",
        described(window_at(caption))
    );
    assert!(
        within_two_seconds(|| !in_menu(window)),
        "Escape did not close the system menu"
    );

    // The bar's buttons: maximize, restore, minimize.
    move_mouse(maximize);
    std::thread::sleep(Duration::from_millis(300));
    click();
    assert!(
        within_two_seconds(|| zoomed(window)),
        "the button at {maximize:?} did not maximize the window"
    );
    let restore = laid_out("maximized by its button")[1];
    move_mouse(restore);
    std::thread::sleep(Duration::from_millis(300));
    click();
    assert!(
        within_two_seconds(|| !zoomed(window) && bounds(window) == placed),
        "the button at {restore:?} did not restore the window at {placed:?}: {:?}",
        bounds(window)
    );
    let minimize = laid_out("restored by its button")[0];
    move_mouse(minimize);
    std::thread::sleep(Duration::from_millis(300));
    click();
    // SAFETY: a plain read of the window's state.
    let minimized = within_two_seconds(|| unsafe { IsIconic(window) } != 0);
    // SAFETY: the example's live window, shown again.
    unsafe { ShowWindow(window, SW_RESTORE) };
    assert!(
        minimized,
        "the button at {minimize:?} did not minimize the window"
    );
    println!("bar: buttons maximized, restored and minimized");

    // The caption dragged moves the window.
    assert!(
        within_two_seconds(|| bounds(window) == placed),
        "the window did not come back at {placed:?}: {:?}",
        bounds(window)
    );
    let caption = on_screen(window, [200.0, f64::from(BAR_HEIGHT) / 2.0]);
    move_mouse(caption);
    std::thread::sleep(Duration::from_millis(300));
    left_button(true);
    let held = Held { at: caption };
    drag(held.at, 48);
    let moved = within_two_seconds(|| bounds(window) != placed);
    drop(held);
    assert!(
        moved,
        "the drag of the caption from {caption:?} did not move the window"
    );

    // The button of closing asks the application, which ends.
    let close = laid_out("moved")[2];
    move_mouse(close);
    std::thread::sleep(Duration::from_millis(300));
    click();
    assert_eq!(
        example.ended(),
        (
            true,
            ["closing asked", "stopped", "dropped"]
                .map(str::to_owned)
                .to_vec()
        ),
        "the button at {close:?} did not ask the example to close"
    );
}

/// How long Windows may take to show or hide its Snap Layouts: it waits about half a second over
/// the button.
const SNAP_LAYOUTS: Duration = Duration::from_secs(5);

/// Where the shell's view lies on the screen, as `bounds` gives it, while it shows one, Windows' Snap
/// Layouts or Alt+Tab's: a window of the shell's own, which `EnumWindows` passes over.
fn shells_view() -> Option<[i32; 4]> {
    let class: Vec<u16> = "XamlExplorerHostIslandWindow\0".encode_utf16().collect();
    let mut window: HWND = std::ptr::null_mut();
    loop {
        // SAFETY: a class's name ended by a null, live during the call; the window before is one
        // that the call gave, and one gone since ends the walk.
        window = unsafe {
            FindWindowExW(
                std::ptr::null_mut(),
                window,
                class.as_ptr(),
                std::ptr::null(),
            )
        };
        if window.is_null() {
            return None;
        }
        // SAFETY: a plain read of a window's state, none for one gone since.
        if unsafe { IsWindowVisible(window) } != 0 {
            let at = bounds(window);
            if at[2] > at[0] && at[3] > at[1] {
                return Some(at);
            }
        }
    }
}

#[test]
fn the_bars_buttons_hover_press_and_let_go_and_windows_shows_shells_view() {
    let example = Example::start("buttons", &[]);
    let window = window_of(example.pid());
    let caption = on_screen(window, [200.0, f64::from(BAR_HEIGHT) / 2.0]);
    move_mouse(caption);
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    let [_, maximize, close] = bar_buttons(window)[..] else {
        panic!("the bar holds no three buttons");
    };

    // The pointer over a button lights it, and leaving it for the caption, which Windows tells by
    // no leaving, puts it out: frames are drawn at each, then none.
    for (at, what) in [
        (close, "the pointer over the button of closing"),
        (caption, "the pointer gone back to the caption"),
        (close, "the pointer over the button of closing again"),
        (
            in_content(window, [200.0, 100.0]),
            "the pointer gone to the content",
        ),
    ] {
        let before = example.frames();
        move_mouse(at);
        example.drawn_after(before, what);
        if let Err(error) = example.settled() {
            panic!("{what}: the example does not come to rest: {error}");
        }
    }
    println!("buttons: hovered and left");

    // A press dragged off its button acts not, nor does a secondary click, which shows no menu.
    for to in [caption, in_content(window, [200.0, 100.0])] {
        move_mouse(maximize);
        left_button(true);
        std::thread::sleep(Duration::from_millis(100));
        move_mouse(to);
        std::thread::sleep(Duration::from_millis(100));
        left_button(false);
        std::thread::sleep(Duration::from_millis(500));
        assert!(
            !zoomed(window) && !in_menu(window),
            "a press let go at {to:?}, off its button, acted"
        );
    }
    move_mouse(maximize);
    send_mouse(0, 0, MOUSEEVENTF_RIGHTDOWN);
    send_mouse(0, 0, MOUSEEVENTF_RIGHTUP);
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        !zoomed(window) && !in_menu(window),
        "a secondary click on the button of maximizing acted"
    );
    println!("buttons: a press dragged off and a secondary click act not");

    // Windows shows its Snap Layouts below the button of maximizing as the pointer rests on it,
    // and takes them away as it leaves; a click with them open maximizes still.
    move_mouse(caption);
    assert!(
        within(SNAP_LAYOUTS, || shells_view().is_none()),
        "Snap Layouts show with the pointer on the caption"
    );
    let over = |what: &str| {
        move_mouse([maximize[0] - 1, maximize[1] + 1]);
        move_mouse(maximize);
        let mut shown = None;
        within(SNAP_LAYOUTS, || {
            shown = shells_view();
            shown.is_some()
        });
        assert!(
            shown.is_some() || std::env::var_os("UWUI_TEST_EXPECTS_SNAP_LAYOUTS").is_none(),
            "{what}: Windows shows no Snap Layouts over the button of maximizing at {maximize:?}, \
             which UWUI_TEST_EXPECTS_SNAP_LAYOUTS asks"
        );
        shown
    };
    match over("hovered") {
        Some(at) => {
            assert!(
                at[0] < maximize[0] && maximize[0] < at[2] && at[1] > maximize[1],
                "Snap Layouts lie at {at:?}, not below the button at {maximize:?}"
            );
            move_mouse(caption);
            assert!(
                within(SNAP_LAYOUTS, || shells_view().is_none()),
                "Snap Layouts stay once the pointer left the button"
            );
            over("hovered again");
            println!("snap layouts: shown at {at:?}, gone, shown again");
        }
        None => println!("snap layouts: not shown"),
    }
    click();
    assert!(
        within_two_seconds(|| zoomed(window)),
        "a click on the button of maximizing, Snap Layouts open, did not maximize the window"
    );
    assert!(
        within(SNAP_LAYOUTS, || shells_view().is_none()),
        "Snap Layouts stay once the window is maximized"
    );
    example.close();
    assert!(example.ended().0, "the example did not end with success");
}

/// A finger of the touch that the test injects: down from `press` until `lift`, or until this
/// drops, so that a test that fails leaves no contact held.
struct Finger {
    /// Where it lies on the screen, in pixels.
    at: [i32; 2],
    down: bool,
}

impl Finger {
    /// Puts a finger down at `at`: Windows' error if it refused.
    fn press(at: [i32; 2]) -> Result<Self, std::io::Error> {
        inject_touch(
            at,
            POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT | POINTER_FLAG_DOWN,
        )?;
        Ok(Self { at, down: true })
    }

    /// Holds the finger where it lies, as Windows' state machine wants before it lifts.
    fn hold(&self) -> Result<(), std::io::Error> {
        inject_touch(
            self.at,
            POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT | POINTER_FLAG_UPDATE,
        )
    }

    /// Lifts the finger, at the point where it was held.
    fn lift(&mut self) -> Result<(), std::io::Error> {
        self.down = false;
        inject_touch(self.at, POINTER_FLAG_UP)
    }
}

impl Drop for Finger {
    fn drop(&mut self) {
        if self.down {
            // The best that can be done where the test already failed: the error is the test's.
            let _ = inject_touch(self.at, POINTER_FLAG_UP);
        }
    }
}

/// Injects one frame of the one touch contact, at the screen's pixel `at`, with `flags`. Windows
/// times it, which `InjectTouchInput` refuses if two frames lie less than a tenth of a millisecond
/// apart: that frame is sent again.
fn inject_touch(at: [i32; 2], flags: POINTER_FLAGS) -> Result<(), std::io::Error> {
    let contact = POINTER_TOUCH_INFO {
        pointerInfo: POINTER_INFO {
            pointerType: PT_TOUCH,
            pointerId: 0,
            pointerFlags: flags,
            ptPixelLocation: POINT { x: at[0], y: at[1] },
            ..Default::default()
        },
        touchFlags: TOUCH_FLAG_NONE,
        touchMask: TOUCH_MASK_CONTACTAREA | TOUCH_MASK_ORIENTATION | TOUCH_MASK_PRESSURE,
        rcContact: RECT {
            left: at[0] - 2,
            top: at[1] - 2,
            right: at[0] + 2,
            bottom: at[1] + 2,
        },
        orientation: 90,
        pressure: 512,
        ..Default::default()
    };
    let mut error = 0;
    for _ in 0..50 {
        // SAFETY: one live contact, which the call reads.
        if unsafe { InjectTouchInput(1, &raw const contact) } != 0 {
            return Ok(());
        }
        // SAFETY: a plain read of the thread's last error.
        error = unsafe { GetLastError() };
        if error != ERROR_NOT_READY {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Err(std::io::Error::from_raw_os_error(
        i32::try_from(error).unwrap_or(i32::MAX),
    ))
}

/// Says that touch was not run, because of `why`; fails where `UWUI_TEST_EXPECTS_TOUCH=1` asks for
/// touch.
fn touch_not_run(why: &str) {
    let expected = std::env::var_os("UWUI_TEST_EXPECTS_TOUCH").is_some_and(|value| value == "1");
    assert!(
        !expected,
        "touch was not run, which UWUI_TEST_EXPECTS_TOUCH asks: {why}"
    );
    println!("touch: not run, {why}");
}

#[test]
fn a_tap_on_add_through_touch_makes_one_row_where_the_runner_injects_it() {
    let example = Example::start("touched", &[]);
    let window = window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }

    // Some runners, those without a touch digitizer among them perhaps, refuse injection: the
    // test says so and passes, as it has nothing to find there, but where
    // `UWUI_TEST_EXPECTS_TOUCH=1` asks for touch, as CI's runner does.
    // SAFETY: a call without pointers; touch injection of this process, for one contact.
    if unsafe { InitializeTouchInjection(1, TOUCH_FEEDBACK_NONE) } == 0 {
        // SAFETY: a plain read of the thread's last error.
        let error = std::io::Error::from_raw_os_error(
            i32::try_from(unsafe { GetLastError() }).unwrap_or(i32::MAX),
        );
        touch_not_run(&format!("InitializeTouchInjection: {error}"));
        return;
    }
    let mut finger = match Finger::press(in_content(window, ADD)) {
        Ok(finger) => finger,
        Err(error) => {
            touch_not_run(&format!("InjectTouchInput: {error}"));
            return;
        }
    };
    // The frames lie apart, as a finger's do: a tap that the press and the lift alone made would
    // be one that no hand makes.
    std::thread::sleep(Duration::from_millis(50));
    finger.hold().expect("the finger was not held");
    std::thread::sleep(Duration::from_millis(50));
    finger.lift().expect("the finger was not lifted");

    let added = example
        .lines
        .recv_timeout(Duration::from_secs(10))
        .expect("the tap on Add made no row within 10 s");
    assert_eq!(added, "added Added 1", "the tap did not press Add");
    match example.lines.recv_timeout(Duration::from_secs(1)) {
        Err(mpsc::RecvTimeoutError::Timeout) => {}
        other => panic!("the tap made a second row, or the example ended: {other:?}"),
    }
    println!("touch: tapped");

    example.close();
    assert_eq!(
        example.ended(),
        (
            true,
            ["closing asked", "stopped", "dropped"]
                .map(str::to_owned)
                .to_vec()
        ),
        "the example was not asked to close, then stopped, with success"
    );
}

/// The pen that the test injects, from a device of its own, which goes as this drops, its contact
/// with it.
struct Pen(HSYNTHETICPOINTERDEVICE);

impl Pen {
    /// A pen away from the screen: Windows' error if it refused.
    fn new() -> Result<Self, std::io::Error> {
        // SAFETY: a call without pointers.
        let device = unsafe { CreateSyntheticPointerDevice(PT_PEN, 1, POINTER_FEEDBACK_NONE) };
        if device.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self(device))
    }

    /// Puts the pen at the screen's pixel `at`, with `flags`, then rests as a hand does.
    fn point(&self, at: [i32; 2], flags: POINTER_FLAGS) -> Result<(), std::io::Error> {
        let point = POINTER_TYPE_INFO {
            r#type: PT_PEN,
            Anonymous: POINTER_TYPE_INFO_0 {
                penInfo: POINTER_PEN_INFO {
                    pointerInfo: POINTER_INFO {
                        pointerType: PT_PEN,
                        pointerFlags: flags,
                        ptPixelLocation: POINT { x: at[0], y: at[1] },
                        ..Default::default()
                    },
                    ..Default::default()
                },
            },
        };
        // SAFETY: the live device, and one live point, which the call reads.
        if unsafe { InjectSyntheticPointerInput(self.0, &raw const point, 1) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        std::thread::sleep(Duration::from_millis(50));
        Ok(())
    }

    /// Hovers `at`, touches there and lifts, near the screen still.
    fn tap(&self, at: [i32; 2]) -> Result<(), std::io::Error> {
        self.point(at, POINTER_FLAG_INRANGE | POINTER_FLAG_UPDATE)?;
        let touching = POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT;
        self.point(at, touching | POINTER_FLAG_DOWN)?;
        self.point(at, touching | POINTER_FLAG_UPDATE)?;
        self.point(at, POINTER_FLAG_INRANGE | POINTER_FLAG_UP)
    }
}

impl Drop for Pen {
    fn drop(&mut self) {
        // SAFETY: the device that this made, let go of once.
        unsafe { DestroySyntheticPointerDevice(self.0) };
    }
}

#[test]
fn the_bars_buttons_act_through_touch_and_the_pen_where_the_runner_injects_them() {
    let example = Example::start("touched-buttons", &[]);
    let window = window_of(example.pid());
    let content = in_content(window, [200.0, 100.0]);
    move_mouse(content);
    let shown = within(SETTLE, || bar_buttons(window).len() == 3);
    assert!(shown, "the bar's three buttons are not laid out");
    let placed = bounds(window);
    let right = client_bounds(window)[2];
    let from_right: Vec<i32> = bar_buttons(window).iter().map(|at| right - at[0]).collect();
    let maximize = |what: &str| {
        buttons_laid_out(window, &from_right).unwrap_or_else(|found| {
            panic!("{what}: the bar's buttons lie at {found:?}, not {from_right:?} from its right")
        })[1]
    };

    // SAFETY: a call without pointers; touch injection of this process, for one contact.
    if unsafe { InitializeTouchInjection(1, TOUCH_FEEDBACK_NONE) } == 0 {
        touch_not_run(&format!(
            "InitializeTouchInjection: {}",
            std::io::Error::last_os_error()
        ));
        return;
    }
    // Each finger's frames lie apart, as a hand's do; let go at `to`.
    let touch = |at: [i32; 2], to: [i32; 2]| -> Result<(), std::io::Error> {
        let mut finger = Finger::press(at)?;
        for at in [at, to] {
            std::thread::sleep(Duration::from_millis(50));
            finger.at = at;
            finger.hold()?;
        }
        std::thread::sleep(Duration::from_millis(50));
        finger.lift()
    };
    let at = maximize("at the start");
    if let Err(error) = touch(at, content) {
        touch_not_run(&format!("InjectTouchInput: {error}"));
        return;
    }
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        !zoomed(window),
        "a finger that touched the button of maximizing and lifted off it maximized the window"
    );
    touch(at, at).expect("the finger was not injected");
    assert!(
        within_two_seconds(|| zoomed(window)),
        "a tap on the button of maximizing at {at:?} did not maximize the window"
    );
    // Once, not again through the mouse's messages that Windows would make of the finger.
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        zoomed(window),
        "a tap maximized the window, then restored it"
    );
    let at = maximize("maximized by a tap");
    touch(at, at).expect("the finger was not injected");
    assert!(
        within_two_seconds(|| !zoomed(window) && bounds(window) == placed),
        "a tap on the button of restoring did not restore the window at {placed:?}: {:?}",
        bounds(window)
    );
    println!("buttons: tapped by a finger");

    // A finger held on a button as F11 has the window fill its display, its bar gone, lifts for
    // uwui too: the mouse, which uwui does not follow while a finger touches, is heard after.
    move_mouse(in_content(window, FIELD));
    click();
    // SAFETY: a plain read of the system's foreground window.
    let foreground = within(FOREGROUND, || unsafe { GetForegroundWindow() } == window);
    assert!(
        foreground,
        "the example's window does not hold the foreground {FOREGROUND:?} after the click on its \
         field: F11 would reach another window"
    );
    let at = maximize("before F11");
    let mut finger = Finger::press(at).expect("the finger was not injected");
    std::thread::sleep(Duration::from_millis(50));
    finger.hold().expect("the finger was not held");
    let mut keys = Keys::default();
    let framed = bounds(window);
    keys.tap(SCAN_F11);
    let filled = within(FOREGROUND, || {
        let _ = finger.hold();
        bounds(window) == display_bounds(window)
    });
    finger.lift().expect("the finger was not lifted");
    assert!(
        filled,
        "F11 did not fill the display: {:?}, the foreground {}",
        bounds(window),
        self::foreground()
    );
    keys.tap(SCAN_F11);
    assert!(
        within_two_seconds(|| bounds(window) == framed),
        "F11 did not bring the window back at {framed:?}: {:?}",
        bounds(window)
    );
    move_mouse(in_content(window, [200.0, 100.0]));
    assert!(example.stopped_drawing(), "the example does not rest");
    let before = example.frames();
    move_mouse(in_content(window, ADD));
    example.drawn_after(
        before,
        "the mouse over Add, after a finger lifted off a bar gone",
    );
    println!("buttons: a finger lifted from a bar gone");

    // A finger that goes down on the maximized window's caption is Windows' to its lift, across
    // the buttons too: the window comes with it, and no button acts.
    let at = maximize("before a finger's drag");
    touch(at, at).expect("the finger was not injected");
    assert!(
        within_two_seconds(|| zoomed(window)),
        "a tap did not maximize the window"
    );
    let at = maximize("maximized before a finger's drag");
    let mut finger = Finger::press([at[0] - 120, at[1]]).expect("the finger was not injected");
    // As far as the button of maximizing, a point off the display being refused; then back to its
    // middle. Windows may still snap the window to a side, so nothing after counts on its place.
    let there = [at[0] - 120, at[1]];
    let middle = [at[0] / 2, at[1] + 100];
    for [from, to] in [[there, at], [at, middle]] {
        for step in 1..=30 {
            std::thread::sleep(Duration::from_millis(20));
            finger.at = [0, 1].map(|side| from[side] + (to[side] - from[side]) * step / 30);
            finger.hold().expect("the finger was not held");
        }
    }
    std::thread::sleep(Duration::from_millis(50));
    finger.lift().expect("the finger was not lifted");
    let dragged = within_two_seconds(|| !zoomed(window));
    // SAFETY: a plain read of the window's state.
    let iconic = unsafe { IsIconic(window) } != 0;
    println!(
        "buttons: a finger's drag from the caption across them left the window at {:?}, maximized \
         {}, minimized {iconic}",
        bounds(window),
        !dragged
    );
    assert!(
        dragged && !iconic,
        "a finger's drag of the maximized caption did not bring the window with it"
    );

    let pen = match Pen::new() {
        Ok(pen) => pen,
        Err(error) => {
            touch_not_run(&format!("CreateSyntheticPointerDevice: {error}"));
            return;
        }
    };
    maximize("before the pen");
    let close = bar_buttons(window)[2];
    assert!(example.stopped_drawing(), "the example does not rest");
    let before = example.frames();
    if let Err(error) = pen.point(close, POINTER_FLAG_INRANGE | POINTER_FLAG_UPDATE) {
        touch_not_run(&format!("InjectSyntheticPointerInput: {error}"));
        return;
    }
    example.drawn_after(before, "the pen over the button of closing");
    let at = maximize("hovered by the pen");
    pen.tap(at).expect("the pen was not injected");
    assert!(
        within_two_seconds(|| zoomed(window)),
        "the pen's tap on the button of maximizing at {at:?} did not maximize the window"
    );
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        zoomed(window),
        "the pen's tap maximized the window, then restored it"
    );
    pen.tap(maximize("maximized by the pen"))
        .expect("the pen was not injected");
    assert!(
        within_two_seconds(|| !zoomed(window)),
        "the pen's tap on the button of restoring did not restore the window"
    );
    println!("buttons: hovered and tapped by the pen");

    // The pen's tap on the button of closing asks the application, which ends.
    let close = buttons_laid_out(window, &from_right).expect("the bar's buttons, restored")[2];
    pen.tap(close).expect("the pen was not injected");
    // The example says its window's sizes before it.
    let (well, said) = example.ended();
    assert!(
        well && said.ends_with(&["closing asked", "stopped", "dropped"].map(str::to_owned)),
        "the pen's tap at {close:?} did not ask the example to close: {said:?}, well {well}"
    );
}

/// Whether Windows shows a window's content while the person drags its border, rather than an
/// outline that resizes it at the release: the system's setting, on by default on Windows 10 and
/// 11. A test that asks it, `UWUI_TEST_SETS_DRAG_FULL_WINDOWS=1`, as CI's throwaway runner does,
/// turns it on for the session, unsaved; elsewhere it is never changed.
fn drag_full_windows() -> bool {
    let mut on: BOOL = 0;
    // SAFETY: a read of the setting into a live `BOOL`.
    unsafe {
        SystemParametersInfoW(SPI_GETDRAGFULLWINDOWS, 0, (&raw mut on).cast(), 0);
    }
    if on != 0 {
        return true;
    }
    if std::env::var_os("UWUI_TEST_SETS_DRAG_FULL_WINDOWS").is_some_and(|value| value == "1") {
        // SAFETY: the setting, turned on for the session alone: no profile is written.
        let set =
            unsafe { SystemParametersInfoW(SPI_SETDRAGFULLWINDOWS, 1, std::ptr::null_mut(), 0) };
        println!("drag full windows: off, turned on for the session");
        return set != 0;
    }
    false
}

/// Waits until `done` holds, for at most 2 s: whether it did.
fn within_two_seconds(done: impl FnMut() -> bool) -> bool {
    within(Duration::from_secs(2), done)
}

/// Waits until `done` holds, for at most `limit`: whether it did.
fn within(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while !done() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

/// The mouse's left button, held while this lives: released however the test ends, so that a
/// failure leaves no button down for the tests after it.
struct Held {
    /// Where the mouse lies.
    at: [i32; 2],
}

impl Drop for Held {
    fn drop(&mut self) {
        // Checked but while a panic unwinds, where a second panic would abort the run.
        if !mouse_input(0, 0, MOUSEEVENTF_LEFTUP) && !std::thread::panicking() {
            panic!("the mouse's release was not sent: the button stays down");
        }
    }
}

/// Moves `window` to the screen's top left, so that its right border lies on the screen, whose
/// width CI's runner keeps at 1024 pixels, puts the mouse on that border, in its invisible band of
/// resizing, halfway down, waits until `example` is still, and presses the left button there.
fn hold_right_border(example: &Example, window: HWND) -> Held {
    assert!(
        drag_full_windows(),
        "Windows shows an outline, not the window, while a border is dragged: turn on \"Show \
         window contents while dragging\", or set UWUI_TEST_SETS_DRAG_FULL_WINDOWS=1 on a \
         throwaway machine"
    );
    // SAFETY: the example's live window, moved and neither sized nor raised.
    let moved = unsafe {
        SetWindowPos(
            window,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
    assert_ne!(moved, 0, "the window was not moved");
    let rect = window_rect(window);
    let grip = [rect.right - 3, (rect.top + rect.bottom) / 2];
    move_mouse(grip);
    if let Err(error) = example.settled() {
        panic!("the example is not still with the mouse on its border: {error}");
    }
    left_button(true);
    std::thread::sleep(Duration::from_millis(200));
    Held { at: grip }
}

/// Drags the mouse, its button held, `by` pixels across from `from`, in six steps.
fn drag(from: [i32; 2], by: i32) -> [i32; 2] {
    for step in 1..=6 {
        move_mouse([from[0] + by * step / 6, from[1]]);
        std::thread::sleep(Duration::from_millis(100));
    }
    [from[0] + by, from[1]]
}

#[test]
fn the_application_draws_while_the_person_resizes_its_window_down_to_its_smallest() {
    let example = Example::start("resize", &[]);
    let window = window_of(example.pid());
    let width = client_width(window);
    let held = hold_right_border(&example, window);
    let grip = held.at;
    // Counted once the example is still and the button pressed: only frames that the drag draws
    // follow.
    let before = example.frames();
    let at = drag(grip, -60);
    // The button still held: Win32's own modal loop of the resize runs, and the host draws only
    // where the layer turns it from there.
    let resized = within_two_seconds(|| client_width(window) < width);
    let drew = within_two_seconds(|| example.frames() > before);
    let during = example.frames();
    // Far past the example's smallest width, 480 logical pixels, at any scale.
    // SAFETY: the example's live window.
    let scale = f64::from(unsafe { GetDpiForWindow(window) }.max(1)) / 96.0;
    let smallest = (480.0 * scale).round() as i32;
    drag(at, -(client_width(window) - smallest + 100));
    let held_at_smallest = within_two_seconds(|| client_width(window) == smallest);
    drop(held);
    assert!(
        resized,
        "the border's drag from {grip:?} did not resize the window, {} pixels wide",
        client_width(window)
    );
    assert!(
        drew,
        "no frame was drawn while the border was held: {before} frames before, {during} during"
    );
    assert!(
        held_at_smallest,
        "the window is {} pixels wide, not its smallest, {smallest}",
        client_width(window)
    );
    println!("resized: {} frames during the drag", during - before);
    // Off the border, where Windows showed its arrows of resizing, onto the window's content: the
    // window's own cursor again, which its procedure sets.
    move_mouse(in_content(window, ADD));
    assert!(
        within_two_seconds(|| cursor_is(IDC_ARROW)),
        "the cursor stayed Windows' own after the border: {}",
        cursor_shown()
    );
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest after its resize: {error}");
    }
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

#[test]
fn ctrl_break_during_a_resize_ends_the_run_with_the_border_still_held() {
    let example = Example::start("ctrl-break-in-resize", &[]);
    let window = window_of(example.pid());
    let width = client_width(window);
    let held = hold_right_border(&example, window);
    drag(held.at, -30);
    assert!(
        within_two_seconds(|| client_width(window) < width),
        "the border's drag did not resize the window"
    );
    // SAFETY: the example's own process group, which `spawn` made.
    let sent = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, example.pid()) };
    assert_ne!(sent, 0, "Ctrl+Break was not sent");
    // Win32's modal loop of the resize, which the run's end ends, the button still held.
    let ended = example.ended();
    drop(held);
    assert_eq!(
        ended,
        (
            true,
            ["closing asked", "stopped", "dropped"]
                .map(str::to_owned)
                .to_vec()
        ),
        "Ctrl+Break during the resize did not end the run"
    );
}

#[test]
fn ctrl_break_asks_the_application_to_close() {
    let example = Example::start("ctrl-break", &[]);
    window_of(example.pid());
    // SAFETY: the example's own process group, which `spawn` made.
    let sent = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, example.pid()) };
    assert_ne!(
        sent,
        0,
        "Ctrl+Break was not sent: {}",
        std::io::Error::last_os_error()
    );
    assert_eq!(
        example.ended(),
        (
            true,
            ["closing asked", "stopped", "dropped"]
                .map(str::to_owned)
                .to_vec()
        ),
        "the example was not asked to close by Ctrl+Break"
    );
}

/// An image that a trace tells shown, its times in microseconds.
#[derive(Debug)]
struct ImageShown {
    image: u64,
    at: f64,
    /// When its own present ended.
    presented: f64,
    /// How many images were presented after it, before it showed.
    behind: usize,
}

/// The images that `trace` tells shown, in its order.
fn images_shown(trace: &str) -> Vec<ImageShown> {
    let number = |line: &str, key: &str| -> Option<f64> {
        let (_, rest) = line.split_once(key)?;
        let end = rest.find([',', '}'])?;
        rest[..end].parse().ok()
    };
    // Each event named `name`: its image, and its end.
    let events = |name: &str| {
        let start = format!("{{\"name\":\"{name}\",");
        trace
            .lines()
            .filter(|line| line.starts_with(&start) && line.contains("\"args\""))
            .filter_map(|line| {
                let image = number(line, "\"image\":")? as u64;
                let at = number(line, "\"ts\":")?;
                Some((image, at + number(line, "\"dur\":").unwrap_or(0.0)))
            })
            .collect::<Vec<_>>()
    };
    let frames: BTreeMap<u64, f64> = events("frame").into_iter().collect();
    events("shown")
        .into_iter()
        .map(|(image, at)| ImageShown {
            image,
            at,
            presented: *frames
                .get(&image)
                .unwrap_or_else(|| panic!("image {image} showed without a frame")),
            behind: frames
                .iter()
                .filter(|(later, ended)| **later > image && **ended < at)
                .count(),
        })
        .collect()
}

#[test]
fn the_images_times_are_told_where_dxgi_gives_them() {
    let mut example = Example::start("shown", &["--commands"]);
    example.command("spin", "spinning");
    // Whether it tells `count` images' times before it draws `ENOUGH` frames more: the statistics
    // run a few images behind.
    const ENOUGH: usize = 25;
    let told = |example: &Example, count: usize| {
        let before = example.frames();
        within(Duration::from_secs(20), || {
            images_shown(&example.read_trace()).len() >= count
                || example.frames() >= before + ENOUGH
        });
        images_shown(&example.read_trace()).len() >= count
    };
    if !told(&example, 5) {
        assert!(
            example.frames() >= ENOUGH,
            "too few frames to tell an image's time"
        );
        println!("the images' times: not told by DXGI");
        assert!(
            std::env::var_os("UWUI_TEST_EXPECTS_SHOWN").is_none(),
            "DXGI told no image's time, which UWUI_TEST_EXPECTS_SHOWN asks"
        );
        return;
    }
    // A swap chain made again numbers its presents anew: its images are told still.
    let before = images_shown(&example.read_trace()).len();
    example.command("lose surface", "losing the surface");
    assert!(
        told(&example, before + 5),
        "no image's time told once the surface was made again"
    );
    example.close();
    let trace = example.read_trace();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
    let images = images_shown(&trace);
    for pair in images.windows(2) {
        assert!(
            pair[0].image < pair[1].image && pair[0].at <= pair[1].at,
            "images told out of order, or twice: {pair:?}"
        );
    }
    for image in &images {
        // The host asks two images at most to wait (`SetMaximumFrameLatency`), and one more
        // is being shown: far more, and another image's time was told for this one's, as with the
        // numbers of a swap chain that is gone.
        assert!(
            image.at >= image.presented && image.behind <= 5,
            "an image told at a time that is not its own: {image:?}"
        );
    }
    let mut after: Vec<f64> = images
        .iter()
        .map(|image| (image.at - image.presented) / 1000.0)
        .collect();
    after.sort_by(f64::total_cmp);
    println!(
        "the images' times: {} of {} images told, each {:.1} ms after its present at the median, \
         {:.1} ms at most",
        images.len(),
        traced(&trace, "frame"),
        after[after.len() / 2],
        after[after.len() - 1]
    );
}

#[test]
fn the_application_draws_again_after_its_device_and_its_surface_are_lost() {
    let mut example = Example::start("losses", &["--commands"]);
    window_of(example.pid());
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest after its start: {error}");
    }
    for (command, taken, name) in [
        ("lose device", "losing the device", "lose device"),
        ("lose surface", "losing the surface", "lost"),
    ] {
        let before = example.frames();
        example.command(command, taken);
        let took = example.drawn_after(before, command);
        println!("{name}: drawn again in {} ms", took.as_millis());
        if let Err(error) = example.at_rest() {
            panic!("the example is not at rest after `{command}`: {error}");
        }
    }
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

/// The device and the surface lost while the window changes its size, one after the other and
/// together: each time the application draws again, then settles, and rests in the end.
#[test]
fn the_application_draws_again_after_losses_during_a_resize() {
    let mut example = Example::start("losses-resized", &["--commands"]);
    window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example never settled: {error}");
    }
    let device = ("lose device", "losing the device");
    let surface = ("lose surface", "losing the surface");
    for (resize, losses) in [
        (("fill", "filling"), &[device][..]),
        (("unfill", "unfilling"), &[surface]),
        (("maximize", "maximizing"), &[device, surface]),
        (("restore", "restoring"), &[surface, device]),
    ] {
        let before = example.frames();
        let asked = || std::iter::once(&resize).chain(losses);
        // Sent together, without waiting for the resize, nor for a loss to be recovered from.
        for (command, _) in asked() {
            example.tell(command);
        }
        for (command, taken) in asked() {
            let line = example.lines.recv_timeout(Duration::from_secs(10));
            assert_eq!(line.as_deref(), Ok(*taken), "{command:?}");
        }
        example.drawn_after(before, &format!("{resize:?} and {losses:?}"));
        if let Err(error) = example.settled() {
            panic!("the example never settled after {resize:?} and {losses:?}: {error}");
        }
    }
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest after its losses during a resize: {error}");
    }
    println!("lost during a resize: drawn again");
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

#[test]
fn a_device_that_comes_back_later_finds_the_application_answering() {
    let mut example = Example::start("late-device", &["--commands"]);
    window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example never settled: {error}");
    }
    let before = example.frames();
    example.command("lose device 3", "losing the device");
    let told = "no new GPU device replaces the lost one yet";
    let deadline = Instant::now() + Duration::from_secs(10);
    while example.read_log().matches(told).count() < 2 {
        assert!(
            Instant::now() < deadline,
            "it did not ask twice for a new device"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // The device comes back at the fourth attempt, 6 s later.
    example.command("title without a device", "naming the window");
    assert_eq!(example.frames(), before, "it drew without a device");
    example.drawn_after(before, "the device came back");
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest once its device came back: {error}");
    }
    println!("lost for a while: answering, then drawn again");
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

#[test]
fn the_blank_window_presents_its_first_image_and_ends_when_asked() {
    let example = Example::spawn("blank", "blank", &[]);
    let window = window_of(example.pid());
    let deadline = Instant::now() + SETTLE;
    while example.frames() == 0 {
        assert!(
            Instant::now() < deadline,
            "the blank window traced no frame within {SETTLE:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    // Without a bar of uwui's, it keeps Windows' caption above its client area.
    let caption = on_screen(window, [100.0, -8.0]);
    assert_eq!(
        hit_at(window, caption),
        Some(HTCAPTION),
        "the blank window has no caption of Windows' above its client area at {caption:?}"
    );
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the blank window did not end with status 0");
}

#[test]
fn the_blank_window_opens_filling_its_display_without_borders() {
    let example = Example::spawn("blank", "blank-fullscreen", &["--fullscreen"]);
    let window = window_of(example.pid());
    let deadline = Instant::now() + SETTLE;
    while example.frames() == 0 {
        assert!(
            Instant::now() < deadline,
            "the blank window traced no frame within {SETTLE:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        bounds(window),
        display_bounds(window),
        "the window does not cover its display"
    );
    let style = style(window);
    assert!(
        style & WS_POPUP != 0 && style & WS_CAPTION == 0,
        "the window keeps a frame: its style {style:#x}"
    );
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the blank window did not end with status 0");
}

/// The span over which a window's frames are counted.
const COUNTED: Duration = Duration::from_secs(2);

/// The fewest frames that an endless bar of progress draws in [`COUNTED`] on the runner, whose
/// WARP draws from 5 to 13 there, from run to run: enough to tell that frames run. A window that
/// holds its frames draws none, once the frames already on their way, up to three, are drawn.
const SPINNING: usize = 2;

#[test]
fn a_hidden_window_holds_its_frames_and_draws_again_once_shown() {
    let mut example = Example::start("hidden", &["--commands"]);
    window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    let before = example.frames();
    example.command("spin", "spinning");
    example.drawn_after(before, "the bar of progress");
    let spinning = example.frames_in(Duration::ZERO, COUNTED);
    println!("hidden: {spinning} frames in {COUNTED:?} shown");
    assert!(
        spinning >= SPINNING,
        "the bar of progress drew {spinning} frames in {COUNTED:?}"
    );

    // Its session locked, then unlocked.
    example.post(WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK as usize, 0);
    assert!(
        example.stopped_drawing(),
        "the window kept drawing while its session was locked"
    );
    let locked = example.frames_in(Duration::ZERO, COUNTED);
    println!("hidden: {locked} frames in {COUNTED:?} locked");
    assert_eq!(locked, 0, "the window drew while its session was locked");
    let before = example.frames();
    example.post(WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK as usize, 0);
    example.drawn_after(before, "the session unlocked");
    let unlocked = example.frames_in(Duration::ZERO, COUNTED);
    assert!(
        unlocked >= SPINNING,
        "the window drew {unlocked} frames in {COUNTED:?} once unlocked"
    );

    // Cloaked by the program, then shown: Windows tells the cloak's events of its own windows.
    example.command("cloak", "cloaking");
    assert!(
        example.stopped_drawing(),
        "the window kept drawing while cloaked"
    );
    let cloaked = example.frames_in(Duration::ZERO, COUNTED);
    println!("hidden: {cloaked} frames in {COUNTED:?} cloaked");
    assert_eq!(cloaked, 0, "the window drew while cloaked");
    let before = example.frames();
    example.command("uncloak", "uncloaking");
    example.drawn_after(before, "the window uncloaked");
    let shown = example.frames_in(Duration::ZERO, COUNTED);
    assert!(
        shown >= SPINNING,
        "the window drew {shown} frames in {COUNTED:?} once uncloaked"
    );

    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

/// A window of the test's own, opaque and topmost, laid over the example's, on a thread that reads
/// its messages, so that Windows never takes it for one that hangs; closed as it drops.
struct Cover {
    window: isize,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Cover {
    /// Opens the window at `at`, its left, top, right and bottom on the screen.
    fn over(at: [i32; 4]) -> Self {
        unsafe extern "system" fn procedure(
            window: HWND,
            message: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            if message == WM_DESTROY {
                // SAFETY: a call of the window's own thread, which ends its loop.
                unsafe { PostQuitMessage(0) };
                return 0;
            }
            // SAFETY: Windows' own handling of a message of the live window.
            unsafe { DefWindowProcW(window, message, wparam, lparam) }
        }
        let (send, made) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let class: Vec<u16> = "uwui test cover\0".encode_utf16().collect();
            let description = WNDCLASSEXW {
                cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).expect("a small structure"),
                lpfnWndProc: Some(procedure),
                lpszClassName: class.as_ptr(),
                hbrBackground: (COLOR_WINDOW + 1) as usize as HBRUSH,
                ..Default::default()
            };
            // SAFETY: a live description whose class name lives during the call; registered
            // already by an earlier cover, it answers zero and serves.
            unsafe { RegisterClassExW(&raw const description) };
            // SAFETY: the class registered above, a name ended by a null, no parent nor menu.
            let window = unsafe {
                CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                    class.as_ptr(),
                    class.as_ptr(),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    at[0],
                    at[1],
                    at[2] - at[0],
                    at[3] - at[1],
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                )
            };
            send.send(window as isize)
                .expect("the test waits for its cover");
            let mut message = MSG::default();
            // SAFETY: a live message, which the calls fill, then read, of this thread's queue.
            while unsafe { GetMessageW(&raw mut message, std::ptr::null_mut(), 0, 0) } > 0 {
                // SAFETY: the message just taken.
                unsafe { DispatchMessageW(&raw const message) };
            }
        });
        let window = made.recv().expect("the cover's thread");
        assert_ne!(window, 0, "the cover did not open");
        Self {
            window,
            thread: Some(thread),
        }
    }

    fn hwnd(&self) -> HWND {
        self.window as HWND
    }

    /// Moves it to `at`, topmost still.
    fn place(&self, at: [i32; 4]) {
        // SAFETY: the live cover, whose thread reads the messages that the call sends.
        unsafe {
            SetWindowPos(
                self.hwnd(),
                HWND_TOPMOST,
                at[0],
                at[1],
                at[2] - at[0],
                at[3] - at[1],
                SWP_NOACTIVATE,
            );
        }
    }

    /// Lets half of what lies behind it show, or none.
    fn translucent(&self, translucent: bool) {
        // SAFETY: the live cover's styles, whose thread reads the messages that the calls send.
        unsafe {
            let styles = GetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE);
            let layered = WS_EX_LAYERED as isize;
            let styles = if translucent {
                styles | layered
            } else {
                styles & !layered
            };
            SetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE, styles);
            if translucent {
                SetLayeredWindowAttributes(self.hwnd(), 0, 128, LWA_ALPHA);
            }
        }
    }

    fn show(&self, shown: bool) {
        let command = if shown { SW_SHOWNOACTIVATE } else { SW_HIDE };
        // SAFETY: the live cover, whose thread reads the messages that the call sends.
        unsafe { ShowWindow(self.hwnd(), command) };
    }
}

impl Drop for Cover {
    fn drop(&mut self) {
        // SAFETY: the live cover, which its thread destroys, ending its loop.
        unsafe { PostMessageW(self.hwnd(), WM_CLOSE, 0, 0) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Example {
    /// Waits until it draws no more, then counts none drawn for [`COUNTED`]: `what` holds it.
    fn holds(&self, what: &str) {
        self.holds_of(None, what);
    }

    /// [`Self::holds`], of the window of `target`.
    fn holds_of(&self, target: Option<u32>, what: &str) {
        let window = target.map_or_else(String::new, |target| format!(" {target}"));
        assert!(
            self.stopped_drawing_of(target),
            "the window{window} kept drawing {what}"
        );
        let drawn = self.frames_in_of(target, Duration::ZERO, COUNTED);
        println!("covered: window{window}, {drawn} frames in {COUNTED:?} {what}");
        assert_eq!(drawn, 0, "the window{window} drew {what}");
    }

    /// Waits until it draws again, within `limit` where one is given, then counts [`SPINNING`]
    /// frames at least in [`COUNTED`], a second after, those already on their way drawn: `what`
    /// lets it draw.
    fn draws(&self, what: &str, limit: Option<Duration>) {
        self.draws_of(None, what, limit);
    }

    /// [`Self::draws`], of the window of `target`.
    fn draws_of(&self, target: Option<u32>, what: &str, limit: Option<Duration>) {
        let window = target.map_or_else(String::new, |target| format!(" {target}"));
        let before = self.frames_of(target);
        let took = self.drawn_after_of(target, before, what);
        if let Some(limit) = limit {
            assert!(
                took < limit,
                "the window{window} drew again {took:?} after {what}"
            );
        }
        let drawn = self.frames_in_of(target, STILL, COUNTED);
        println!(
            "covered: window{window}, drawn again in {took:?}, {drawn} frames in {COUNTED:?} {what}"
        );
        assert!(
            drawn >= SPINNING,
            "the window{window} drew {drawn} frames {what}"
        );
    }
}

/// How soon a covered window draws again once an event that Windows tells uncovers it: under the
/// walks made while it is held, the first two seconds after, that a missed event leaves to.
const EVENTS_TOLD: Duration = Duration::from_millis(1500);

#[test]
fn a_window_covered_by_others_holds_its_frames_and_draws_again_once_seen() {
    let mut example = Example::start("covered", &["--commands"]);
    let window = window_of(example.pid());
    // At rest, its cover's thread hears no other program's windows: one of the test's own, beside
    // it, shown and hidden again and again, wakes none of its threads.
    let [left, top, right, _] = bounds(window);
    let display = display_bounds(window);
    let beside = if right + 200 <= display[2] {
        [right + 20, top, right + 180, top + 160]
    } else {
        [left - 180, top, left - 20, top + 160]
    };
    // Windows moves the pointer in place as windows show or hide, a move told to the window under
    // it: the pointer is put over the blinking window, never over the example.
    move_mouse([(beside[0] + beside[2]) / 2, (beside[1] + beside[3]) / 2]);
    let blinking = Cover::over(beside);
    let rest = std::sync::atomic::AtomicBool::new(false);
    let rested = std::thread::scope(|scope| {
        scope.spawn(|| {
            while !rest.load(std::sync::atomic::Ordering::Relaxed) {
                blinking.show(false);
                std::thread::sleep(Duration::from_millis(250));
                blinking.show(true);
                std::thread::sleep(Duration::from_millis(250));
            }
        });
        let rested = example.at_rest();
        rest.store(true, std::sync::atomic::Ordering::Relaxed);
        rested
    });
    drop(blinking);
    if let Err(error) = rested {
        panic!("the example woke at rest while another window blinked: {error}");
    }
    // Its rectangle, with room for the cover's invisible borders; then all but a strip of its
    // client area at its top, which the taskbar never covers.
    let [left, top, right, bottom] = bounds(window);
    let whole = [left - 40, top - 40, right + 40, bottom + 40];
    let strip_top = on_screen(window, [0.0, 0.0])[1] + 40;
    let all_but_a_strip = [left - 40, strip_top, right + 40, bottom + 40];

    let cover = Cover::over(whole);
    let mut keys = Keys::default();
    // Covered at rest, it starts to draw while a view already previews it, whose showing no event
    // told its cover's thread, which heard none at rest.
    keys.press(SCAN_ALT);
    keys.tap(SCAN_TAB);
    assert!(
        within(FOREGROUND, || shells_view().is_some()),
        "Alt+Tab shows no view within {FOREGROUND:?}"
    );
    example.command("spin", "spinning");
    example.draws("once started while Alt+Tab previews it", None);
    keys.tap(SCAN_ESCAPE);
    keys.release(SCAN_ALT);
    example.holds("under an opaque window");
    cover.place(all_but_a_strip);
    example.draws("with a strip of it seen", Some(EVENTS_TOLD));
    cover.place(whole);
    example.holds("covered again");
    // The live previews of Windows' own views show it, covered still.
    keys.press(SCAN_ALT);
    keys.tap(SCAN_TAB);
    example.draws("while Alt+Tab previews it", Some(EVENTS_TOLD));
    keys.tap(SCAN_ESCAPE);
    keys.release(SCAN_ALT);
    example.holds("once Alt+Tab went");
    // Made translucent, which Windows tells by no event: the walks made while it is held find it.
    cover.translucent(true);
    example.draws("under a translucent window", None);
    // Opaque again, hidden, then shown.
    cover.translucent(false);
    cover.show(false);
    cover.show(true);
    example.holds("under the window shown again");
    cover.show(false);
    example.draws("once the window hid", Some(EVENTS_TOLD));
    cover.show(true);
    example.holds("under the window shown once more");
    drop(cover);
    example.draws("once the window closed", Some(EVENTS_TOLD));

    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

/// The window of the process `pid` titled `title`, waited for 60 s at most.
fn window_titled(pid: u32, title: &str) -> HWND {
    struct Search<'a> {
        pid: u32,
        title: &'a str,
        found: HWND,
    }
    unsafe extern "system" fn each(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY: the search given below, live during the enumeration.
        let search = unsafe { &mut *(search as *mut Search<'_>) };
        let mut pid = 0;
        // SAFETY: a window that the system enumerates, and a live id that the call writes.
        unsafe { GetWindowThreadProcessId(window, &raw mut pid) };
        if pid == search.pid && window_title(window) == search.title {
            search.found = window;
            return 0;
        }
        1
    }
    let deadline = Instant::now() + SETTLE;
    loop {
        let mut search = Search {
            pid,
            title,
            found: std::ptr::null_mut(),
        };
        // SAFETY: the callback above, given the live search.
        unsafe { EnumWindows(Some(each), (&raw mut search) as LPARAM) };
        if !search.found.is_null() {
            return search.found;
        }
        assert!(
            Instant::now() < deadline,
            "the example shows no window {title:?} within {SETTLE:?}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Puts the mouse on the primary screen where none of `windows` lies: Windows moves the pointer in
/// place as a window shows, hides or moves, a move told to the window under it, which would wake
/// it, or release it from a cover.
fn park_mouse_away_from(windows: &[HWND]) {
    // SAFETY: plain reads of the screen's size.
    let size = unsafe { [GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)] };
    let under = |point: [i32; 2]| {
        windows.iter().any(|&window| {
            let [left, top, right, bottom] = bounds(window);
            (left..right).contains(&point[0]) && (top..bottom).contains(&point[1])
        })
    };
    let away = [
        [size[0] - 8, size[1] / 2],
        [8, size[1] / 2],
        [size[0] / 2, 8],
        [size[0] - 8, 8],
        [8, 8],
    ]
    .into_iter()
    .find(|&point| !under(point))
    .expect("a point of the screen that no window of the example covers");
    move_mouse(away);
}

/// How many threads of the process `pid` are named `name`.
fn threads_named(pid: u32, name: &str) -> usize {
    threads(pid)
        .keys()
        .filter(|&&tid| thread_name(tid) == name)
        .count()
}

impl Example {
    /// Opens its second window, `opened window 1`, and starts its endless bar of progress in both:
    /// the first window's handle and the second's, each drawing.
    fn two_windows_spinning(&mut self) -> (HWND, HWND) {
        let first = window_titled(self.pid(), "uwui application");
        self.command("window", "opened window 1");
        let second = window_titled(self.pid(), "uwui application 1");
        park_mouse_away_from(&[first, second]);
        let before = [0, 1].map(|target| self.frames_of(Some(target)));
        self.command("spin", "spinning");
        for target in [0, 1] {
            self.drawn_after_of(Some(target), before[target as usize], "the bar of progress");
        }
        (first, second)
    }
}

#[test]
fn two_windows_rest_and_the_program_hears_a_wake_and_ctrl_break_once_its_first_closed() {
    let mut example = Example::start("windows-wake", &["--commands"]);
    let first = window_titled(example.pid(), "uwui application");
    example.command("window", "opened window 1");
    let second = window_titled(example.pid(), "uwui application 1");
    park_mouse_away_from(&[first, second]);
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest with two windows: {error}");
    }
    // The first closed: the second goes on alone, at rest.
    example.command("close 0", "closing window 0");
    example.told_within_ten_seconds("window 0 closed", "the first window was not closed");
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest once its first window closed: {error}");
    }
    // A command, which the waker brings, opens a third window.
    example.command("window", "opened window 2");
    let third = window_titled(example.pid(), "uwui application 2");
    park_mouse_away_from(&[second, third]);
    // At rest first, so that only the termination's wake can turn the loop.
    if let Err(error) = example.at_rest() {
        panic!("the example is not at rest with its second and third windows: {error}");
    }
    // One question for the whole program, its two windows open.
    // SAFETY: the example's own process group, which `spawn` made.
    let sent = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, example.pid()) };
    assert_ne!(sent, 0, "Ctrl+Break was not sent");
    assert_eq!(
        example.ended(),
        (
            true,
            ["closing asked", "stopped", "dropped"]
                .map(str::to_owned)
                .to_vec()
        ),
        "Ctrl+Break was not asked once for every window"
    );
}

#[test]
fn two_windows_draw_while_one_is_dragged_and_one_closed_within_its_drag_lets_the_other_draw() {
    assert!(
        drag_full_windows(),
        "Windows moves an outline, not the window, while its title is dragged: turn on \"Show \
         window contents while dragging\", or set UWUI_TEST_SETS_DRAG_FULL_WINDOWS=1 on a \
         throwaway machine"
    );
    let mut example = Example::start("drag", &["--commands"]);
    let (first, second) = example.two_windows_spinning();
    // Each turn longer than a refresh, as WARP's are on a slow runner: the next refresh's message
    // waits at the end of each, which Windows reads before the mouse's moves.
    example.command("slow", "slowing");
    // The second on the right of the first, its title in reach, away from the screen's edges,
    // which would snap it.
    let [_, top, right, _] = bounds(first);
    // SAFETY: the example's live window, moved and neither sized nor raised.
    unsafe {
        SetWindowPos(
            second,
            std::ptr::null_mut(),
            (right - 200).max(40),
            top + 60,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    // On the caption of uwui's bar, well left of its buttons.
    let title = on_screen(second, [100.0, f64::from(BAR_HEIGHT) / 2.0]);
    move_mouse(title);
    std::thread::sleep(Duration::from_millis(300));
    let placed = bounds(second);
    left_button(true);
    let held = Held { at: title };
    // Past Windows' threshold at once, in one direction, which no shake of the window reads.
    let at = drag(held.at, 48);
    let moved = within_two_seconds(|| bounds(second) != placed);
    if !moved {
        // What lay around, then whether it moved later, and how the windows drew meanwhile.
        let around = format!(
            "under the title {}, the foreground {}, the second window's thread {}, {}",
            described(window_at(title)),
            foreground(),
            gui_thread(second),
            cursor_shown()
        );
        let frames = [0, 1].map(|target| example.frames_of(Some(target)));
        let start = Instant::now();
        let later =
            within(Duration::from_secs(10), || bounds(second) != placed).then(|| start.elapsed());
        let drawn = [0, 1].map(|target| example.frames_of(Some(target)) - frames[target as usize]);
        panic!(
            "the drag of the title from {title:?} to {at:?} did not move the second window within \
             2 s: {around}; moved {later:?} later, the windows drawing {drawn:?} frames meanwhile"
        );
    }
    // Held still: no message comes to the dragged window, only the layer's own turn the host.
    std::thread::sleep(Duration::from_millis(300));
    let before = [0, 1].map(|target| example.frames_of(Some(target)));
    let both = within(Duration::from_secs(10), || {
        [0, 1]
            .iter()
            .all(|&target| example.frames_of(Some(target)) >= before[target as usize] + SPINNING)
    });
    let during = [0, 1].map(|target| example.frames_of(Some(target)) - before[target as usize]);
    println!("dragged: {during:?} frames of each window, the button held still");
    assert!(
        both,
        "the windows drew {during:?} frames while the second was dragged"
    );
    // The drag still runs: a nudge moves the window, whose frames were counted within it.
    let placed = bounds(second);
    let at = drag(at, 6);
    assert!(
        within_two_seconds(|| bounds(second) != placed),
        "the drag had ended at {at:?} before the frames were counted"
    );
    // Closed from within its own drag: the first draws on, the button still held.
    example.command("close 1", "closing window 1");
    example.told_within_ten_seconds("window 1 closed", "the second window was not closed");
    let before = example.frames_of(Some(0));
    let drew = within(Duration::from_secs(10), || {
        example.frames_of(Some(0)) >= before + SPINNING
    });
    drop(held);
    assert!(
        drew,
        "the first window drew {} frames once the second closed within its drag",
        example.frames_of(Some(0)) - before
    );
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

#[test]
fn each_window_is_held_while_covered_one_cover_thread_for_both() {
    let mut example = Example::start("covered-two", &["--commands"]);
    let (first, second) = example.two_windows_spinning();
    // One display on the runner: one thread of its vertical blank for both windows, and one
    // cover's thread for the process.
    let pid = example.pid();
    assert_eq!(threads_named(pid, "uwui cover"), 1, "the cover's threads");
    assert_eq!(threads_named(pid, "uwui signal"), 1, "the signal's threads");

    // A window of the test's own over both.
    let union = |a: [i32; 4], b: [i32; 4]| {
        [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]
    };
    let [left, top, right, bottom] = union(bounds(first), bounds(second));
    let cover = Cover::over([left - 40, top - 40, right + 40, bottom + 40]);
    example.holds_of(Some(0), "under an opaque window");
    example.holds_of(Some(1), "under an opaque window");
    // Both counted as the cover goes, each timed from then, so that each draws again within the
    // bound.
    let before = [0, 1].map(|target| example.frames_of(Some(target)));
    let uncovered = Instant::now();
    drop(cover);
    for target in [0, 1] {
        example.drawn_after_of(
            Some(target),
            before[target as usize],
            "once the window closed",
        );
        let took = uncovered.elapsed();
        println!("covered: window {target}, drawn again in {took:?} once the window closed");
        assert!(
            took < EVENTS_TOLD,
            "the window {target} drew again {took:?} after its cover closed"
        );
    }

    // The second over the whole first: the program's own window covers.
    let [left, top, right, bottom] = bounds(first);
    // SAFETY: the example's live window, raised, placed and sized, not activated.
    unsafe {
        SetWindowPos(
            second,
            std::ptr::null_mut(),
            left - 40,
            top - 40,
            right - left + 80,
            bottom - top + 80,
            SWP_NOACTIVATE,
        );
    }
    park_mouse_away_from(&[first, second]);
    example.holds_of(Some(0), "under the program's other window");
    let drawn = example.frames_in_of(Some(1), Duration::ZERO, COUNTED);
    assert!(
        drawn >= SPINNING,
        "the window over the other drew {drawn} frames in {COUNTED:?}"
    );
    // Moved away, to the left of where the first lies.
    // SAFETY: as above.
    unsafe {
        SetWindowPos(
            second,
            std::ptr::null_mut(),
            0,
            0,
            360,
            240,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    park_mouse_away_from(&[first, second]);
    example.draws_of(
        Some(0),
        "once the program's other window moved away",
        Some(EVENTS_TOLD),
    );

    // The second minimized: it draws nothing, though the first draws on the same display.
    // SAFETY: the example's live window, minimized without its activation.
    unsafe { ShowWindow(second, SW_SHOWMINNOACTIVE) };
    example.holds_of(Some(1), "minimized beside a window that draws");
    let drawn = example.frames_in_of(Some(0), Duration::ZERO, COUNTED);
    assert!(
        drawn >= SPINNING,
        "the first window drew {drawn} frames in {COUNTED:?} beside the minimized one"
    );

    // Each closed as its close button closes it: the second, minimized, the last, ends the run.
    let close = |window: HWND| {
        // SAFETY: the example's live window, given a message without pointers.
        let posted = unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
        assert_ne!(posted, 0, "WM_CLOSE was not posted");
    };
    close(first);
    example.told_within_ten_seconds("window 0 closed", "the first window was not closed");
    close(second);
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

#[test]
fn a_resume_that_windows_tells_is_told_at_once_from_its_suspends_notice() {
    let example = Example::start("resume", &[]);
    window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    // The clocks go alike, as they may on Modern Standby: the time since the suspend's notice.
    example.post(WM_POWERBROADCAST, PBT_APMSUSPEND as usize, 0);
    std::thread::sleep(Duration::from_millis(1500));
    example.post(WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC as usize, 0);
    example.told_within_ten_seconds("resumed after 1 s", "the resume was not told");
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

/// The names of the files of `directory` that start with `start`.
fn files_named(directory: &std::path::Path, start: &str) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(start))
        .collect()
}

#[test]
fn the_sessions_end_stops_the_application_and_ends_the_process() {
    let example = Example::start("session-end", &[]);
    window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    assert_eq!(
        example.send(WM_QUERYENDSESSION, 0, 0),
        Some(1),
        "the session's end was held back"
    );
    // The process ends within the message: its answer, if one comes, is not the window's.
    let answer = example.send(WM_ENDSESSION, 1, 0);
    let crashes = example.crashes.clone();
    let (code, lines) = example.ended_with();
    println!("session's end: answered {answer:?}");
    assert_eq!(code, Some(0), "the process did not end with success");
    assert_eq!(
        lines,
        ["stopped"].map(str::to_owned).to_vec(),
        "the application was not stopped alone, without being asked nor dropped"
    );
    // A clean end: its marker gone, the run counted without a crash.
    let left = files_named(&crashes, "session-");
    assert!(left.is_empty(), "the session's end left a marker: {left:?}");
    let hours = std::fs::read_to_string(crashes.join("hours")).expect("the tally reads");
    assert!(
        hours.ends_with("sessions 1\ncrashes 0\n"),
        "the session's end was not counted as a clean run: {hours}"
    );
}

#[test]
fn a_stop_that_panics_as_the_session_ends_is_a_crash() {
    let example = Example::start("session-end-panic", &["--panic-in", "stop"]);
    window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    example.send(WM_ENDSESSION, 1, 0);
    let crashes = example.crashes.clone();
    let (code, lines) = example.ended_with();
    assert_eq!(
        code,
        Some(101),
        "the process did not end with EXIT_PANICKED"
    );
    assert!(lines.is_empty(), "the application wrote {lines:?}");
    assert_eq!(
        files_named(&crashes, "session-").len(),
        1,
        "the panic left no marker"
    );
    assert_eq!(
        files_named(&crashes, "crash-").len(),
        1,
        "the panic wrote no report"
    );
}

#[test]
fn an_installers_end_of_the_application_ends_its_run_as_a_close_does() {
    let example = Example::start("restart-manager", &[]);
    window_of(example.pid());
    if let Err(error) = example.settled() {
        panic!("the example is not still after its start: {error}");
    }
    assert_eq!(
        example.send(WM_QUERYENDSESSION, 0, ENDSESSION_CLOSEAPP as isize),
        Some(1)
    );
    assert_eq!(
        example.send(WM_ENDSESSION, 1, ENDSESSION_CLOSEAPP as isize),
        Some(0)
    );
    assert_eq!(
        example.ended(),
        (true, ["stopped", "dropped"].map(str::to_owned).to_vec()),
        "the application was not stopped, then dropped, with success"
    );
}
