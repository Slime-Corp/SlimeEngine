//! Tests of the crash reports and of the hours of use, on programs that crash on purpose.
//!
//! What is kept is global to a process, so each test runs this test binary again as a program that
//! ends as [`ROLE`] says, with a state directory of the test's own, and looks at what it left and at
//! what the next start tells.

use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use slime_app::{AppConfig, AppError, Simulation, SimulationContext, keep_crash_reports, run};
use slime_world::World;

/// How the program ends: read by [`program`].
const ROLE: &str = "SLIME_CRASHES_ROLE";

/// What starts the line in which the program says what it was told of the runs before.
const TOLD: &str = "told: ";

/// The directory of a test, its programs' state in it, removed at its end.
struct State(PathBuf);

impl State {
    fn new(test: &str) -> Self {
        let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("crashes-{test}"));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("the test's directory");
        Self(directory)
    }

    fn command(&self, role: &str) -> Command {
        let program = std::env::current_exe().expect("test binary path");
        // A program that crashes leaves no copy of its memory on the disk.
        let mut command = if cfg!(unix) {
            let mut shell = Command::new("sh");
            shell
                .args(["-c", r#"ulimit -c 0; exec "$0" "$@""#])
                .arg(program);
            shell
        } else {
            Command::new(program)
        };
        command
            .args(["--exact", "program", "--nocapture", "--test-threads=1"])
            .env(ROLE, role)
            .env("XDG_STATE_HOME", &self.0)
            .env("LOCALAPPDATA", &self.0)
            .env(if cfg!(windows) { "USERPROFILE" } else { "HOME" }, &self.0)
            .env_remove(slime_channel::TOKEN_ENV_VAR)
            .env_remove(slime_app::LOG_ENV_VAR)
            .stdin(Stdio::null());
        command
    }

    /// Runs the program to its end.
    fn run(&self, role: &str) -> Output {
        self.command(role).output().expect("the program runs")
    }

    /// What a program that ends well was told of the runs before.
    fn told(&self) -> String {
        let output = self.run("ends");
        assert!(output.status.success(), "{output:?}");
        told(&output)
    }

    fn crashes(&self) -> PathBuf {
        self.0.join("test-program").join("crashes")
    }

    /// The names in the crash directory's folder `below` that start with `start`.
    fn names(&self, below: &str, start: &str) -> Vec<String> {
        let names = fs::read_dir(self.crashes().join(below)).expect("the crash directory");
        names
            .map(|entry| entry.expect("an entry").file_name())
            .map(|name| name.into_string().expect("a name"))
            .filter(|name| name.starts_with(start))
            .collect()
    }

    /// The only report, and its path.
    fn report(&self) -> (String, String) {
        let names = self.names("", "crash-");
        let [name] = names.as_slice() else {
            panic!("one report: {names:?}");
        };
        let path = self.crashes().join(name);
        let text = fs::read_to_string(&path).expect("a report");
        (text, path.display().to_string())
    }

    /// The runs and the crashes counted.
    fn counted(&self) -> (u64, u64) {
        let text = fs::read_to_string(self.crashes().join("hours")).expect("the hours");
        let count = |name| {
            let line = text.lines().find_map(|line| line.strip_prefix(name));
            line.expect("a count").trim().parse().expect("a number")
        };
        (count("runs"), count("crashes"))
    }
}

impl Drop for State {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn told(output: &Output) -> String {
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text
        .lines()
        .find_map(|line| line.split_once(TOLD).map(|(_, told)| told));
    line.unwrap_or_else(|| panic!("nothing told: {output:?}"))
        .to_owned()
}

/// Rules that panic in their first step, or run until they are stopped.
struct Rules {
    panics: bool,
    blocks: bool,
}

impl Simulation for Rules {
    fn update(&mut self, ctx: &mut SimulationContext<'_>, _world: &World) {
        assert!(!self.panics, "deliberate panic of the rules");
        if self.blocks {
            println!("blocked");
            std::thread::sleep(Duration::from_secs(30));
        }
        ctx.request_exit();
    }

    fn start(&mut self, _: &mut SimulationContext<'_>, _: &mut World) -> Result<(), AppError> {
        Ok(())
    }
}

/// Ends the program as no part of it can see.
fn is_killed() {
    if cfg!(unix) {
        let _ = Command::new("kill")
            .args(["-KILL", &std::process::id().to_string()])
            .status();
        std::thread::sleep(Duration::from_secs(20));
    }
    // On Windows a fast fail, of which no filter is told.
    std::process::abort();
}

#[inline(never)]
fn write_where_it_may_not() {
    #[expect(unsafe_code, reason = "the crash that the tests look at")]
    // SAFETY: not sound, on purpose: no system gives memory at this address, so the write reaches
    // none and the processor's fault ends the program.
    unsafe {
        std::ptr::with_exposed_provenance_mut::<u8>(8).write_volatile(1);
    }
}

/// Calls itself until no stack is left.
#[expect(unconditional_recursion, reason = "the crash that the tests look at")]
#[inline(never)]
fn deep(depth: u64) -> u64 {
    let kept = std::hint::black_box([depth; 64]);
    deep(depth + 1) + kept[1]
}

/// The program that the tests run: nothing without its role.
#[test]
fn program() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    let reports = keep_crash_reports("test-program", "1.2.3");
    println!("{TOLD}{}", reports.notice().unwrap_or("nothing"));
    let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).expect("a home");
    tracing::info!("the level is {home}/level.scene");
    let rules = |panics, blocks| {
        let _ = run(
            &mut Rules { panics, blocks },
            &mut (),
            &AppConfig::default(),
        );
    };
    match role.as_str() {
        "ends" => rules(false, false),
        // As a game's program, whose `main` returns after the run that panicked.
        "panics" => rules(true, false),
        "panics outside a run" => panic!("deliberate panic outside a run"),
        "panics on a thread" => {
            let _ = std::thread::spawn(|| panic!("deliberate panic of a thread")).join();
            rules(false, false);
        }
        "aborts" => std::process::abort(),
        "is killed" => is_killed(),
        "is killed after a panic" => {
            let _ = std::thread::spawn(|| panic!("deliberate panic of a thread")).join();
            is_killed();
        }
        "writes where it may not" => write_where_it_may_not(),
        "writes where it may not, on a thread" => {
            let thread = std::thread::Builder::new().name("worker".to_owned());
            let _ = thread.spawn(write_where_it_may_not).map(|it| it.join());
        }
        "overflows its stack" => {
            println!("{}", deep(1));
        }
        "blocks" => rules(false, true),
        "logs" => {
            for line in 0..20_000 {
                tracing::info!(
                    line,
                    "a line of a long log, of a length that the lines of a log have"
                );
            }
            std::process::abort();
        }
        role => panic!("no role {role}"),
    }
}

