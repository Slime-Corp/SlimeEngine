//! The `application` example on the display that the environment names, a Wayland compositor or
//! an X server, as the host's layer chooses it: it starts,
//! draws and rests, none of its threads waking in 10 s (`docs/adr/0185-rest-checked-in-ci.md`);
//! where the compositor takes a person's input, the pointer put on its button *Add* hovers it,
//! which draws frames, and it rests again once the hover's transition ends; then a click in its
//! field, `s` and `a` typed, and a click on *Add*, whose row is named `sa`; a termination signal
//! then asks it to close, and it ends cleanly. It writes on its standard output `keys: typed` once
//! the row is added, and how its cursor was set, `cursor: by shape`. The series' input counts the
//! output in logical pixels at a scale of 1: this test runs at that scale.
//!
//! A second test loses the example's GPU device on purpose, then its surface, through its
//! commands on its standard input, and finds after each a new swap chain's images presented, then
//! the example at rest; it writes how long each took, `lose device: drawn again in 120 ms`, and
//! `lost: drawn again`. Two devices more lost are replaced, and the fourth within five minutes
//! ends the run with status 1, the application stopped.
//!
//! Another loses them while the window changes its size, one at a time, then both, in each order: it
//! finds a new swap chain's image presented each time, then the example at rest.
//!
//! Another gives the first of two windows' surface up, then loses the device before that surface is made
//! again, and finds both windows drawn on the new one.
//!
//! Two have the first attempts to replace the lost device fail, as while a driver is updated. The
//! first gives one back at the fourth, 7 s after the loss: meanwhile the example answers, one of its two
//! windows closes, another opens, and none of its threads wakes between two attempts; the two that are
//! open then draw. The second gives none back, and the example closes as it is asked.
//!
//! Where `VK_ADD_LAYER_PATH` names the folder of Vulkan's validation layer, the layer checks every
//! call of the example, built in debug: one test finds that it listens, and any message of it, in the
//! example's log, fails the test that ran it.
//!
//! Another, run in a compositor at another scale, finds the window drawn at the scale that
//! the compositor prefers, its surface the window's geometry and its frame's margins, and the
//! start's token of activation passed to the compositor through `xdg_activation_v1`, then
//! ends it, and writes that scale, `scale: 1.5`, on its standard output. In a Yuna whose outputs the
//! test may change (`UWUI_TEST_SETS_SCALE=1`), one more moves the window to an output of scale 2, brings
//! it back to scale 1, then gives its output 1.5, and finds the window drawn at each.
//!
//! Three more, each in a state directory of its own. The first makes the example panic in its
//! step: the run ends with status 101, the application neither stopped nor dropped, its crash
//! report written; the next start finds that run's marker, then is killed, and the start after
//! finds the killed run's, ends cleanly and counts the three runs and the two crashes. It writes
//! `crashes: reported and found`. The second makes it panic in its start, then in its stop: each
//! run ends with status 101, without another call, each with its report. The third keeps the
//! window open when asked to close: a second termination signal ends it with status 130.
//!
//! Where the display takes a person's input, one runs the example twice and copies and pastes
//! between the two, by the keys in a field and as a program does; it writes `clipboard: copied and
//! pasted, kept after its program's end`, or `lost`, or why it did not run.
//!
//! Where a test drives the compositor's input method (`SLIME_INPUT_METHOD`, by
//! `scripts/compositor-input.py method`), four more write in the example's fields through it: what
//! it composes, commits and deletes, the text around the caret and the caret's place told back; a
//! composition left by the focus, for another field, a secret one or another window, or ended by
//! the program's own text; a method that ends and another that comes; the example at rest while its
//! field takes text. Each writes `method: <what>`, or `method: not run: no input method`.
//!
//! Where the compositor draws no bar and takes a person's input, one more moves the example's
//! window by uwui's bar, resizes it by its corner from its frame's margin, clicks in the margin
//! beyond the edges' reach, which passes through, maximizes it, without margins, restores and
//! minimizes it by its buttons, each by the request that the compositor takes, seen from where the
//! window lies under the pointer, its geometry and the size of its buffers; a second run's window
//! is closed by its button, which ends the run with status 0. It writes `bar: moved, resized by its
//! margin, passed through beyond it, maximized, restored, minimized, closed`, or why it did not
//! run. Where uwui draws the bar, the pointer's places in the window's content lie below it.
//!
//! Where uwui draws the frame, another reads in the protocol the shape that the window gives the
//! compositor with its images: the window within its surface's margins, its geometry, its input
//! and opaque regions and its image's alpha; it writes `frame: margins, regions and alpha given`.
//! The bar's, the frame's and the scale's tests force the frame's shadow on lavapipe
//! (`UWUI_FRAME_SHADOW=1`). Yuna takes the bar on its side, and draws none: there the first two do
//! not run.
//!
//! Where the example is built with the feature `agents`, as this test then is, and the compositor
//! takes a person's input, an agent attaches to it as the person allows it: a click on the
//! example's button *Agents* has it listen; the prompt that the agent's request opens takes no
//! click in its first half second, then a click on *Allow this time* lets the agent in, which finds
//! the example's elements, presses *Add*, waits for a dialog and is refused a capture; the mark
//! shown, the example rests; a click on the mark's *Detach* ends the connection. It writes `agents:
//! allowed, attached, detached`, or why it did not run.
//!
//! A last test runs the blank window, `examples/blank.rs`, which `scripts/host-cost.py` measures
//! the host above: it presents its first image, writes it in its trace, and ends on SIGTERM with
//! status 0.
//!
//! On X11, the first two and the clipboard's run under Xvfb, without a window manager: the window lies at the screen's
//! top left, and the pointer and the keys reach it through `scripts/compositor-input.py`'s XTest,
//! which gives the window under the pointer the focus. The cursor's shapes are seen by
//! `uwui-windowing`'s own test under the same server, as another client sees them: this test
//! writes no `cursor:` there. A software driver presents without Present: the trace tells no image
//! shown, and the test writes `period: none, measured from the signals`. One more runs on X11
//! alone: the example stays at rest while `xdotool` clicks, scrolls and types Shift over the root
//! window, far from its own.
//!
//! On Wayland, the example writes its protocol with `WAYLAND_DEBUG=client` into a file of each
//! test's own,
//! read for the images it presented and their size, the scale preferred, the pointer's events and
//! where its window lies, then written on the test's standard error, where
//! `scripts/compositors.sh` reads who draws its bar; and its trace (`UWUI_TRACE`) beside it, which
//! the first test reads for its frames, an image shown, and, where the compositor takes input, an
//! input to present.
//!
//! The examples are built first, `cargo build -p uwui-desktop --features agents --example application
//! --example blank`, and this test with the same feature, or both without it;
//! `scripts/check.sh windowed` runs this test in a headless Yuna, and `scripts/compositors.sh` in
//! each compositor of the series; their input reaches it through `scripts/compositor-input.py`'s
//! socket, which `SLIME_COMPOSITOR_INPUT` names.
//!
//! A program at rest leaves its waits for nothing: Linux counts each thread's switches off its core
//! in `/proc/<pid>/task/<tid>/status`, and its time on the processor in `stat`, which reading them
//! does not wake. Every thread counts, the drivers' with the program's own.

#![cfg(target_os = "linux")]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

mod common;

use common::input_method::Method;
use common::{ADD, example, traced};

/// How long the program is watched: the quality bar's window of rest.
const REST: Duration = Duration::from_secs(10);
/// How long it must stay still before it is watched.
const STILL: Duration = Duration::from_secs(1);
/// How long it may take to come to rest: its first frames, on a GPU of the CPU.
const SETTLE: Duration = Duration::from_secs(60);

/// A session bus that nothing serves: the developer's screen reader, if one runs, neither reads the
/// example nor wakes it. Without an address, D-Bus would find the session's by its runtime folder.
/// `scripts/screen-reader-check.sh` gives the example a bus of its own.
const NO_BUS: &str = "unix:path=/nonexistent/uwui-tests-no-bus";

/// Each thread's switches and time on the processor, by its id.
type Threads = BTreeMap<u32, (u64, u64)>;

/// The display that the example opens its window on, as the host's layer chooses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Display {
    Wayland,
    X11,
}

/// The display that the environment names: a Wayland compositor first, else an X server.
fn display() -> Display {
    let named = |variable| std::env::var_os(variable).is_some_and(|value| !value.is_empty());
    if named("WAYLAND_DISPLAY") || named("WAYLAND_SOCKET") {
        Display::Wayland
    } else {
        assert!(
            named("DISPLAY"),
            "the test runs on a display, which WAYLAND_DISPLAY or DISPLAY names"
        );
        Display::X11
    }
}

/// Reads the threads of `pid`; an error if it ended.
fn threads(pid: u32) -> Result<Threads, String> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .map_err(|error| format!("the program cannot be read: {error}"))?;
    let state = stat
        .rsplit_once(')')
        .and_then(|(_, fields)| fields.split_whitespace().next());
    if matches!(state, Some("Z" | "X")) {
        return Err("the program ended".to_owned());
    }
    let mut threads = Threads::new();
    let tasks = std::fs::read_dir(format!("/proc/{pid}/task"))
        .map_err(|error| format!("the program cannot be read: {error}"))?;
    for task in tasks.flatten() {
        let Some(tid) = task.file_name().to_str().and_then(|tid| tid.parse().ok()) else {
            continue;
        };
        // A thread that ends as it is read is left out, as one that ended before.
        let (Ok(status), Ok(stat)) = (
            std::fs::read_to_string(task.path().join("status")),
            std::fs::read_to_string(task.path().join("stat")),
        ) else {
            continue;
        };
        let switches: u64 = status
            .lines()
            .filter_map(|line| {
                let (name, count) = line.split_once(':')?;
                name.ends_with("voluntary_ctxt_switches")
                    .then(|| count.trim().parse::<u64>().ok())?
            })
            .sum();
        // `utime` and `stime`, the 12th and 13th fields after the program's name.
        let ticks: u64 = stat
            .rsplit_once(')')
            .map(|(_, fields)| {
                fields
                    .split_whitespace()
                    .skip(11)
                    .take(2)
                    .filter_map(|ticks| ticks.parse::<u64>().ok())
                    .sum()
            })
            .unwrap_or(0);
        threads.insert(tid, (switches, ticks));
    }
    Ok(threads)
}

/// Waits until `example` stays still for a second, every frame callback that it asked answered by
/// the compositor, for at most `SETTLE`: its threads as they are then. A compositor that answers
/// late, on a loaded machine, would otherwise wake it in the window of rest, by a message
/// that it asked for.
fn settled(example: &Example) -> Result<Threads, String> {
    let pid = example.pid();
    let deadline = Instant::now() + SETTLE;
    let mut before = threads(pid)?;
    loop {
        std::thread::sleep(STILL);
        let after = threads(pid)?;
        let still = after == before;
        before = after;
        let awaited = awaited_callbacks(&example.read_log());
        if still && awaited.is_empty() {
            return Ok(before);
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "never still for {STILL:?} within {SETTLE:?}, its callbacks {awaited:?} awaited"
            ));
        }
    }
}

/// The frame callbacks that the log asked and the compositor has not answered yet, by their
/// object's number, which the protocol reuses once one is answered.
fn awaited_callbacks(log: &str) -> Vec<String> {
    let mut awaited = Vec::new();
    for line in log.lines() {
        if let Some((_, asked)) = line.split_once(".frame(new id wl_callback#") {
            awaited.push(asked.trim_end_matches(')').to_owned());
        } else if let Some((before, _)) = line.split_once(".done(")
            && let Some((_, id)) = before.rsplit_once("wl_callback#")
        {
            awaited.retain(|asked| asked != id);
        }
    }
    awaited
}

/// The wall clock's place against the monotonic clock, from `since`, in nanoseconds: it moves only
/// when the wall clock steps or the machine sleeps, the two causes of the host's notice of a
/// resume, a slew moving both alike.
fn wall_clock_offset(since: Instant) -> i128 {
    let nanos = |duration: Duration| i128::try_from(duration.as_nanos()).unwrap_or(i128::MAX);
    let wall = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, nanos);
    wall - nanos(since.elapsed())
}

