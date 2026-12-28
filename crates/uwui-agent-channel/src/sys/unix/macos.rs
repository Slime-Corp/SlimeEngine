//! What the channel asks of macOS, through `libc`: the standard library and rustix give none of it
//! but the program's own user (`docs/dependencies.md`).

use std::ffi::OsStr;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

/// The most bytes of a Unix socket's path on macOS: `sun_path`'s 104, its last a zero.
pub(super) const MOST_PATH: usize = 103;

/// The most bytes that a path given by the system takes: `PROC_PIDPATHINFO_MAXSIZE`, four times
/// `PATH_MAX`.
const PATH_BYTES: usize = 4 * libc::PATH_MAX as usize;

/// The program's own effective user.
pub(super) fn own_user() -> u32 {
    #[expect(unsafe_code, reason = "a call to macOS's API")]
    // SAFETY: the call takes nothing and never fails.
    unsafe {
        libc::geteuid()
    }
}

/// The user's folder that holds the channel's: the folder of caches that the system keeps for each
/// user under `/var/folders`, of mode 0700, asked of the system rather than of the environment, so
/// that a tool and a program started apart name the same one; an application in Apple's sandbox gets
/// one of its own. Not the folder of temporary files beside it, `$TMPDIR`: the system may remove from
/// there the files left unread for three days, as a program's lock is (`confstr(3)`).
pub(super) fn place() -> io::Result<PathBuf> {
    let mut bytes = [0_u8; PATH_BYTES];
    #[expect(unsafe_code, reason = "a call to macOS's API")]
    // SAFETY: the pointer is to `bytes`, live and writable for the length given, which the call
    // does not pass.
    let length = unsafe {
        libc::confstr(
            libc::_CS_DARWIN_USER_CACHE_DIR,
            bytes.as_mut_ptr().cast(),
            bytes.len(),
        )
    };
    // The length counts the zero that ends the path; above the buffer's, the path was cut.
    match length.checked_sub(1).and_then(|length| bytes.get(..length)) {
        Some(path) if path.starts_with(b"/") => Ok(PathBuf::from(OsStr::from_bytes(path))),
        _ => Err(io::Error::new(
            io::ErrorKind::NotFound,
            "macOS names no folder of the user's caches, where the channel's sockets are",
        )),
    }
}

/// The user and the process at the other end of `stream`: the user as the system gave it as it
/// connected (`getpeereid`), the process that last used that end, while it is open
/// (`LOCAL_PEERPID`): the one that connected, unless it handed its socket to another. An error once
/// that end closed.
pub(super) fn peer(stream: &UnixStream) -> io::Result<(u32, u32)> {
    let socket = stream.as_raw_fd();
    let (mut user, mut group): (libc::uid_t, libc::gid_t) = (0, 0);
    #[expect(unsafe_code, reason = "a call to macOS's API")]
    // SAFETY: `socket` is open while `stream` is borrowed; the pointers are to live, aligned
    // values that the call writes.
    let named = unsafe { libc::getpeereid(socket, &raw mut user, &raw mut group) };
    if named != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut process: libc::pid_t = 0;
    let mut length = libc::socklen_t::try_from(size_of_val(&process)).expect("four bytes");
    #[expect(unsafe_code, reason = "a call to macOS's API")]
    // SAFETY: as above; `length` tells the bytes of `process`, which the call does not pass.
    let named = unsafe {
        libc::getsockopt(
            socket,
            libc::SOL_LOCAL,
            libc::LOCAL_PEERPID,
            (&raw mut process).cast(),
            &raw mut length,
        )
    };
    if named != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((user, process.cast_unsigned()))
}

/// The path of the executable that runs as the process `process`, as the system names it
/// (`proc_pidpath`); none where the system does not, as for a process that ended.
pub(crate) fn executable(process: u32) -> Option<String> {
    let mut bytes = [0_u8; PATH_BYTES];
    let size = u32::try_from(bytes.len()).expect("a few thousand bytes");
    #[expect(unsafe_code, reason = "a call to macOS's API")]
    // SAFETY: the pointer is to `bytes`, live and writable for the length given, which the call
    // does not pass.
    let length =
        unsafe { libc::proc_pidpath(process.cast_signed(), bytes.as_mut_ptr().cast(), size) };
    let path = bytes.get(..usize::try_from(length).ok()?)?;
    if path.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(path).into_owned())
}

/// Bounds the time of each read of `stream`, or no longer. macOS refuses every option of a socket
/// whose peer closed (`EINVAL`), where Linux takes it: nothing is left to bound there, since a read
/// gives at once what the peer wrote before, then its end.
pub(super) fn set_read_timeout(stream: &UnixStream, timeout: Option<Duration>) -> io::Result<()> {
    match stream.set_read_timeout(timeout) {
        Err(error) if error.raw_os_error() == Some(libc::EINVAL) => Ok(()),
        set => set,
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;

    #[test]
    fn a_socket_whose_peer_closed_gives_what_it_wrote_then_its_end() {
        let (mut here, mut there) = UnixStream::pair().expect("a pair");
        there.write_all(b"refused").expect("written");
        drop(there);
        assert!(
            here.set_read_timeout(None).is_err(),
            "macOS refuses the option: otherwise this module needs no function of its own"
        );
        set_read_timeout(&here, Some(Duration::from_secs(5))).expect("nothing to bound");
        let mut read = String::new();
        here.read_to_string(&mut read).expect("read to its end");
        assert_eq!(read, "refused");
    }

    #[test]
    fn the_folder_is_the_user_s_own_of_caches() {
        use std::os::unix::fs::MetadataExt;

        let place = place().expect("a folder");
        assert!(
            place.starts_with("/var/folders") && place.ends_with("C"),
            "not the folder of temporary files, `T`: {}",
            place.display()
        );
        let metadata = std::fs::metadata(&place).expect("the folder");
        assert_eq!(
            (metadata.uid(), metadata.mode() & 0o777),
            (own_user(), 0o700)
        );
    }
}