#[test]
fn a_program_that_ends_well_leaves_its_hours_alone() {
    let state = State::new("well");
    assert_eq!(state.told(), "nothing");
    assert_eq!(state.told(), "nothing");
    assert_eq!(state.names("", "crash-"), [""; 0]);
    assert_eq!(state.names("runs", ""), [""; 0]);
    assert_eq!(state.counted(), (2, 0));
}

#[test]
fn a_run_that_panics_writes_its_report_which_the_next_start_shows() {
    for (role, message) in [
        ("panics", "deliberate panic of the rules"),
        ("panics outside a run", "deliberate panic outside a run"),
    ] {
        let state = State::new(&role.replace(' ', "-"));
        state.run(role);
        // Before any other start.
        let (report, path) = state.report();
        for held in [
            message,
            "program: test-program 1.2.3",
            "end: the run ended by a panic",
            "crashes.rs:",
            // The backtrace, and the log.
            "keep_panic",
            "INFO crashes: the level is ~/level.scene",
        ] {
            assert!(report.contains(held), "{role}: `{held}` missing\n{report}");
        }
        let home = state.0.display().to_string();
        assert!(
            !report.contains(&home),
            "{role}: the home is named\n{report}"
        );

        let told = state.told();
        assert!(told.contains("ended by a panic"), "{told}");
        assert!(told.contains(&path), "{told}");
        assert_eq!(state.told(), "nothing", "told once");
        assert_eq!(state.counted(), (3, 1));
        assert_eq!(state.report().0, report, "the report stays as it was");
    }
}