/// Waits until `example` settles, then watches it for `REST`: what woke, if anything did. A wake
/// is told with the threads that woke, by name, the lines that its protocol's log gained
/// meanwhile, the compositor's messages among them, and how far the wall clock moved against the
/// monotonic clock, a step or a sleep, which the host's notice of a resume wakes for
/// (`docs/adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md`),
/// so that a failure in CI shows its cause.
fn at_rest(example: &Example) -> Result<(), String> {
    let pid = example.pid();
    let before = settled(example)?;
    let logged = example.read_log().len();
    let since = Instant::now();
    let offset = wall_clock_offset(since);
    std::thread::sleep(REST);
    let after = threads(pid)?;
    if after == before {
        return Ok(());
    }
    let stepped = wall_clock_offset(since) - offset;
    let woke: Vec<String> = after
        .iter()
        .filter(|(tid, counts)| before.get(tid) != Some(counts))
        .map(|(tid, (switches, ticks))| {
            let name = std::fs::read_to_string(format!("/proc/{pid}/task/{tid}/comm"))
                .map_or_else(|_| "?".to_owned(), |name| name.trim().to_owned());
            let (was_switches, was_ticks) = before.get(tid).copied().unwrap_or_default();
            format!(
                "{tid} {name:?}: {} switches, {} ticks",
                switches.saturating_sub(was_switches),
                ticks.saturating_sub(was_ticks)
            )
        })
        .collect();
    let gone: Vec<&u32> = before
        .keys()
        .filter(|tid| !after.contains_key(tid))
        .collect();
    let log = example.read_log();
    let gained = log.get(logged..).unwrap_or("");
    let clock = if stepped.abs() > 1_000_000 {
        format!(
            " The wall clock moved by {stepped} ns against the monotonic clock meanwhile, a step or \
             a sleep, which wakes the host's loop."
        )
    } else {
        String::new()
    };
    Err(format!(
        "it woke in {REST:?}: {woke:?}, threads ended {gone:?}.{clock} Its protocol meanwhile:\n{gained}"
    ))
}

/// Where the field's middle lies: past *Add* and *Remove* and their gaps, then half the field.
const FIELD: [f64; 2] = [12.0 + 88.0 + 8.0 + 88.0 + 8.0 + 100.0, 8.0 + 14.0];

/// The example's logical width where the compositor leaves its size to it.
const WIDTH: f64 = 720.0;

/// The numbers between the parentheses of the last line of `log` that holds `call`.
fn last_call(log: &str, call: &str) -> Option<Vec<String>> {
    let line = log.lines().rev().find(|line| line.contains(call))?;
    let (_, arguments) = line.split_once(call)?;
    let arguments = arguments.split_once(')')?.0;
    Some(
        arguments
            .split(',')
            .map(|argument| argument.trim().to_owned())
            .collect(),
    )
}

/// The scale that the compositor prefers for the window, in its log: the fractional one, else the
/// integer one of its surface, else the largest of the outputs', else 1.
fn preferred_scale(log: &str) -> f64 {
    let number =
        |call| last_call(log, call).and_then(|arguments| arguments.first()?.parse::<f64>().ok());
    let outputs = log
        .lines()
        .filter(|line| line.contains("wl_output#") && !line.contains(" -> "))
        .filter_map(|line| {
            line.split_once(".scale(")?
                .1
                .split(')')
                .next()?
                .parse::<f64>()
                .ok()
        })
        .reduce(f64::max);
    number(".preferred_scale(")
        .map(|scale| scale / 120.0)
        .or_else(|| number(".preferred_buffer_scale("))
        .or(outputs)
        .unwrap_or(1.0)
}

/// How the window drew, in its log: the width of the last image that its driver made, by wl_shm
/// or by dmabuf; the logical width that the surface shows it at, as its requests say, its
/// viewport's destination or else the image's width over its buffer's scale; and the window's own
/// logical width, the toplevel's last configure's or the example's.
struct Drawn {
    pixels: f64,
    shown: f64,
    logical: f64,
}

impl Drawn {
    fn read(log: &str) -> Option<Self> {
        // wl_shm's width is its third argument, dmabuf's its second.
        let line = log
            .lines()
            .rev()
            .find(|line| line.contains(".create_buffer(") || line.contains(".create_immed("))?;
        let (call, at) = if line.contains(".create_buffer(") {
            (".create_buffer(", 2)
        } else {
            (".create_immed(", 1)
        };
        let pixels: f64 = last_call(line, call)?.get(at)?.parse().ok()?;
        let number = |call| {
            last_call(log, call).and_then(|arguments| arguments.first()?.parse::<f64>().ok())
        };
        // A destination of -1 unsets the viewport's.
        let shown = number(".set_destination(")
            .filter(|&width| width > 0.0)
            .unwrap_or_else(|| pixels / number(".set_buffer_scale(").unwrap_or(1.0));
        let logical = log
            .lines()
            .filter(|line| line.contains("xdg_toplevel#") && line.contains(".configure("))
            .filter_map(|line| {
                line.split_once(".configure(")?
                    .1
                    .split(',')
                    .next()?
                    .trim()
                    .parse::<f64>()
                    .ok()
            })
            .rfind(|&width| width > 0.0)
            .unwrap_or(WIDTH);
        Some(Self {
            pixels,
            shown,
            logical,
        })
    }

    /// The physical pixels per logical one that the window drew at.
    fn scale(&self) -> f64 {
        (self.pixels / self.shown * 100.0).round() / 100.0
    }
}

/// How many images the driver attached to the example's surface so far, in its protocol's log.
fn commits(log: &str) -> usize {
    log.lines()
        .filter(|line| line.contains(".attach(wl_buffer#"))
        .count()
}

/// How many images the driver made for the example's swap chains so far, by wl_shm or by dmabuf,
/// in its protocol's log: a new swap chain makes its own.
fn images_made(log: &str) -> usize {
    log.lines()
        .filter(|line| line.contains(".create_buffer(") || line.contains(".create_immed("))
        .count()
}

/// Where the pointer last entered or moved in the window, in the window's logical pixels: the
/// last two numbers of the last `wl_pointer`'s `enter` or `motion` in the log.
fn pointer_in_window(log: &str) -> Option<[f64; 2]> {
    let line = log.lines().rev().find(|line| {
        line.contains("wl_pointer#") && (line.contains(".enter(") || line.contains(".motion("))
    })?;
    let arguments = line.rsplit_once('(')?.1.trim_end().trim_end_matches(')');
    let mut numbers = arguments
        .rsplit(',')
        .map(|number| number.trim().parse::<f64>());
    let y = numbers.next()?.ok()?;
    let x = numbers.next()?.ok()?;
    Some([x, y])
}

/// The height of the bar that the host draws, in logical pixels, where the compositor draws none
/// in the log: no configure of `zxdg_toplevel_decoration_v1` in its server side's mode, 2.
fn host_bar(log: &str) -> f64 {
    let server = log.lines().any(|line| {
        line.contains("zxdg_toplevel_decoration_v1#") && line.contains(".configure(2)")
    });
    if server {
        0.0
    } else {
        f64::from(uwui::host::BAR_HEIGHT)
    }
}

/// Gives `command` to the series' input, if the compositor takes input, `scripts/compositor-input.py`.
fn input(command: &str) -> bool {
    let Some(socket) = std::env::var_os("SLIME_COMPOSITOR_INPUT") else {
        return false;
    };
    let mut stream = UnixStream::connect(socket).expect("the input's server");
    writeln!(stream, "{command}").expect("the command is sent");
    let mut answer = String::new();
    BufReader::new(stream)
        .read_line(&mut answer)
        .expect("the input's server answers");
    assert_eq!(
        answer.trim(),
        "done",
        "the input's server did not run {command:?}"
    );
    true
}

/// Moves the pointer to `x` and `y` of the output through the series' input, if it takes input.
fn move_pointer(x: u32, y: u32) -> bool {
    input(&format!("move-to {x} {y}"))
}

/// The example running, its protocol logged into a file named for the test, its output read on
/// a thread of its own so that the test waits for each line with a bound.
struct Example {
    child: Child,
    lines: mpsc::Receiver<String>,
    log: PathBuf,
    /// Its standard input, where it takes commands, with `--commands`.
    commands: Option<ChildStdin>,
    display: Display,
}

impl Example {
    /// Starts the example, its log in `log`, a file of the test's directory, and its start's
    /// token of activation `token`, and waits for its first line.
    fn start(log: &str, token: &str) -> Self {
        Self::start_with(log, token, false)
    }

    /// Starts the example as [`start`](Self::start) does, taking commands on its input if
    /// `commands`, in a state directory of its own, empty, named after `log`.
    fn start_with(log: &str, token: &str, commands: bool) -> Self {
        let state = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("state-{log}"));
        let _ = std::fs::remove_dir_all(&state);
        Self::start_in(log, token, commands, &state)
    }

    /// Starts the example as [`start_with`](Self::start_with) does, in the state directory
    /// `state`, where it keeps its crash reports, never the user's own.
    fn start_in(log: &str, token: &str, commands: bool, state: &std::path::Path) -> Self {
        Self::spawn(log, token, commands, state, &[]).started()
    }

    /// Starts the example as [`start`](Self::start) does, its frame's shadow forced on the
    /// processor's adapter, lavapipe (`UWUI_FRAME_SHADOW`): its window has margins where uwui
    /// draws its frame.
    fn start_framed(log: &str, token: &str) -> Self {
        let state = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("state-{log}"));
        let _ = std::fs::remove_dir_all(&state);
        Self::spawn_with(
            log,
            token,
            false,
            &state,
            &[],
            &[("UWUI_FRAME_SHADOW", "1")],
        )
        .started()
    }

    /// Waits for its first line, `started`.
    fn started(self) -> Self {
        let started = self
            .lines
            .recv_timeout(SETTLE)
            .expect("the example writes its first line");
        assert_eq!(started, "started", "the example did not start");
        self
    }

    /// Starts the example as [`start_in`](Self::start_in) does, with `arguments` more, without
    /// waiting for its first line.
    fn spawn(
        log: &str,
        token: &str,
        commands: bool,
        state: &std::path::Path,
        arguments: &[&str],
    ) -> Self {
        Self::spawn_with(log, token, commands, state, arguments, &[])
    }

    /// Starts the example as [`spawn`](Self::spawn) does, with the variables of `environment`.
    fn spawn_with(
        log: &str,
        token: &str,
        commands: bool,
        state: &std::path::Path,
        arguments: &[&str],
        environment: &[(&str, &str)],
    ) -> Self {
        let display = display();
        let log = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(log);
        let log_file = std::fs::File::create(&log).expect("the example's log");
        let mut command = Command::new(example("application"));
        command.args(arguments).envs(environment.iter().copied());
        if commands {
            command.arg("--commands").stdin(Stdio::piped());
        }
        let mut child = command
            .env("UWUI_TRACE", log.with_extension("trace.json"))
            .env("WAYLAND_DEBUG", "client")
            .env("XDG_ACTIVATION_TOKEN", token)
            .env("XDG_STATE_HOME", state)
            .env("DBUS_SESSION_BUS_ADDRESS", NO_BUS)
            .stdout(Stdio::piped())
            .stderr(log_file)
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
            log,
            commands,
            display,
        }
    }

    /// Gives it `command` on its input, then waits for the line that it writes as it takes it.
    fn command(&mut self, command: &str, taken: &str) {
        assert_eq!(
            self.asked(command),
            taken,
            "the example did not take {command:?}"
        );
    }

    /// Gives it `command` on its input.
    fn send(&mut self, command: &str) {
        let input = self.commands.as_mut().expect("started with its commands");
        writeln!(input, "{command}").expect("the command is written");
        input.flush().expect("the command is sent");
    }

    /// Gives it `command` on its input: the line that it writes as it takes it.
    fn asked(&mut self, command: &str) -> String {
        self.send(command);
        self.lines
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("the example did not take {command:?}"))
    }

    /// Where the element at `path` lies in its window's image, and whether it takes input.
    #[cfg(feature = "agents")]
    fn place(&mut self, path: &str) -> Option<([f64; 2], bool)> {
        common::agents::placed(&self.asked(&format!("where {path}")))
    }

    fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Its protocol's log so far.
    fn read_log(&self) -> String {
        std::fs::read_to_string(&self.log).expect("the example's log reads")
    }

    /// Its trace so far, which the host writes from the window's opening.
    fn read_trace(&self) -> String {
        std::fs::read_to_string(self.log.with_extension("trace.json")).unwrap_or_default()
    }

    /// How many images it presented so far, and how many its swap chains made: on Wayland, as
    /// its protocol's log tells; on X11, the frames that its trace tells, for both.
    fn presented(&self) -> (usize, usize) {
        match self.display {
            Display::Wayland => {
                let log = self.read_log();
                (commits(&log), images_made(&log))
            }
            Display::X11 => {
                let frames = traced(&self.read_trace(), "frame");
                (frames, frames)
            }
        }
    }

    /// Where its window's top left lies on the screen, in pixels at a scale of 1, on X11: as
    /// `xdotool` finds it by the process that `_NET_WM_PID` names.
    fn x11_origin(&self) -> [f64; 2] {
        let xdotool = |arguments: &[&str]| {
            let output = Command::new("xdotool")
                .args(arguments)
                .output()
                .expect("xdotool runs");
            String::from_utf8_lossy(&output.stdout).into_owned()
        };
        let pid = self.pid().to_string();
        let found = xdotool(&["search", "--sync", "--pid", &pid]);
        let window = found
            .lines()
            .next()
            .unwrap_or_else(|| panic!("xdotool finds no window of the example"));
        let geometry = xdotool(&["getwindowgeometry", "--shell", window]);
        let value = |name: &str| {
            geometry
                .lines()
                .find_map(|line| line.strip_prefix(name)?.parse::<f64>().ok())
                .unwrap_or_else(|| panic!("xdotool gives no {name} of the window: {geometry}"))
        };
        [value("X="), value("Y=")]
    }

    /// Sends it `signal`, `TERM` or `KILL`.
    fn signal(&self, signal: &str) {
        let sent = Command::new("kill")
            .args([&format!("-{signal}"), &self.pid().to_string()])
            .status()
            .expect("kill runs");
        assert!(sent.success(), "SIG{signal} was not sent");
    }

    /// Ends it by SIGTERM, which asks it to close: its last lines, once it ended with success.
    fn end_on_sigterm(mut self) -> Vec<String> {
        self.signal("TERM");
        let deadline = Instant::now() + Duration::from_secs(10);
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("the example's status") {
                break status;
            }
            assert!(
                Instant::now() < deadline,
                "the example did not end on SIGTERM"
            );
            std::thread::sleep(Duration::from_millis(50));
        };
        // Its output ended with it: the thread sends what is left, then stops.
        let rest = self.lines.iter().collect();
        eprint!("{}", self.read_log());
        assert!(status.success(), "the example ended with {status}");
        rest
    }
}

