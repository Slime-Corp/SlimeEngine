//! The `application` example on macOS, on the display that the session shows, opened as a person
//! opens an application: in a bundle of its own, by the system's `open`, its main thread at the
//! priority of an application in front, which a program started by a shell in the background, as
//! CI's, does not have.
//!
//! - It starts, draws and rests, none of its threads running for 10 s
//!   (`docs/adr/0185-rest-checked-in-ci.md`); the mouse put on its button *Add* hovers it, which
//!   draws frames, and it rests again; its wheel scrolls the list; a click on the window's close
//!   button asks it to close, which ends it.
//! - Its endless bar of progress draws at the display's rate, and it draws while its window is
//!   resized by its border, the button held, down to its smallest size and no smaller, never still
//!   for long; the screen itself, captured, shows the interface up to the border held.
//! - macOS's own buttons zoom the window and back, minimize it, and give it the whole display: it
//!   draws after each. Asked the same by itself, it shows its interface whole in every capture made
//!   while the system animates it.
//! - Each later window opens below and right of the one in use, and closes alone; one closed while
//!   the person drags it by its title goes once they let go; the others draw on.
//! - Made to stay open without a window, it rests so, and opens one again as its icon in the Dock is
//!   clicked, which `open` does too.
//! - The keys of its menu bar hide it, minimize, fill the display, close and quit.
//! - The cursor takes the text's shape over a field. A trackpad's two fingers scroll the list, and so
//!   does their momentum, then it rests.
//! - SIGTERM ends it with success, as a program without a bundle too, and while the person holds
//!   its border or its title; the Dock's Quit asks it, and an application that keeps its window
//!   stays, asked twice; a quit that the system asks as it restarts, sent here by the test, stops
//!   it and ends its process at once; a panic in its step ends it with 101.
//! - Its GPU device lost on purpose, then its surface, it draws again after each, then rests; so too
//!   while its border is dragged.
//! - Windows opened, resized and closed over and over leave none of their images in its memory.
//! - Where it is built with the feature `agents`, as this test then is, as CI builds both, an agent
//!   attaches to it as the person allows it, by the mouse.
//!
//! The example is built first, `cargo build -p uwui-desktop --features agents --example
//! application`, and the tests run one at a time, `-- --test-threads=1`: they share the mouse. They
//! click where the example's window lies on the session's display, in whatever lies over it then:
//! for a hosted machine, or a session where nothing else is touched meanwhile. Each run keeps its
//! state and its trace in a directory of the test's own. Metal's validation, which the variables
//! `MTL_…` of the tests' environment turn on (`MTL_DEBUG_LAYER=1`), is the example's too: it stops the
//! example at a wrong call.
//!
//! A program at rest leaves its waits for nothing: macOS counts each thread's time on the processor
//! (`proc_pidinfo`), which reading does not wake. macOS itself wakes any program with a window, uwui
//! or not (`docs/measurements.md`, "What wakes a program at rest on macOS"): for the 30 s after its
//! launch and once 30 s after its surface is made again, to tell that its images showed; and now and
//! then for its news, another program that starts, a preference that changes. So the 16 s in a row
//! where nothing may run are sought from whichever wake they follow, within a limit: a program that
//! wakes by itself more often, or draws, never gives them; one that wakes less often could pass. What
//! ran before is written, each thread with its name.
//!
//! Once in 276 launches, macOS 26 never said what became of an image given to show, and its own
//! framework that counts them, `FramePacing`, ticked once a second for as long as it was watched. Past
//! the limit, such ticks alone are let be, and only while `FramePacing` still counts an image as in
//! flight, which the system's `heap` tells. They run on the system's worker threads, which have no name;
//! what is uwui's runs on the main thread or on a thread that it names, and must be still for the 16 s
//! all the same.

#![cfg(target_os = "macos")]
#![expect(unsafe_code, reason = "macOS' calls, through objc2 and its C library")]

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{ClassType, msg_send};
use objc2_app_kit::{NSApplication, NSCursor, NSRunningApplication};
use objc2_core_foundation::{CFArray, CFRetained, CGPoint};
use objc2_core_graphics::{
    CGDisplayBounds, CGDisplayCopyDisplayMode, CGDisplayMode, CGEvent, CGEventField, CGEventFlags,
    CGEventTapLocation, CGEventType, CGMainDisplayID, CGMouseButton, CGScrollEventUnit,
    CGWindowListCopyWindowInfo, CGWindowListOption,
};
use objc2_foundation::{
    NSAppleEventDescriptor, NSArray, NSDictionary, NSError, NSNumber, NSString,
};

mod common;

use common::{ADD, example, traced};

/// How long the example may take to start.
const START: Duration = Duration::from_secs(30);
/// How long what it does may go on drawing, before it is watched.
const DRAWS: Duration = Duration::from_secs(3);
/// How long macOS may wake it to tell that its images showed, after its launch and after its surface
/// is made again: some 30 s after each, but for the image that it never tells
/// ([`image_in_flight`]).
const RECORDS: Duration = Duration::from_secs(60);
/// How long it may take to be still, once that is over.
const SETTLE: Duration = Duration::from_secs(30);
/// How long nothing of it may run, in a row, for it to be at rest.
const REST: Duration = Duration::from_secs(16);
/// How much longer than to be still it may take to begin its rest, for macOS's news in between.
const NEWS: Duration = Duration::from_secs(48);
/// How long it must be still to count as settled: longer than a worker thread of the system's stays
/// idle before it ends.
const STILL: Duration = Duration::from_secs(6);
/// The time between two readings of its threads.
const LOOK: Duration = Duration::from_millis(250);
/// How long what the example does may take.
const PATIENCE: Duration = Duration::from_secs(10);
/// The height of the example's content as it opens, in logical pixels.
const HEIGHT: f64 = 480.0;
/// The middle of the menu bar, from the display's top, in logical pixels.
const MENU_BAR: f64 = 12.0;
/// The smallest width that the example takes, in logical pixels.
const SMALLEST: f64 = 480.0;
/// The longest that it may stay without an image while it draws at each refresh: a wait for an image
/// that Core Animation holds lasts a second.
const LONGEST_GAP: Duration = Duration::from_millis(500);
/// What the example writes as it ends, asked to close.
const ENDED: [&str; 3] = ["closing asked", "stopped", "dropped"];

/// Each thread by its number, which the system gives to no later one, and which `sample` writes too,
/// and the system's log in hexadecimal.
type Threads = BTreeMap<u64, Thread>;

/// A thread, as it is read.
#[derive(Clone, Debug, PartialEq)]
struct Thread {
    name: String,
    /// Its time on the processor, in nanoseconds.
    time: u64,
}

/// What `proc_pidinfo` tells of `about` in the process `pid`, as the `flavor` asks: none for a
/// process or a thread that went.
fn process_info<T>(pid: i32, flavor: i32, about: u64) -> Option<T> {
    // SAFETY: the structures asked are numbers and arrays of numbers, for which zero is a value.
    let mut info: T = unsafe { std::mem::zeroed() };
    let size = size_of::<T>() as i32;
    // SAFETY: a live structure of the size given, which the call writes.
    let read = unsafe { libc::proc_pidinfo(pid, flavor, about, (&raw mut info).cast(), size) };
    (read > 0).then_some(info)
}

/// The memory that the system counts as the process `pid`'s, in bytes: its windows' images too.
fn footprint(pid: i32) -> u64 {
    // SAFETY: the structure asked is of numbers, for which zero is a value.
    let mut usage: libc::rusage_info_v0 = unsafe { std::mem::zeroed() };
    // SAFETY: a live structure of the kind that this flavor writes.
    let read = unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V0, (&raw mut usage).cast()) };
    assert_eq!(read, 0, "the system tells no memory of the process {pid}");
    usage.ri_phys_footprint
}

/// The threads of the process `pid`, each by its number, with what the system tells of it.
fn threads_info(pid: i32) -> Vec<(u64, libc::proc_threadinfo)> {
    /// `PROC_PIDLISTTHREADIDS` and `PROC_PIDTHREADID64INFO`, which the `libc` crate does not
    /// declare. The first is in the kernel's private header alone, so a later macOS may change it: no
    /// thread would be read then, and each test of rest would fail.
    const LIST: i32 = 28;
    const INFO: i32 = 15;
    let ids: [u64; 256] = process_info(pid, LIST, 0).unwrap_or([0; 256]);
    ids.into_iter()
        .filter(|id| *id != 0)
        .filter_map(|id| Some((id, process_info(pid, INFO, id)?)))
        .collect()
}

fn threads(pid: i32) -> Threads {
    threads_info(pid)
        .into_iter()
        .map(|(id, info)| {
            let name = info.pth_name.iter().take_while(|&&letter| letter != 0);
            let name: Vec<u8> = name.map(|letter| letter.cast_unsigned()).collect();
            let thread = Thread {
                name: String::from_utf8_lossy(&name).into_owned(),
                time: info.pth_user_time + info.pth_system_time,
            };
            (id, thread)
        })
        .collect()
}

/// The name of a thread that has none: a worker of the system's queues, or a thread that the example
/// itself made, blocked but for a command.
const UNNAMED: &str = "unnamed";

