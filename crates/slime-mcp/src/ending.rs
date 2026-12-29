//! How the server ends, and the game that it started.

use std::process::{Child, ExitStatus};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use rmcp::service::RunningServiceCancellationToken;
use slime_channel::{Address, Launched, Token};

use crate::Game;

/// How long a game is given to end once its standard input closed, before it is killed: it ends
/// at its next frame, which takes tens of seconds for *Hunna Wood*'s zone on a CPU driver such as
/// CI's lavapipe.
pub(crate) const STOP_TIMEOUT: Duration = Duration::from_secs(120);
/// How long the threads still at work are given once the server ended: enough to kill what a start began,
/// not to wait for a program that a call is attaching to, whose person may take minutes to answer.
pub(crate) const LEFT: Duration = Duration::from_secs(10);
/// How long a game still has to end, and to save what it saves, once a second signal hurries the server:
/// past a long frame, and no more than a person waits.
const HURRIED_STOP: Duration = Duration::from_secs(2);
/// How long after that signal the server ends, whatever still runs: past the kill of that game.
const HURRIED_END: Duration = Duration::from_secs(3);

/// When a second signal hurried the server, if one did.
static HURRIED: OnceLock<Instant> = OnceLock::new();
/// The programs whose welcome a start waits for, which nothing can cancel yet: the server's end finds
/// them here, to kill them.
static CONNECTING: Mutex<Vec<Child>> = Mutex::new(Vec::new());

/// Runs `served` to its end, and gives its result once the threads that it left at work ended, or
/// after the time that it gives them.
pub(crate) fn run<T>(
    served: impl Future<Output = (Duration, Result<T, Box<dyn std::error::Error>>)>,
) -> Result<T, Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (left, result) = runtime.block_on(served);
    kill_connecting();
    runtime.shutdown_timeout(left);
    // One that a start came to meanwhile.
    kill_connecting();
    result
}

/// Connects to the program `launched` by `connect`, which waits for its welcome; killed if `connect` fails,
/// or if the server ends meanwhile.
pub(crate) fn connecting<T, E>(
    launched: Launched,
    connect: impl FnOnce(&Address, &Token) -> Result<T, E>,
) -> Result<(Launched, T), E> {
    let connecting = || CONNECTING.lock().unwrap_or_else(PoisonError::into_inner);
    let Launched {
        child,
        address,
        token,
    } = launched;
    let number = child.id();
    connecting().push(child);
    let connected = connect(&address, &token);
    let mut kept = connecting();
    let at = kept.iter().position(|child| child.id() == number);
    let mut child = kept.swap_remove(at.expect("taken here alone"));
    drop(kept);
    match connected {
        Ok(connected) => Ok((
            Launched {
                child,
                address,
                token,
            },
            connected,
        )),
        Err(error) => {
            killed(&mut child);
            Err(error)
        }
    }
}

/// Kills the programs that starts connect to.
fn kill_connecting() {
    let mut connecting = CONNECTING.lock().unwrap_or_else(PoisonError::into_inner);
    connecting.iter_mut().for_each(killed);
}

/// Has the service of `ending` end once the person or the system ends the server by a signal, as when
/// its agent leaves: what it started is then stopped. cargo, in a group of its own, hears no Ctrl+C.
/// A second signal, half a second or more after the first, leaves [`HURRIED_STOP`] to the game that is given
/// time to end, then kills it, and ends the server within [`HURRIED_END`].
pub(crate) fn on_a_signal(ending: RunningServiceCancellationToken) -> Result<(), ctrlc::Error> {
    let mut ending = Some(ending);
    let mut first = Instant::now();
    ctrlc::set_handler(move || match ending.take() {
        Some(ending) => {
            first = Instant::now();
            ending.cancel();
        }
        // Sooner, it repeats the first: a terminal that closes sends SIGHUP twice.
        None if first.elapsed() >= Duration::from_millis(500) => {
            let _ = HURRIED.set(Instant::now());
            std::thread::sleep(HURRIED_END);
            std::process::exit(130);
        }
        None => {}
    })
}

/// Stops `running` by closing its standard input, which it reads to its end
/// (`slime_channel::launch`): it ends as at a termination signal, needing no place in flight, which
/// long requests may all hold. Killed if it did not end within [`STOP_TIMEOUT`], or
/// [`HURRIED_STOP`] after a second signal. An editor ends with the game that it plays.
pub(crate) fn stopped(mut running: Game) -> String {
    let Some(child) = &mut running.child else {
        let program = running.client.program().to_owned();
        drop(running);
        return format!("the server detached from {program}, which runs on");
    };
    drop(child.stdin.take());
    let asked = Instant::now();
    match wait(child, STOP_TIMEOUT) {
        Some(status) => format!("the game ended: {status}"),
        None => {
            killed(child);
            format!(
                "the game did not end within {:?}, and was killed\n{}",
                asked.elapsed(),
                running.log()
            )
        }
    }
}

/// Kills `child`, and waits for its end, so that it leaves no process behind.
pub(crate) fn killed(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Waits for `child` to end, at most `timeout`, or [`HURRIED_STOP`] once the server is hurried.
fn wait(child: &mut Child, timeout: Duration) -> Option<ExitStatus> {
    let until = Instant::now() + timeout;
    let hurried = || HURRIED.get().is_some_and(|at| at.elapsed() >= HURRIED_STOP);
    while Instant::now() < until && !hurried() {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As a call that attaches to a program waits for its person.
    #[test]
    fn a_thread_that_waits_for_minutes_does_not_hold_the_server_s_end() {
        let asked = Instant::now();
        let left = Duration::from_millis(50);
        let ended = run(async move {
            tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_secs(600)));
            (left, Ok(1))
        });
        assert_eq!(ended.expect("ended"), 1);
        assert!(asked.elapsed() < Duration::from_secs(300));
    }
}
