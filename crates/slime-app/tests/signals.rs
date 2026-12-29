//! Tests of the clean shutdown on termination signals.
//!
//! Signal handlers are global to a process, so each test re-runs this test binary as a child
//! process, restricted to that one test. The child runs a headless application that prints
//! `ready` when it starts and `stop` when it stops; the parent sends it signals with the
//! `kill` command and checks how it ended.
//!
//! Unix only: Windows has no signals to send, and a console Ctrl+C cannot be sent to a single
//! child process from a test. On Windows, Ctrl+C is checked by hand.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use slime_app::{AppConfig, AppError, Simulation, SimulationContext, run};
use slime_world::World;

const CHILD_ENV: &str = "SLIME_APP_TEST_CHILD";
const TIMEOUT: Duration = Duration::from_secs(10);

/// How long a `start` that waits for an exit request waits before giving up.
const INIT_WAIT: Duration = Duration::from_secs(5);

/// Prints its lifecycle on standard output; optionally waits in `start` for an exit request, as a
/// long loading would check between files, blocks during the first frame, by sleeping or by logging
/// without end, or sleeps in every frame so that a run lasts long enough to receive a signal.
#[derive(Default)]
struct Announcer {
    wait_for_exit_in_start: bool,
    block_first_frame: bool,
    log_in_first_frame: bool,
    sleep_per_frame: Duration,
    frames: u64,
}

impl Simulation for Announcer {
    fn start(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        _world: &mut World,
    ) -> Result<(), AppError> {
        println!("ready");
        if self.wait_for_exit_in_start {
            let deadline = Instant::now() + INIT_WAIT;
            while !ctx.exit_requested() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(10));
            }
            if ctx.exit_requested() {
                println!("start cancelled");
            } else {
                println!("start timed out");
            }
        }
        Ok(())
    }

    fn update(&mut self, ctx: &mut SimulationContext<'_>, _world: &World) {
        let first = ctx.time().real().index() == 0;
        if self.block_first_frame && first {
            println!("blocked");
            thread::sleep(Duration::from_secs(30));
        }
        if self.log_in_first_frame && first {
            // Blocks once standard error is full, when nobody reads it.
            loop {
                tracing::info!("a line of the first frame");
            }
        }
        thread::sleep(self.sleep_per_frame);
        self.frames += 1;
    }

    fn stop(&mut self, _ctx: &mut SimulationContext<'_>, _world: &mut World) {
        println!("stop frames={}", self.frames);
    }
}

fn is_child() -> bool {
    std::env::var_os(CHILD_ENV).is_some()
}

fn run_child_app(block_first_frame: bool) {
    let mut app = Announcer {
        block_first_frame,
        ..Announcer::default()
    };
    run(&mut app, &mut (), &AppConfig::default()).expect("this application starts");
}

/// Starts the test named `test` in a child process and waits until its application is running.
/// Returns the child and the lines it prints on standard output from then on. With
/// `sigint_ignored`, the child inherits SIGINT set to "ignore", as a process started in the
/// background by a shell script does. The child's standard error goes to `stderr`; a pipe is kept
/// open, unread, until the child is waited for. `env` adds variables to the child's environment.
fn spawn_child(
    test: &str,
    sigint_ignored: bool,
    stderr: Stdio,
    env: &[(&str, &str)],
) -> (Child, Receiver<String>) {
    let exe = std::env::current_exe().expect("test binary path");
    let arguments = ["--exact", test, "--nocapture", "--test-threads=1"];
    let mut command = if sigint_ignored {
        let mut command = Command::new("sh");
        command
            .args(["-c", r#"trap '' INT; exec "$0" "$@""#])
            .arg(exe)
            .args(arguments);
        command
    } else {
        let mut command = Command::new(exe);
        command.args(arguments);
        command
    };
    let mut child = command
        .envs(env.iter().copied())
        .env(CHILD_ENV, "1")
        .env_remove(slime_app::LOG_ENV_VAR)
        .stdout(Stdio::piped())
        .stderr(stderr)
        .spawn()
        .expect("child test process starts");
    let stdout = child.stdout.take().expect("piped stdout");
    let (sender, lines) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });

    // The test harness prints "test <name> ... " without a line break, so "ready" ends a line.
    let deadline = Instant::now() + TIMEOUT;
    loop {
        match lines.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(line) if line.ends_with("ready") => return (child, lines),
            Ok(_) => {}
            Err(_) => {
                let _ = child.kill();
                panic!("the child's application did not start within {TIMEOUT:?}");
            }
        }
    }
}

