//! The system's side of the channel: a program's socket or pipe, a connection's stream, and the
//! peer that the system names (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
//!
//! Each platform gives the same items:
//!
//! - `Stream`, a connection, which reads and writes, and whose clone reads while another writes:
//!   `connect`, `try_clone`, `shutdown`, which ends the reads and writes of every clone at once,
//!   `set_read_timeout` and `peer`.
//! - `Socket`, where a program listens: `bind` makes it and the `Place` that keeps its name while
//!   the program listens, `accept` gives the next connection.
//! - `user`, the program's own user, `executable`, the path of a process's executable, and
//!   `find`, the programs of the user's that listen.

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use unix::{Place, Socket, Stream, User, executable, find, user};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::{Place, Socket, Stream, User, executable, find, user};

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod unsupported;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub(crate) use unsupported::{Place, Socket, Stream, User, executable, find, user};

/// The other end of a connection, as the system names it: its user, and its process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Peer {
    pub(crate) user: User,
    pub(crate) process: u32,
}

/// A program that listens, as `find` reads it from its socket's or its pipe's name.
pub(crate) struct Listening {
    pub(crate) address: String,
    pub(crate) program: String,
    pub(crate) process: u32,
}

/// The most bytes of a program's name in its socket's or its pipe's name, fewer where a Unix
/// socket's path leaves less room after the user's folder: at most 107 bytes on Linux, 103 on
/// macOS.
const MOST_NAME: usize = 40;

/// How many listeners a process may open at once, each at a name of its own.
pub(crate) const MOST_LISTENERS: u32 = 64;

/// The name of the socket or the pipe of `program`, of the process `process`, of at most `room`
/// bytes: the program's name, each character but an ASCII letter, a digit, `.` or `_` written
/// `-`, cut to 40 bytes or to what `room` leaves, then `-` and the process's number:
/// `my-game-4242`; then, for the process's listener after its first, numbered `instance` from 1,
/// `.` and that number: `my-game-4242.1`. None when `room` leaves no byte for the name.
pub(crate) fn stem(program: &str, process: u32, instance: u32, room: usize) -> Option<String> {
    let tail = if instance == 0 {
        format!("-{process}")
    } else {
        format!("-{process}.{instance}")
    };
    let most = room.checked_sub(tail.len()).filter(|&most| most > 0)?;
    let mut name: String = program
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .take(MOST_NAME.min(most))
        .collect();
    if name.is_empty() {
        name.push_str(&"program"[..most.min(7)]);
    }
    Some(name + &tail)
}

/// The program's name and its process's number that `stem` wrote, if it reads so.
pub(crate) fn read_stem(stem: &str) -> Option<(String, u32)> {
    let (name, process) = stem.rsplit_once('-')?;
    let process = process
        .split_once('.')
        .map_or(process, |(process, _)| process);
    Some((name.to_owned(), process.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_the_program_s_written_plainly_then_its_process() {
        let any = usize::MAX;
        assert_eq!(stem("my game", 4242, 0, any).unwrap(), "my-game-4242");
        assert_eq!(stem("my game", 4242, 3, any).unwrap(), "my-game-4242.3");
        assert_eq!(
            stem("the tests' game/2", 7, 0, any).unwrap(),
            "the-tests--game-2-7"
        );
        assert_eq!(stem("", 1, 0, any).unwrap(), "program-1");
        assert_eq!(
            stem(&"é".repeat(60), 1, 0, any).unwrap().len(),
            MOST_NAME + 2
        );
        // Cut to the room that a socket's path leaves.
        assert_eq!(stem("my game", 4242, 0, 7).unwrap(), "my-4242");
        assert_eq!(stem("my game", 4242, 1, 8).unwrap(), "m-4242.1");
        assert_eq!(stem("", 4242, 0, 6).unwrap(), "p-4242");
        assert_eq!(stem("my game", 4242, 0, 5), None);
        assert_eq!(
            read_stem("my-game-4242"),
            Some(("my-game".to_owned(), 4242))
        );
        assert_eq!(read_stem("v1.2-4242.3"), Some(("v1.2".to_owned(), 4242)));
        assert_eq!(read_stem("game"), None);
        assert_eq!(read_stem("game-x"), None);
    }
}
