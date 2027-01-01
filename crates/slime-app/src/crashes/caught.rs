//! A crash that is no panic, caught as the system tells the program of it: a signal on Linux
//! (`caught/linux.rs`), an unhandled exception on Windows (`caught/windows.rs`).
//!
//! What runs then runs in a program that is broken: another thread may hold any lock, the
//! allocator's among them. So it writes what it can without one, in files opened as the run
//! started, and lets the system end the program as it would have. The next start reads them, and
//! turns the addresses into places ([`Caught::read`]). A program that the system kills at once, or
//! that Windows ends by a *fast fail*, as Rust's abort does there, is not told: its folder alone
//! says that it ended.

#[cfg(target_os = "linux")]
#[path = "caught/linux.rs"]
mod system;
#[cfg(windows)]
#[path = "caught/windows.rs"]
mod system;

use std::fmt::{self, Write as _};
use std::fs::File;
use std::io::{self, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError, TryLockError};
use std::time::Duration;

use crate::host_clock;

/// The name of the file of the crash in the run's folder.
const CRASH: &str = "crash";

/// The most places of the stack that a report holds.
const MOST_PLACES: usize = 40;

/// What is written into as the program crashes, from [`arm`] to [`disarm`]. The first thread that
/// crashes takes it.
static READY: Mutex<Option<Ready>> = Mutex::new(None);

/// Whether a crash was told of, and ends the program.
static TOLD: AtomicBool = AtomicBool::new(false);

struct Ready {
    crash: File,
    /// What Linux's part reads and writes besides.
    #[cfg(target_os = "linux")]
    more: system::More,
    /// When the run started, by [`host_clock::running`].
    started: Duration,
}

/// Catches the crashes of the program from now on, for the run whose folder is `folder`, started at
/// `started`.
///
/// # Errors
///
/// The file system's, or the system's that does not tell of crashes: none is caught.
pub(super) fn arm(folder: &Path, started: Duration) -> io::Result<()> {
    #[cfg(any(target_os = "linux", windows))]
    {
        let ready = Ready {
            crash: File::create_new(folder.join(CRASH))?,
            #[cfg(target_os = "linux")]
            more: system::More::open(folder)?,
            started,
        };
        *READY.lock().unwrap_or_else(PoisonError::into_inner) = Some(ready);
        system::install()?;
    }
    Ok(())
}

/// Catches no crash any more: the program goes on to its end. Returns whether a thread crashed
/// before, and ends it instead.
pub(super) fn disarm() -> bool {
    *READY.lock().unwrap_or_else(PoisonError::into_inner) = None;
    TOLD.load(Ordering::Relaxed)
}

/// Called as the program crashes: has `write` tell of it, unless another thread does or did. A
/// thread that crashes meanwhile waits for it, a second at most: what it does next ends the
/// program.
///
/// It waits for no lock and allocates nothing, nor may `write`.
#[cfg(any(target_os = "linux", windows))]
fn tell(write: impl FnOnce(&mut Ready) -> io::Result<()>) {
    for _ in 0..200 {
        match READY.try_lock() {
            Ok(mut ready) => {
                if let Some(mut ready) = ready.take() {
                    TOLD.store(true, Ordering::Relaxed);
                    let after = host_clock::running().saturating_sub(ready.started);
                    let _ = line(&ready.crash, format_args!("after {}", after.as_secs()));
                    // What cannot be written is missing from the report.
                    let _ = write(&mut ready);
                }
                return;
            }
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(5)),
            Err(TryLockError::Poisoned(_)) => return,
        }
    }
}

/// Writes `text` in one line of `file`, cut to the 256 bytes that it is made in, without allocating:
/// the stack kept for a crash is small.
#[cfg(any(target_os = "linux", windows))]
fn line(mut file: &File, text: fmt::Arguments<'_>) -> io::Result<()> {
    struct Line {
        bytes: [u8; 256],
        length: usize,
    }
    impl fmt::Write for Line {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            let left = self.bytes.len() - 1 - self.length;
            let taken = text.len().min(left);
            let to = self.length + taken;
            self.bytes[self.length..to].copy_from_slice(&text.as_bytes()[..taken]);
            self.length = to;
            Ok(())
        }
    }
    let mut made = Line {
        bytes: [0; 256],
        length: 0,
    };
    let _ = made.write_fmt(text);
    made.bytes[made.length] = b'\n';
    file.write_all(&made.bytes[..=made.length])
}

/// What was written of a crash.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Caught {
    /// What the system said, in the report's words.
    cause: String,
    /// The seconds that the run had lasted.
    pub(super) after: u64,
    thread: String,
    /// Where it came, `<module>+<offset>`.
    place: Option<String>,
    /// What lay on the stack and is the address of code, the nearest call first.
    stack: Vec<String>,
}

impl Caught {
    /// What the folder `folder` holds of a crash, if one was caught.
    pub(super) fn read(folder: &Path) -> Option<Self> {
        // It holds every mapping of the program on Linux, thousands in one that draws.
        const MOST_BYTES: u64 = 16 << 20;
        let bytes = slime_files::read(&folder.join(CRASH), MOST_BYTES).ok()?;
        let text = String::from_utf8_lossy(&bytes);
        if text.is_empty() {
            return None;
        }
        #[cfg(any(target_os = "linux", windows))]
        return Some(system::read(&text, folder));
        #[cfg(not(any(target_os = "linux", windows)))]
        None
    }

    /// Its part of the report.
    pub(super) fn text(&self) -> String {
        let known = |text: &str| if text.is_empty() { "unknown" } else { text }.to_owned();
        let mut text = format!(
            "crash: {}\nthread: {}\nplace: {}\n",
            known(&self.cause),
            known(&self.thread),
            self.place.as_deref().unwrap_or("in no code of a module")
        );
        if !self.stack.is_empty() {
            text.push_str(
                "on its stack, the nearest first; some may be left from calls that had returned:\n",
            );
            for place in &self.stack {
                let _ = writeln!(text, "  {place}");
            }
        }
        text.push_str(if cfg!(windows) {
            "With the same build and its `.pdb` file, a debugger names each place.\n"
        } else {
            "With the same build, `addr2line -f -C -i -e <module> <offset>`, or a debugger, names \
             each place.\n"
        });
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_too_long_is_cut_and_ends() {
        let path = std::env::temp_dir().join(format!("slime-app-line-{}", std::process::id()));
        let file = File::create(&path).expect("created");
        line(&file, format_args!("{}", "o".repeat(2000))).expect("written");
        line(&file, format_args!("{} {:x}", "next", 255)).expect("written");
        let text = std::fs::read_to_string(&path).expect("read");
        std::fs::remove_file(&path).expect("removed");
        assert_eq!(text, format!("{}\nnext ff\n", "o".repeat(255)));
    }
}