fn send_signal(child: &Child, signal: &str) {
    let status = Command::new("kill")
        .args([&format!("-{signal}"), &child.id().to_string()])
        .status()
        .expect("the kill command runs");
    assert!(status.success(), "kill -{signal} failed");
}

/// Waits for the child to end, then returns its exit status and what it printed after `ready`.
/// Kills it and fails the test if it takes too long.
fn wait_for_end(mut child: Child, lines: &Receiver<String>) -> (ExitStatus, String) {
    let deadline = Instant::now() + TIMEOUT;
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll the child") {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("the child did not stop within {TIMEOUT:?}");
        }
        thread::sleep(Duration::from_millis(10));
    };
    let output = lines.iter().collect::<Vec<_>>().join("\n");
    (status, output)
}

fn assert_clean_stop_on(signal: &str, test: &str, sigint_ignored: bool) {
    let (child, lines) = spawn_child(test, sigint_ignored, Stdio::null(), &[]);
    send_signal(&child, signal);
    let (status, output) = wait_for_end(child, &lines);
    assert!(
        status.success(),
        "SIG{signal} must end the run cleanly: {status}"
    );
    assert!(
        output.contains("stop frames"),
        "Simulation::stop must run after SIG{signal}; output: {output}"
    );
}

#[test]
fn sigint_stops_the_run_cleanly() {
    if is_child() {
        return run_child_app(false);
    }
    assert_clean_stop_on("INT", "sigint_stops_the_run_cleanly", false);
}

#[test]
fn sigterm_stops_the_run_cleanly() {
    if is_child() {
        return run_child_app(false);
    }
    assert_clean_stop_on("TERM", "sigterm_stops_the_run_cleanly", false);
}

/// A process started in the background by a shell script inherits SIGINT set to "ignore"; the
/// engine's handler replaces it (ADR-0012).
#[test]
fn an_inherited_ignore_of_sigint_is_lifted() {
    if is_child() {
        return run_child_app(false);
    }
    assert_clean_stop_on("INT", "an_inherited_ignore_of_sigint_is_lifted", true);
}

#[test]
fn a_second_signal_ends_a_stuck_process_at_once() {
    if is_child() {
        return run_child_app(true);
    }
    let (child, lines) = spawn_child(
        "a_second_signal_ends_a_stuck_process_at_once",
        false,
        Stdio::null(),
        &[],
    );
    // Before the frame that blocks, a signal would end the run cleanly.
    let told = lines.recv_timeout(TIMEOUT).expect("the first frame begins");
    assert!(told.contains("blocked"), "{told}");
    send_signal(&child, "INT");
    // Beyond the half second within which a signal only repeats the first.
    thread::sleep(Duration::from_millis(700));
    send_signal(&child, "INT");
    let (status, output) = wait_for_end(child, &lines);
    assert_eq!(
        status.code(),
        Some(130),
        "a second signal must exit with code 130"
    );
    assert!(
        !output.contains("stop frames"),
        "a forced exit does not run Simulation::stop; output: {output}"
    );
}

/// A terminal that closes sends SIGHUP twice, from the shell and then from the kernel, about a
/// millisecond apart: the repeat must not end the process before the run stops cleanly.
#[test]
fn a_repeated_sighup_stops_the_run_cleanly() {
    if is_child() {
        let mut app = Announcer {
            sleep_per_frame: Duration::from_millis(50),
            ..Announcer::default()
        };
        run(&mut app, &mut (), &AppConfig::default()).expect("this application starts");
        return;
    }
    let (child, lines) = spawn_child(
        "a_repeated_sighup_stops_the_run_cleanly",
        false,
        Stdio::null(),
        &[],
    );
    send_signal(&child, "HUP");
    thread::sleep(Duration::from_millis(2));
    send_signal(&child, "HUP");
    let (status, output) = wait_for_end(child, &lines);
    assert!(status.success(), "{status}");
    assert!(
        output.contains("stop frames"),
        "Simulation::stop must run; output: {output}"
    );
}

