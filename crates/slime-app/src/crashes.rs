//! The reports of the runs that did not end well, and the hours of use
//! (`docs/rules/engine/crash-reports.md`), in the *crash directory* of each program,
//! `<the user's state directory>/<program>/crashes`:
//!
//! - `runs/<start>-<process>/`, a folder for each run that lives (`folder.rs`), into which a crash
//!   that is no panic is told too (`caught.rs`);
//! - `crash-<start>-<process>.txt`, the reports, the newest (`report.rs`);
//! - `hours`, the hours of use and the crashes counted (`hours.rs`), changed by the one that holds
//!   `hours.lock`: the start of a program, which looks for the runs that did not end, and its end.
//!
//! What fails here is logged and the program goes on: its reports are never a reason to stop.

mod caught;
mod folder;
mod hours;
mod report;

use std::backtrace::Backtrace;
use std::fs;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use slime_files::{HeldFile, HoldError};

use crate::host_clock;
use crate::kept_lines::{Keeper, keep_for};
use folder::{Facts, Found, RunFolder};
use hours::Hours;

/// The folder of the runs in the crash directory.
const RUNS: &str = "runs";

/// How the name of a report starts.
const REPORT: &str = "crash-";

/// The reports kept, the newest: a start removes the others.
const REPORTS_KEPT: usize = 20;

/// How long a start or an end waits for the hours, which another run holds for some milliseconds.
const HOURS_WAIT: Duration = Duration::from_secs(1);

/// The run whose crash would be reported, from [`keep_crash_reports`] on: one for the process.
static RUN: OnceLock<Run> = OnceLock::new();

/// A run whose crash would be reported.
#[derive(Debug)]
struct Run {
    folder: RunFolder,
    /// The crash directory.
    directory: PathBuf,
    /// When it started, by a clock that stops while the machine sleeps.
    started: Duration,
    /// Whether a panic ended a run of the engine's loop.
    panicked: AtomicBool,
    /// Whether a tool started it.
    by_a_tool: bool,
}

/// The crash reports of the program, kept from [`keep_crash_reports`] until this is dropped, which
/// says that the program ended well, unless a panic ended its run or unwinds, or a thread crashed: hold
/// it until `main` returns. `std::process::exit` drops nothing, and the run then counts as a crash.
#[derive(Debug)]
#[must_use = "dropped at once, it says that the program ended"]
pub struct CrashReports {
    kept: bool,
    notice: Option<String>,
}

impl CrashReports {
    /// What to tell the person at the program's start: that the run before did not end well, and
    /// where its report is. The log says it already.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }
}

/// Keeps a report of this run of `program`, at `version`, should it crash, and counts its hours of
/// use, in `<program>/crashes` of the user's state directory
/// ([`slime_files::state_directory`]); tells of the runs before that did not end well
/// ([`CrashReports::notice`]). It calls [`init_diagnostics`](crate::init_diagnostics) first. Nothing
/// leaves the machine.
///
/// - A run that panics writes its report as it ends. Any other that does not end well is reported
///   by the next start, from what it wrote while it lived: one that crashed by a signal, or by an
///   exception on Windows, as it touches memory that it may not, wrote what and where as the system
///   told it, then ended as it would have; one that was killed, or that Windows ended by a fast
///   fail, as Rust's abort does there, ended *without a word*.
/// - A run that a tool started, with a token, and that ends without a word is not reported: the
///   tool, which may have killed it, sees how it ended. Nor does its start report the person's runs,
///   which wait for the person's next one.
/// - A report holds how the run ended, its last panics with their backtraces, the versions, the
///   system, the GPU and its driver, and the last lines of the log, as
///   [`LOG_ENV_VAR`](crate::LOG_ENV_VAR) filters it. The person's home folder is written `~`.
/// - The hours count while the program runs, without the time that the machine sleeps; those of a
///   run that ended without a word are not known, and not counted, nor are those of a run that a
///   tool started, whose crash is.
///
/// Where no state directory is given, or the files cannot be made, the log says so and the program
/// goes on without reports. Only the first call of a process keeps them.
pub fn keep_crash_reports(program: &str, version: &str) -> CrashReports {
    crate::init_diagnostics();
    let none = CrashReports {
        kept: false,
        notice: None,
    };
    if RUN.get().is_some() {
        return none;
    }
    let Some(state) = slime_files::state_directory() else {
        tracing::warn!("no state directory: a crash of this run leaves no report");
        return none;
    };
    let directory = state.join(program).join("crashes");
    let (run, notice) = start(directory, &format!("{program} {version}"));
    let kept = run.is_some_and(|run| RUN.set(run).is_ok());
    if let Some(run) = RUN.get().filter(|_| kept) {
        keep_for(Keeper::Crashes);
        if let Err(error) = caught::arm(run.folder.path(), run.started) {
            tracing::warn!(%error, "a crash that is no panic is told without its cause");
        }
    }
    CrashReports { kept, notice }
}

