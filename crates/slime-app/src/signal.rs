//! Clean shutdown on termination signals: Ctrl+C in a terminal (SIGINT), a service manager
//! stopping the process (SIGTERM), or the terminal closing (SIGHUP).
//!
//! On Windows, the same handler receives the console's events: Ctrl+C and Ctrl+Break stop the run
//! cleanly. Closing the console window also reaches it, but Windows ends the process as soon as the
//! handler returns, which it does at once, so this gets no clean shutdown. Logging off and shutting
//! down never reach it: Windows does not send these events to a process that has loaded user32.dll,
//! and every engine process loads it, through the windowing library that `run` links in, windowed
//! or not. A window receives them as end-session messages instead, which the windowing library does
//! not report, so they get no clean shutdown either. A program without a console (a Windows game)
//! receives none of the console's events.

use std::sync::{Once, OnceLock};
use std::time::{Duration, Instant};

/// When the first termination signal arrived; set once and never cleared: a signal asks the whole
/// process to stop.
static FIRST: OnceLock<Instant> = OnceLock::new();

/// Signals that arrive within this time of the first one repeat it rather than insist: a terminal
/// that closes sends SIGHUP twice, from the shell and then from the kernel, less than a millisecond
/// apart (ADR-0012).
const REPEAT_WINDOW: Duration = Duration::from_millis(500);

/// Installs the process-wide signal handler, once. The first signal records when it arrived, which
/// the drivers check between frames and `Context::exit_requested` reports at once, and logs that it
/// was received, from another thread: the line can come after lines the run writes later, and is
/// lost if the process ends first. A second signal, half a second or more after the first, ends
/// the process at once, with exit code 130 and without a log line, in case the application no
/// longer reaches the end of a frame; one that comes sooner repeats the first and is ignored.
///
/// The handler replaces whatever the process had set for these signals: another library's
/// handlers, or an inherited "ignore" (as under `nohup`, or for a command started in the
/// background by a script). Keeping an inherited "ignore" would mean, since `ctrlc` installs the
/// three signals together, not handling SIGTERM either. The only exception is a handler installed
/// earlier through the `ctrlc` crate, for example by the game: it is kept, and the engine logs a
/// warning.
pub(crate) fn install_handler() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        // `ctrlc` runs this on one thread, which waits for the next signal only once it returns.
        // Writing to standard error can block, when it is a pipe that nobody reads, so a log line
        // written here could keep the second signal from ever being handled: the second signal
        // writes no line, but for a fact in a file of the run's (`crashes`), and the first one's line is written from a thread of its own, which is
        // not waited for. The line can therefore come after the run's own lines, and is lost if
        // the process ends before that thread writes it, or if the thread cannot start.
        let installed = ctrlc::set_handler(|| {
            // Only this thread sets it, so nothing can set it between the two calls.
            if let Some(first) = FIRST.get() {
                if first.elapsed() >= REPEAT_WINDOW {
                    crate::crashes::insisted();
                    std::process::exit(130);
                }
                return;
            }
            let _ = FIRST.set(Instant::now());
            // A run whose frames run on demand, or whose window holds its frames, may be waiting:
            // it stops at its next look.
            crate::runs::stop_all();
            let _ = std::thread::Builder::new()
                .name("signal log".to_owned())
                .spawn(|| {
                    tracing::info!(
                        "termination signal received, stopping after the current frame (send it \
                         again, half a second later or more, to quit immediately)"
                    );
                });
        });
        match installed {
            Ok(()) => {}
            Err(ctrlc::Error::MultipleHandlers) => tracing::warn!(
                "termination signals are already handled through the ctrlc crate, probably by the \
                 game: the engine leaves them to that handler, so they do not stop runs cleanly"
            ),
            // `ctrlc` installs its handlers, then starts the thread that waits for what they catch.
            // When the thread cannot start (a limit on threads is reached), the handlers stay and
            // what they catch reaches nobody, so the signals are ignored; when the handlers cannot
            // be installed, the signals keep their previous effect. The error does not say which
            // step failed. Its `Display` only names its kind: the cause is the error it holds.
            Err(ctrlc::Error::System(cause)) => tracing::warn!(
                %cause,
                "cannot handle termination signals: Ctrl+C, SIGTERM and SIGHUP either keep their \
                 previous effect, usually ending the process without a clean shutdown, or are \
                 ignored from now on (SIGKILL, or closing the console on Windows, still ends the \
                 process)"
            ),
            Err(error) => tracing::warn!(%error, "cannot handle termination signals"),
        }
    });
}

/// Whether a termination signal was received since the handler was installed.
pub(crate) fn received() -> bool {
    FIRST.get().is_some()
}