/// The log can be what blocks a stuck process: its standard error is a full pipe that nobody reads,
/// and a frame waits to write a line. The first signal's own log line then waits as well, which
/// must not keep the second signal from ending the process.
#[test]
fn a_second_signal_ends_a_process_whose_log_is_blocked() {
    if is_child() {
        let mut app = Announcer {
            log_in_first_frame: true,
            ..Announcer::default()
        };
        run(&mut app, &mut (), &AppConfig::default()).expect("this application starts");
        return;
    }
    let (child, lines) = spawn_child(
        "a_second_signal_ends_a_process_whose_log_is_blocked",
        false,
        Stdio::piped(),
        &[],
    );
    // Leaves the first frame time to fill the pipe.
    thread::sleep(Duration::from_millis(200));
    send_signal(&child, "INT");
    // Beyond the half second within which a signal only repeats the first.
    thread::sleep(Duration::from_millis(700));
    send_signal(&child, "INT");
    let (status, output) = wait_for_end(child, &lines);
    assert_eq!(
        status.code(),
        Some(130),
        "a second signal must exit with code 130"
    );
    assert!(
        !output.contains("stop frames"),
        "the frames were blocked, so Simulation::stop cannot have run; output: {output}"
    );
}

/// A game sees a signal through `SimulationContext::exit_requested` as soon as it arrives, even in
/// a long `start`, which can then stop early: no frame runs and `stop` is called.
#[test]
fn a_signal_received_during_start_is_seen_by_exit_requested() {
    if is_child() {
        let mut app = Announcer {
            wait_for_exit_in_start: true,
            ..Announcer::default()
        };
        run(&mut app, &mut (), &AppConfig::default()).expect("this application starts");
        return;
    }
    let (child, lines) = spawn_child(
        "a_signal_received_during_start_is_seen_by_exit_requested",
        false,
        Stdio::null(),
        &[],
    );
    send_signal(&child, "INT");
    let (status, output) = wait_for_end(child, &lines);
    assert!(status.success(), "{status}");
    assert!(
        output.contains("start cancelled\nstop frames=0"),
        "start must see the signal, then the run must stop before its first frame; output: {output}"
    );
}

/// A signal asks the whole process to stop: a later run stops before its first frame, after its
/// `start` and with its `stop`.
#[test]
fn a_signal_stops_every_later_run_in_the_process() {
    if is_child() {
        run_child_app(false);
        let mut second = Announcer::default();
        let config = AppConfig {
            frame_limit: Some(100),
            ..AppConfig::default()
        };
        run(&mut second, &mut (), &config).expect("the second run starts");
        println!("second run frames={}", second.frames);
        return;
    }
    let (child, lines) = spawn_child(
        "a_signal_stops_every_later_run_in_the_process",
        false,
        Stdio::null(),
        &[],
    );
    send_signal(&child, "INT");
    let (status, output) = wait_for_end(child, &lines);
    assert!(status.success(), "{status}");
    assert!(
        output.contains("ready\nstop frames=0\nsecond run frames=0"),
        "a later run must run start and stop but no frame; output: {output}"
    );
}

/// Another run that begins once a signal came hears of it in its `start`, as the first would.
#[test]
fn a_later_runs_start_sees_the_signal() {
    if is_child() {
        run_child_app(false);
        let mut second = Announcer {
            wait_for_exit_in_start: true,
            ..Announcer::default()
        };
        run(&mut second, &mut (), &AppConfig::default()).expect("the second run starts");
        return;
    }
    let (child, lines) = spawn_child(
        "a_later_runs_start_sees_the_signal",
        false,
        Stdio::null(),
        &[],
    );
    send_signal(&child, "INT");
    let (status, output) = wait_for_end(child, &lines);
    assert!(status.success(), "{status}");
    assert!(
        output.contains("ready\nstart cancelled\nstop frames=0"),
        "{output}"
    );
}

/// The log names the signal, not the handle by which it stops the run.
#[test]
fn the_log_says_that_a_signal_stopped_the_run() {
    if is_child() {
        return run_child_app(false);
    }
    let (mut child, lines) = spawn_child(
        "the_log_says_that_a_signal_stopped_the_run",
        false,
        Stdio::piped(),
        &[],
    );
    let mut stderr = child.stderr.take().expect("piped");
    let log = thread::spawn(move || {
        let mut log = String::new();
        stderr.read_to_string(&mut log).map(|_| log)
    });
    send_signal(&child, "INT");
    let (status, _) = wait_for_end(child, &lines);
    assert!(status.success(), "{status}");
    let log = log.join().expect("read").expect("the log is text");
    assert!(
        log.contains("stopping: a termination signal was received"),
        "{log}"
    );
}