impl Drop for CrashReports {
    fn drop(&mut self) {
        if let Some(run) = RUN.get().filter(|_| self.kept) {
            run.end(std::thread::panicking());
        }
    }
}

/// Starts a run of `program`, its version with it, in the crash directory `directory`: the run,
/// none where its folder cannot be made, and what to tell of those before.
fn start(directory: PathBuf, program: &str) -> (Option<Run>, Option<String>) {
    let runs = directory.join(RUNS);
    if let Err(error) = folder::private_directory(&runs, true) {
        tracing::warn!(%error, "a crash of this run leaves no report: {}", runs.display());
        return (None, None);
    }
    // Held until this run's folder is, or another start would take it for one that crashed.
    let Some(_counting) = hold_hours(&directory) else {
        return (None, None);
    };
    #[cfg(feature = "development")]
    let by_a_tool = std::env::var_os(slime_channel::TOKEN_ENV_VAR).is_some();
    #[cfg(not(feature = "development"))]
    let by_a_tool = false;
    let notice = notice(&settle(&directory, by_a_tool));
    if let Some(notice) = &notice {
        tracing::warn!("{notice}");
    }
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let name = format!("{}-{}", report::stamp(now), std::process::id());
    let made = RunFolder::make(runs.join(name)).and_then(|folder| {
        folder.note("started", &now.to_string())?;
        folder.note("program", program)?;
        folder.note("engine", env!("CARGO_PKG_VERSION"))?;
        if let Ok(executable) = std::env::current_exe() {
            folder.note("executable", &executable.display().to_string())?;
        }
        folder.note("system", &report::system())?;
        if by_a_tool {
            folder.note("tool", "")?;
        }
        Ok(folder)
    });
    let run = made
        .inspect_err(|error| tracing::warn!(%error, "a crash of this run leaves no report"))
        .ok()
        .map(|folder| Run {
            folder,
            directory,
            started: host_clock::running(),
            panicked: AtomicBool::new(false),
            by_a_tool,
        });
    (run, notice)
}

/// A run found that did not end well: how, and its report, where it could be written.
#[derive(Debug, PartialEq, Eq)]
struct Unended {
    started: Option<u64>,
    how: String,
    report: Option<PathBuf>,
}

/// Reports, counts and removes the runs of the crash directory `directory` that did not end well,
/// and removes the oldest reports. A run that a tool started, `by_a_tool`, leaves those of the
/// person to the person's next start, which shows them. Called while the hours are held.
fn settle(directory: &Path, by_a_tool: bool) -> Vec<Unended> {
    let runs = directory.join(RUNS);
    let mut unended = Vec::new();
    let mut settled = Vec::new();
    let mut hours = Hours::read(directory)
        .inspect(|hours| log_hours(*hours))
        .inspect_err(|why| tracing::warn!("the hours of use are not counted: {why}"));
    for name in folder::names_in(&runs, "") {
        let path = runs.join(name);
        match folder::look(&path) {
            Found::Left => continue,
            Found::Remains => {}
            Found::Unended(facts, _) if by_a_tool && !facts.by_a_tool => continue,
            // The tool that started it saw how it ended.
            Found::Unended(facts, _) if facts.by_a_tool && facts.lasted().is_none() => {}
            Found::Unended(facts, _held) => {
                let report = write_report(directory, &facts, &path);
                let written = report.is_some();
                unended.push(Unended {
                    started: facts.started,
                    how: report::ending(&facts),
                    report,
                });
                // Its folder holds all that is known of it: it stays, to be reported, counted and
                // told of by the next start.
                if !written {
                    continue;
                }
                // A tool's hours are never counted, or a long run of its own would hide its crash.
                let lasted = facts.lasted().filter(|_| !facts.by_a_tool).unwrap_or(0);
                hours = hours.map(|hours| hours.with_run(lasted, true));
            }
        }
        settled.push(path);
    }
    if !unended.is_empty()
        && let Ok(hours) = hours
        && let Err(error) = hours.write(directory)
        && !error.is_written()
    {
        // Their folders stay, to be counted and told of again: a crash is never forgotten.
        tracing::warn!(%error, "the crashes found are not counted");
        return unended;
    }
    for path in settled {
        if let Err(error) = folder::remove(&path) {
            tracing::warn!(%error, "a run's folder stays: {}", path.display());
        }
    }
    remove_older_reports(directory, &unended);
    unended
}

