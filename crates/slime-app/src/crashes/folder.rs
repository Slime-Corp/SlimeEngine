//! A run's folder, in `runs` of the crash directory, from its start to its end: what its report
//! needs, written as the run learns it, so that nothing is left to do as it crashes. What the
//! system holds of a file reaches the disk though the program is killed; nothing here waits for the
//! disk.
//!
//! - `run`, a line for each fact ([`Facts`]); the lock of `run.lock` says that the run lives;
//! - `log-0` and `log-1`, the last lines of the log, one file begun again as the other is full;
//! - `panic-<number>`, each of the last panics;
//! - what [`caught`](super::caught) writes of a crash that is no panic.

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs::{self, DirBuilder, File};
use std::io::{self, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use slime_files::{HeldFile, HoldError};

use super::caught::Caught;

/// The name of the file of facts.
const FACTS: &str = "run";

/// The first line of the file of facts, which names its version.
const HEADER: &str = "# run 1";

/// The names of the two files of the log.
const LOGS: [&str; 2] = ["log-0", "log-1"];

/// How large a file of the log grows before the other begins again: the last lines are between one
/// and two of these.
const LOG_BYTES: usize = 64 << 10;

/// How long one event of the log is kept, at most.
const EVENT_BYTES: usize = 8 << 10;

/// The panics kept, the last ones.
const PANICS: u32 = 4;

/// The most kept of a panic: its message may be of any length.
const PANIC_BYTES: usize = 128 << 10;

/// Makes `directory`, and those above it that are missing, for the user alone where the system has
/// modes: a report says what they ran, and when.
pub(super) fn private_directory(directory: &Path, recursive: bool) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(recursive);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(directory)
}

/// `text`, cut to at most `bytes` bytes on a character's boundary.
fn cut(text: &str, bytes: usize) -> &str {
    &text[..text.floor_char_boundary(bytes)]
}

/// The folder of the run that lives.
#[derive(Debug)]
pub(super) struct RunFolder {
    path: PathBuf,
    /// Says that the run lives, until it is let go.
    held: Mutex<Option<HeldFile>>,
    /// What is written while the run lives: none once it ended, since Windows removes no folder
    /// whose files are open.
    facts: Mutex<Option<File>>,
    log: Mutex<Option<Log>>,
    /// The number of the next panic.
    panics: AtomicU32,
}

/// The files of the log.
#[derive(Debug)]
struct Log {
    files: [File; 2],
    /// The number of the file written, which says which of the two is the later, and its bytes.
    number: usize,
    written: usize,
}

impl RunFolder {
    /// Makes the folder `path`, whose parent exists, and holds it.
    ///
    /// # Errors
    ///
    /// The file system's, the folder removed.
    pub(super) fn make(path: PathBuf) -> io::Result<Self> {
        private_directory(&path, false)?;
        Self::fill(path.clone()).inspect_err(|_| {
            let _ = fs::remove_dir_all(&path);
        })
    }

    fn fill(path: PathBuf) -> io::Result<Self> {
        let held = HeldFile::hold(path.join(FACTS)).map_err(|error| match error {
            HoldError::Io { source, .. } => source,
            error => io::Error::other(error.to_string()),
        })?;
        let create = |name: &str| File::create_new(path.join(name));
        let mut facts = create(FACTS)?;
        facts.write_all(format!("{HEADER}\n").as_bytes())?;
        let mut log = Log {
            files: [create(LOGS[0])?, create(LOGS[1])?],
            number: 0,
            written: 0,
        };
        log.begin()?;
        Ok(Self {
            path,
            held: Mutex::new(Some(held)),
            facts: Mutex::new(Some(facts)),
            log: Mutex::new(Some(log)),
            panics: AtomicU32::new(0),
        })
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the fact `name`, `value`, in one line.
    pub(super) fn note(&self, name: &str, value: &str) -> io::Result<()> {
        let value = value.replace(['\n', '\r'], " ");
        match locked(&self.facts).as_mut() {
            Some(facts) => facts.write_all(format!("{name} {value}\n").as_bytes()),
            None => Ok(()),
        }
    }

    /// Writes an event of the log, which came `at` after the program's start. A line that cannot be
    /// written is lost: the log cannot tell of it.
    pub(super) fn log(&self, at: Duration, text: &str) {
        if let Some(log) = locked(&self.log).as_mut() {
            let text = cut(text.trim_end(), EVENT_BYTES);
            let _ = log.write(&format!("{:9.3} {text}\n", at.as_secs_f64()));
        }
    }

    /// Writes the panic `text` in a file of its own, the oldest removed past [`PANICS`].
    ///
    /// It is called by the panic hook, in which a panic would abort the process: nothing here
    /// panics, nor takes a lock.
    pub(super) fn panic(&self, text: &str) {
        let number = self.panics.fetch_add(1, Ordering::Relaxed);
        let name = |number: u32| self.path.join(format!("{PANIC}{number:010}"));
        let _ = fs::write(name(number), cut(text, PANIC_BYTES));
        if let Some(oldest) = number.checked_sub(PANICS) {
            let _ = fs::remove_file(name(oldest));
        }
    }

    /// Ends the writing of the facts and of the log, the folder still held.
    pub(super) fn close(&self) {
        *locked(&self.facts) = None;
        *locked(&self.log) = None;
    }

    /// Lets the folder go, for [`remove`] or the next start.
    pub(super) fn let_go(&self) {
        *locked(&self.held) = None;
    }
}

/// What `shared` guards, which no code that holds it leaves half changed.
fn locked<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How the name of a panic's file starts, its number after.
const PANIC: &str = "panic-";

impl Log {
    /// Begins the file of `number` again, its first line the number.
    fn begin(&mut self) -> io::Result<()> {
        let mut file = &self.files[self.number % 2];
        // Not opened to append, as Windows then refuses to cut it.
        file.set_len(0)?;
        file.rewind()?;
        self.written = 0;
        file.write_all(format!("{}\n", self.number).as_bytes())
    }