/// Two runs side by side share nothing but the process: a signal wakes and stops both, at rest, where
/// neither looks for one.
#[test]
fn a_signal_stops_every_run_in_progress() {
    fn run_at_rest() {
        let config = AppConfig {
            on_demand: true,
            ..AppConfig::default()
        };
        run(&mut Announcer::default(), &mut (), &config).expect("this application starts");
    }
    if is_child() {
        let other = thread::spawn(run_at_rest);
        run_at_rest();
        other.join().expect("the other run stopped");
        return;
    }
    let (child, lines) = spawn_child(
        "a_signal_stops_every_run_in_progress",
        false,
        Stdio::null(),
        &[],
    );
    // Leaves both time to start and to come to rest.
    thread::sleep(Duration::from_millis(500));
    send_signal(&child, "INT");
    let (status, output) = wait_for_end(child, &lines);
    assert!(status.success(), "{status}");
    assert_eq!(output.matches("stop frames").count(), 2, "{output}");
}

/// A handler installed through the `ctrlc` crate before `run`, by the game, is kept: the signal
/// goes to it and does not stop the run.
#[test]
fn a_handler_installed_through_ctrlc_before_run_is_kept() {
    if is_child() {
        ctrlc::set_handler(|| println!("game handler")).expect("the game installs its handler");
        let mut app = Announcer {
            sleep_per_frame: Duration::from_millis(50),
            ..Announcer::default()
        };
        let config = AppConfig {
            frame_limit: Some(40),
            ..AppConfig::default()
        };
        run(&mut app, &mut (), &config).expect("this application starts");
        return;
    }
    let (child, lines) = spawn_child(
        "a_handler_installed_through_ctrlc_before_run_is_kept",
        false,
        Stdio::null(),
        &[],
    );
    send_signal(&child, "INT");
    let (status, output) = wait_for_end(child, &lines);
    assert!(status.success(), "{status}");
    assert!(
        output.contains("game handler"),
        "the game's handler receives the signal; output: {output}"
    );
    assert!(
        output.contains("stop frames=40"),
        "the run goes on to its frame limit; output: {output}"
    );
}

/// `ctrlc` installs its handlers, then starts the thread that waits for what they catch. When that
/// thread cannot start, here because the stack asked for every new thread through `RUST_MIN_STACK`
/// (1 EiB) is larger than any address space, the handlers stay installed and nothing reads what
/// they catch: signals are ignored. The engine's warning must say so, and give the system's error.
#[test]
fn a_signal_thread_that_cannot_start_is_reported_with_its_cause() {
    if is_child() {
        let mut app = Announcer {
            sleep_per_frame: Duration::from_millis(50),
            ..Announcer::default()
        };
        let config = AppConfig {
            frame_limit: Some(20),
            ..AppConfig::default()
        };
        run(&mut app, &mut (), &config).expect("this application starts");
        return;
    }
    // The test harness runs the child's test on its main thread when it cannot start one.
    let (mut child, lines) = spawn_child(
        "a_signal_thread_that_cannot_start_is_reported_with_its_cause",
        false,
        Stdio::piped(),
        &[("RUST_MIN_STACK", "1152921504606846976")],
    );
    let mut stderr = child.stderr.take().expect("piped stderr");
    send_signal(&child, "TERM");
    let (status, output) = wait_for_end(child, &lines);
    let mut log = String::new();
    stderr
        .read_to_string(&mut log)
        .expect("the child's standard error");
    assert!(status.success(), "SIGTERM is ignored: {status}");
    assert!(
        output.contains("stop frames=20"),
        "the run goes on to its frame limit; output: {output}"
    );
    let warning = log
        .lines()
        .find(|line| line.contains("cannot handle termination signals"))
        .unwrap_or_else(|| panic!("a warning says that signals are not handled: {log}"));
    assert!(
        warning.contains("ignored"),
        "the warning says that signals can be ignored: {warning}"
    );
    assert!(
        warning.contains("os error"),
        "the warning gives the system's error: {warning}"
    );
}