/// What ran between `before` and `after`: the name of each thread that did, that came or that ended,
/// with its number and its time meanwhile. The first is the program's main thread.
fn ran<'a>(before: &'a Threads, after: &'a Threads) -> Vec<(&'a str, String)> {
    let every: BTreeMap<_, _> = before.iter().chain(after).collect();
    let main = every.keys().next().copied();
    let told = every.iter().filter_map(|(&id, thread)| {
        let what = match (before.get(id), after.get(id)) {
            (Some(before), Some(after)) if before.time == after.time => return None,
            (Some(before), Some(after)) => microseconds(after.time.saturating_sub(before.time)),
            (None, Some(after)) => format!("came, {}", microseconds(after.time)),
            (_, None) => "ended".to_owned(),
        };
        let name = match &*thread.name {
            _ if Some(id) == main => "main",
            "" => UNNAMED,
            name => name,
        };
        Some((name, format!("{id}: {what}")))
    });
    told.collect()
}

/// Waits until nothing of the process `pid` ran for `long` in a row, which must begin by `latest`:
/// how many threads it has then, or why not. What ran meanwhile is written.
///
/// Past `latest`, it is still too where the ticks of Apple's `FramePacing` alone ran for `long`, a row
/// that began by then: threads without a name, in half of the looks at most, while an image is
/// [in flight](image_in_flight).
fn still(pid: i32, long: Duration, latest: Instant) -> Result<usize, String> {
    let start = Instant::now();
    let mut before = threads(pid);
    let mut since = start;
    // Since when nothing but threads without a name ran, and of the looks from then on, how many there
    // were and in how many some did.
    let (mut alone, mut looks, mut ticks) = (start, 0, 0);
    loop {
        if before.is_empty() {
            return Err("it ended".to_owned());
        }
        std::thread::sleep(LOOK);
        let read = Instant::now();
        let after = threads(pid);
        looks += 1;
        if after == before {
            if read.duration_since(since) >= long {
                return Ok(before.len());
            }
            continue;
        }
        let ran = ran(&before, &after);
        if ran.iter().all(|&(name, _)| name == UNNAMED) {
            ticks += 1;
        } else {
            (alone, looks, ticks) = (read, 0, 0);
        }
        let ran = ran.into_iter().map(|(name, what)| format!("{name} {what}"));
        let ran = ran.collect::<Vec<_>>().join("; ");
        println!("  ran after {:.1?}: {ran}", start.elapsed());
        let waited = read.duration_since(alone) >= long;
        if alone > latest || (read > latest && waited) {
            if alone <= latest && 2 * ticks <= looks && image_in_flight(pid) {
                println!("  still, but for {ticks} ticks of FramePacing's, an image in flight");
                return Ok(after.len());
            }
            return Err(format!("not {long:?} without a thread that ran, {ran}"));
        }
        before = after;
        since = read;
    }
}

/// Whether Apple's `FramePacing`, within the process `pid`, still counts an image that was given to
/// show as in flight, by the objects that the system's `heap` finds there: on macOS 26, it ticks until
/// Core Animation says what became of the last one, some 30 s after it was given, or never.
fn image_in_flight(pid: i32) -> bool {
    let heap = Command::new("heap").arg(pid.to_string()).output();
    heap.is_ok_and(|heap| {
        String::from_utf8_lossy(&heap.stdout).contains("FPInFlightDrawableLifetime")
    })
}

fn microseconds(nanoseconds: u64) -> String {
    format!("{} µs", nanoseconds / 1000)
}

/// What the threads of the process `pid` do for two seconds, as the system's `sample` tells: what
/// keeps the example from resting.
fn sampled(pid: i32) -> String {
    Command::new("sample")
        .args([&pid.to_string(), "2", "-mayDie"])
        .stderr(Stdio::null())
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default()
}

/// Whether AppKit wrote a state of the windows of the process `pid`, as it told the system's log.
fn state_written(pid: i32) -> bool {
    let told = Command::new("log")
        .args(["show", "--last", "10m", "--style", "compact", "--predicate"])
        .arg(format!(
            r#"processIdentifier == {pid} AND subsystem == "com.apple.AppKit""#
        ))
        .output()
        .expect("the system's log reads");
    let errors = String::from_utf8_lossy(&told.stderr);
    assert!(told.status.success(), "the system's log: {errors}");
    String::from_utf8_lossy(&told.stdout).contains("flushAllChanges")
}

/// The person's own setting that has AppKit keep the state of the windows of the application that
/// [`Example::open`] names after a run, taken back as this is dropped.
struct StateKept(String);

impl StateKept {
    fn of(run: &str) -> Self {
        let application = format!("dev.uwui.test.{run}");
        let kept = Command::new("defaults")
            .args(["write", &application, "ApplePersistence", "-bool", "YES"])
            .status();
        assert!(kept.is_ok_and(|status| status.success()), "not set");
        Self(application)
    }
}

impl Drop for StateKept {
    fn drop(&mut self) {
        let _ = Command::new("defaults").args(["delete", &self.0]).status();
    }
}

/// The process whose executable is `path`, if it runs.
fn process_of(path: &Path) -> Option<i32> {
    let mut pids = [0_i32; 4096];
    // SAFETY: a live array of the size given, which the call writes.
    let count =
        unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), size_of_val(&pids) as i32) };
    let count = usize::try_from(count).unwrap_or(0).min(pids.len());
    pids[..count].iter().copied().find(|&pid| {
        let mut name = [0_u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        // SAFETY: a live array of the size given, which the call writes.
        let read = unsafe { libc::proc_pidpath(pid, name.as_mut_ptr().cast(), name.len() as u32) };
        let read = usize::try_from(read).unwrap_or(0);
        std::str::from_utf8(&name[..read]).is_ok_and(|name| Path::new(name) == path)
    })
}

/// Whether the process `pid` runs, a zombie apart.
fn runs(pid: i32) -> bool {
    process_info::<libc::proc_bsdinfo>(pid, libc::PROC_PIDTBSDINFO, 0)
        .is_some_and(|info| info.pbi_status != libc::SZOMB)
}

fn signal(pid: i32, signal: i32) {
    // SAFETY: a call without pointers, to a process that the test started.
    unsafe { libc::kill(pid, signal) };
}

/// The physical pixels of a logical one on the main display.
fn scale() -> f64 {
    let mode = CGDisplayCopyDisplayMode(CGMainDisplayID()).expect("the display's mode");
    let mode = Some(&*mode);
    CGDisplayMode::pixel_width(mode) as f64 / CGDisplayMode::width(mode) as f64
}

/// A window's frame, its title bar included, in logical pixels from the main display's top left.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Frame {
    /// Whether it holds the point `at` of the display.
    fn holds(&self, at: [f64; 2]) -> bool {
        (self.x..self.x + self.width).contains(&at[0])
            && (self.y..self.y + self.height).contains(&at[1])
    }
}

/// The frame of the frontmost window of the process `pid` that is on the display, if it has one.
fn frame_of(pid: i32) -> Option<Frame> {
    frames_of(pid).first().copied()
}

/// The frames of the windows of the process `pid` that are on the display, the frontmost first: its
/// own, not those that AppKit gives it above, a menu or a tooltip, nor the title bar that it keeps
/// past the display's top for a window in full screen.
fn frames_of(pid: i32) -> Vec<Frame> {
    let own = |shown: &Shown| shown.pid == pid && shown.layer == 0 && shown.frame.y >= 0.0;
    let shown = windows_shown().into_iter().filter(own);
    shown.map(|shown| shown.frame).collect()
}

/// A window on the display.
struct Shown {
    pid: i32,
    /// The name of the program that it belongs to.
    program: String,
    /// The layer that it lies in, 0 for an application's windows, above it for the system's.
    layer: i32,
    frame: Frame,
}

/// Every program's windows that are on the display, the frontmost first.
fn windows_shown() -> Vec<Shown> {
    let Some(list) = CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, 0) else {
        return Vec::new();
    };
    let list: CFRetained<CFArray> = list;
    // SAFETY: Core Foundation's array and Foundation's are one class, and this list's elements
    // are dictionaries whose keys are strings, as Core Graphics documents.
    let list: &NSArray<NSDictionary<NSString, AnyObject>> =
        unsafe { &*CFRetained::as_ptr(&list).as_ptr().cast() };
    let number = |of: &NSDictionary<NSString, AnyObject>, key: &str| {
        of.objectForKey(&NSString::from_str(key))?
            .downcast::<NSNumber>()
            .ok()
            .map(|number| number.doubleValue())
    };
    let shown = |window: Retained<NSDictionary<NSString, AnyObject>>| {
        let bounds = window.objectForKey(&NSString::from_str("kCGWindowBounds"))?;
        // SAFETY: a dictionary whose keys are strings, as Core Graphics documents.
        let bounds: Retained<NSDictionary<NSString, AnyObject>> =
            unsafe { Retained::cast_unchecked(bounds) };
        let program = window
            .objectForKey(&NSString::from_str("kCGWindowOwnerName"))
            .and_then(|name| name.downcast::<NSString>().ok());
        Some(Shown {
            pid: number(&window, "kCGWindowOwnerPID")? as i32,
            program: program.map(|name| name.to_string()).unwrap_or_default(),
            layer: number(&window, "kCGWindowLayer")? as i32,
            frame: Frame {
                x: number(&bounds, "X")?,
                y: number(&bounds, "Y")?,
                width: number(&bounds, "Width")?,
                height: number(&bounds, "Height")?,
            },
        })
    };
    list.iter().filter_map(shown).collect()
}