    fn write(&mut self, text: &str) -> io::Result<()> {
        if self.written + text.len() > LOG_BYTES {
            self.number += 1;
            self.begin()?;
        }
        self.written += text.len();
        (&self.files[self.number % 2]).write_all(text.as_bytes())
    }
}

/// Removes the folder `path`, which no run holds, its facts first: a folder without them, left by
/// a removal cut short, is no run's.
pub(super) fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path.join(FACTS)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    fs::remove_dir_all(path)
}

/// What a folder found says of its run.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Facts {
    /// When it started, in seconds since the Unix epoch.
    pub(super) started: Option<u64>,
    /// The program and its version, the engine's, the executable, the system, the GPU.
    pub(super) program: Option<String>,
    pub(super) engine: Option<String>,
    pub(super) executable: Option<String>,
    pub(super) system: Option<String>,
    pub(super) gpu: Option<String>,
    /// Whether a tool started it, which sees how it ends.
    pub(super) by_a_tool: bool,
    /// How many seconds it had lasted as a panic ended it.
    pub(super) panicked: Option<u64>,
    /// The crash that was caught, if one was.
    pub(super) caught: Option<Caught>,
    /// How many seconds it had lasted as a second termination signal ended it at once.
    pub(super) insisted: Option<u64>,
}

impl Facts {
    /// The facts that the folder `path` holds; none for those of a later version.
    pub(super) fn read(path: &Path) -> Option<Self> {
        let facts = Self::of(&text_of(&path.join(FACTS)))?;
        Some(Self {
            caught: Caught::read(path),
            ..facts
        })
    }

    /// The facts of `text`, as [`Facts::read`] gives them.
    fn of(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines
            .next()
            .is_some_and(|line| line.starts_with("# run ") && line != HEADER)
        {
            return None;
        }
        let mut facts = Self::default();
        for line in lines {
            let (name, value) = line.split_once(' ').unwrap_or((line, ""));
            let text = || Some(value.to_owned());
            match name {
                "started" => facts.started = value.parse().ok(),
                "program" => facts.program = text(),
                "engine" => facts.engine = text(),
                "executable" => facts.executable = text(),
                "system" => facts.system = text(),
                "gpu" => facts.gpu = text(),
                "tool" => facts.by_a_tool = true,
                "panicked" => facts.panicked = value.parse().ok(),
                "insisted" => facts.insisted = value.parse().ok(),
                // One that a crash of the system cut short, or damaged.
                _ => {}
            }
        }
        Some(facts)
    }

    /// The seconds that the run lasted, where it had the time to say so.
    pub(super) fn lasted(&self) -> Option<u64> {
        let caught = self.caught.as_ref().map(|caught| caught.after);
        self.panicked.or(caught).or(self.insisted)
    }
}

/// What the start of a program makes of a folder of `runs`.
#[derive(Debug)]
pub(super) enum Found {
    /// Its run lives, or nothing can be told of it: it stays.
    Left,
    /// No run's: what a removal cut short left.
    Remains,
    /// A run that did not end well, held by this program meanwhile.
    Unended(Box<Facts>, HeldFile),
}

/// What the folder `path` is.
pub(super) fn look(path: &Path) -> Found {
    let file = path.join(FACTS);
    let held = match HeldFile::hold(file.clone()) {
        Ok(held) => held,
        Err(HoldError::Held { .. }) => return Found::Left,
        Err(error) => {
            tracing::debug!(%error, "a run's folder is left");
            return Found::Left;
        }
    };
    if !file.exists() {
        return Found::Remains;
    }
    match Facts::read(path) {
        Some(facts) => Found::Unended(Box::new(facts), held),
        None => Found::Left,
    }
}

/// The text of the file `path`, what is not UTF-8 replaced: empty for one that cannot be read, or
/// is far larger than the run wrote it.
fn text_of(path: &Path) -> String {
    const MOST_BYTES: u64 = 1 << 20;
    match slime_files::read(path, MOST_BYTES) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => String::new(),
    }
}

/// The last `most` lines of the log that the folder `path` holds.
pub(super) fn last_lines(path: &Path, most: usize) -> String {
    let mut files: Vec<(usize, String)> = LOGS
        .iter()
        .filter_map(|name| {
            let text = text_of(&path.join(name));
            let (number, lines) = text.split_once('\n')?;
            Some((number.parse().ok()?, lines.to_owned()))
        })
        .collect();
    files.sort();
    let whole: String = files.into_iter().map(|(_, lines)| lines).collect();
    let lines: Vec<&str> = whole.lines().collect();
    let mut last = String::new();
    for line in &lines[lines.len().saturating_sub(most)..] {
        let _ = writeln!(last, "{line}");
    }
    last
}

/// The panics that the folder `path` holds, the oldest first.
pub(super) fn panics(path: &Path) -> Vec<String> {
    names_in(path, PANIC)
        .into_iter()
        .map(|name| text_of(&path.join(name)))
        .collect()
}

/// The names in `directory` that start with `start`, in the order of their letters; none where it cannot be read.
pub(super) fn names_in(directory: &Path, start: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(directory)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().to_str().map(str::to_owned))
        .filter(|name| name.starts_with(start))
        .collect();
    names.sort();
    names
}

/// The folder's name, which its report's takes.
pub(super) fn name_of(path: &Path) -> &str {
    path.file_name().and_then(OsStr::to_str).unwrap_or("run")
}