#[test]
fn a_program_that_is_killed_is_reported_by_the_next_start() {
    let state = State::new("killed");
    let crashed = state.run("is killed after a panic");
    assert!(!crashed.status.success());
    assert_eq!(state.names("", "crash-"), [""; 0]);

    let told = state.told();
    let (report, path) = state.report();
    assert!(told.contains("ended without a word"), "{told}");
    assert!(told.contains(&path), "{told}");
    for held in [
        "end: the run ended without a word",
        "the level is ~/level.scene",
        // A panic that ended no run, but may say what went wrong.
        "deliberate panic of a thread",
    ] {
        assert!(report.contains(held), "`{held}` missing\n{report}");
    }
    assert_eq!(state.counted(), (2, 1));
}

/// Whether `output` is of a program that the system ended as it would have without the reports: by
/// the signal `signal`, or on Windows by the exception `exception`.
#[cfg(any(target_os = "linux", windows))]
fn ended_by(output: &Output, signal: i32, exception: u32) -> bool {
    #[cfg(unix)]
    {
        let _ = exception;
        std::os::unix::process::ExitStatusExt::signal(&output.status) == Some(signal)
    }
    #[cfg(windows)]
    {
        let _ = signal;
        output.status.code() == Some(exception.cast_signed())
    }
}

/// The line of `report` that starts with `name`, without it.
#[cfg(any(target_os = "linux", windows))]
fn line_of<'t>(report: &'t str, name: &str) -> &'t str {
    let line = report.lines().find_map(|line| line.strip_prefix(name));
    line.unwrap_or_else(|| panic!("no `{name}`\n{report}"))
}

#[cfg(any(target_os = "linux", windows))]
#[test]
fn a_crash_that_is_no_panic_says_what_and_where() {
    for (role, thread) in [
        ("writes where it may not", None),
        ("writes where it may not, on a thread", Some("worker")),
    ] {
        let state = State::new(if thread.is_some() {
            "fault-thread"
        } else {
            "fault"
        });
        let crashed = state.run(role);
        assert!(ended_by(&crashed, 11, 0xC000_0005), "{crashed:?}");
        let told = state.told();
        let (report, path) = state.report();
        assert!(told.contains("ended by a crash, after 0 s"), "{told}");
        assert!(told.contains(&path), "{told}");
        let crash = line_of(&report, "crash: ");
        let cause = if cfg!(windows) {
            "an access violation"
        } else {
            "SIGSEGV"
        };
        assert!(crash.starts_with(cause), "{crash}");
        assert!(crash.ends_with("at the address 0x8"), "{crash}");
        if cfg!(unix) {
            assert_eq!(line_of(&report, "thread: "), thread.unwrap_or("program"));
        }
        // The program's own code, by its file's name alone.
        let program = std::env::current_exe().expect("test binary path");
        let program = program.file_name().expect("a name").to_string_lossy();
        let here = format!("{program}+0x");
        assert!(line_of(&report, "place: ").starts_with(&here), "{report}");
        let callers = report
            .lines()
            .filter(|line| line.trim_start().starts_with(&here));
        assert!(callers.count() > 1, "{report}");
        assert!(report.contains("the level is ~/level.scene"), "{report}");
        assert_eq!(state.names("runs", ""), [""; 0]);
        assert_eq!(state.counted(), (2, 1));
    }
}

#[cfg(any(target_os = "linux", windows))]
#[test]
fn a_stack_that_overflows_is_caught_and_still_told_by_rust() {
    let state = State::new("overflow");
    let crashed = state.run("overflows its stack");
    // Rust says so, then aborts on Linux.
    assert!(ended_by(&crashed, 6, 0xC000_00FD), "{crashed:?}");
    let said = String::from_utf8_lossy(&crashed.stderr);
    assert!(said.contains("overflowed its stack"), "{said}");
    assert!(state.told().contains("ended by a crash"));
    let (report, _) = state.report();
    let cause = if cfg!(windows) {
        "a stack that overflowed"
    } else {
        "SIGSEGV"
    };
    assert!(line_of(&report, "crash: ").starts_with(cause), "{report}");
    assert!(line_of(&report, "place: ").contains("+0x"), "{report}");
    // The calls that filled it.
    assert!(report.matches("+0x").count() > 10, "{report}");
}