/// Part of what the display shows, as the system's `screencapture` writes it.
struct Captured {
    frame: Frame,
    size: [usize; 2],
    /// Each pixel's blue, green and red, by row from the top.
    pixels: Vec<[u8; 3]>,
}

impl Captured {
    /// What the display shows within `frame`, through the file at `path`: a bitmap, whose header
    /// says its size and how each pixel is written.
    fn of(frame: Frame, path: &Path) -> Self {
        let Frame {
            x,
            y,
            width,
            height,
        } = frame;
        let done = Command::new("screencapture")
            .args(["-x", "-t", "bmp", "-R"])
            .arg(format!("{x},{y},{width},{height}"))
            .arg(path)
            .status();
        assert!(done.is_ok_and(|status| status.success()), "no capture");
        let bitmap = fs::read(path).expect("the capture reads");
        let number = |at: usize| i32::from_le_bytes(bitmap[at..at + 4].try_into().expect("four"));
        let (start, wide, high) = (number(10) as usize, number(18) as usize, number(22));
        let bytes = usize::from(bitmap[28]) / 8;
        assert!(bytes == 3 || bytes == 4, "{bytes} bytes a pixel");
        let row = (wide * bytes).next_multiple_of(4);
        let rows = high.unsigned_abs() as usize;
        let pixels = (0..rows)
            // From the bottom, but where the height is below zero.
            .map(|at| if high < 0 { at } else { rows - 1 - at })
            .flat_map(|at| bitmap[start + at * row..][..wide * bytes].chunks_exact(bytes))
            .map(|pixel| [pixel[0], pixel[1], pixel[2]])
            .collect();
        Self {
            frame,
            size: [wide, rows],
            pixels,
        }
    }

    /// The pixel at `at`, in logical pixels from its top left.
    fn at(&self, at: [f64; 2]) -> [u8; 3] {
        let scale = self.size[0] as f64 / self.frame.width;
        let [x, y] = at.map(|side| (side * scale) as usize);
        self.pixels[y * self.size[0] + x]
    }

    /// Whether the interface shows, under a title bar `bar` high: its rows' texts, bright, on its
    /// dark ground, which reaches the window's right edge. A window without its image is light or
    /// black there, and one whose image is late shows what lies behind.
    fn shows_the_interface(&self, bar: f64) -> Result<(), String> {
        let dark = |pixel: [u8; 3]| pixel.iter().all(|side| (12..90).contains(side));
        for at in self.along_the_edge(bar) {
            let pixel = self.at(at);
            if !dark(pixel) {
                return Err(format!("{pixel:?} at {at:?}"));
            }
        }
        let bright = (0..100 * 300)
            .map(|at| [f64::from(at % 100) + 15.0, bar + 60.0 + f64::from(at / 100)])
            .filter(|&at| self.at(at).iter().all(|side| *side > 140))
            .count();
        if bright < 200 {
            return Err(format!("no texts: {bright} bright pixels"));
        }
        Ok(())
    }

    /// Points of the list by the window's right edge, where it holds no text.
    fn along_the_edge(&self, bar: f64) -> [[f64; 2]; 3] {
        [4.0, 60.0, 200.0].map(|from_edge| [self.frame.width - from_edge, bar + 300.0])
    }

    /// Of a capture of the whole display, each point by the right edge that is too bright for the
    /// desktop and the interface, with its pixel.
    fn bare(&self) -> Vec<([f64; 2], [u8; 3])> {
        let points = [4.0, 60.0, 120.0].map(|from_edge| [self.frame.width - from_edge, 400.0]);
        let points = points.map(|at| (at, self.at(at)));
        let bright = |&(_, pixel): &([f64; 2], [u8; 3])| pixel.iter().any(|side| *side >= 90);
        points.into_iter().filter(bright).collect()
    }
}

fn post(kind: CGEventType, at: [f64; 2]) {
    post_with(kind, at, CGEventFlags::empty());
}

/// Posts the mouse's event with the modifiers of `flags` held.
fn post_with(kind: CGEventType, at: [f64; 2], flags: CGEventFlags) {
    let at = CGPoint::new(at[0], at[1]);
    let event = CGEvent::new_mouse_event(None, kind, at, CGMouseButton::Left);
    CGEvent::set_flags(event.as_deref(), flags);
    CGEvent::post(CGEventTapLocation::HIDEventTap, event.as_deref());
}

fn click(at: [f64; 2]) {
    click_with(at, CGEventFlags::empty());
}

fn click_with(at: [f64; 2], flags: CGEventFlags) {
    post_with(CGEventType::MouseMoved, at, flags);
    std::thread::sleep(Duration::from_millis(200));
    post_with(CGEventType::LeftMouseDown, at, flags);
    std::thread::sleep(Duration::from_millis(80));
    post_with(CGEventType::LeftMouseUp, at, flags);
}

