//! What the channel asks of Linux.

use std::io;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

/// The most bytes of a Unix socket's path on Linux: `sun_path`'s 108, its last a zero.
pub(super) const MOST_PATH: usize = 107;

/// The program's own effective user.
pub(super) fn own_user() -> u32 {
    rustix::process::geteuid().as_raw()
}

/// The user's folder that holds the channel's: their runtime folder, `$XDG_RUNTIME_DIR`.
pub(super) fn place() -> io::Result<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|runtime| runtime.is_absolute())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "XDG_RUNTIME_DIR names no folder: the channel's sockets are in the user's runtime \
                 folder alone",
            )
        })
}

/// The user and the process at the other end of `stream`, as the system gave them as it connected
/// (`SO_PEERCRED`).
pub(super) fn peer(stream: &UnixStream) -> io::Result<(u32, u32)> {
    let credentials = rustix::net::sockopt::socket_peercred(stream)?;
    Ok((
        credentials.uid.as_raw(),
        credentials.pid.as_raw_pid().cast_unsigned(),
    ))
}

/// The path of the executable that runs as the process `process`, as the system names it
/// (`/proc/<process>/exe`); none where the system does not, as for a process that ended.
pub(crate) fn executable(process: u32) -> Option<String> {
    let path = std::fs::read_link(format!("/proc/{process}/exe")).ok()?;
    Some(path.to_string_lossy().into_owned())
}

/// Bounds the time of each read of `stream`, or no longer.
pub(super) fn set_read_timeout(stream: &UnixStream, timeout: Option<Duration>) -> io::Result<()> {
    stream.set_read_timeout(timeout)
}