#[cfg(target_os = "linux")]
#[test]
fn an_abort_says_so() {
    let state = State::new("aborts");
    let crashed = state.run("aborts");
    assert!(ended_by(&crashed, 6, 0), "{crashed:?}");
    assert!(state.told().contains("ended by a crash"));
    let (report, _) = state.report();
    let crash = line_of(&report, "crash: ");
    assert!(crash.starts_with("SIGABRT"), "{crash}");
    assert!(!crash.contains("another program"), "{crash}");
}

/// An agent's editor shows its notice to nobody.
#[cfg(feature = "development")]
#[test]
fn a_run_of_a_tool_leaves_the_persons_crash_to_the_person() {
    let state = State::new("tool-after");
    state.run("is killed");
    let mut command = state.command("ends");
    let tool = command
        .env(slime_channel::TOKEN_ENV_VAR, "a token")
        .output();
    assert_eq!(told(&tool.expect("the program runs")), "nothing");
    assert!(state.told().contains("ended without a word"));
    // Neither the tool's run nor its hours.
    assert_eq!(state.counted(), (2, 1));
}

/// Its file may not grow past 512 bytes.
#[cfg(target_os = "linux")]
#[test]
fn a_report_that_cannot_be_written_is_written_by_a_later_start() {
    let state = State::new("full");
    state.run("is killed");
    let start = state.command("ends");
    let mut full = Command::new("sh");
    full.args(["-c", r#"trap '' XFSZ; ulimit -f 1; exec "$0" "$@""#])
        .arg(start.get_program())
        .args(start.get_args())
        .stdin(Stdio::null());
    for (name, value) in start.get_envs() {
        match value {
            Some(value) => full.env(name, value),
            None => full.env_remove(name),
        };
    }
    let told = told(&full.output().expect("the program runs"));
    assert!(told.contains("could not be written"), "{told}");
    assert_eq!(state.names("", "crash-"), [""; 0]);
    let again = state.told();
    let (_, path) = state.report();
    assert!(again.contains(&path), "{again}");
    assert_eq!(state.counted(), (3, 1));
}

/// The system names the executable by where the link leads.
#[cfg(unix)]
#[test]
fn a_home_that_is_a_link_is_left_out_by_both_its_paths() {
    let state = State::new("link");
    let program = std::env::current_exe().expect("test binary path");
    let real = program.parent().expect("its folder");
    let link = state.0.join("home");
    std::os::unix::fs::symlink(real, &link).expect("a link");
    state.run("is killed");
    let mut command = state.command("ends");
    command.env("HOME", &link);
    command.output().expect("the program runs");
    let (report, _) = state.report();
    assert!(!report.contains(&real.display().to_string()), "{report}");
}

/// The tool killed nothing: the run crashed by itself.
#[cfg(all(feature = "development", any(target_os = "linux", windows)))]
#[test]
fn a_run_of_a_tool_that_crashes_is_reported() {
    let state = State::new("tool-fault");
    let mut command = state.command("writes where it may not");
    let crashed = command
        .env(slime_channel::TOKEN_ENV_VAR, "a token")
        .output();
    assert!(!crashed.expect("the program runs").status.success());
    assert!(state.told().contains("ended by a crash"));
    assert_eq!(state.counted(), (2, 1));
}

#[test]
fn several_runs_that_crashed_are_told_of_at_once() {
    let state = State::new("several");
    let start = |_| state.command("aborts").output().expect("the program runs");
    // Each finds the one before.
    let _: Vec<Output> = (0..2).map(start).collect();
    let runs = state.crashes().join("runs");
    let one = fs::read_dir(&runs)
        .expect("runs")
        .next()
        .expect("one")
        .expect("one");
    // A second one, as two programs that crashed together leave.
    let other = runs.join("20260101T000000Z-1");
    fs::create_dir(&other).expect("made");
    fs::copy(one.path().join("run"), other.join("run")).expect("copied");
    let told = state.told();
    assert!(
        told.starts_with("2 runs before this one did not end well"),
        "{told}"
    );
    assert_eq!(state.names("", "crash-").len(), 3);
    assert_eq!(state.counted(), (4, 3));
}

#[test]
fn a_panic_that_ends_no_run_is_no_crash() {
    let state = State::new("thread");
    assert!(state.run("panics on a thread").status.success());
    assert_eq!(state.told(), "nothing");
    assert_eq!(state.counted(), (2, 0));
}

/// Without the `development` feature, no run knows that a tool started it.
#[cfg(feature = "development")]
#[test]
fn a_run_of_a_tool_that_ends_without_a_word_is_left_to_the_tool() {
    let state = State::new("tool");
    let mut command = state.command("is killed");
    let killed = command
        .env(slime_channel::TOKEN_ENV_VAR, "a token")
        .output();
    assert!(!killed.expect("the program runs").status.success());
    assert_eq!(state.names("runs", "").len(), 1);
    assert_eq!(state.told(), "nothing");
    assert_eq!(state.names("runs", ""), [""; 0]);
    assert_eq!(state.counted(), (1, 0));
}

#[test]
fn a_report_holds_the_last_lines_of_a_long_log() {
    let state = State::new("long");
    state.run("logs");
    let runs = state.names("runs", "");
    let folder = state.crashes().join("runs").join(&runs[0]);
    let bytes: u64 = fs::read_dir(folder)
        .expect("the run's folder")
        .map(|file| file.expect("a file").metadata().expect("its size").len())
        .sum();
    assert!(bytes < 140 << 10, "{bytes} bytes kept");
    state.told();
    let (report, _) = state.report();
    let lines = report.lines().filter(|line| line.contains("a long log"));
    let last = lines.clone().next_back().expect("a line");
    assert!(last.ends_with("line=19999"), "{last}");
    assert_eq!(lines.count(), 200);
}

/// Waits until `child`, blocked in its run, lives.
fn wait_for_the_run(state: &State) {
    let until = Instant::now() + Duration::from_secs(20);
    while !state.crashes().join("runs").is_dir() || state.names("runs", "").is_empty() {
        assert!(Instant::now() < until, "the program does not start");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Killed at the test's end, whatever its result.
struct Living(Child);

impl Drop for Living {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_run_that_lives_is_no_crash_and_is_one_once_killed() {
    let state = State::new("lives");
    let mut command = state.command("blocks");
    let living = command.stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    let living = Living(living.expect("the program starts"));
    wait_for_the_run(&state);
    assert_eq!(state.told(), "nothing");
    assert_eq!(state.names("runs", "").len(), 1, "it still lives");
    drop(living);
    assert!(state.told().contains("ended without a word"));
    assert_eq!(state.counted(), (3, 1));
}

/// Waits until the run of `living`, whose output is piped, blocks.
#[cfg(unix)]
fn wait_until_blocked(living: &mut Living) {
    use std::io::{BufRead as _, BufReader};
    let output = BufReader::new(living.0.stdout.take().expect("piped"));
    let blocked = output
        .lines()
        .map_while(Result::ok)
        .find(|line| line.ends_with("blocked"));
    assert!(blocked.is_some(), "the program ended first");
}

/// A run that no longer finishes its frames, which the person ends at once.
#[cfg(unix)]
#[test]
fn a_run_ended_by_a_second_signal_says_so() {
    let state = State::new("insisted");
    let mut command = state.command("blocks");
    command.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut living = Living(command.spawn().expect("the program starts"));
    wait_until_blocked(&mut living);
    for _ in 0..2 {
        let kill = Command::new("kill")
            .args(["-TERM", &living.0.id().to_string()])
            .status();
        assert!(kill.expect("kill runs").success());
        std::thread::sleep(Duration::from_millis(700));
    }
    assert_eq!(living.0.wait().expect("ended").code(), Some(130));
    let told = state.told();
    assert!(told.contains("a second termination signal"), "{told}");
}

/// A person, or the system, that sends the signal of a crash still ends the program by it.
#[cfg(target_os = "linux")]
#[test]
fn a_signal_of_a_crash_sent_by_another_program_still_ends_this_one() {
    use std::os::unix::process::ExitStatusExt as _;
    let state = State::new("sent");
    let mut command = state.command("blocks");
    command.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut living = Living(command.spawn().expect("the program starts"));
    wait_until_blocked(&mut living);
    let kill = Command::new("kill")
        .args(["-SEGV", &living.0.id().to_string()])
        .status();
    assert!(kill.expect("kill runs").success());
    assert_eq!(living.0.wait().expect("ended").signal(), Some(11));
    state.told();
    let (report, _) = state.report();
    assert!(
        line_of(&report, "crash: ").ends_with("another program sent the signal"),
        "{report}"
    );
}