/// Writes the report of the run of `facts`, whose folder is `path`, unless its own end did: where
/// it is, or none where it cannot be written, which the log says.
fn write_report(directory: &Path, facts: &Facts, path: &Path) -> Option<PathBuf> {
    let report = directory.join(format!("{REPORT}{}.txt", folder::name_of(path)));
    if report.exists() {
        return Some(report);
    }
    match slime_files::write(&report, report::text(facts, path).as_bytes()) {
        Err(error) if !error.is_written() => {
            tracing::error!(%error, "a crash report is not written");
            None
        }
        _ => Some(report),
    }
}

/// What the person is told of the runs `unended`, if there is any.
fn notice(unended: &[Unended]) -> Option<String> {
    let last = unended.last()?;
    let which = match unended.len() {
        1 => "The run before this one".to_owned(),
        count => format!("{count} runs before this one did not end well. The last"),
    };
    let started = last.started.map_or_else(String::new, |at| {
        format!(", started {},", report::shown(at))
    });
    let report = match &last.report {
        Some(report) => format!(
            "Its report is {}. Nothing sent it: read it, then attach it to an issue if you wish",
            report.display()
        ),
        None => "Its report could not be written, as the log says: the next start tries again"
            .to_owned(),
    };
    Some(format!("{which}{started} {}. {report}", last.how))
}

/// Logs what `hours` counts.
fn log_hours(hours: Hours) {
    let share = hours.without_a_crash().map_or_else(String::new, |share| {
        format!(", {:.2} % of them without a crash", share * 100.0)
    });
    tracing::info!(
        runs = hours.runs,
        crashes = hours.crashes,
        "{:.1} hours of use{share}",
        Duration::from_secs(hours.seconds).as_secs_f64() / 3600.0
    );
}

/// Holds the hours of the crash directory `directory`, waiting for another run
/// [`HOURS_WAIT`] at most; none past it, or where they cannot be held, which the log says.
fn hold_hours(directory: &Path) -> Option<HeldFile> {
    let until = Instant::now() + HOURS_WAIT;
    loop {
        match HeldFile::hold(directory.join(hours::FILE)) {
            Ok(held) => return Some(held),
            Err(HoldError::Held { .. }) if Instant::now() < until => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(error) => {
                tracing::warn!(%error, "this run is not counted in the hours of use");
                return None;
            }
        }
    }
}

/// Removes the reports of `directory` but the [`REPORTS_KEPT`] last written, and those of `told`, of
/// which the person is being told. Their names do not say which those are: a clock that was behind
/// makes the time in one older than it is, and that of the file while it still is.
fn remove_older_reports(directory: &Path, told: &[Unended]) {
    let written = |name: &String| fs::metadata(directory.join(name)).and_then(|it| it.modified());
    let mut reports = folder::names_in(directory, REPORT);
    reports.sort_by_cached_key(|name| written(name).ok());
    let older = reports.len().saturating_sub(REPORTS_KEPT);
    for name in &reports[..older] {
        let path = directory.join(name);
        if told.iter().any(|run| run.report.as_ref() == Some(&path)) {
            continue;
        }
        if let Err(error) = fs::remove_file(path) {
            tracing::warn!(%error, "an older crash report stays: {name}");
        }
    }
}

impl Run {
    /// The whole seconds that it has lasted.
    fn lasted(&self) -> u64 {
        host_clock::running().saturating_sub(self.started).as_secs()
    }

