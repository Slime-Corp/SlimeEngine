//! The commands that the server runs to their end, cargo's: `cook` and `run_tests`.

use std::collections::VecDeque;
use std::io::Read;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use rmcp::model::CallToolResult;
use uwui_mcp::{failure, text};

use crate::TAIL;

/// The last bytes that a command wrote, on its two outputs as they came.
type Tail = Arc<Mutex<VecDeque<u8>>>;

/// A command that runs, killed as it is dropped with what it started: a call that its agent cancels,
/// or that the server's end leaves, drops it.
struct Running(Arc<Mutex<Child>>);

impl Drop for Running {
    fn drop(&mut self) {
        let mut child = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        // cargo's tests are its children, which its own end leaves running. It is not waited for yet,
        // so its number is still its own.
        #[cfg(unix)]
        let _ = rustix::process::kill_process_group(
            rustix::process::Pid::from_child(&child),
            rustix::process::Signal::KILL,
        );
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Runs `command` to its end, and says how it ended, with the end of its output; kills it, with what
/// it started, once `cancelled`, or as the call is dropped.
pub(crate) async fn run_to_end(
    mut command: Command,
    cancelled: impl Future<Output = ()>,
) -> CallToolResult {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Its number names what it starts too, for its end.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => return failure(format!("cannot run it: {error}")),
    };
    let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
    let running = Running(Arc::new(Mutex::new(child)));
    let child = Arc::clone(&running.0);
    let ended = tokio::task::spawn_blocking(move || {
        let written = Tail::default();
        thread::scope(|scope| {
            scope.spawn(|| stdout.map(|stdout| keep_tail(stdout, &written)));
            if let Some(stderr) = stderr {
                keep_tail(stderr, &written);
            }
        });
        (status(&child), said(&written))
    });
    let ended = tokio::select! {
        ended = ended => ended,
        () = cancelled => return failure("given up, by the call's cancel"),
    };
    match ended {
        Ok((Ok(status), said)) if status.success() => text(format!("{status}\n{said}")),
        Ok((Ok(status), said)) => failure(format!("{status}\n{said}")),
        Ok((Err(error), _)) => failure(format!("cannot wait for it: {error}")),
        Err(error) => failure(format!("the thread that waits for it failed: {error}")),
    }
}

/// How `child`, which closed its outputs, ended, once it did, left free meanwhile to be killed.
fn status(child: &Mutex<Child>) -> std::io::Result<ExitStatus> {
    loop {
        let ended = child
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .try_wait()?;
        match ended {
            Some(status) => return Ok(status),
            None => thread::sleep(Duration::from_millis(20)),
        }
    }
}

/// Reads `output` until it closes, the last [`TAIL`] bytes of all outputs kept in `written`.
fn keep_tail(mut output: impl Read, written: &Tail) {
    let mut bytes = [0; 8192];
    while let Ok(read @ 1..) = output.read(&mut bytes) {
        let mut written = written.lock().unwrap_or_else(PoisonError::into_inner);
        written.extend(&bytes[..read]);
        let past = written.len().saturating_sub(TAIL as usize);
        written.drain(..past);
    }
}

/// The text of `written`, from its first whole character.
fn said(written: &Tail) -> String {
    let mut written = written.lock().unwrap_or_else(PoisonError::into_inner);
    let bytes = written.make_contiguous();
    let cut = bytes
        .iter()
        .take_while(|&&byte| byte & 0xC0 == 0x80)
        .count();
    String::from_utf8_lossy(&bytes[cut..]).into_owned()
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn run(script: &str, cancelled: impl Future<Output = ()>) -> String {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        format!("{:?}", runtime.block_on(run_to_end(command, cancelled)))
    }

    #[test]
    fn a_command_says_how_it_ended_and_the_end_of_what_it_wrote() {
        let said = run("echo out; echo err >&2; exit 3", std::future::pending());
        assert!(said.contains("exit status: 3"), "{said}");
        assert!(said.contains("out") && said.contains("err"), "{said}");
        // More than a pipe holds, on both outputs at once.
        let long = "yes é | head -c 300000 >&2 & yes é | head -c 300000; wait; echo last";
        let said = run(long, std::future::pending());
        assert!(said.contains("last"), "{said}");
        assert!(said.len() < 3 * TAIL as usize, "{} bytes", said.len());
    }

    /// Its own children too, as cargo's tests, and at once.
    #[test]
    fn a_command_given_up_is_killed_with_what_it_started() {
        let file = std::env::temp_dir().join(format!("slime-mcp-command-{}", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let script = format!(
            "sleep 600 & echo $! > '{0}.part'; mv '{0}.part' '{0}'; wait",
            file.display()
        );
        let started = {
            let file = file.clone();
            // Polled again as the outputs say nothing: the runtime's one thread waits here.
            std::future::poll_fn(move |context| {
                if file.exists() {
                    return std::task::Poll::Ready(());
                }
                thread::sleep(Duration::from_millis(5));
                context.waker().wake_by_ref();
                std::task::Poll::Pending
            })
        };
        // The runtime ends once its blocking thread does, which reads the outputs that the child holds.
        let said = run(&script, started);
        assert!(said.contains("given up"), "{said}");
        let child: i32 = std::fs::read_to_string(&file)
            .expect("written")
            .trim()
            .parse()
            .expect("a number");
        let child = rustix::process::Pid::from_raw(child).expect("a process");
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while rustix::process::test_kill_process(child).is_ok() {
            assert!(std::time::Instant::now() < until, "it still runs");
            thread::sleep(Duration::from_millis(10));
        }
        let _ = std::fs::remove_file(&file);
    }
}