impl Example {
    /// Waits for it to end by itself, for at most 10 s: its status and its last lines.
    fn end_by_itself(&mut self) -> (std::process::ExitStatus, Vec<String>) {
        let deadline = Instant::now() + Duration::from_secs(10);
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("the example's status") {
                break status;
            }
            assert!(Instant::now() < deadline, "the example did not end");
            std::thread::sleep(Duration::from_millis(50));
        };
        (status, self.lines.iter().collect())
    }
}

impl Drop for Example {
    /// Ends the example if the test fails before it does; a test that passed fails if Vulkan's
    /// validation layer, where it is installed, found something wrong in the run.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if std::thread::panicking() {
            return;
        }
        let log = self.read_log();
        let said: Vec<&str> = log
            .lines()
            .filter(|line| line.contains("validation layer says"))
            .collect();
        assert!(said.is_empty(), "{}", said.join("\n"));
    }
}

/// Where the environment names the folder of Vulkan's validation layer, it checks the example: a
/// layer that nobody hears would pass for one that has nothing to say.
#[test]
fn the_validation_layer_checks_the_application_where_it_is_installed() {
    if std::env::var_os("VK_ADD_LAYER_PATH").is_none() {
        println!("validation: not run, no layer named");
        return;
    }
    let example = Example::start_with("validation-application.log", "", true);
    example.first_image_of(0);
    let log = example.read_log();
    assert!(
        log.contains("validation layer checks every call"),
        "no validation layer checks the example: {}",
        example.log.display()
    );
    println!("validation: the layer checks every call");
    let _ = example.end_on_sigterm();
}

#[test]
fn the_application_rests_wakes_for_the_pointer_and_ends_on_a_signal() {
    let example = Example::start("rest-application.log", "");
    let shown = example.log.display().to_string();
    if let Err(error) = at_rest(&example) {
        panic!("the example is not at rest after its start: {error}");
    }
    assert!(
        example.presented().0 > 0,
        "the example presented no image: {shown}"
    );
    assert!(
        traced(&example.read_trace(), "frame") > 0,
        "the example's trace holds no frame: {shown}"
    );
    // Every compositor of the series tells when an image showed (`wp_presentation`); X11 only
    // where the driver presents through Present, which a software one does not.
    if example.display == Display::Wayland {
        assert!(
            traced(&example.read_trace(), "shown") > 0,
            "the example's trace tells no image shown: {shown}"
        );
    }

    // The output's middle first, which the window covers in most compositors of the series; else
    // the points that `window_origin` tries, as Yuna lays a first window in a column at the left.
    let mut typed = false;
    if move_pointer(960, 540) {
        std::thread::sleep(Duration::from_secs(1));
        let origin = content_origin(&example);
        let before = example.presented().0;
        let place =
            |at: [f64; 2]| [origin[0] + at[0], origin[1] + at[1]].map(|side| side.round() as u32);
        let add = place(ADD);
        assert!(move_pointer(add[0], add[1]));
        let deadline = Instant::now() + Duration::from_secs(5);
        while example.presented().0 == before {
            assert!(
                Instant::now() < deadline,
                "the pointer on the button drew no frame: {shown}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        if let Err(error) = at_rest(&example) {
            panic!("the example is not at rest after the pointer hovered its button: {error}");
        }
        assert!(
            traced(&example.read_trace(), "input to present") > 0,
            "the hover's frames are in no input to present of the trace: {shown}"
        );

        // A name typed into the field, and a row added under it: the keyboard's way whole.
        let field = place(FIELD);
        assert!(move_pointer(field[0], field[1]));
        assert!(input("click"));
        assert!(input("key s"));
        assert!(input("key a"));
        assert!(move_pointer(add[0], add[1]));
        assert!(input("click"));
        let added = example
            .lines
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("the click on Add added no row: {shown}"));
        assert_eq!(added, "added sa", "the field did not take the keys typed");
        println!("keys: typed");
        typed = true;
        if let Err(error) = at_rest(&example) {
            panic!("the example is not at rest after the keys typed: {error}");
        }
    }

    if example.display == Display::X11 {
        // Present tells the images shown where the driver presents through it, with RandR's
        // period where it gives one.
        if traced(&example.read_trace(), "shown") > 0 {
            println!("period: images shown told by Present");
        } else {
            println!("period: none, measured from the signals");
        }
        assert_eq!(
            example.end_on_sigterm(),
            ["closing asked", "stopped", "dropped"],
            "the example was not asked to close, then stopped"
        );
        return;
    }

    // The cursor that the host set, each shape of `wp_cursor_shape_v1` by its number: 9 is the
    // I-beam, which the field asks while the pointer lies over it.
    let log = example.read_log();
    let shapes: Vec<String> = log
        .lines()
        .filter(|line| line.contains("wp_cursor_shape_device_v1#") && line.contains(".set_shape("))
        .filter_map(|line| last_call(line, ".set_shape(")?.get(1).cloned())
        .collect();
    let entered = log.contains("wl_pointer#") && log.contains(".enter(");
    let cursor = match (shapes.is_empty(), entered) {
        (false, _) => "by shape",
        (true, true) => "the compositor's",
        (true, false) => "not run, the pointer never entered",
    };
    if !shapes.is_empty() && typed {
        assert!(
            shapes.iter().any(|shape| shape == "9"),
            "the cursor over the field was never the I-beam, its shapes {shapes:?}: {shown}"
        );
    }
    println!("cursor: {cursor}");
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"],
        "the example was not asked to close, then stopped"
    );
}