    /// The run ends: well, its time counted and its folder removed; or by a panic, which `unwinds`
    /// or ended its loop, its report written and its folder left to the next start, which tells of it and
    /// counts it. The hours of a run that a tool started are not a person's: they are not counted.
    fn end(&self, unwinds: bool) {
        if caught::disarm() {
            // Another thread crashed meanwhile: the next start tells of it.
            return;
        }
        let path = self.folder.path();
        if unwinds || self.panicked.load(Ordering::Relaxed) {
            if let Err(error) = self.folder.note("panicked", &self.lasted().to_string()) {
                tracing::warn!(%error, "the crash is told without its panic");
            }
            self.folder.close();
            // Written while the folder is held, or a program that starts would settle it meanwhile.
            if let Some(facts) = Facts::read(path)
                && let Some(report) = write_report(&self.directory, &facts, path)
            {
                tracing::error!("the crash's report is {}", report.display());
            }
            self.folder.let_go();
            return;
        }
        let counting = hold_hours(&self.directory);
        self.folder.close();
        self.folder.let_go();
        if counting.is_some() && !self.by_a_tool {
            let counted = Hours::read(&self.directory).and_then(|hours| {
                hours
                    .with_run(self.lasted(), false)
                    .write(&self.directory)
                    .or_else(|error| error.is_written().then_some(()).ok_or(error))
                    .map_err(|error| error.to_string())
            });
            if let Err(why) = counted {
                tracing::warn!("this run is not counted in the hours of use: {why}");
            }
        }
        if let Err(error) = folder::remove(path) {
            tracing::warn!(%error, "the next start will take this run for a crash");
        }
    }
}

/// Keeps the panic of `info` for the report. Called by the panic hook, where a panic would abort the
/// process: it does nothing that panics.
pub(crate) fn keep_panic(info: &PanicHookInfo<'_>) {
    let Some(run) = RUN.get() else {
        return;
    };
    let thread = std::thread::current();
    let place = info
        .location()
        .map_or_else(|| "unknown".to_owned(), ToString::to_string);
    run.folder.panic(&format!(
        "after {} s, on the thread {}, at {place}:\n{}\n\n{}",
        run.lasted(),
        thread.name().unwrap_or("<unnamed>"),
        info.payload_as_str().unwrap_or("a panic without a text"),
        Backtrace::force_capture()
    ));
}

/// Keeps `text`, an event of the log, for the report.
pub(crate) fn keep_log(text: &str) {
    if let Some(run) = RUN.get() {
        run.folder.log(crate::since_start(), text);
    }
}

/// A run of the engine's loop panicked: the program's end is a crash, though its `main` returns.
pub(crate) fn run_panicked() {
    if let Some(run) = RUN.get() {
        run.panicked.store(true, Ordering::Relaxed);
    }
}

/// The GPU that the run draws with, for the report.
pub(crate) fn keep_gpu(gpu: &slime_gfx::Gpu) {
    note("gpu", &format!("{}, {}", gpu.adapter_name(), gpu.driver()));
}

/// A second termination signal ends the process at once: a run that no longer finished its frames.
pub(crate) fn insisted() {
    if let Some(run) = RUN.get() {
        note("insisted", &run.lasted().to_string());
    }
}