/// Taps the key of the code `key`, one of a keyboard's places, with the modifiers of `flags` held.
fn tap(key: u16, flags: CGEventFlags) {
    for down in [true, false] {
        let event = CGEvent::new_keyboard_event(None, key, down);
        CGEvent::set_flags(event.as_deref(), flags);
        CGEvent::post(CGEventTapLocation::HIDEventTap, event.as_deref());
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The places of the keys W, Q, H, M and F.
const KEY_W: u16 = 13;
const KEY_Q: u16 = 12;
const KEY_H: u16 = 4;
const KEY_M: u16 = 46;
const KEY_F: u16 = 3;

/// The cursor that the display shows.
#[expect(deprecated, reason = "no other call reads another program's cursor")]
fn cursor_shown() -> Option<Cursor> {
    let cursor = NSCursor::currentSystemCursor()?;
    let (size, at) = (cursor.image().size(), cursor.hotSpot());
    Some(Cursor {
        size: [size.width, size.height],
        at: [at.x, at.y],
    })
}

/// A cursor: its image's size, and the point of it that points.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cursor {
    size: [f64; 2],
    at: [f64; 2],
}

/// The mouse's button held on a window's border or title, let go of as this is dropped.
struct Held {
    at: [f64; 2],
}

impl Held {
    /// Presses the button on the right border of the window at `frame`, halfway down.
    fn right_border(frame: Frame) -> Self {
        Self::press([frame.x + frame.width, frame.y + frame.height / 2.0])
    }

    /// Presses the button on the title bar, `bar` high, of the window at `frame`, right of its
    /// title.
    fn title(frame: Frame, bar: f64) -> Self {
        Self::press([frame.x + frame.width * 0.9, frame.y + bar / 2.0])
    }

    fn press(at: [f64; 2]) -> Self {
        post(CGEventType::MouseMoved, at);
        std::thread::sleep(Duration::from_millis(500));
        post(CGEventType::LeftMouseDown, at);
        std::thread::sleep(Duration::from_millis(100));
        Self { at }
    }

    /// Drags it `by` logical pixels across, in `steps`, one each 8 ms.
    fn drag(&mut self, by: f64, steps: u32) {
        let from = self.at[0];
        for step in 1..=steps {
            self.at[0] = from + by * f64::from(step) / f64::from(steps);
            post(CGEventType::LeftMouseDragged, self.at);
            std::thread::sleep(Duration::from_millis(8));
        }
    }

    /// Drags it up into the menu bar, as [`Held::drag`] does.
    fn drag_to_menu_bar(&mut self) {
        let from = self.at[1];
        for step in 1..=20 {
            self.at[1] = from + (MENU_BAR - from) * f64::from(step) / 20.0;
            post(CGEventType::LeftMouseDragged, self.at);
            std::thread::sleep(Duration::from_millis(8));
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        post(CGEventType::LeftMouseUp, self.at);
    }
}

/// Waits for `done`, for at most [`PATIENCE`].
fn within_patience(mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + PATIENCE;
    while !done() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// The example running as an application, its output's lines as they come.
struct Example {
    pid: i32,
    /// Where it runs: its bundle, its state and what it writes.
    directory: PathBuf,
    bundle: PathBuf,
    lines: mpsc::Receiver<String>,
    trace: PathBuf,
    /// Its standard input, a named pipe that the test holds open.
    commands: File,
    /// The height of its window's title bar, in logical pixels.
    bar: f64,
    /// When its surface was last made: as it was opened, or after a loss.
    surfaced: Instant,
}

impl Example {
    /// Opens the example, which takes commands, as the application of a bundle named after `run`,
    /// and waits for its first line and its window.
    fn open(run: &str) -> Self {
        let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("macos-{run}"));
        let _ = fs::remove_dir_all(&directory);
        let contents = directory.join(format!("uwui {run}.app")).join("Contents");
        fs::create_dir_all(contents.join("MacOS")).expect("the bundle's directory");
        // The paths that the system gives back hold no link.
        let directory = directory.canonicalize().expect("the test's directory");
        let bundle = directory.join(format!("uwui {run}.app"));
        let program = bundle.join("Contents/MacOS/application");
        fs::copy(example("application"), &program).expect("the example is copied");
        fs::write(
            contents.join("Info.plist"),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>application</string>
<key>CFBundleIdentifier</key><string>dev.uwui.test.{run}</string>
<key>CFBundleName</key><string>uwui {run}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
"#
            ),
        )
        .expect("the bundle's description");
        let state = directory.join("state");
        fs::create_dir_all(&state).expect("the state's directory");
        let trace = directory.join("trace.json");
        let (input, output, errors) = (
            directory.join("input"),
            directory.join("output"),
            directory.join("errors"),
        );
        fs::write(&output, "").expect("the output's file");
        fs::write(&errors, "").expect("the errors' file");
        let made = Command::new("mkfifo").arg(&input).status();
        assert!(made.is_ok_and(|status| status.success()), "no named pipe");
        // Read too, so that opening it waits for no reader.
        let commands = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&input)
            .expect("the named pipe opens");
        // The system gives an application none of the environment of what opens it.
        let validation = std::env::vars()
            .filter(|(name, _)| name.starts_with("MTL_"))
            .flat_map(|(name, value)| ["--env".to_owned(), format!("{name}={value}")]);
        let surfaced = Instant::now();
        let started = Command::new("open")
            .arg("-n")
            .arg("--stdin")
            .arg(&input)
            .arg("--stdout")
            .arg(&output)
            .arg("--stderr")
            .arg(&errors)
            .arg("--env")
            .arg(format!("UWUI_TRACE={}", trace.display()))
            .arg("--env")
            .arg(format!("XDG_STATE_HOME={}", state.display()))
            .args(validation)
            .arg(&bundle)
            .args(["--args", "--commands"])
            .status();
        assert!(
            started.is_ok_and(|status| status.success()),
            "the system did not open the example"
        );
        let mut pid = None;
        assert!(
            within_patience(|| {
                pid = process_of(&program);
                pid.is_some()
            }),
            "the example's process never showed: {}",
            fs::read_to_string(&errors).unwrap_or_default()
        );
        let pid = pid.expect("found above");
        let lines = lines_of(&output, pid);
        let mut example = Self {
            pid,
            directory,
            bundle,
            lines,
            trace,
            commands,
            bar: 0.0,
            surfaced,
        };
        let started = example.lines.recv_timeout(START);
        assert_eq!(
            started.as_deref(),
            Ok("started"),
            "the example did not start: {}",
            fs::read_to_string(&errors).unwrap_or_default()
        );
        example.bar = example.frame().height - HEIGHT;
        example
    }

    /// The frame of its window, waited for.
    fn frame(&self) -> Frame {
        let mut frame = None;
        within_patience(|| {
            frame = frame_of(self.pid);
            frame.is_some()
        });
        frame.expect("the example shows a window")
    }

    /// The point `at` of its window's content, in logical pixels, on the display.
    fn on_display(&self, at: [f64; 2]) -> [f64; 2] {
        let frame = self.frame();
        [frame.x + at[0], frame.y + self.bar + at[1]]
    }

    fn frames(&self) -> usize {
        traced(&self.read_trace(), "frame")
    }

    /// The longest time between two of its frames that follow each other, from its frame numbered
    /// `first`.
    fn longest_gap(&self, first: usize) -> Duration {
        let trace = self.read_trace();
        let times: Vec<f64> = trace
            .lines()
            .filter(|line| line.contains(r#""name":"frame","#))
            .filter_map(|line| {
                line.split_once(r#""ts":"#)?
                    .1
                    .split(',')
                    .next()?
                    .parse()
                    .ok()
            })
            .skip(first)
            .collect();
        let gaps = times.windows(2).map(|pair| pair[1] - pair[0]);
        Duration::from_secs_f64(gaps.fold(0.0, f64::max) / 1e6)
    }

    /// Checks that the display shows its interface in its window, whole.
    fn shows_its_interface(&self, when: &str) {
        let captured = Captured::of(self.frame(), &self.directory.join("captured.bmp"));
        if let Err(why) = captured.shows_the_interface(self.bar) {
            panic!("the window does not show the interface {when}: {why}");
        }
    }

    /// Puts the mouse on its button *Add* then away, and waits for the frames that this draws.
    fn answers_the_mouse(&self, when: &str) {
        let before = self.frames();
        post(CGEventType::MouseMoved, self.on_display(ADD));
        self.drawn_after(before, when);
        park_mouse();
    }

    fn read_trace(&self) -> String {
        fs::read_to_string(&self.trace).unwrap_or_default()
    }

    /// When it must be still at the latest: [`SETTLE`] from now, or [`RECORDS`] after its surface was
    /// last made.
    fn still_by(&self) -> Instant {
        (Instant::now() + SETTLE).max(self.surfaced + RECORDS)
    }

    /// Waits until it stays still for [`STILL`].
    fn settled(&self) {
        if let Err(why) = still(self.pid, STILL, self.still_by()) {
            panic!("never still: {why}\n{}", sampled(self.pid));
        }
    }

    /// Waits until it rests: nothing of it runs for [`REST`] in a row, and it draws no frame from
    /// [`DRAWS`] after what it did.
    fn rests(&self, when: &str) {
        std::thread::sleep(DRAWS);
        let (start, frames) = (Instant::now(), self.frames());
        let rested = still(self.pid, REST, self.still_by() + NEWS);
        assert_eq!(self.frames(), frames, "it draws {when}");
        match rested {
            Ok(threads) => {
                let took = start.elapsed();
                println!("at rest {when} within {took:.1?}: {threads} threads watched");
            }
            Err(why) => panic!("not at rest {when}: {why}\n{}", sampled(self.pid)),
        }
    }

    /// Waits until its trace holds more frames than `before`: how long it took.
    fn drawn_after(&self, before: usize, what: &str) -> Duration {
        let start = Instant::now();
        assert!(
            within_patience(|| self.frames() > before),
            "{what} drew no frame"
        );
        start.elapsed()
    }

    /// Gives it `command` on its input: the line that it writes as it takes it.
    fn asked(&mut self, command: &str) -> String {
        writeln!(self.commands, "{command}").expect("the command is written");
        self.line(command)
    }

    fn command(&mut self, command: &str, taken: &str) {
        assert_eq!(self.asked(command), taken, "{command:?} not taken");
    }

    /// Its next line, waited for after `what`.
    fn line(&self, what: &str) -> String {
        self.lines
            .recv_timeout(PATIENCE)
            .unwrap_or_else(|_| panic!("the example wrote nothing after {what:?}"))
    }

    /// Waits for it to end: its last lines.
    fn ended(self) -> Vec<String> {
        assert!(
            within_patience(|| !runs(self.pid)),
            "the example did not end: {:?}",
            self.lines.try_iter().collect::<Vec<_>>()
        );
        self.lines.iter().collect()
    }

    /// Opens it again, as a click on its icon in the Dock does.
    fn open_again(&self) {
        let opened = Command::new("open").arg(&self.bundle).status();
        assert!(
            opened.is_ok_and(|status| status.success()),
            "not opened again"
        );
    }

    /// Waits until its frontmost window is as `wanted` asks, then stays so while an animation of the
    /// system's would last: its frame.
    fn framed(&self, what: &str, wanted: impl Fn(Frame) -> bool) -> Frame {
        let mut frame = None;
        let reached = within_patience(|| {
            frame = frame_of(self.pid);
            frame.is_some_and(&wanted)
        });
        assert!(reached, "{what}: {frame:?}");
        std::thread::sleep(Duration::from_secs(1));
        let frame = self.frame();
        assert!(wanted(frame), "{what}, a second later: {frame:?}");
        frame
    }

    /// Its frames in the next second.
    fn frames_in_a_second(&self) -> usize {
        let before = self.frames();
        std::thread::sleep(Duration::from_secs(1));
        self.frames() - before
    }

    /// Checks what the display shows for a second and a half, as the system takes the window from a
    /// size to another: on the right of the display, past the window as it opens, the desktop or the
    /// interface, both dark, and never the light ground of a window whose image does not cover it.
    /// Gives how many captures began within the system's animation, half a second and more.
    fn stays_drawn(&self, what: &str) -> usize {
        let start = Instant::now();
        let mut captures = Vec::new();
        while start.elapsed() < Duration::from_millis(1500) {
            let at = start.elapsed().as_millis();
            let captured = self.display();
            let bare = captured.bare();
            assert!(bare.is_empty(), "{what}: {bare:?} {at} ms after, or later");
            captures.push(at);
        }
        println!("{what}: drawn whole in the captures begun after {captures:?} ms");
        let animated = captures.iter().filter(|&&at| (1..700).contains(&at));
        animated.count()
    }

    /// What the whole display shows.
    fn display(&self) -> Captured {
        let display = CGDisplayBounds(CGMainDisplayID()).size;
        let whole = Frame {
            x: 0.0,
            y: 0.0,
            width: display.width,
            height: display.height,
        };
        Captured::of(whole, &self.directory.join("captured.bmp"))
    }

    /// Asks it to quit, as the Dock does.
    fn quit(&self) {
        let application = NSRunningApplication::runningApplicationWithProcessIdentifier(self.pid)
            .expect("the example is an application");
        assert!(application.terminate(), "the quit was not sent");
    }
}

impl Drop for Example {
    /// Ends the example if the test fails before it does.
    fn drop(&mut self) {
        if runs(self.pid) {
            signal(self.pid, libc::SIGKILL);
        }
    }
}

/// The lines that the process `pid` writes in the file at `path`, as they come, until it ends.
fn lines_of(path: &Path, pid: i32) -> mpsc::Receiver<String> {
    let (send, lines) = mpsc::channel();
    let mut output = BufReader::new(File::open(path).expect("the output opens"));
    std::thread::spawn(move || {
        let mut line = String::new();
        loop {
            // Read before the file's end is, so that nothing written before its end is lost.
            let running = runs(pid);
            while output.read_line(&mut line).is_ok_and(|read| read > 0) {
                // A line cut in its middle waits for its end.
                if line.ends_with('\n') {
                    if send.send(line.trim_end().to_owned()).is_err() {
                        return;
                    }
                    line.clear();
                }
            }
            if !running {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    lines
}

/// The mouse away from every window of the example's.
fn park_mouse() {
    post(CGEventType::MouseMoved, [5.0, 400.0]);
}

/// The tests' own watch: it finds the rest of a program that waits, and tells one that wakes by
/// itself, however late it is let begin, and one that ended.
#[test]
fn a_program_that_wakes_by_itself_is_not_at_rest() {
    let watched = |command: &[&str]| {
        let mut program = Command::new(command[0])
            .args(&command[1..])
            .stdin(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let latest = Instant::now() + Duration::from_secs(4);
        let found = still(program.id().cast_signed(), Duration::from_secs(2), latest);
        let _ = program.kill();
        program.wait().expect("the program ends");
        found
    };
    assert_eq!(watched(&["sh", "-c", "read line"]), Ok(1));
    let woke = watched(&["sh", "-c", "while sleep 1; do :; done"]).expect_err("each second");
    assert!(woke.contains("main"), "{woke}");
    // It ends while it is watched: nothing is left to run.
    assert!(watched(&["sh", "-c", "sleep 1"]).is_err());
    // As a worker of the system's does, but no image is in flight.
    let ticks = "threads->create(sub { sleep 1 while 1 })->detach; <STDIN>";
    let woke = watched(&["perl", "-Mthreads", "-e", ticks]).expect_err("each second, beside");
    assert!(woke.contains(UNNAMED) && !woke.contains("main"), "{woke}");
}

#[test]
fn the_application_rests_wakes_for_the_mouse_and_closes_by_its_button() {
    park_mouse();
    let example = Example::open("rest");
    let main = threads_info(example.pid);
    let priority = main.iter().map(|(_, info)| info.pth_priority).max();
    assert!(
        priority >= Some(31),
        "the example does not run as an application in front: {priority:?}"
    );
    example.rests("after its start");
    assert!(example.frames() > 0, "no frame in the example's trace");
    example.shows_its_interface("at rest");

    let before = example.frames();
    post(CGEventType::MouseMoved, example.on_display(ADD));
    let hovered = example.drawn_after(before, "the mouse on the button");
    println!("hover: drawn in {} ms", hovered.as_millis());
    example.rests("after the hover");
    assert!(
        traced(&example.read_trace(), "input to present") > 0,
        "no input to present in the trace"
    );

    post(CGEventType::MouseMoved, example.on_display([300.0, 300.0]));
    example.settled();
    let before = example.frames();
    let wheel = CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Line, 1, -3, 0, 0);
    CGEvent::post(CGEventTapLocation::HIDEventTap, wheel.as_deref());
    example.drawn_after(before, "the wheel over the list");
    park_mouse();
    example.rests("after the wheel");

    let frame = example.frame();
    click([frame.x + 14.0, frame.y + example.bar / 2.0]);
    assert_eq!(example.ended(), ENDED);
}

#[test]
fn it_draws_at_the_displays_rate_and_while_its_window_is_resized() {
    park_mouse();
    let mut example = Example::open("resize");
    example.command("spin", "spinning");
    std::thread::sleep(Duration::from_secs(1));
    let (before, start) = (example.frames(), Instant::now());
    std::thread::sleep(Duration::from_secs(2));
    let rate = (example.frames() - before) as f64 / start.elapsed().as_secs_f64();
    println!("spinning: {rate:.1} frames a second");
    assert!(rate > 45.0, "{rate:.1} frames a second");

    let spinning = example.frames();
    let opened = example.frame();
    let mut held = Held::right_border(opened);
    let (before, start) = (example.frames(), Instant::now());
    held.drag(-160.0, 60);
    held.drag(120.0, 60);
    let drew = example.frames() - before;
    let rate = drew as f64 / start.elapsed().as_secs_f64();
    // The window server tells its last size a little after the drag.
    let mut resized = opened;
    let narrower = within_patience(|| {
        resized = example.frame();
        (resized.width - (opened.width - 40.0)).abs() < 1.0
    });
    println!("resizing: {drew} frames, {rate:.1} a second, {opened:?} then {resized:?}");
    // The button held still, the bar of progress goes on.
    std::thread::sleep(Duration::from_millis(500));
    let before = example.frames();
    example.drawn_after(before, "the border held still");
    example.shows_its_interface("as its border is held");
    held.drag(-500.0, 40);
    let narrowest = within_patience(|| example.frame().width == SMALLEST);
    let least = example.frame();
    drop(held);
    assert!(
        narrower,
        "the drag did not resize the window: {opened:?} then {resized:?}"
    );
    assert!(rate > 45.0, "{rate:.1} frames a second as it is resized");
    assert!(narrowest, "the window is not at its smallest: {least:?}");
    // A stall as the resize ends shows within a second.
    std::thread::sleep(Duration::from_secs(2));
    let gap = example.longest_gap(spinning);
    println!(
        "resizing: {} ms at most between two frames",
        gap.as_millis()
    );
    assert!(gap < LONGEST_GAP, "no frame for {gap:?}");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

#[test]
fn sigterm_ends_the_run_within_a_resize_with_the_border_still_held() {
    let example = Example::open("sigterm-in-resize");
    let opened = example.frame();
    let mut held = Held::right_border(opened);
    held.drag(-60.0, 20);
    assert!(
        within_patience(|| example.frame().width < opened.width),
        "the drag did not resize the window"
    );
    signal(example.pid, libc::SIGTERM);
    let ended = example.ended();
    drop(held);
    assert_eq!(ended, ENDED);
}

#[test]
fn sigterm_ends_the_run_while_the_person_holds_the_title() {
    let example = Example::open("sigterm-in-drag");
    let opened = example.frame();
    let mut held = Held::title(opened, example.bar);
    held.drag(-60.0, 20);
    assert!(
        within_patience(|| example.frame().x < opened.x),
        "the drag did not move the window"
    );
    signal(example.pid, libc::SIGTERM);
    let ended = example.ended();
    drop(held);
    assert_eq!(ended, ENDED);
}

#[test]
fn a_window_closed_while_it_is_dragged_goes_and_the_other_draws_on() {
    park_mouse();
    let mut example = Example::open("close-in-drag");
    let first = example.frame();
    example.command("window", "opened window 1");
    assert!(
        within_patience(|| frames_of(example.pid).len() == 2),
        "the second window did not show"
    );
    let second = example.frame();
    assert_ne!(second, first, "the second window is not in front");
    let mut held = Held::title(second, example.bar);
    held.drag(60.0, 20);
    assert!(
        within_patience(|| example.frame().x > second.x),
        "the drag did not move the window"
    );
    example.command("close 1", "closing window 1");
    assert_eq!(example.line("the close"), "window 1 closed");
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        frames_of(example.pid).len(),
        2,
        "the window went while the person holds it"
    );
    held.drag(20.0, 10);
    // Into the menu bar, where the window does not follow the pointer.
    held.drag_to_menu_bar();
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        frames_of(example.pid).len(),
        2,
        "the window went while the person holds it, the pointer in the menu bar"
    );
    drop(held);
    assert!(
        within_patience(|| frames_of(example.pid) == [first]),
        "the window closed stays on the display: {:?}",
        frames_of(example.pid)
    );
    example.answers_the_mouse("the mouse, a window closed");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

#[test]
fn the_systems_buttons_zoom_minimize_and_fill_the_display() {
    park_mouse();
    let mut example = Example::open("buttons");
    example.command("spin", "spinning");
    let opened = example.frame();
    // Farther apart on macOS 26, whose title bar is higher.
    let apart = if example.bar > 30.0 { 23.0 } else { 20.0 };
    let button =
        |frame: Frame, number: f64| [frame.x + 16.0 + number * apart, frame.y + example.bar / 2.0];
    let started = example.frames();

    let mut zoomed = opened;
    for (what, wider) in [("zoomed", true), ("back", false)] {
        click_with(button(zoomed, 2.0), CGEventFlags::MaskAlternate);
        park_mouse();
        let sized = within_patience(|| {
            zoomed = example.frame();
            (zoomed.width > opened.width) == wider
        });
        assert!(sized, "not {what}: {zoomed:?}");
        std::thread::sleep(Duration::from_secs(1));
        zoomed = example.frame();
        println!("{what}: {zoomed:?}");
        example.shows_its_interface(what);
    }
    let gap = example.longest_gap(started);
    println!("zoomed: {} ms at most between two frames", gap.as_millis());
    assert!(gap < LONGEST_GAP, "no frame for {gap:?} as it is zoomed");

    click(button(example.frame(), 1.0));
    park_mouse();
    let gone = within_patience(|| frames_of(example.pid).is_empty());
    assert!(gone, "not minimized: {:?}", frames_of(example.pid));
    // As a click on its icon in the Dock.
    example.open_again();
    assert!(
        within_patience(|| !frames_of(example.pid).is_empty()),
        "the window minimized does not come back"
    );
    std::thread::sleep(Duration::from_secs(1));
    let before = example.frames();
    example.drawn_after(before, "the window come back");
    example.shows_its_interface("come back");

    let display = CGDisplayBounds(CGMainDisplayID()).size;
    click(button(example.frame(), 2.0));
    park_mouse();
    let filled = within_patience(|| {
        let frame = example.frame();
        frame.width == display.width && frame.height == display.height
    });
    println!("filling the display: {:?}", example.frame());
    std::thread::sleep(Duration::from_secs(2));
    let before = example.frames();
    example.drawn_after(before, "the window that fills the display");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
    assert!(filled, "the window does not fill the display");
}

#[test]
fn the_program_fills_the_display_with_its_window_zooms_and_minimizes_it() {
    park_mouse();
    let mut example = Example::open("asked");
    example.command("spin", "spinning");
    let display = CGDisplayBounds(CGMainDisplayID()).size;
    let fills = |frame: Frame| frame.width == display.width && frame.height == display.height;
    let opened = example.frame();
    let started = example.frames();
    let desktop = example.display().bare();
    assert!(desktop.is_empty(), "no dark desktop: {desktop:?}");
    let mut captures = 0;

    example.command("fill", "filling");
    captures += example.stays_drawn("filling");
    example.framed("not filling the display", fills);
    let before = example.frames();
    example.drawn_after(before, "the window that fills the display");
    example.command("unfill", "unfilling");
    captures += example.stays_drawn("unfilling");
    example.framed("not back", |frame| frame == opened);
    example.shows_its_interface("back from the whole display");
    // Asked while the system still takes it there: the last asked holds.
    example.command("fill", "filling");
    example.command("unfill", "unfilling");
    example.command("fill", "filling");
    example.framed("the last asked is not held", fills);
    example.command("unfill", "unfilling");
    example.framed("not back again", |frame| frame == opened);
    // The other way round, asked as the system has begun.
    example.command("fill", "filling");
    let begun = within_patience(|| frame_of(example.pid) != Some(opened));
    assert!(begun, "the display is never filled");
    example.command("unfill", "unfilling");
    example.framed("the last asked, back, is not held", |frame| frame == opened);

    example.command("maximize", "maximizing");
    captures += example.stays_drawn("maximizing");
    example.framed("not zoomed", |frame| frame.width > opened.width);
    example.shows_its_interface("zoomed");
    example.command("maximize", "maximizing");
    example.framed("zoomed twice", |frame| frame.width > opened.width);
    // As wide as the display already.
    let zoomed = example.frame();
    example.command("fill", "filling");
    captures += example.stays_drawn("filling from the zoom");
    example.framed("not filling the display from the zoom", fills);
    example.command("unfill", "unfilling");
    captures += example.stays_drawn("unfilling to the zoom");
    example.framed("not zoomed again", |frame| frame == zoomed);
    example.command("restore", "restoring");
    example.framed("not restored", |frame| frame == opened);
    // Asked while the system still zooms it.
    example.command("maximize", "maximizing");
    example.command("restore", "restoring");
    example.framed("not restored at once", |frame| frame == opened);
    // A slow machine takes none within one of the five changes, not within all.
    assert!(captures >= 5, "{captures} captures within the changes");
    // Each change hides the window for half a second and more, while nothing can be drawn. Where a
    // return follows the way there at once, an image of the size that it goes back to parts the two.
    let gap = example.longest_gap(started);
    println!("asked: {} ms at most between two frames", gap.as_millis());
    assert!(gap < Duration::from_secs(1), "no frame for {gap:?}");

    let minimize = |example: &mut Example| {
        example.command("minimize", "minimizing");
        let gone = within_patience(|| frames_of(example.pid).is_empty());
        assert!(gone, "not minimized");
        std::thread::sleep(Duration::from_secs(1));
    };
    minimize(&mut example);
    example.command("fill", "filling");
    example.framed("minimized, it does not fill the display", fills);
    example.command("unfill", "unfilling");
    example.framed("not back from there", |frame| frame == opened);
    minimize(&mut example);
    example.command("front", "asking for the front");
    example.framed("not come back", |frame| frame == opened);
    example.shows_its_interface("come back from the Dock");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

#[test]
fn a_window_closed_in_full_screen_or_on_its_way_there_goes_and_the_other_draws_on() {
    park_mouse();
    let display = CGDisplayBounds(CGMainDisplayID()).size;
    let fills = |frame: Frame| frame.width == display.width && frame.height == display.height;
    for (run, arrived) in [("close-on-the-way", false), ("close-filling", true)] {
        let mut example = Example::open(run);
        let first = example.frame();
        example.command("window", "opened window 1");
        assert!(
            within_patience(|| frames_of(example.pid).len() == 2),
            "the second window did not show"
        );
        let second = example.frame();
        example.command("spin", "spinning");
        // The first window's, which lies behind.
        example.command("fill", "filling");
        if arrived {
            example.framed("not filling the display", fills);
        } else {
            let begun = within_patience(|| !frames_of(example.pid).contains(&first));
            assert!(begun, "the display is never filled");
        }
        example.command("close 0", "closing window 0");
        assert_eq!(example.line("the close"), "window 0 closed");
        assert!(
            within_patience(|| frames_of(example.pid) == [second]),
            "{run}: {:?} on the display, not {second:?} alone",
            frames_of(example.pid)
        );
        // Shown again a little after the system says where it lies.
        std::thread::sleep(Duration::from_secs(1));
        let before = example.frames();
        example.drawn_after(before, "the window left");
        signal(example.pid, libc::SIGTERM);
        assert_eq!(example.ended(), ENDED);
    }
}

#[test]
fn each_window_opens_below_and_right_of_the_one_in_use_and_goes_alone() {
    park_mouse();
    let mut example = Example::open("two");
    let mut frames = vec![example.frame()];
    for number in 1..=2 {
        example.command("window", &format!("opened window {number}"));
        assert!(
            within_patience(|| frames_of(example.pid).len() == number + 1),
            "window {number} did not show"
        );
        let (frame, before) = (example.frame(), frames[number - 1]);
        println!("window {number}: {frame:?}, after {before:?}");
        assert!(
            frame.x > before.x && frame.y > before.y && frame.y < before.y + 2.0 * example.bar,
            "not below and right of the one before"
        );
        frames.push(frame);
    }
    example.command("close 1", "closing window 1");
    assert_eq!(example.line("the close"), "window 1 closed");
    assert!(
        within_patience(|| frames_of(example.pid) == [frames[2], frames[0]]),
        "{:?}",
        frames_of(example.pid)
    );
    // The first, which lies behind, in part under the last.
    example.command("spin", "spinning");
    let two = example.frames_in_a_second();
    tap(KEY_W, CGEventFlags::MaskCommand);
    assert_eq!(example.line("Command and W"), "closing window 2 asked");
    assert_eq!(example.line("Command and W"), "window 2 closed");
    assert!(within_patience(|| frames_of(example.pid) == [frames[0]]));
    let one = example.frames_in_a_second();
    println!("frames in a second: {two} in two windows, {one} in one");
    assert!(
        one > 0 && 2 * two > 3 * one,
        "{two} frames in a second in two windows, {one} in one"
    );
    example.shows_its_interface("the others closed");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

#[test]
fn an_application_that_stays_open_rests_without_a_window_and_opens_another_from_the_dock() {
    park_mouse();
    let mut example = Example::open("stays");
    example.command("stay", "staying open");
    for closed in 0..2 {
        tap(KEY_W, CGEventFlags::MaskCommand);
        if closed == 0 {
            assert_eq!(example.line("Command and W"), "closing asked");
        } else {
            assert_eq!(example.line("Command and W"), "closing window 1 asked");
        }
        assert_eq!(example.line("the close"), format!("window {closed} closed"));
        assert!(
            within_patience(|| frames_of(example.pid).is_empty()),
            "the window stays on the display"
        );
        if closed == 0 {
            example.rests("without a window");
        }
        let before = example.frames();
        example.open_again();
        assert_eq!(example.line("opened again"), "reopened");
        // The numbers of the targets, never given twice.
        assert_eq!(
            example.line("opened again"),
            format!("opened window {}", closed + 1)
        );
        let took = example.drawn_after(before, "the window opened again");
        println!("opened again: drawn in {} ms", took.as_millis());
        assert!(within_patience(|| frame_of(example.pid).is_some()));
    }
    tap(KEY_W, CGEventFlags::MaskCommand);
    assert_eq!(example.line("Command and W"), "closing window 2 asked");
    assert_eq!(example.line("the close"), "window 2 closed");
    tap(KEY_Q, CGEventFlags::MaskCommand);
    assert_eq!(example.ended(), ENDED);
}

/// AppKit writes one 15 s after the launch: shown by a second example, opened later, whose person asks
/// for it, so that a system that tells its log otherwise fails the test too.
#[test]
fn appkit_keeps_no_state_of_its_windows_unless_the_person_asks() {
    park_mouse();
    let refused = Example::open("state-refused");
    let _kept = StateKept::of("state-kept");
    let kept = Example::open("state-kept");
    std::thread::sleep(Duration::from_secs(15));
    assert!(
        within_patience(|| state_written(kept.pid)),
        "AppKit wrote no state where the person asks for it"
    );
    assert!(
        !state_written(refused.pid),
        "AppKit wrote a state of its windows"
    );
}

#[test]
fn its_menu_bar_hides_minimizes_fills_and_quits_by_the_keys() {
    park_mouse();
    let example = Example::open("menus");
    let opened = example.frame();
    let shows = |shown: bool| within_patience(|| frame_of(example.pid).is_some() == shown);
    for (what, key) in [("hidden", KEY_H), ("minimized", KEY_M)] {
        tap(key, CGEventFlags::MaskCommand);
        assert!(shows(false), "not {what}");
        example.open_again();
        assert!(shows(true), "{what}, not come back");
        std::thread::sleep(Duration::from_secs(1));
        assert_eq!(example.frame(), opened);
        example.shows_its_interface(what);
    }
    let display = CGDisplayBounds(CGMainDisplayID()).size;
    let held = CGEventFlags::MaskCommand | CGEventFlags::MaskControl;
    tap(KEY_F, held);
    example.framed("not filling the display", |frame| {
        frame.width == display.width && frame.height == display.height
    });
    tap(KEY_F, held);
    example.framed("not back", |frame| frame == opened);
    tap(KEY_Q, CGEventFlags::MaskCommand);
    assert_eq!(example.ended(), ENDED);
}

#[test]
fn the_cursor_takes_the_shape_of_what_lies_under_it() {
    park_mouse();
    let mut example = Example::open("cursor");
    let scale = scale();
    let place = |line: String| {
        let mut numbers = line.split(' ').skip(1).map(str::parse::<f64>);
        let mut next = || numbers.next().and_then(Result::ok).expect("a place");
        [next() / scale, next() / scale]
    };
    let field = place(example.asked("where main/window/bar/name"));
    // What reads the cursors asks a connection to the window server, which AppKit makes.
    assert!(NSApplication::load(), "AppKit does not load");
    std::thread::sleep(Duration::from_secs(1));
    let away = cursor_shown().expect("a cursor away from the window");
    let over = |what: &str, at: [f64; 2], wanted: &dyn Fn(Cursor) -> bool| {
        post(CGEventType::MouseMoved, example.on_display(at));
        let mut shown = None;
        let right = within_patience(|| {
            shown = cursor_shown();
            shown.is_some_and(wanted)
        });
        println!("{what}: {shown:?}, away {away:?}");
        assert!(right, "{what}: {shown:?}");
    };
    over("over the button", ADD, &|shown| shown == away);
    // The text's beam points by its middle, to the point, as the arrow does not.
    over("over the field", field, &|shown| {
        shown != away && (shown.at[0] - shown.size[0] / 2.0).abs() <= 1.0
    });
    over("over the button again", ADD, &|shown| shown == away);
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

/// Two fingers that scroll, then their momentum, as the system gives them: a phase of the fingers',
/// then one of the momentum's, each delta in pixels.
#[test]
fn the_trackpad_scrolls_and_its_momentum_goes_on_then_it_rests() {
    let example = Example::open("trackpad");
    post(CGEventType::MouseMoved, example.on_display([300.0, 300.0]));
    example.settled();
    let whole = || Captured::of(example.frame(), &example.directory.join("list.bmp")).pixels;
    // `CGScrollPhase` and `CGMomentumScrollPhase`: begins, goes on, ends.
    let scroll = |by: i32, fingers: i64, momentum: i64| {
        let event = CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Pixel, 1, by, 0, 0);
        let event = event.as_deref();
        CGEvent::set_integer_value_field(event, CGEventField::ScrollWheelEventScrollPhase, fingers);
        CGEvent::set_integer_value_field(
            event,
            CGEventField::ScrollWheelEventMomentumPhase,
            momentum,
        );
        CGEvent::post(CGEventTapLocation::HIDEventTap, event);
        std::thread::sleep(Duration::from_millis(16));
    };
    let (at_first, before) = (whole(), example.frames());
    scroll(-4, 1, 0);
    for _ in 0..10 {
        scroll(-8, 2, 0);
    }
    scroll(0, 4, 0);
    let fingers = example.drawn_after(before, "two fingers over the list");
    std::thread::sleep(Duration::from_millis(300));
    let scrolled = whole();
    assert!(scrolled != at_first, "the fingers scrolled nothing");
    let before = example.frames();
    scroll(-8, 0, 1);
    for by in (1..8).rev() {
        scroll(-by, 0, 2);
    }
    scroll(0, 0, 3);
    std::thread::sleep(Duration::from_millis(300));
    let drew = example.frames() - before;
    println!("trackpad: {fingers:?}, {drew} frames in the momentum");
    assert!(drew >= 5, "{drew} frames in the momentum");
    assert!(whole() != scrolled, "the momentum scrolled nothing");
    example.rests("after the momentum");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

/// The example started without a bundle, as `cargo run` starts it, whose exit status a test reads:
/// killed as this is dropped.
struct Child(std::process::Child);

impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Child {
    /// Starts it, its state in a directory named after `run`; waits for its window, has it end by
    /// `end`, and gives its last lines and its status.
    fn ended_by(run: &str, end: impl FnOnce(i32, &mut dyn Write)) -> (Vec<String>, Option<i32>) {
        let state = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("macos-{run}"));
        let _ = fs::remove_dir_all(&state);
        let mut child = Self(
            Command::new(example("application"))
                .arg("--commands")
                .env("XDG_STATE_HOME", &state)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .expect("the example starts"),
        );
        let output = BufReader::new(child.0.stdout.take().expect("its output"));
        let (send, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                let _ = send.send(line);
            }
        });
        assert_eq!(lines.recv_timeout(START).as_deref(), Ok("started"));
        let pid = child.0.id().cast_signed();
        assert!(within_patience(|| frame_of(pid).is_some()), "no window");
        let mut input = child.0.stdin.take().expect("its input");
        end(pid, &mut input);
        let mut status = None;
        let ended = within_patience(|| {
            status = child.0.try_wait().expect("the example's status");
            status.is_some()
        });
        assert!(ended, "the example did not end");
        (
            lines.iter().collect(),
            status.and_then(|status| status.code()),
        )
    }
}

#[test]
fn sigterm_ends_a_program_without_a_bundle_with_success() {
    let (last, status) = Child::ended_by("no-bundle", |pid, _| signal(pid, libc::SIGTERM));
    assert_eq!(last, ENDED);
    assert_eq!(status, Some(0));
}

/// The step runs within a call of AppKit's, which the panic must not unwind through.
#[test]
fn a_panic_in_the_step_ends_the_program_with_101() {
    let (last, status) = Child::ended_by("panic", |_, input| {
        writeln!(input, "panic").expect("the command is written");
    });
    assert_eq!(last, ["panicking"], "called after its panic");
    assert_eq!(status, Some(101));
}

/// The quit that the system sends every application as it restarts: here only to the example.
#[test]
fn the_sessions_end_stops_the_application_and_ends_the_process() {
    let mut example = Example::open("session-end");
    example.command("keep", "keeping its window");
    // Declared here: the binding asks for the whole crate of Core Services, for the names of the
    // codes' types.
    let class = NSAppleEventDescriptor::class();
    let code = u32::from_be_bytes;
    // SAFETY: the method takes a process's number, and answers a descriptor.
    let target: Retained<NSAppleEventDescriptor> =
        unsafe { msg_send![class, descriptorWithProcessIdentifier: example.pid] };
    // SAFETY: the method takes two codes of four characters, a descriptor and two numbers, and
    // answers a descriptor.
    let event: Retained<NSAppleEventDescriptor> = unsafe {
        msg_send![
            class,
            appleEventWithEventClass: code(*b"aevt"),
            eventID: code(*b"quit"),
            targetDescriptor: &*target,
            returnID: -1_i16,
            transactionID: 0_i32,
        ]
    };
    let reason = NSAppleEventDescriptor::descriptorWithEnumCode(code(*b"rrst"));
    // SAFETY: the method takes a descriptor and a code.
    let _: () =
        unsafe { msg_send![&*event, setAttributeDescriptor: &*reason, forKeyword: code(*b"why?")] };
    /// `NSAppleEventSendNoReply`.
    const NO_REPLY: usize = 1;
    // SAFETY: the method takes the options, a time in seconds and a place for its error, and
    // answers a descriptor, or none with the error.
    let sent: Result<Retained<NSAppleEventDescriptor>, Retained<NSError>> =
        unsafe { msg_send![&*event, sendEventWithOptions: NO_REPLY, timeout: 10.0_f64, error: _] };
    if let Err(error) = sent {
        panic!("the quit was not sent: {error}");
    }
    let crashes = example.directory.join("state/dev.uwui.Application/crashes");
    assert_eq!(
        example.ended(),
        ["stopped"],
        "the application was not stopped alone, without being asked nor dropped"
    );
    let hours = fs::read_to_string(crashes.join("hours")).expect("the tally reads");
    assert!(
        hours.ends_with("sessions 1\ncrashes 0\n"),
        "the session's end was not counted as a clean run: {hours}"
    );
}

#[test]
fn a_quit_asks_the_application_which_may_keep_its_window() {
    let mut example = Example::open("quit");
    example.command("keep", "keeping its window");
    for _ in 0..2 {
        example.quit();
        assert_eq!(example.line("a quit"), "closing asked");
        // As long as a second termination signal that insists.
        std::thread::sleep(Duration::from_secs(1));
    }
    assert!(runs(example.pid), "a second quit ended the application");
    signal(example.pid, libc::SIGKILL);

    let example = Example::open("quit-allowed");
    example.quit();
    assert_eq!(example.ended(), ENDED);
}

#[test]
fn it_draws_again_after_its_device_and_its_surface_are_lost() {
    let mut example = Example::open("losses");
    example.settled();
    for (command, taken) in [
        ("lose device", "losing the device"),
        ("lose surface", "losing the surface"),
    ] {
        let before = example.frames();
        example.command(command, taken);
        let took = example.drawn_after(before, command);
        println!("{command}: drawn again in {} ms", took.as_millis());
    }
    example.surfaced = Instant::now();
    example.rests("after its losses");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

/// What is lost is made again within the change of size, whose images show within Core Animation's
/// transactions.
#[test]
fn it_draws_again_after_losses_while_its_border_is_dragged() {
    park_mouse();
    let mut example = Example::open("losses-in-resize");
    let opened = example.frame();
    let mut held = Held::right_border(opened);
    for (command, taken) in [
        ("lose device", "losing the device"),
        ("lose surface", "losing the surface"),
    ] {
        held.drag(-60.0, 20);
        example.command(command, taken);
        let before = example.frames();
        held.drag(-20.0, 20);
        let took = example.drawn_after(before, command);
        println!("{command}: drawn again in {} ms", took.as_millis());
    }
    let narrower = within_patience(|| (example.frame().width - (opened.width - 160.0)).abs() < 1.0);
    // The window's last size may still be on its way to the display.
    std::thread::sleep(Duration::from_secs(1));
    example.shows_its_interface("as its border is held, after its losses");
    drop(held);
    assert!(narrower, "the drag did not resize the window");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

/// How many windows come and go before the memory is first read, then until it is read again.
const FIRST: u32 = 4;
const THEN: u32 = 12;

/// Opens and closes windows of `example`, one after the other, the first of them numbered `number`,
/// `meanwhile` run while each is open: [`FIRST`], then [`THEN`]. By how many bytes the program's memory
/// grew over the latter, and the frame that each of them had.
fn come_and_go(
    example: &mut Example,
    number: u32,
    meanwhile: impl Fn(&mut Example),
) -> (u64, Frame) {
    let opened = example.frame();
    let mut frame = opened;
    let mut read = Vec::new();
    for come in 1..=FIRST + THEN {
        let number = number + come - 1;
        example.command("window", &format!("opened window {number}"));
        let other = within_patience(|| {
            let other = frames_of(example.pid).into_iter().find(|at| *at != opened);
            frame = other.unwrap_or(frame);
            other.is_some()
        });
        assert!(other, "window {number} did not show");
        meanwhile(example);
        example.command(
            &format!("close {number}"),
            &format!("closing window {number}"),
        );
        assert_eq!(example.line("the close"), format!("window {number} closed"));
        assert!(within_patience(|| frames_of(example.pid) == [opened]));
        if come == FIRST || come == FIRST + THEN {
            // What the system frees later.
            std::thread::sleep(Duration::from_secs(3));
            read.push(footprint(example.pid));
        }
    }
    println!("memory: {read:?} bytes after {FIRST} windows then {THEN} more");
    (read[1].saturating_sub(read[0]), frame)
}

/// The windows closed are small beside the one that changes size: an image kept of each would go unseen
/// in what those changes may leave, so that closing is measured alone first.
#[test]
fn windows_opened_resized_and_closed_leave_no_image_in_memory() {
    park_mouse();
    let mut example = Example::open("memory");
    let opened = example.frame();
    let bytes = |width: f64, height: f64| width * height * scale().powi(2) * 4.0;

    // Each open for as long as it draws what it shows.
    let drawn = |_: &mut Example| std::thread::sleep(Duration::from_millis(300));
    let (grown, closed) = come_and_go(&mut example, 1, drawn);
    // Half of the three images that a layer has at most. Not less: at each turn of what follows, the
    // memory grew by 240 to 350 KB on hosted Macs, about one image of theirs, of whatever that is.
    let limit = f64::from(THEN) * bytes(closed.width, closed.height) * 1.5;
    println!("closed: {grown} bytes more, of {limit} allowed");
    assert!(
        (grown as f64) < limit,
        "{grown} bytes more after {THEN} windows closed, each {closed:?}"
    );

    let (grown, _) = come_and_go(&mut example, FIRST + THEN + 1, |example| {
        example.command("maximize", "maximizing");
        let larger = |frame: &Frame| frame.width > opened.width;
        assert!(
            within_patience(|| frames_of(example.pid).iter().any(larger)),
            "the first window is not zoomed"
        );
        example.command("restore", "restoring");
        assert!(
            within_patience(|| frames_of(example.pid).contains(&opened)),
            "the first window is not restored"
        );
    });
    // Zoomed, the window is about as large as the display.
    let display = CGDisplayBounds(CGMainDisplayID()).size;
    let limit = f64::from(THEN) * bytes(display.width, display.height) / 2.0;
    println!("resized: {grown} bytes more, of {limit} allowed");
    assert!(
        (grown as f64) < limit,
        "{grown} bytes more after {THEN} windows and changes of size"
    );
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}

/// An agent, a program of its own, finds the example and attaches once the person allows it.
#[cfg(feature = "agents")]
#[test]
fn an_agent_attaches_as_the_person_allows_it() {
    use common::agents::{self, ACT, ALLOW_ONCE, DETACH, LISTEN};

    let mut example = Example::open("agents");
    let scale = scale();
    // The middle of the element at `path`, on the display, once it takes the person's input.
    let place = |example: &mut Example, what: &str, path: &str| {
        let at = agents::enabled(what, || {
            agents::placed(&example.asked(&format!("where {path}")))
        });
        example.on_display(at.map(|side| side / scale))
    };
    click(place(&mut example, "the button Agents", LISTEN));
    assert_eq!(example.line("the click"), "listening for agents");
    let attaching = agents::attaching(example.pid.cast_unsigned());
    click(place(&mut example, "the prompt's choice", ACT));
    let allow = place(&mut example, "the prompt", ALLOW_ONCE);
    click(allow);
    // The channel itself would wait ten minutes for the person.
    if !within_patience(|| attaching.is_finished()) {
        let over: Vec<_> = windows_shown()
            .into_iter()
            .filter(|shown| shown.frame.holds(allow))
            .map(|shown| (shown.program, shown.layer, shown.frame))
            .collect();
        let front = windows_shown().into_iter().find(|shown| shown.layer == 0);
        let front = front.map(|shown| shown.program);
        let prompt = example.asked(&format!("where {ALLOW_ONCE}"));
        let trace = example.read_trace();
        let last: Vec<&str> = trace.lines().rev().take(8).collect();
        panic!(
            "a click at {allow:?} did not allow it: the prompt {prompt}, there {over:?}, in front \
             {front:?}, last traced {last:#?}"
        );
    }
    let (client, grant) = attaching
        .join()
        .expect("the attachment ends")
        .expect("the person allowed it");
    assert!(grant.is_none(), "this time alone gives no grant");
    agents::drives(&client, &example.lines);
    let detach = place(&mut example, "the mark", DETACH);
    // The mark takes no press in the half second after it shows (`PERSON_ROOT_DELAY`).
    example.rests("with an agent attached");
    click(detach);
    agents::detached(&client);
    println!("agents: allowed, attached, detached");
    signal(example.pid, libc::SIGTERM);
    assert_eq!(example.ended(), ENDED);
}