/// Gives `example` `command`, which it answers with `taken`, then waits until a new swap chain's
/// image is presented, for at most 10 s: how long that took from the command, to 50 ms. On X11,
/// whose trace tells no swap chain, until an image is presented after the command.
fn drawn_again(example: &mut Example, command: &str, taken: &str) -> Duration {
    let (presented, made) = example.presented();
    let asked = Instant::now();
    example.command(command, taken);
    let deadline = asked + Duration::from_secs(10);
    loop {
        let (now_presented, now_made) = example.presented();
        if now_presented > presented && now_made > made {
            return asked.elapsed();
        }
        assert!(
            Instant::now() < deadline,
            "after {command:?}, no new swap chain's image was presented: {}",
            example.log.display()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn the_application_draws_again_after_its_device_and_its_surface_are_lost() {
    let mut example = Example::start_with("lost-application.log", "", true);
    if let Err(error) = settled(&example) {
        panic!("the example never settled: {error}");
    }
    for (command, taken) in [
        ("lose device", "losing the device"),
        ("lose surface", "losing the surface"),
    ] {
        let took = drawn_again(&mut example, command, taken);
        // The surface given up is made again a second later.
        println!("{command}: drawn again in {} ms", took.as_millis());
        if let Err(error) = settled(&example) {
            panic!("the example never settled after {command:?}: {error}");
        }
    }
    // Once, after both: a recovery that keeps waking would wake it still.
    if let Err(error) = at_rest(&example) {
        panic!("the example is not at rest after its losses: {error}");
    }
    println!("lost: drawn again");
    // Two devices more are replaced; the fourth lost within five minutes ends the run, the
    // application stopped all the same.
    for _ in 0..2 {
        drawn_again(&mut example, "lose device", "losing the device");
    }
    example.command("lose device", "losing the device");
    let (status, rest) = example.end_by_itself();
    assert_eq!(
        status.code(),
        Some(1),
        "the fourth device lost did not end the run with EXIT_HOST_FAILED"
    );
    assert_eq!(
        rest,
        ["stopped", "dropped"],
        "the application was not stopped"
    );
    let log = example.read_log();
    assert!(
        log.contains("the GPU's device was lost again after 3 new ones within 5 minutes"),
        "the host did not tell why it ended: {}",
        example.log.display()
    );
}

/// The device and the surface lost while the window changes its size, one after the other and
/// together: each time the application draws again, then settles, and rests in the end. Where the
/// system resizes no window that asks, as an X server without a window manager, they are lost all the
/// same.
#[test]
fn the_application_draws_again_after_losses_during_a_resize() {
    let mut example = Example::start_with("lost-resized-application.log", "", true);
    if let Err(error) = settled(&example) {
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
        let (presented, made) = example.presented();
        let asked = || std::iter::once(&resize).chain(losses);
        // Sent together, without waiting for the resize, nor for a loss to be recovered from.
        for (command, _) in asked() {
            example.send(command);
        }
        for (command, taken) in asked() {
            assert_eq!(example.next_line(command), *taken);
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let (now_presented, now_made) = example.presented();
            if now_presented > presented && now_made > made {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "after {resize:?} and {losses:?}, no new swap chain's image was presented: {}",
                example.log.display()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        if let Err(error) = settled(&example) {
            panic!("the example never settled after {resize:?} and {losses:?}: {error}");
        }
    }
    if let Err(error) = at_rest(&example) {
        panic!("the example is not at rest after its losses during a resize: {error}");
    }
    println!("lost during a resize: drawn again");
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"]
    );
}

impl Example {
    /// Waits, for at most 10 s, until `done` says that it did `what`.
    fn until(&self, what: &str, done: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(
                Instant::now() < deadline,
                "not done within 10 s: {what}: {}",
                self.log.display()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Waits, for at most 10 s, until it told that `attempts` to replace its lost device failed.
    fn device_refused(&self, attempts: usize) {
        let told = "no new GPU device replaces the lost one yet";
        self.until(&format!("{attempts} attempts at a new device"), || {
            self.read_log().matches(told).count() >= attempts
        });
    }

    /// The frames of the window of the target numbered `target`, as its trace tells them.
    fn frames_of(&self, target: u32) -> usize {
        let of = format!("\"target\":{target}}}");
        let trace = self.read_trace();
        let lines = trace.lines().filter(|line| line.contains(&of));
        lines.map(|line| traced(line, "frame")).sum()
    }
}

/// The first window's surface is given up, then the device is lost by the other window's next frame,
/// while the host still waits to make that surface again: the new device makes both.
#[test]
fn a_window_without_its_surface_as_the_device_is_lost_draws_again_with_the_others() {
    let mut example = Example::start_with("lost-together-application.log", "", true);
    example.first_image_of(0);
    example.command("window", "opened window 1");
    example.first_image_of(1);
    // Every window draws without an end.
    example.command("spin", "spinning");
    example.send("lose surface");
    example.send("lose device");
    for taken in ["losing the surface", "losing the device"] {
        assert_eq!(example.next_line(taken), taken);
    }
    let replaced = "the GPU's device was lost; a new one replaces it";
    example.until("the device replaced", || {
        example.read_log().contains(replaced)
    });
    let before = [0, 1].map(|target| example.frames_of(target));
    example.until("both windows drawn on the new device", || {
        (0..)
            .zip(before)
            .all(|(target, before)| example.frames_of(target) > before)
    });
    println!("a surface and the device lost: both windows drawn again");
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"]
    );
}

/// The device comes back at the fourth attempt: the attempts come at once, then 1, 3 and 7 s after
/// the loss.
#[test]
fn a_device_that_comes_back_later_finds_the_application_at_rest_and_answering() {
    let mut example = Example::start_with("late-device-application.log", "", true);
    example.first_image_of(0);
    example.command("window", "opened window 1");
    example.first_image_of(1);
    if let Err(error) = settled(&example) {
        panic!("the example never settled with two windows: {error}");
    }
    let (presented, made) = example.presented();
    example.command("lose device 3", "losing the device");
    example.device_refused(1);
    // It answers, and the window closed is no longer one to draw into.
    example.command("close 1", "closing window 1");
    assert_eq!(
        example.next_line("a window closed without a device"),
        "window 1 closed"
    );
    example.command("title without a device", "naming the window");
    example.command("window", "opened window 2");
    example.device_refused(3);
    // Two seconds of the four before the next attempt, once this one's turn is over.
    std::thread::sleep(Duration::from_millis(500));
    let before = threads(example.pid()).expect("it runs");
    std::thread::sleep(Duration::from_secs(2));
    let after = threads(example.pid()).expect("it runs");
    assert_eq!(before, after, "it woke between two attempts for a device");
    assert_eq!(
        example.presented(),
        (presented, made),
        "it presented an image without a device: {}",
        example.log.display()
    );
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let (now_presented, now_made) = example.presented();
        if now_presented > presented && now_made > made {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the device came back, and no image was presented: {}",
            example.log.display()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    example.first_image_of(2);
    if let Err(error) = settled(&example) {
        panic!("the example never settled once its device came back: {error}");
    }
    println!("lost for a while: at rest, answering, then drawn again");
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"]
    );
}

#[test]
fn an_application_without_its_device_closes_when_asked() {
    let mut example = Example::start_with("no-device-application.log", "", true);
    example.first_image_of(0);
    example.command("lose device 100", "losing the device");
    example.device_refused(2);
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"]
    );
    println!("lost for good: closed when asked");
}

/// The files in `directory` whose names start with `start`, sorted.
fn files(directory: &std::path::Path, start: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(start))
        .map(|entry| entry.path())
        .collect();
    files.sort();
    files
}

#[test]
fn a_panic_leaves_its_report_and_the_next_start_finds_each_runs_marker() {
    let state = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("state-crashes");
    let _ = std::fs::remove_dir_all(&state);
    let crashes = state.join("dev.uwui.Application").join("crashes");

    // A panic in the application's step ends the run with EXIT_PANICKED, the application neither
    // stopped nor dropped, its report written and its marker left.
    let mut example = Example::start_in("panic-application.log", "", true, &state);
    example.command("panic", "panicking");
    let (status, rest) = example.end_by_itself();
    let shown = example.log.display().to_string();
    assert_eq!(
        status.code(),
        Some(101),
        "the panic did not end the run with EXIT_PANICKED: {shown}"
    );
    assert!(
        rest.is_empty(),
        "the application was called after its panic: {rest:?}"
    );
    let message = "the application was made to panic by its command";
    assert!(
        example
            .read_log()
            .contains(&format!("uwui's desktop host ended on a panic: {message}")),
        "the host did not tell the panic: {shown}"
    );
    let reports = files(&crashes, "crash-");
    assert_eq!(reports.len(), 1, "no report, or more than one: {reports:?}");
    let report = std::fs::read_to_string(&reports[0]).expect("the report reads");
    for told in [
        format!("message:\n{message}\n"),
        format!(
            "application: dev.uwui.Application {}\n",
            env!("CARGO_PKG_VERSION")
        ),
        "at: crates/uwui-desktop/examples/application.rs:".to_owned(),
        "backtrace:\n".to_owned(),
    ] {
        assert!(
            report.contains(&told),
            "{told:?} not in the report: {report}"
        );
    }
    assert!(
        !report.contains("GPU: none opened yet"),
        "the report names no GPU: {report}"
    );
    if let Some(home) = std::env::var_os("HOME").filter(|home| home.len() > 1) {
        let home = home.to_string_lossy();
        assert!(
            !report.contains(home.as_ref()),
            "the report names the home directory"
        );
    }
    assert_eq!(
        files(&crashes, "session-").len(),
        1,
        "the panic left no marker"
    );

    // The next start finds the panic's marker with its report; then a run killed, as the system's
    // killer of memory would, leaves its own.
    let example = Example::start_in("killed-application.log", "", false, &state);
    let report_name = reports[0]
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let log = example.read_log();
    assert!(
        log.contains("ended by a panic after") && log.contains(&report_name),
        "the next start did not find the panic's marker: {}",
        example.log.display()
    );
    example.signal("KILL");
    drop(example);

    // The start after finds the killed run's marker, ends cleanly, and the tally counts the three.
    let example = Example::start_in("after-crashes-application.log", "", false, &state);
    assert!(
        example
            .read_log()
            .contains("did not end: it was killed or aborted"),
        "the next start did not find the killed run's marker: {}",
        example.log.display()
    );
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"]
    );
    assert!(
        files(&crashes, "session-").is_empty(),
        "a marker was left after a clean end"
    );
    let hours = std::fs::read_to_string(crashes.join("hours")).expect("the tally reads");
    assert!(
        hours.starts_with("# hours 1\n") && hours.ends_with("sessions 3\ncrashes 2\n"),
        "the runs were not counted: {hours}"
    );
    println!("crashes: reported and found");
}

#[test]
fn a_panic_in_the_start_or_the_stop_ends_the_run_without_another_call() {
    let state = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("state-panic-calls");
    let _ = std::fs::remove_dir_all(&state);
    let crashes = state.join("dev.uwui.Application").join("crashes");
    // In its start: the run ends with EXIT_PANICKED before the application writes anything.
    let mut example = Example::spawn(
        "panic-start-application.log",
        "",
        false,
        &state,
        &["--panic-in", "start"],
    );
    let (status, rest) = example.end_by_itself();
    assert_eq!(
        status.code(),
        Some(101),
        "a panic in the start did not end the run with EXIT_PANICKED: {}",
        example.log.display()
    );
    assert!(
        rest.is_empty(),
        "the application was called after its panic: {rest:?}"
    );
    drop(example);
    // In its stop, once asked to close: neither stopped again nor dropped.
    let example = Example::spawn(
        "panic-stop-application.log",
        "",
        false,
        &state,
        &["--panic-in", "stop"],
    );
    let started = example
        .lines
        .recv_timeout(SETTLE)
        .expect("the example writes its first line");
    assert_eq!(started, "started");
    let mut example = example;
    example.signal("TERM");
    let (status, rest) = example.end_by_itself();
    assert_eq!(
        status.code(),
        Some(101),
        "a panic in the stop did not end the run with EXIT_PANICKED: {}",
        example.log.display()
    );
    assert_eq!(
        rest,
        ["closing asked"],
        "the application was called after its panic"
    );
    let reports = files(&crashes, "crash-");
    assert_eq!(reports.len(), 2, "a report for each panic: {reports:?}");
    for (report, call) in reports.iter().zip(["start", "stop"]) {
        let report = std::fs::read_to_string(report).expect("the report reads");
        assert!(
            report.contains(&format!("made to panic in its {call}")),
            "the report of the panic in its {call}: {report}"
        );
    }
}

#[test]
fn a_second_termination_ends_an_application_that_keeps_its_window() {
    let mut example = Example::start_with("keep-application.log", "", true);
    example.command("keep", "keeping its window");
    example.signal("TERM");
    let asked = example
        .lines
        .recv_timeout(Duration::from_secs(10))
        .expect("the example was asked to close");
    assert_eq!(asked, "closing asked");
    // Past the window within which a signal repeats the first.
    std::thread::sleep(Duration::from_millis(700));
    assert!(
        example
            .child
            .try_wait()
            .expect("the example's status")
            .is_none(),
        "the example ended though it kept its window"
    );
    example.signal("TERM");
    let (status, rest) = example.end_by_itself();
    assert_eq!(
        status.code(),
        Some(130),
        "the second termination did not end the run with EXIT_TERMINATED"
    );
    assert!(
        rest.is_empty(),
        "the application was called after the second signal: {rest:?}"
    );
}

impl Example {
    /// Waits for the first image of the window of the target numbered `target` to be presented,
    /// as its trace tells, for at most `SETTLE`.
    fn first_image_of(&self, target: u32) {
        let first = format!("\"image\":0,\"target\":{target}}}");
        let deadline = Instant::now() + SETTLE;
        while !self.read_trace().contains(&first) {
            assert!(
                Instant::now() < deadline,
                "the window of target {target} presented no image: {}",
                self.log.display()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Its next line, within 10 s.
    fn next_line(&self, what: &str) -> String {
        self.lines
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("the example wrote no line: {what}"))
    }
}

/// Two windows open, each drawing its first image, then at rest; the first closed while the
/// second stays, which goes on and settles; a third opened; a termination signal then asked once for
/// both, which end with the run
/// (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`).
#[test]
fn several_windows_rest_close_one_by_one_and_end_on_one_question() {
    let mut example = Example::start_with("windows-application.log", "", true);
    example.first_image_of(0);
    example.command("window", "opened window 1");
    example.first_image_of(1);
    if let Err(error) = settled(&example) {
        panic!("the example never settled with two windows: {error}");
    }
    if let Err(error) = at_rest(&example) {
        panic!("the example is not at rest with two windows: {error}");
    }
    println!("two windows: at rest");
    // The first window closed: the second goes on alone.
    example.command("close 0", "closing window 0");
    assert_eq!(
        example.next_line("the first window closed"),
        "window 0 closed"
    );
    if let Err(error) = settled(&example) {
        panic!("the example never settled once its first window closed: {error}");
    }
    example.command("window", "opened window 2");
    example.first_image_of(2);
    println!("the first window closed: the others go on");
    // One question for the whole program, its two windows open.
    let rest = example.end_on_sigterm();
    assert_eq!(
        rest,
        ["closing asked", "stopped", "dropped"],
        "the termination was not asked once for every window"
    );
}

/// The application closes its only window: the run ends, the application stopped, with
/// status 0.
#[test]
fn the_last_window_closed_ends_the_run() {
    let mut example = Example::start_with("last-window-application.log", "", true);
    example.first_image_of(0);
    example.command("close 0", "closing window 0");
    let (status, rest) = example.end_by_itself();
    assert!(status.success(), "the run ended with {status}");
    assert_eq!(rest, ["stopped", "dropped"]);
}

/// How many lines `copy lines` puts on the clipboard: over a megabyte, many times what a pipe holds.
const LINES: usize = 200_000;

/// What the example writes once it pasted [`LINES`] lines.
fn lines_pasted() -> String {
    let lines: String = (0..LINES).map(|at| format!("{at}\n")).collect();
    let shown: String = lines.chars().take(60).collect();
    format!("pasted {} {}", lines.len(), shown.replace('\n', "\\n"))
}

/// Waits until `example`'s window shows and lies still: a compositor may move it as it opens.
fn opened(example: &Example) {
    example.first_image_of(0);
    if let Err(error) = settled(example) {
        panic!("the example never settled: {error}");
    }
}

/// The clipboard between two programs and within each, as a person copies and pastes
/// by the keys in a field and as a program does: a text with an accent, another of over a megabyte
/// each way, one that replaces another, several after one press, or from behind another program's
/// window; more reads than the layer takes of a program that answers none, the one too many told
/// at once; the program at rest after it; a copy that the program makes in the step that ends it, or
/// as it is asked to close. It writes
/// `clipboard: copied and pasted, kept after its program's end`, or `lost`, as the compositor
/// keeps a text or not once its program went.
#[test]
fn a_text_is_copied_and_pasted_between_programs() {
    let mut first = Example::start_with("clipboard-first.log", "", true);
    opened(&first);
    if std::env::var_os("SLIME_COMPOSITOR_INPUT").is_none() {
        println!("clipboard: not run, no input");
        let _ = first.end_on_sigterm();
        return;
    }
    let origin = content_origin(&first);
    let place = |at: [f64; 2]| [origin[0] + at[0], origin[1] + at[1]];

    // Within the program: a field's keys, and the program's own.
    click_at(place(FIELD));
    for keys in ["s", "a", "ctrl+a", "ctrl+c"] {
        assert!(input(&format!("key {keys}")));
    }
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(first.asked("paste"), "pasted 2 sa", "the field's copy");
    // The selection replaced, then the same text after it.
    assert!(input("key ctrl+v"));
    std::thread::sleep(Duration::from_millis(500));
    assert!(input("key ctrl+v"));
    std::thread::sleep(Duration::from_millis(500));
    click_at(place(ADD));
    assert_eq!(first.next_line("the row added"), "added sasa");
    first.command("copy café", "copying");
    assert_eq!(first.asked("paste"), "pasted 5 café");
    // Many copies after one press, each in the place of the one before, which Mutter refuses while
    // that one lives.
    for at in 0..4 {
        first.command(&format!("copy {at}"), "copying");
    }
    assert_eq!(first.asked("paste"), "pasted 1 3");
    assert_eq!(first.asked("paste after both"), "pasted 4 both");
    first.command(&format!("copy lines {LINES}"), "copying");
    assert_eq!(first.asked("paste"), lines_pasted());

    // To another program, which takes the focus as it opens, or once it is clicked.
    let mut second = Example::start_with("clipboard-second.log", "", true);
    opened(&second);
    let origin = content_origin(&second);
    let place = |at: [f64; 2]| [origin[0] + at[0], origin[1] + at[1]];
    click_at(place(FIELD));
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(second.asked("paste"), lines_pasted(), "from the other");
    // The first copies again while the second has the keyboard: some compositors refuse it, and the
    // copy that it still holds gives the new text.
    for at in 0..6 {
        first.command(&format!("copy behind {at}"), "copying");
    }
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(second.asked("paste"), "pasted 8 behind 5", "from behind");
    // The first stops answering. Of 17 reads, the layer refuses the last, which the program is told
    // though no event comes, and uwui drops the first for it; the others are given up in time.
    first.signal("STOP");
    let asked = Instant::now();
    for _ in 0..16 {
        second.send("paste");
    }
    // Once the layer has them: asked in the same step, uwui would drop one before the layer sees it.
    second.command("where nothing", "nowhere");
    second.send("paste");
    for at in 0..17 {
        assert_eq!(second.next_line("a read answered"), "pasted nothing");
        let took = asked.elapsed();
        assert_eq!(took < Duration::from_secs(4), at < 2, "read {at}: {took:?}");
    }
    first.signal("CONT");
    // Its time to drop the readers gone: on Wayland, they count among the sixteen until then
    // (`docs/debt.md`).
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        second.asked("paste"),
        "pasted 8 behind 5",
        "once it goes on"
    );
    // Replaced by the second, the first's copies are let go of, on Wayland but for one that the
    // compositor refused without a word; `uwui-windowing`'s own tests check X11's.
    second.command("copy other", "copying");
    assert_eq!(second.asked("paste"), "pasted 5 other");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let log = first.read_log();
        let made = log.matches(".create_data_source(").count();
        let gone = log
            .lines()
            .filter(|line| line.contains("wl_data_source") && line.contains(".destroy("))
            .count();
        if made - gone <= 1 {
            break;
        }
        assert!(Instant::now() < deadline, "{gone} let go of, of {made}");
        std::thread::sleep(Duration::from_millis(50));
    }
    if let Err(error) = at_rest(&first) {
        panic!("the first is not at rest once its copies were replaced: {error}");
    }

    // Copied in the step that ends the program, after the same press as the copy before.
    let asked = Instant::now();
    second.command("quit with last words", "copying and closing");
    let (status, rest) = second.end_by_itself();
    let took = asked.elapsed();
    assert!(status.success(), "the run ended with {status}");
    assert_eq!(rest, ["stopped", "dropped"]);
    // The layer waits a second at most, which its own tests check; a loaded machine adds its own.
    assert!(
        (Duration::from_millis(200)..Duration::from_secs(5)).contains(&took),
        "the end took {took:?}"
    );
    let log = second.read_log();
    let copies = |log: &str| log.matches(".set_selection(wl_data_source").count();
    if second.display == Display::Wayland {
        assert_eq!(copies(&log), 2, "the last copy reached the compositor");
    }
    // The first takes the focus back, by a click where the second lay above it.
    click_at(place(FIELD));
    std::thread::sleep(Duration::from_millis(500));
    let kept = match first.asked("paste").as_str() {
        "pasted 10 last words" => "kept",
        "pasted nothing" => "lost",
        other => panic!("another text: {other:?}"),
    };
    println!("clipboard: copied and pasted, {kept} after its program's end");
    // Copied as the program is asked to close: it reaches the compositor, and the program's end
    // waits for its readers.
    first.command("closing with goodbye", "copying once asked to close");
    let before = copies(&first.read_log());
    let (log, shown) = (first.log.clone(), first.display);
    let asked = Instant::now();
    let _ = first.end_on_sigterm();
    let took = asked.elapsed();
    assert!(took >= Duration::from_millis(200), "the end took {took:?}");
    if shown == Display::Wayland {
        let log = std::fs::read_to_string(log).expect("the example's log reads");
        assert_eq!(copies(&log), before + 1, "the copy as it closed");
    }
}

/// A token of activation that no compositor gave, which the example's start passes on all the same.
const TOKEN: &str = "uwui-desktop-test-token";

/// The bar's field of the example, and those that `fields` shows, by their paths.
const NAME: &str = "main/window/bar/name";
const NOTES: &str = "main/window/fields/notes";
const SECRET: &str = "main/window/fields/secret";

/// The example started with its log in `log`, its fields shown, that of its bar in focus, and the input
/// method that the test drives, which was told the field; none where there is none.
fn written_through_a_method(log: &str) -> Option<(Example, Method)> {
    let Some(method) = Method::of_the_environment() else {
        println!("method: not run: no input method");
        return None;
    };
    let mut example = Example::start_with(log, "", true);
    example.command("fields", "showing the fields");
    example.command(&format!("focus {NAME}"), "focusing");
    // Its own input: the method may still be told of an example that just ended.
    until_told(&method, &example, 1);
    Some((example, method))
}

impl Example {
    /// Waits until its field at `path` holds `text`, for 5 s at most.
    fn holds(&mut self, path: &str, text: &str) {
        let expected = format!("holds {text}");
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let held = self.asked(&format!("holds {path}"));
            if held == expected.trim_end() || held == expected {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "{path}: {held:?}, not {expected:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Whether an image went to the compositor since it last sent `request` of its text input.
    fn presents_after(&self, request: &str) -> bool {
        let log = self.read_log();
        let last = log.rfind(&format!(".{request}(")).expect("the request");
        log[last..]
            .lines()
            .any(|line| line.contains("-> wl_surface#") && line.contains(".commit()"))
    }

    /// How many times it sent `request` of its text input.
    fn told_its_method(&self, request: &str) -> usize {
        let sent = format!(".{request}(");
        let lines = self.read_log();
        let lines = lines.lines();
        lines
            .filter(|line| line.contains("-> zwp_text_input_v3") && line.contains(&sent))
            .count()
    }
}

#[test]
fn an_input_method_writes_in_a_field() {
    let Some((mut example, method)) = written_through_a_method("method.log") else {
        return;
    };
    // Composed, then written, the caret's box told as it moves.
    example.is_edited(&method, "composing=にほ", "にほ");
    example.is_edited(&method, "composing=にほん", "にほん");
    example.is_edited(&method, "commit=日本", "日本");
    // The two at once, and nothing composed any more.
    example.is_edited(&method, "commit=の composing=ご", "日本のご");
    example.is_edited(&method, "", "日本の");
    if method.is("yuna") {
        println!("method: composed, written");
        example.end_on_sigterm();
        return;
    }
    // The text around the caret told back, then a deletion across characters of three bytes.
    method.is_told(&["focus=9 anchor=9", "text=日本の"]);
    example.is_edited(&method, "delete=6,0 commit=é", "日é");
    method.is_told(&["focus=5 anchor=5", "text=日é"]);
    // A clause converted, marked from its start: the method's window beside it, not at the caret.
    let caret = example.is_edited(&method, "composing=いろは marked=9-9", "日éいろは");
    let clause = example.is_edited(&method, "composing=いろは marked=0-3", "日éいろは");
    assert!(clause < caret, "the box at {clause}, the caret at {caret}");
    // Both compositors say again what is composed, KWin without its clause: it stays.
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(example.last_box()[0], clause, "the box left the clause");
    method.does("edit");
    println!("method: composed, written, deleted, told");
    example.end_on_sigterm();
}

impl Example {
    /// Has `method` make `edit` in the bar's field, which then holds `text`: gives the left of the
    /// box that it tells the method next, which the edit moves. A compositor may drop an edit that
    /// crosses what the field tells: the next one waits for it, as a person's next key does. KWin
    /// gives what is written and what is composed as two edits, a box told between them maybe: the
    /// box is the one that follows the last text given.
    fn is_edited(&mut self, method: &Method, edit: &str, text: &str) -> f64 {
        let (before, start) = (self.last_box()[0], self.read_log().len());
        method.does(format!("edit {edit}").trim_end());
        self.holds(NAME, text);
        let given = |what: &str| edit.split(' ').find_map(|part| part.strip_prefix(what));
        let last = given("composing=").or_else(|| given("commit="));
        let last = last.map_or(".done(".to_owned(), |text| format!("(\"{text}\""));
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let left = self.last_box()[0];
            let log = self.read_log();
            let followed = log[start..].split_once(&last);
            let followed =
                followed.is_some_and(|(_, after)| after.contains(".set_cursor_rectangle("));
            if followed && left != before {
                return left;
            }
            assert!(Instant::now() < deadline, "the box stays at {left}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The box that it last told its input method, in logical pixels: its left, its top, its width
    /// and its height.
    fn last_box(&self) -> [f64; 4] {
        let log = self.read_log();
        let call = last_call(&log, ".set_cursor_rectangle(").expect("a box told");
        let sides: Vec<f64> = call.iter().filter_map(|side| side.parse().ok()).collect();
        sides.try_into().expect("four sides")
    }
}

#[test]
fn a_composition_left_is_kept_and_nothing_of_it_comes_late() {
    let Some((mut example, method)) = written_through_a_method("method-left.log") else {
        return;
    };
    // Left for a field of several lines, then for a secret, whose text no one is told.
    method.does("edit composing=にほ");
    example.holds(NAME, "にほ");
    example.command(&format!("focus {NOTES}"), "focusing");
    if !method.is("yuna") {
        method.is_told(&["told on", "multiline=1", "text="]);
    }
    example.holds(NAME, "にほ");
    example.holds(NOTES, "");
    until_told(&method, &example, 2);
    method.does("edit composing=か");
    example.holds(NOTES, "か");
    example.command(&format!("focus {SECRET}"), "focusing");
    until_told(&method, &example, 3);
    method.does("edit commit=pass");
    example.holds(SECRET, "pass");
    example.holds(NOTES, "か");
    if !method.is("yuna") {
        method.is_told(&["secret=1", "focus=0 anchor=0 text="]);
    }
    let log = example.read_log();
    assert!(
        !log.contains("set_surrounding_text(\"p"),
        "the secret is told"
    );
    // The program's own text ends what is composed, and the method writes after it.
    example.command(&format!("focus {NAME}"), "focusing");
    until_told(&method, &example, 4);
    method.does("edit composing=ん");
    example.holds(NAME, "にほん");
    example.command("write new", "writing");
    example.holds(NAME, "new");
    until_told(&method, &example, 5);
    method.does("edit commit=日");
    example.holds(NAME, "new日");
    // Another window takes the keyboard, then gives it back.
    method.does("edit composing=よ");
    example.holds(NAME, "new日よ");
    example.command("window", "opened window 1");
    let left = Instant::now() + Duration::from_secs(5);
    while example.told_its_method("disable") < 5 {
        assert!(Instant::now() < left, "the first window's input is not off");
        std::thread::sleep(Duration::from_millis(10));
    }
    example.holds(NAME, "new日よ");
    example.command("focus other/panel/name", "focusing");
    until_told(&method, &example, 6);
    method.does("edit commit=る");
    example.holds("other/panel/name", "る");
    example.command("close 1", "closing window 1");
    assert_eq!(example.next_line("the window closed"), "window 1 closed");
    until_told(&method, &example, 7);
    method.does("edit commit=！");
    example.holds(NAME, "new日よ！");
    println!("method: kept when left");
    example.end_on_sigterm();
}

/// Waits until `example` turned its input on `times` times and `method` is told a field.
fn until_told(method: &Method, example: &Example, times: usize) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while example.told_its_method("enable") < times {
        assert!(
            Instant::now() < deadline,
            "{} inputs started, not {times}",
            example.told_its_method("enable")
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    method.is_told(&["told on"]);
}

#[test]
fn an_input_method_ends_and_another_comes() {
    let Some((mut example, method)) = written_through_a_method("method-ends.log") else {
        return;
    };
    if !method.is("sway") {
        println!("method: never ends");
        example.end_on_sigterm();
        return;
    }
    method.does("edit composing=にほ");
    example.holds(NAME, "にほ");
    method.does("leave");
    example.holds(NAME, "にほ");
    method.does("come");
    until_told(&method, &example, 2);
    method.is_told(&["focus=6 anchor=6", "text=にほ"]);
    method.does("edit commit=ん");
    example.holds(NAME, "にほん");
    println!("method: ends, another comes");
    example.end_on_sigterm();
}

#[test]
fn a_field_that_takes_text_rests() {
    let Some((mut example, method)) = written_through_a_method("method-rests.log") else {
        return;
    };
    method.does("edit composing=に");
    example.holds(NAME, "に");
    // Still, so that no image comes but for the input: a text of the program's starts another, on
    // once its own image is drawn. KWin, of version 2, takes its box with the next one alone.
    if let Err(error) = settled(&example) {
        panic!("{error}");
    }
    example.command("write new", "writing");
    until_told(&method, &example, 2);
    let deadline = Instant::now() + Duration::from_secs(5);
    while method.is("kwin") && !example.presents_after("enable") {
        assert!(Instant::now() < deadline, "no image follows the input");
        std::thread::sleep(Duration::from_millis(10));
    }
    method.does("edit composing=に");
    example.holds(NAME, "newに");
    if let Err(error) = at_rest(&example) {
        panic!("{error}");
    }
    println!("method: at rest");
    example.end_on_sigterm();
}

#[test]
fn the_window_draws_at_the_scale_that_the_compositor_prefers() {
    let example = Example::start_framed("scale-application.log", TOKEN);
    // Settled, the window has its last scale: the compositor tells it once the window shows.
    if let Err(error) = settled(&example) {
        panic!("the example never settled: {error}");
    }
    let log = example.read_log();
    let preferred = preferred_scale(&log);
    let drawn = Drawn::read(&log)
        .unwrap_or_else(|| panic!("the example made no image: {}", example.log.display()));
    // The window's geometry is its size, and the surface shows the image at the window's size
    // and its margins, as wide on each side: the scale reached the compositor.
    let [left, _, width, _] = geometry(&log).unwrap_or([0.0, 0.0, drawn.shown, 0.0]);
    assert!(
        (width - drawn.logical).abs() < 1.0,
        "the window's geometry is {width} wide, the window being {}: {}",
        drawn.logical,
        example.log.display()
    );
    assert!(
        (drawn.shown - width - 2.0 * left).abs() < 1.0,
        "the surface shows its image {} wide, the window being {width} in margins of {left}: {}",
        drawn.shown,
        example.log.display()
    );
    let scale = drawn.scale();
    assert!(
        (scale - preferred).abs() < 0.01,
        "the window drew at {scale}, the compositor preferring {preferred}: {}",
        example.log.display()
    );
    println!("scale: {scale:?}");
    // The start's token activates the window.
    assert!(
        log.contains(&format!(".activate(\"{TOKEN}\", wl_surface#")),
        "the start's token did not activate the window: {}",
        example.log.display()
    );
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"]
    );
}

/// The window goes to another output, of scale 2, and comes back, then its output's scale becomes 1.5:
/// each time it is drawn at the scale of where it is, then rests. Only in a Yuna that the test may
/// change, `UWUI_TEST_SETS_SCALE=1`, whose outputs it leaves as it found them.
#[test]
fn the_window_follows_a_scale_that_changes() {
    if std::env::var_os("UWUI_TEST_SETS_SCALE").is_none_or(|value| value != "1") {
        println!("scale: not changed, UWUI_TEST_SETS_SCALE is not set");
        return;
    }
    let outputs = Outputs::with_a_second();
    let example = Example::start_framed("rescaled-application.log", "");
    if let Err(error) = settled(&example) {
        panic!("the example never settled: {error}");
    }
    let pid = example.pid().to_string();
    let window = yuna_msg(&["wait-window", "--pid", &pid, "--timeout", "10"]);
    draws_at(&example, 1.0);
    yuna_request(&format!(
        r#"{{"kind":"move_window_to_output","window":{window},"output":{}}}"#,
        outputs.second
    ));
    draws_at(&example, 2.0);
    yuna_request(&format!(
        r#"{{"kind":"move_window_to_output","window":{window},"output":{}}}"#,
        outputs.first
    ));
    draws_at(&example, 1.0);
    yuna_request(&format!(
        r#"{{"kind":"configure_output","output":{},"scale":1.5}}"#,
        outputs.first
    ));
    draws_at(&example, 1.5);
    if let Err(error) = at_rest(&example) {
        panic!("the example is not at rest after its scale changed: {error}");
    }
    println!("scale: followed from 1 to 2 and back, then to 1.5");
    let _ = example.end_on_sigterm();
}

/// Waits until the example's window is drawn at `scale`, which the compositor then prefers for it,
/// and has settled; fails after 10 s.
fn draws_at(example: &Example, scale: f64) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let log = example.read_log();
        let drawn = Drawn::read(&log).map(|drawn| drawn.scale());
        let preferred = preferred_scale(&log);
        if preferred == scale && drawn.is_some_and(|drawn| (drawn - scale).abs() < 0.01) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "where the scale is {scale}, the window drew at {drawn:?}, preferring {preferred}: {}",
            example.log.display()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    if let Err(error) = settled(example) {
        panic!("the example never settled at a scale of {scale}: {error}");
    }
}

/// Yuna's first output, at a scale of 1, and a second one beside it, at 2: their ids. Dropped, it
/// gives the first its scale back, in which the series' input counts, and takes the second away.
struct Outputs {
    first: String,
    second: String,
}

impl Outputs {
    fn with_a_second() -> Self {
        // A line for each output, `output <id> <name>: ...`.
        let ids = || -> Vec<String> {
            yuna_msg(&["outputs"])
                .lines()
                .filter_map(|line| line.split_whitespace().nth(1).map(str::to_owned))
                .collect()
        };
        let before = ids();
        yuna_request(r#"{"kind":"add_output","width":1920,"height":1080,"rate":60,"scale":2}"#);
        let second = ids().into_iter().find(|id| !before.contains(id));
        Self {
            first: before.into_iter().next().expect("Yuna has an output"),
            second: second.expect("Yuna lists the output added"),
        }
    }
}

impl Drop for Outputs {
    fn drop(&mut self) {
        // While the test fails already, a second panic would hide why.
        for request in [
            format!(
                r#"{{"kind":"configure_output","output":{},"scale":1}}"#,
                self.first
            ),
            format!(r#"{{"kind":"remove_output","output":{}}}"#, self.second),
        ] {
            let done = yuna(&["request", &request]);
            assert!(std::thread::panicking() || done.is_ok(), "{done:?}");
        }
    }
}

/// Sends `request`, in JSON, to the Yuna that `WAYLAND_DISPLAY` names.
fn yuna_request(request: &str) {
    yuna_msg(&["request", request]);
}

/// What `yuna msg` prints with `arguments`; the test fails if Yuna refuses.
fn yuna_msg(arguments: &[&str]) -> String {
    yuna(arguments).unwrap_or_else(|error| panic!("{error}"))
}

/// Runs `yuna msg` with `arguments`, its socket found beside `WAYLAND_DISPLAY`'s: what it printed, or
/// why it failed.
fn yuna(arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("yuna")
        .arg("msg")
        .args(arguments)
        .env_remove("YUNA_SOCKET")
        .output()
        .map_err(|error| format!("`yuna msg` does not run, Yuna not on the PATH? {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "`yuna msg {}`: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[test]
fn a_frame_callback_awaits_its_done() {
    // As a compositor on a loaded machine leaves them: two frames asked, then their callbacks
    // answered late, the object numbers reused.
    let asked = "[17:42:13.1] -> wl_surface#7.frame(new id wl_callback#53)
[17:42:13.2] {mesa vk display queue}  -> wl_surface#7.commit()
[17:42:13.4] -> wl_surface#7.frame(new id wl_callback#55)";
    assert_eq!(awaited_callbacks(asked), ["53", "55"]);
    let answered = format!(
        "{asked}
[17:42:15.2] {{Display Queue}} wl_display#1.delete_id(53)
[17:42:15.2] wl_callback#53.done(495841)
[17:42:15.2] wl_callback#55.done(495841)
[17:42:15.3] -> wl_surface#7.frame(new id wl_callback#53)"
    );
    assert_eq!(awaited_callbacks(&answered), ["53"]);
    assert!(awaited_callbacks("").is_empty());
}

/// A program that the test started, ended if the test fails before it does.
struct Started(Child);

impl Drop for Started {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn the_blank_window_presents_its_first_image_and_ends_on_a_signal() {
    let blank = example("blank");
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("rest-blank");
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("the test's directory");
    let trace = directory.join("trace.json");
    let mut started = Started(
        Command::new(&blank)
            .env("UWUI_TRACE", &trace)
            .env("XDG_STATE_HOME", &directory)
            .env("DBUS_SESSION_BUS_ADDRESS", NO_BUS)
            .stdout(Stdio::null())
            .spawn()
            .expect("the blank window starts"),
    );
    let deadline = Instant::now() + SETTLE;
    while traced(
        &std::fs::read_to_string(&trace).unwrap_or_default(),
        "frame",
    ) == 0
    {
        assert!(
            started.0.try_wait().expect("its status").is_none(),
            "the blank window ended before its first image"
        );
        assert!(
            Instant::now() < deadline,
            "the blank window presented no image within {SETTLE:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let sent = Command::new("kill")
        .args(["-TERM", &started.0.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(sent.success(), "SIGTERM was not sent");
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        if let Some(status) = started.0.try_wait().expect("its status") {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "the blank window did not end on SIGTERM"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(status.success(), "the blank window ended with {status}");
}

/// The size of the window's last buffer in the log, in pixels: its width and height, after a
/// shared memory pool's offset, or first of a dmabuf's; in logical pixels at the series' scale of
/// 1. None before the first.
fn buffer_size(log: &str) -> Option<[f64; 2]> {
    let line = log
        .lines()
        .rev()
        .find(|line| line.contains(".create_buffer(") || line.contains(".create_immed("))?;
    let (call, arguments) = line.split_once('(')?;
    let numbers: Vec<f64> = arguments
        .split(',')
        .filter_map(|number| number.trim().trim_end_matches(')').parse().ok())
        .collect();
    // A pool's buffer: the offset, then the width and the height; a dmabuf's: both first.
    let at = usize::from(call.ends_with(".create_buffer"));
    Some([*numbers.get(at)?, *numbers.get(at + 1)?])
}

/// The numbers among the arguments of `call` in `line`.
fn numbers_of(line: &str, call: &str) -> Vec<f64> {
    line.split_once(call)
        .and_then(|(_, arguments)| arguments.split(')').next())
        .map(|arguments| {
            arguments
                .split(',')
                .filter_map(|number| number.trim().parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// A rectangle of four numbers, `[x, y, width, height]`, from the first four of `numbers`.
fn rectangle(numbers: &[f64]) -> Option<[f64; 4]> {
    Some([
        *numbers.first()?,
        *numbers.get(1)?,
        *numbers.get(2)?,
        *numbers.get(3)?,
    ])
}

/// The window's geometry within its surface, the last that it asked in the log: its left, its
/// top, its width and its height, in the surface's logical pixels; none before the first, or where
/// uwui draws no frame.
fn geometry(log: &str) -> Option<[f64; 4]> {
    let line = log
        .lines()
        .rev()
        .find(|line| line.contains(".set_window_geometry("))?;
    rectangle(&numbers_of(line, ".set_window_geometry("))
}

/// The rectangles of the last region that the window gave by `request`, `.set_input_region(` or
/// `.set_opaque_region(`, in the log: those added to it since it was made.
fn region(log: &str, request: &str) -> Option<Vec<[f64; 4]>> {
    let lines: Vec<&str> = log.lines().collect();
    let at = lines.iter().rposition(|line| line.contains(request))?;
    let name = lines[at].split_once(request)?.1.split(')').next()?.trim();
    let made = format!("new id {name})");
    let from = lines[..at].iter().rposition(|line| line.contains(&made))?;
    let add = format!("{name}.add(");
    Some(
        lines[from..at]
            .iter()
            .filter(|line| line.contains(&add))
            .filter_map(|line| rectangle(&numbers_of(line, &add)))
            .collect(),
    )
}

/// The surface's size in its logical pixels, in the log: its viewport's destination, else its last
/// buffer's size over its buffer's scale.
fn surface_size(log: &str) -> Option<[f64; 2]> {
    let destination = log
        .lines()
        .rev()
        .find(|line| line.contains(".set_destination("))
        .map(|line| numbers_of(line, ".set_destination("))
        .filter(|numbers| numbers.first().is_some_and(|&width| width > 0.0));
    if let Some(numbers) = destination {
        return Some([*numbers.first()?, *numbers.get(1)?]);
    }
    let scale = log
        .lines()
        .rev()
        .find(|line| line.contains(".set_buffer_scale("))
        .and_then(|line| numbers_of(line, ".set_buffer_scale(").first().copied())
        .unwrap_or(1.0);
    buffer_size(log).map(|size| size.map(|side| side / scale))
}

/// Whether the window's last buffer in the log has alpha: wl_shm's ARGB8888, 0, or a format whose
/// code of four characters starts with `A`, as dmabuf's `AR24`.
fn image_has_alpha(log: &str) -> Option<bool> {
    let line = log
        .lines()
        .rev()
        .find(|line| line.contains(".create_buffer(") || line.contains(".create_immed("))?;
    // wl_shm's format is its last argument; dmabuf's, after its width and height.
    let format = if line.contains(".create_buffer(") {
        *numbers_of(line, ".create_buffer(").last()?
    } else {
        *numbers_of(line, ".create_immed(").get(2)?
    } as u32;
    Some(format == 0 || (format > 1 && format.to_le_bytes()[0] == b'A'))
}

/// The window's size, its geometry's where uwui draws its frame, else its last buffer's, in the
/// log, in logical pixels at the series' scale of 1.
fn window_size(log: &str) -> Option<[f64; 2]> {
    geometry(log)
        .map(|[_, _, width, height]| [width, height])
        .or_else(|| buffer_size(log))
}

/// Waits up to 5 s for the window to have a size that `good` takes ([`window_size`]): that size.
fn drawn_at(example: &Example, what: &str, good: impl Fn([f64; 2]) -> bool) -> [f64; 2] {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let size = window_size(&example.read_log());
        if let Some(size) = size.filter(|&size| good(size)) {
            return size;
        }
        assert!(
            Instant::now() < deadline,
            "the window was not {what}, drawn at {size:?}: {}",
            example.log.display()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Waits up to 5 s for the log to hold `request`, `.move(` or `.set_maximized(`, more than
/// `before` times: whether it did.
fn requested(example: &Example, request: &str, before: usize) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if example.read_log().matches(request).count() > before {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

/// Where the top left of the example's window lies on the output, in logical pixels at the
/// series' scale of 1: the pointer put on points of the output in turn, the middle first, until
/// one lies in the window, found where the compositor says that it lies in its surface, whose
/// margins the window's geometry tells. The place is the compositor's choice: Yuna puts a first
/// window in a column at the left, or in the middle with `--floating`.
fn window_origin(example: &Example) -> [f64; 2] {
    let points = [
        [960, 540],
        [480, 300],
        [1440, 300],
        [480, 780],
        [1440, 780],
        [960, 300],
        [960, 780],
    ];
    for at in points {
        // A step beside first, so that the compositor tells a move even where the pointer lay.
        assert!(move_pointer(at[0] - 1, at[1] - 1));
        std::thread::sleep(Duration::from_millis(100));
        let before = example.read_log().matches("wl_pointer#").count();
        assert!(move_pointer(at[0], at[1]));
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            let log = example.read_log();
            let last = log.lines().rev().find(|line| line.contains("wl_pointer#"));
            if log.matches("wl_pointer#").count() > before
                && last.is_some_and(|line| !line.contains(".leave("))
                && let Some([x, y]) = pointer_in_window(&log)
            {
                let [left, top, _, _] = geometry(&log).unwrap_or_default();
                return [f64::from(at[0]) - x + left, f64::from(at[1]) - y + top];
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    panic!(
        "the pointer reached the window at none of {points:?}: {}",
        example.log.display()
    );
}

/// Where the top left of the window's content lies on the output: below the bar that the host draws
/// where the compositor draws none.
fn content_origin(example: &Example) -> [f64; 2] {
    match example.display {
        Display::Wayland => {
            let [x, y] = window_origin(example);
            [x, y + host_bar(&example.read_log())]
        }
        Display::X11 => example.x11_origin(),
    }
}

/// Drags the primary button from `from` to `to` on the output, in steps, once the window asked
/// `request` of the compositor after the first step past the drag's threshold.
fn drag(example: &Example, request: &str, from: [f64; 2], to: [f64; 2]) {
    let point = |at: [f64; 2]| at.map(|side| side.round() as u32);
    let before = example.read_log().matches(request).count();
    let [x, y] = point(from);
    assert!(move_pointer(x, y));
    std::thread::sleep(Duration::from_millis(300));
    assert!(input("press"));
    let step = [from[0] + 12.0, from[1] + 8.0];
    let [x, y] = point(step);
    assert!(move_pointer(x, y));
    assert!(
        requested(example, request, before),
        "the window asked no {request} of the compositor"
    );
    for share in [0.25, 0.5, 0.75, 1.0] {
        let at = [
            step[0] + (to[0] - step[0]) * share,
            step[1] + (to[1] - step[1]) * share,
        ];
        let [x, y] = point(at);
        assert!(move_pointer(x, y));
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(input("release"));
    std::thread::sleep(Duration::from_millis(500));
}

/// A click of the primary button at `at` on the output, the pointer resting there first.
fn click_at(at: [f64; 2]) {
    let [x, y] = at.map(|side| side.round() as u32);
    assert!(move_pointer(x, y));
    std::thread::sleep(Duration::from_millis(500));
    assert!(input("click"));
}

/// Where the middle of the bar's button `place`, counted from its end, 0 the close button, lies
/// in a window `width` logical pixels wide whose top left lies at `origin`: the bar's end padding,
/// then buttons of 28 pixels with 2 between them, in the look of uwui's tests.
fn bar_button(origin: [f64; 2], width: f64, place: f64) -> [f64; 2] {
    let bar = f64::from(uwui::host::BAR_HEIGHT);
    [
        origin[0] + width - 4.0 - 14.0 - place * 30.0,
        origin[1] + bar / 2.0,
    ]
}

/// An agent attaches to the example once the person clicked its button *Agents* and answered the
/// prompt, drives it, and is let go by the person's click on the mark
/// (`docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`).
#[cfg(feature = "agents")]
#[test]
fn an_agent_attaches_as_the_person_allows_it() {
    use common::agents::{self, ACT, ALLOW_ONCE, DETACH, LISTEN};

    if display() == Display::X11 {
        println!("agents: not run, the window's place is read in Wayland's protocol");
        return;
    }
    let mut example = Example::start_with("agents-application.log", "", true);
    if let Err(error) = settled(&example) {
        panic!("the example never settled: {error}");
    }
    if !move_pointer(960, 540) {
        println!("agents: not run, the compositor takes no input");
        return;
    }
    // The window's image starts at its margins, where uwui draws its frame.
    let [x, y] = window_origin(&example);
    let [left, top, _, _] = geometry(&example.read_log()).unwrap_or_default();
    let on_output = |at: [f64; 2]| [x - left + at[0], y - top + at[1]];

    let listen = agents::enabled("the button Agents", || example.place(LISTEN));
    click_at(on_output(listen));
    assert_eq!(
        example.next_line("the click on Agents"),
        "listening for agents"
    );
    let attaching = agents::attaching(example.pid());
    let act = agents::enabled("the prompt's choice", || example.place(ACT));
    click_at(on_output(act));
    let allow = agents::enabled("the prompt", || example.place(ALLOW_ONCE));
    assert!(
        !attaching.is_finished(),
        "let in before the person answered"
    );
    click_at(on_output(allow));
    let (client, grant) = attaching
        .join()
        .expect("joined")
        .expect("let in by the person");
    assert!(grant.is_none(), "this time alone");
    assert_eq!(example.place(ALLOW_ONCE), None, "the prompt is answered");

    agents::drives(&client, &example.lines);
    let detach = agents::enabled("the mark", || example.place(DETACH));
    if let Err(error) = at_rest(&example) {
        panic!("the example is not at rest with an agent attached: {error}");
    }
    click_at(on_output(detach));
    agents::detached(&client);
    let deadline = Instant::now() + Duration::from_secs(10);
    while example.place(DETACH).is_some() {
        assert!(Instant::now() < deadline, "the mark stayed");
        std::thread::sleep(Duration::from_millis(50));
    }
    println!("agents: allowed, attached, detached");
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"],
        "the example was not asked to close, then stopped"
    );
}

/// Where the compositor draws no bar but takes a person's input, uwui's bar moves the window by
/// its caption, resizes it by its corner from its frame's margin, lets a click beyond the edges'
/// reach pass through, maximizes it, without margins, restores it, and minimizes it, each by the
/// request that the compositor takes; a second run closes it by its button, which ends the run.
/// It writes `bar: moved, resized by its margin, passed through beyond it, maximized, restored,
/// minimized, closed`, else why it did not run.
#[test]
fn the_window_moves_resizes_maximizes_minimizes_and_closes_by_its_bar() {
    if display() == Display::X11 {
        println!("bar: not run, the window manager's");
        return;
    }
    let example = Example::start_framed("bar.log", "");
    if let Err(error) = settled(&example) {
        panic!("the example did not settle: {error}");
    }
    if std::env::var_os("SLIME_COMPOSITOR_INPUT").is_none() {
        println!("bar: not run, no input");
        let _ = example.end_on_sigterm();
        return;
    }
    if host_bar(&example.read_log()) == 0.0 {
        println!("bar: not run, the compositor's");
        let _ = example.end_on_sigterm();
        return;
    }
    let shown = example.log.display().to_string();
    let mut done = Vec::new();
    // Moved by its caption: the window's place changes by the drag's way.
    let origin = window_origin(&example);
    let caption = [origin[0] + 100.0, origin[1] + 12.0];
    drag(
        &example,
        ".move(",
        caption,
        [caption[0] + 120.0, caption[1] + 90.0],
    );
    let moved = window_origin(&example);
    assert!(
        moved[0] - origin[0] > 60.0 && moved[1] - origin[1] > 40.0,
        "the window moved from {origin:?} to {moved:?}: {shown}"
    );
    done.push("moved");
    // Resized by its bottom right corner: from its margin, where its image has alpha to show what
    // lies behind it, within the edges' reach; else from its own pixels, a solid frame.
    let [width, height] = drawn_at(&example, "drawn", |_| true);
    let log = example.read_log();
    let margins = image_has_alpha(&log).unwrap_or(false);
    let outside = if margins {
        let [left, top, _, _] = geometry(&log).unwrap_or_default();
        let surface = surface_size(&log).unwrap_or([width, height]);
        let (right, bottom) = (surface[0] - left - width, surface[1] - top - height);
        assert!(
            left > 0.0 && top > 0.0 && right > 0.0 && bottom > 0.0,
            "a framed window whose image has alpha has no margins on each side: {shown}"
        );
        6.0
    } else {
        -2.0
    };
    let corner = [moved[0] + width + outside, moved[1] + height + outside];
    drag(
        &example,
        ".resize(",
        corner,
        [corner[0] + 120.0, corner[1] + 80.0],
    );
    let resized = drawn_at(&example, "resized", |size| {
        size[0] > width + 40.0 && size[1] > height + 30.0
    });
    done.push(if margins {
        "resized by its margin"
    } else {
        "resized"
    });
    // A click in its margin beyond the edges' reach passes through to what lies behind: the
    // pointer leaves the window, and no button reaches it.
    if margins {
        let log = example.read_log();
        let [_, top, _, height] = geometry(&log).unwrap_or_default();
        let surface = surface_size(&log).unwrap_or_default();
        let input = region(&log, ".set_input_region(")
            .and_then(|rectangles| rectangles.first().copied())
            .unwrap_or_else(|| panic!("the window gave no input region: {shown}"));
        let reach = input[1] + input[3] - top - height;
        let margin = surface[1] - top - height;
        assert!(
            reach > 0.0 && reach + 2.0 < margin,
            "the edges reach {reach} into the bottom margin of {margin}: {shown}"
        );
        let origin = window_origin(&example);
        let middle = origin[0] + resized[0] / 2.0;
        let log = example.read_log();
        let count = |log: &str, event: &str| {
            log.lines()
                .filter(|line| line.contains("wl_pointer#") && line.contains(event))
                .count()
        };
        let (left_before, buttons_before) = (count(&log, ".leave("), count(&log, ".button("));
        click_at([middle, origin[1] + height + (reach + margin) / 2.0]);
        std::thread::sleep(Duration::from_millis(500));
        let log = example.read_log();
        assert!(
            count(&log, ".leave(") > left_before,
            "the pointer did not leave the window beyond its edges' reach: {shown}"
        );
        assert_eq!(
            count(&log, ".button("),
            buttons_before,
            "a click beyond the edges' reach reached the window: {shown}"
        );
        done.push("passed through beyond it");
    }
    // Maximized by its button: the compositor configures it to the output's width.
    let origin = window_origin(&example);
    let before = example.read_log().matches(".set_maximized(").count();
    click_at(bar_button(origin, resized[0], 1.0));
    assert!(
        requested(&example, ".set_maximized(", before),
        "the button of maximizing asked nothing: {shown}"
    );
    let maximized = drawn_at(&example, "maximized", |size| size[0] >= 1920.0);
    // Nothing outside a maximized window: no margins, its image opaque.
    let log = example.read_log();
    assert_eq!(
        surface_size(&log),
        Some(maximized),
        "a maximized window's surface holds more than the window: {shown}"
    );
    assert_eq!(
        image_has_alpha(&log),
        Some(false),
        "a maximized window's image has alpha: {shown}"
    );
    done.push("maximized");
    // Restored by the same button, which now restores it.
    std::thread::sleep(Duration::from_millis(500));
    let origin = window_origin(&example);
    let before = example.read_log().matches(".unset_maximized(").count();
    click_at(bar_button(origin, 1920.0, 1.0));
    assert!(
        requested(&example, ".unset_maximized(", before),
        "the button of restoring asked nothing: {shown}"
    );
    let restored = drawn_at(&example, "restored", |size| size == resized);
    done.push("restored");
    // Minimized by its button: the compositor takes the pointer and the keyboard from it.
    std::thread::sleep(Duration::from_millis(500));
    let origin = window_origin(&example);
    let before = example.read_log().matches(".set_minimized(").count();
    click_at(bar_button(origin, restored[0], 2.0));
    assert!(
        requested(&example, ".set_minimized(", before),
        "the button of minimizing asked nothing: {shown}"
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let log = example.read_log();
        let after = log
            .rsplit_once(".set_minimized(")
            .map_or("", |(_, after)| after);
        if after.contains("wl_pointer#") && after.contains(".leave(") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the pointer never left the minimized window: {shown}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    done.push("minimized");
    let _ = example.end_on_sigterm();
    // Closed by its button: the last window, which ends the run with success.
    let mut example = Example::start_framed("bar-close.log", "");
    if let Err(error) = settled(&example) {
        panic!("the example did not settle: {error}");
    }
    let [width, _] = drawn_at(&example, "drawn", |_| true);
    let origin = window_origin(&example);
    click_at(bar_button(origin, width, 0.0));
    let (status, _) = example.end_by_itself();
    assert!(status.success(), "the example ended with {status}");
    done.push("closed");
    println!("bar: {}", done.join(", "));
}

/// Where uwui draws the frame, its shadow forced on lavapipe, the window gives the compositor its
/// shape with its images: the window lies within margins of its surface, wider below where the
/// shadow lies, its geometry the window's size; the input region holds the window and the edges'
/// reach into each margin, short of the margin's end; the opaque region the window less its
/// rounded corners; and its image has alpha. Where the surface offers no alpha, the frame is solid,
/// the window its whole surface. It writes `frame: margins, regions and alpha given`, or what it
/// found instead.
#[test]
fn the_frame_gives_the_compositor_its_margins_regions_and_alpha() {
    if display() == Display::X11 {
        println!("frame: not run, the window manager's");
        return;
    }
    let example = Example::start_framed("frame.log", "");
    if let Err(error) = settled(&example) {
        panic!("the example did not settle: {error}");
    }
    let log = example.read_log();
    let shown = example.log.display().to_string();
    if host_bar(&log) == 0.0 {
        println!("frame: not run, the compositor's");
        let _ = example.end_on_sigterm();
        return;
    }
    let window = geometry(&log).unwrap_or_else(|| panic!("the window gave no geometry: {shown}"));
    let [x, y, width, height] = window;
    let surface = surface_size(&log).unwrap_or_else(|| panic!("no image: {shown}"));
    let logical = Drawn::read(&log).map_or(WIDTH, |drawn| drawn.logical);
    assert!(
        (width - logical).abs() < 1.0,
        "the window's geometry is {width} wide, the window being {logical}: {shown}"
    );
    if image_has_alpha(&log) != Some(true) {
        assert_eq!(
            window,
            [0.0, 0.0, surface[0], surface[1]],
            "a window whose image has no alpha has margins: {shown}"
        );
        println!("frame: solid, the surface without alpha");
        let _ = example.end_on_sigterm();
        return;
    }
    let margins = [y, surface[1] - y - height, x, surface[0] - x - width];
    assert!(
        margins.iter().all(|&margin| margin > 0.0),
        "the window lies in no margins on each side, {margins:?}: {shown}"
    );
    assert_eq!(
        margins[2], margins[3],
        "the left and right margins differ: {shown}"
    );
    assert!(
        margins[1] > margins[0],
        "the margin below, where the shadow lies, is not the wider: {margins:?}: {shown}"
    );
    let input = region(&log, ".set_input_region(")
        .unwrap_or_else(|| panic!("the window gave no input region: {shown}"));
    let [[ix, iy, iw, ih]] = input[..] else {
        panic!("the input region is not one rectangle, {input:?}: {shown}");
    };
    let reach = [y - iy, iy + ih - y - height, x - ix, ix + iw - x - width];
    for (side, (reach, margin)) in ["top", "bottom", "left", "right"]
        .into_iter()
        .zip(reach.into_iter().zip(margins))
    {
        assert!(
            reach > 0.0 && reach < margin,
            "the {side} edge reaches {reach} into its margin of {margin}: {shown}"
        );
    }
    let opaque = region(&log, ".set_opaque_region(")
        .unwrap_or_else(|| panic!("the window gave no opaque region: {shown}"));
    let bounds = opaque.iter().fold(
        [f64::MAX, f64::MAX, f64::MIN, f64::MIN],
        |[left, top, right, bottom], &[ox, oy, ow, oh]| {
            [
                left.min(ox),
                top.min(oy),
                right.max(ox + ow),
                bottom.max(oy + oh),
            ]
        },
    );
    assert_eq!(
        bounds,
        [x, y, x + width, y + height],
        "the opaque region, {opaque:?}, does not fill the window: {shown}"
    );
    let holds = |[px, py]: [f64; 2]| {
        opaque
            .iter()
            .any(|&[ox, oy, ow, oh]| px >= ox && px < ox + ow && py >= oy && py < oy + oh)
    };
    assert!(
        !holds([x, y]) && !holds([x + width - 1.0, y + height - 1.0]),
        "the window's rounded corners are opaque, {opaque:?}: {shown}"
    );
    assert!(
        holds([x + width / 2.0, y + height / 2.0]),
        "the window's middle is not opaque, {opaque:?}: {shown}"
    );
    println!("frame: margins, regions and alpha given");
    let _ = example.end_on_sigterm();
}

/// On X11, the example at rest, the pointer far from its window: a click, the wheel and Shift
/// over another window, the root here, are nothing of its own, and it stays at rest, before it
/// ever held the focus and after it held it.
#[test]
fn the_application_rests_through_a_click_elsewhere() {
    let example = Example::start("rest-click-elsewhere.log", "");
    if example.display != Display::X11 {
        return;
    }
    let xdotool = |arguments: &[&str]| {
        let status = Command::new("xdotool")
            .args(arguments)
            .status()
            .expect("xdotool runs");
        assert!(status.success(), "xdotool {arguments:?} failed");
    };
    // Far from the window, at the screen's bottom right.
    xdotool(&["mousemove", "1900", "1060"]);
    // Shift once before the rest is measured: XTest's keyboard becomes the one that the server's
    // keyboard follows, a change of device that XKB and XInput2 tell every client, as a person
    // switching keyboards would. What follows measures a modifier held elsewhere alone.
    xdotool(&["key", "shift"]);
    if let Err(error) = at_rest(&example) {
        panic!("the example is not at rest after its start: {error}");
    }
    // A click, the wheel and Shift elsewhere, the window never focused.
    let clicker = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        xdotool(&["click", "1"]);
        std::thread::sleep(Duration::from_secs(2));
        xdotool(&["click", "--repeat", "3", "5"]);
        std::thread::sleep(Duration::from_secs(1));
        xdotool(&["key", "shift"]);
    });
    let rested = at_rest(&example);
    clicker.join().expect("the clicker");
    if let Err(error) = rested {
        panic!("a click, the wheel or Shift over another window woke the example: {error}");
    }
    // The pointer over the window, which the server's focus following it gives the keyboard, then
    // far from it again: the window took the focus and lost it; then Shift elsewhere once more.
    xdotool(&["mousemove", "100", "100"]);
    std::thread::sleep(Duration::from_millis(500));
    xdotool(&["mousemove", "1900", "1060"]);
    if let Err(error) = at_rest(&example) {
        panic!("the example is not at rest after the pointer passed over it: {error}");
    }
    let typist = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        xdotool(&["key", "shift"]);
    });
    let rested = at_rest(&example);
    typist.join().expect("the typist");
    if let Err(error) = rested {
        panic!("Shift over another window woke the example once it had the focus: {error}");
    }
    assert_eq!(
        example.end_on_sigterm(),
        ["closing asked", "stopped", "dropped"],
        "the example was not asked to close, then stopped"
    );
}