/// Notes the fact `name` of the run, if one is kept. One that cannot be written is missing from the
/// report.
fn note(name: &str, value: &str) {
    if let Some(run) = RUN.get() {
        let _ = run.folder.note(name, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A crash directory of the test's own, removed at its end.
    struct Directory(PathBuf);

    impl Directory {
        fn new(test: &str) -> Self {
            let name = format!("slime-app-crashes-{test}-{}", std::process::id());
            let directory = std::env::temp_dir().join(name);
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(directory.join(RUNS)).expect("a directory of the test's own");
            Self(directory)
        }

        /// The folder of a run that did not end, whose file of facts holds `facts`.
        fn run(&self, name: &str, facts: &[u8]) -> PathBuf {
            let path = self.0.join(RUNS).join(name);
            fs::create_dir(&path).expect("made");
            fs::write(path.join("run"), facts).expect("written");
            path
        }
    }

    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_tools_crash_is_counted_without_its_hours() {
        let directory = Directory::new("tools-hours");
        directory.run("one", b"# run 1\nstarted 5\ntool \npanicked 43200\n");
        assert_eq!(settle(&directory.0, false).len(), 1);
        let hours = Hours::read(&directory.0).expect("read");
        assert_eq!((hours.seconds, hours.runs, hours.crashes), (0, 1, 1));
    }

    #[test]
    fn a_report_just_written_is_kept_though_its_clock_was_behind() {
        let directory = Directory::new("behind");
        for day in 0..REPORTS_KEPT {
            let name = format!("{REPORT}2026010{}T00000{}Z-1.txt", day / 10, day % 10);
            let report = fs::File::create(directory.0.join(name)).expect("made");
            let yesterday = SystemTime::now() - Duration::from_secs(86_400);
            report.set_modified(yesterday).expect("its time set");
        }
        directory.run("19700101T000000Z-1", b"# run 1\nstarted 0\n");
        let unended = settle(&directory.0, false);
        let report = unended[0].report.as_ref().expect("a report");
        assert!(report.exists(), "{}", report.display());
        // Nor by a later start, nor while the clock is still behind.
        assert_eq!(settle(&directory.0, false), []);
        assert!(report.exists(), "{}", report.display());
        let file = fs::File::options().write(true).open(report).expect("open");
        file.set_modified(SystemTime::UNIX_EPOCH)
            .expect("its time set");
        // One more than are kept.
        fs::write(directory.0.join(format!("{REPORT}2027")), b"a report").expect("written");
        remove_older_reports(&directory.0, &unended);
        assert!(report.exists(), "{}", report.display());
    }

    #[test]
    fn a_damaged_folder_is_a_crash_all_the_same() {
        let directory = Directory::new("damaged");
        // As a power cut leaves them.
        let runs: [&[u8]; 4] = [
            b"",
            b"\0\0\0\0\0\0",
            b"# run 1\nstarted 17\xff\npanicked x\ngpu",
            b"# run 1\nstarted 99999999999999999999999\npanicked 18446744073709551615\n",
        ];
        for (number, facts) in runs.iter().enumerate() {
            let path = directory.run(&format!("damaged-{number}"), facts);
            fs::write(path.join("log-0"), b"not a number\n\xff\xfe\n").expect("written");
            fs::write(path.join("panic-0000000000"), b"\xff").expect("written");
        }
        let unended = settle(&directory.0, false);
        assert_eq!(unended.len(), runs.len());
        assert!(
            unended.iter().all(|run| run.report.is_some()),
            "{unended:?}"
        );
        assert!(folder::names_in(&directory.0.join(RUNS), "").is_empty());
        let hours = Hours::read(&directory.0).expect("the hours");
        assert_eq!((hours.runs, hours.crashes), (4, 4));
    }

    #[test]
    fn what_a_later_version_left_stays_and_what_a_removal_left_goes() {
        let directory = Directory::new("later");
        let later = directory.run("later", b"# run 2\nstarted 5\n");
        let half = directory.0.join(RUNS).join("half");
        fs::create_dir(&half).expect("made");
        fs::write(half.join("log-0"), "0\n").expect("written");
        assert_eq!(settle(&directory.0, false), []);
        assert!(later.join("run").exists());
        assert!(!half.exists());
        assert!(!directory.0.join("hours").exists(), "nothing to count");
    }

    #[test]
    fn hours_that_do_not_read_are_left_and_the_crash_told_once() {
        let directory = Directory::new("hours");
        fs::write(directory.0.join("hours"), "# hours 9\nages 3\n").expect("written");
        directory.run("one", b"# run 1\nstarted 5\n");
        assert_eq!(settle(&directory.0, false).len(), 1);
        assert_eq!(settle(&directory.0, false), []);
        let hours = fs::read_to_string(directory.0.join("hours")).expect("read");
        assert_eq!(hours, "# hours 9\nages 3\n");
    }

    #[test]
    fn the_newest_reports_are_kept() {
        let directory = Directory::new("reports");
        for number in 0..REPORTS_KEPT + 3 {
            let name = format!("{REPORT}202701{number:02}T000000Z-1.txt");
            fs::write(directory.0.join(name), "").expect("written");
        }
        settle(&directory.0, false);
        let kept = folder::names_in(&directory.0, REPORT);
        assert_eq!(kept.len(), REPORTS_KEPT);
        assert_eq!(kept[0], "crash-20270103T000000Z-1.txt");
    }

    /// A run that ends counts its time, and nothing of it stays.
    #[test]
    fn a_run_starts_and_ends_in_its_directory() {
        let directory = Directory::new("ends");
        let (run, notice) = start(directory.0.clone(), "test 1");
        let mut run = run.expect("kept");
        assert_eq!(notice, None);
        let started = run.started;
        run.started = started.saturating_sub(Duration::from_secs(90));
        let lasted = run.lasted();
        run.end(false);
        // Nothing is written after the end: another thread may still log.
        run.folder.log(Duration::ZERO, "late");
        assert!(folder::names_in(&directory.0.join(RUNS), "").is_empty());
        let hours = Hours::read(&directory.0).expect("the hours");
        assert_eq!((hours.runs, hours.crashes), (1, 0));
        assert!(hours.seconds >= lasted && hours.seconds < lasted + 60);
    }
}
