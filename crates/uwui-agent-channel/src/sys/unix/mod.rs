//! The channel on Linux and macOS: a Unix socket for each program, in a folder of the user's own,
//! told left behind by a lock that the system lets go as its program ends.
//!
//! What differs between the two is in `platform`, `linux` or `macos`, which gives the same items:
//! `MOST_PATH`, a socket's longest path; `place`, the folder of the user's that holds the
//! channel's; `own_user`; `peer`, whom the system names at the other end of a socket;
//! `executable`; and `set_read_timeout`.

use std::fs::{self, DirBuilder, File, OpenOptions, Permissions, TryLockError};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Listening, MOST_LISTENERS, Peer, read_stem, stem};

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod platform;

use platform::MOST_PATH;
pub(crate) use platform::executable;

/// The folder of the channel's sockets, in the user's folder that `platform::place` gives.
const FOLDER: &str = "uwui-agents";

/// A user, by the number that the system gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct User(u32);

#[cfg(test)]
impl User {
    /// A user other than `self`.
    pub(crate) fn other(&self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

/// The program's own user: its effective user, which owns the files that it makes and which the
/// system gives as a socket's peer.
#[expect(clippy::unnecessary_wraps, reason = "Windows' may fail")]
pub(crate) fn user() -> io::Result<User> {
    Ok(User(platform::own_user()))
}

/// The folder of the channel's sockets, `uwui-agents` in the user's folder, made if it is not, and
/// checked to be a folder of the user's alone, mode 0700: one that is not is never used, so that
/// no other user can place a socket where a tool looks, nor reach one placed there.
fn folder() -> io::Result<PathBuf> {
    folder_in(&platform::place()?)
}

/// The folder of the channel's sockets in the user's folder `place`, as [`folder`] says.
fn folder_in(place: &Path) -> io::Result<PathBuf> {
    let folder = place.join(FOLDER);
    match DirBuilder::new().mode(0o700).create(&folder) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let metadata = fs::symlink_metadata(&folder)?;
    if !metadata.is_dir() || metadata.uid() != user()?.0 || metadata.mode() & 0o077 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "{} is not a folder of the user's alone, of mode 0700: the channel does not use it",
                folder.display()
            ),
        ));
    }
    Ok(folder)
}

/// The text of `path`, which an address is.
fn text(path: &Path) -> io::Result<String> {
    path.to_str().map(str::to_owned).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not UTF-8", path.display()),
        )
    })
}

/// A connection, on a Unix socket.
pub(crate) struct Stream(UnixStream);

impl Stream {
    /// Connects to the program that listens at `address`, a socket's path.
    pub(crate) fn connect(address: &str, _within: Duration) -> io::Result<Self> {
        UnixStream::connect(address).map(Self)
    }

    pub(crate) fn try_clone(&self) -> io::Result<Self> {
        self.0.try_clone().map(Self)
    }

    /// Ends the reads and writes of every clone, the peer's reads too, once what was written is.
    pub(crate) fn shutdown(&self) {
        let _ = self.0.shutdown(std::net::Shutdown::Both);
    }

    pub(crate) fn set_read_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> {
        platform::set_read_timeout(&self.0, timeout)
    }

    /// The peer's user and process, as the system names them.
    pub(crate) fn peer(&self) -> io::Result<Peer> {
        let (user, process) = platform::peer(&self.0)?;
        Ok(Peer {
            user: User(user),
            process,
        })
    }
}

impl Read for Stream {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.0.read(bytes)
    }
}

impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

/// Where a program listens.
pub(crate) struct Socket(UnixListener);

/// What keeps a socket's name while its program listens: the socket's file and its lock, held.
/// Dropped, it removes both; a program that ends without dropping it leaves both, and the system
/// lets the lock go, which tells a tool that finds them that they are left behind.
pub(crate) struct Place {
    socket: PathBuf,
    lock_path: PathBuf,
    /// The lock, held while the program listens.
    _lock: Option<File>,
}

#[cfg(test)]
impl Place {
    /// Lets the lock go and keeps the files, as a program that ends without dropping its place.
    pub(crate) fn abandon(mut self) {
        if let Some(lock) = self._lock.take() {
            lock.unlock().expect("let go");
        }
        std::mem::forget(self);
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        // The socket first: a socket whose lock is gone is never removed by a tool, which could
        // otherwise take a starting program's for one left behind.
        let _ = fs::remove_file(&self.socket);
        let _ = fs::remove_file(&self.lock_path);
    }
}

impl Socket {
    /// Listens at a socket named after `program` and this process, of mode 0600, in the folder of
    /// the user's own: the socket, what keeps its name, and its address. Its lock is taken first:
    /// a name whose lock another listener of this process holds is passed for the next. A socket
    /// of the same name, left behind by an earlier process of the same number, is removed.
    pub(crate) fn bind(program: &str) -> io::Result<(Self, Place, String)> {
        Self::bind_in(&folder()?, program)
    }

    /// Listens as [`Socket::bind`] does, in `folder`, the folder of the channel's sockets.
    fn bind_in(folder: &Path, program: &str) -> io::Result<(Self, Place, String)> {
        // The socket's path, `<folder>/<stem>.sock`, within the most that a socket takes.
        let room = MOST_PATH.saturating_sub(folder.as_os_str().len() + "/.sock".len());
        let (stem, lock) = (0..MOST_LISTENERS)
            .find_map(|instance| {
                let Some(stem) = stem(program, std::process::id(), instance, room) else {
                    return Some(Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "{} is too long for a socket's path, of at most {MOST_PATH} bytes",
                            folder.display()
                        ),
                    )));
                };
                take_lock(&folder.join(format!("{stem}.lock")))
                    .transpose()
                    .map(|taken| taken.map(|lock| (stem, lock)))
            })
            .unwrap_or_else(|| {
                Err(io::Error::new(
                    io::ErrorKind::AddrInUse,
                    format!("this process listens at {MOST_LISTENERS} sockets already"),
                ))
            })?;
        let socket = folder.join(format!("{stem}.sock"));
        let lock_path = folder.join(format!("{stem}.lock"));
        let place = Place {
            socket: socket.clone(),
            lock_path,
            _lock: Some(lock),
        };
        let address = text(&socket)?;
        match fs::remove_file(&socket) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let listener = UnixListener::bind(&socket)?;
        fs::set_permissions(&socket, Permissions::from_mode(0o600))?;
        Ok((Self(listener), place, address))
    }

    /// The next connection.
    pub(crate) fn accept(&self) -> io::Result<Stream> {
        self.0.accept().map(|(stream, _)| Stream(stream))
    }
}

/// How many times a listener opens its lock again after the path came to name another file than
/// the one it locked, before it passes to the next name.
const LOCK_ATTEMPTS: usize = 4;

/// Takes the lock at `path`, made if it is not: the lock, held; none while another holds it. A lock
/// taken counts only while `path` still names the file locked: a program that ended, or a tool's
/// `find`, may have removed it meanwhile, and a lock on a file that no path names would tell
/// nothing to the next program or tool. It is opened again then.
fn take_lock(path: &Path) -> io::Result<Option<File>> {
    for _ in 0..LOCK_ATTEMPTS {
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(path)?;
        match lock.try_lock() {
            Ok(()) if names(path, &lock) => return Ok(Some(lock)),
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
    Ok(None)
}

/// Whether `path` names the file that `file` opened.
fn names(path: &Path, file: &File) -> bool {
    match (fs::metadata(path), file.metadata()) {
        (Ok(named), Ok(opened)) => named.dev() == opened.dev() && named.ino() == opened.ino(),
        _ => false,
    }
}

/// The programs that listen in the folder of the user's own. A socket whose lock no program holds
/// was left behind: it is removed, with its lock, and so is a lock that no program holds and whose
/// socket is gone, as one whose program ended as it started. A socket without its lock is passed
/// over, as a program that starts or ends. A lock is removed only while its path names the file
/// locked, so that a lock that a starting program made meanwhile is never taken for one left
/// behind; such a program checks its own lock the same way.
pub(crate) fn find() -> io::Result<Vec<Listening>> {
    let folder = folder()?;
    let mut found = Vec::new();
    for entry in fs::read_dir(&folder)? {
        let name = entry?.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let (stem, socket_named) = match (name.strip_suffix(".sock"), name.strip_suffix(".lock")) {
            (Some(stem), _) => (stem, true),
            (None, Some(stem)) => (stem, false),
            (None, None) => continue,
        };
        let Some((program, process)) = read_stem(stem) else {
            continue;
        };
        let socket = folder.join(format!("{stem}.sock"));
        let lock_path = folder.join(format!("{stem}.lock"));
        // A lock beside its socket is read with the socket.
        if !socket_named && socket.exists() {
            continue;
        }
        let Ok(lock) = File::open(&lock_path) else {
            continue;
        };
        match lock.try_lock() {
            Err(TryLockError::WouldBlock) if socket_named => found.push(Listening {
                address: text(&socket)?,
                program,
                process,
            }),
            Ok(()) if names(&lock_path, &lock) => {
                let _ = fs::remove_file(&socket);
                let _ = fs::remove_file(&lock_path);
            }
            _ => {}
        }
    }
    found.sort_by_key(|listening| listening.process);
    Ok(found)
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};
    use std::time::Instant;

    use super::*;

    #[test]
    fn a_socket_is_the_user_s_alone_and_one_left_behind_is_removed() {
        let (socket, place, address) = Socket::bind("left behind's test").expect("bound");
        let found = find().expect("found");
        assert!(found.iter().any(|listening| listening.address == address
            && listening.program == "left-behind-s-test"
            && listening.process == std::process::id()));
        let mode = fs::metadata(&address).expect("the socket").mode();
        assert_eq!(mode & 0o777, 0o600, "{mode:o}");
        let folder = Path::new(&address).parent().expect("a folder");
        let mode = fs::metadata(folder).expect("the folder").mode();
        assert_eq!(mode & 0o777, 0o700, "{mode:o}");
        let lock_path = PathBuf::from(address.replace(".sock", ".lock"));
        place.abandon();
        drop(socket);
        assert!(
            Path::new(&address).exists() && lock_path.exists(),
            "left behind"
        );
        let found = find().expect("found");
        assert!(found.iter().all(|listening| listening.address != address));
        assert!(
            !Path::new(&address).exists() && !lock_path.exists(),
            "removed"
        );
    }

    #[test]
    fn a_dropped_place_removes_its_socket_and_its_lock() {
        let (socket, place, address) = Socket::bind("dropped's test").expect("bound");
        drop(place);
        drop(socket);
        assert!(!Path::new(&address).exists());
        assert!(!Path::new(&address.replace(".sock", ".lock")).exists());
    }

    /// Names to [`a_peer_in_a_process_of_its_own`] the socket that it connects to.
    const CONNECT_TO: &str = "UWUI_CHANNEL_TEST_CONNECT_TO";

    /// The other end of [`the_peer_is_the_process_that_connected`], which runs this test in a process
    /// apart; by itself, it does nothing.
    #[test]
    fn a_peer_in_a_process_of_its_own() {
        let Some(address) = std::env::var_os(CONNECT_TO) else {
            return;
        };
        let mut stream = UnixStream::connect(address).expect("connected");
        let _ = stream.read(&mut [0]);
    }

    #[test]
    fn the_peer_is_the_process_that_connected() {
        let runtime = Runtime::new("peer");
        let address = runtime.0.join("peer.sock");
        let listener = UnixListener::bind(&address).expect("bound");
        listener.set_nonblocking(true).expect("not blocking");
        let mut other = Command::new(std::env::current_exe().expect("the tests' executable"))
            .args([
                "--exact",
                "sys::unix::tests::a_peer_in_a_process_of_its_own",
            ])
            .env(CONNECT_TO, &address)
            .stdout(Stdio::null())
            .spawn()
            .expect("started");
        let deadline = Instant::now() + Duration::from_secs(30);
        let stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "nobody connected");
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("{error}"),
            }
        };
        let peer = platform::peer(&stream).expect("named");
        drop(stream);
        assert!(other.wait().expect("ended").success());
        assert_eq!(peer, (platform::own_user(), other.id()));
    }

    #[test]
    fn an_executable_is_its_process_s_and_none_once_it_ended() {
        let mut other = Command::new("sleep").arg("60").spawn().expect("started");
        let named = executable(other.id());
        other.kill().expect("killed");
        other.wait().expect("ended");
        let own = executable(std::process::id()).expect("this process's");
        assert!(named.is_some_and(|named| named != own));
        assert_eq!(executable(other.id()), None);
    }

    /// A runtime folder of the test's own, removed as it is dropped; under `/tmp`, whose path is
    /// short, since macOS's `$TMPDIR` leaves a socket's path little room.
    struct Runtime(PathBuf);

    impl Runtime {
        fn new(name: &str) -> Self {
            let path = PathBuf::from(format!(
                "/tmp/uwui-agent-channel-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            DirBuilder::new()
                .mode(0o700)
                .create(&path)
                .expect("a runtime folder");
            Self(path)
        }
    }

    impl Drop for Runtime {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_folder_that_is_not_the_user_s_alone_is_refused() {
        let runtime = Runtime::new("folder");
        let folder = folder_in(&runtime.0).expect("made");
        assert_eq!(fs::metadata(&folder).expect("made").mode() & 0o777, 0o700);
        fs::set_permissions(&folder, Permissions::from_mode(0o750)).expect("its mode");
        let refused = folder_in(&runtime.0).expect_err("open to its group");
        assert_eq!(refused.kind(), io::ErrorKind::PermissionDenied);
        fs::remove_dir(&folder).expect("removed");
        let elsewhere = Runtime::new("elsewhere");
        std::os::unix::fs::symlink(&elsewhere.0, &folder).expect("a link");
        let refused = folder_in(&runtime.0).expect_err("a link");
        assert_eq!(refused.kind(), io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn a_lock_counts_only_while_its_path_names_it() {
        let runtime = Runtime::new("lock");
        let path = runtime.0.join("program-1.lock");
        let first = take_lock(&path).expect("taken").expect("free");
        assert!(take_lock(&path).expect("tried").is_none(), "held");
        // As a program that ended and removed its lock while another opened it.
        let opened = File::open(&path).expect("opened");
        fs::remove_file(&path).expect("removed");
        first.unlock().expect("let go");
        drop(first);
        assert!(opened.try_lock().is_ok(), "the file no path names is free");
        assert!(!names(&path, &opened));
        let second = take_lock(&path).expect("taken").expect("free");
        assert!(
            names(&path, &second),
            "a lock taken is on the file that its path names"
        );
    }

    #[test]
    fn a_name_is_cut_to_the_room_that_a_long_runtime_folder_leaves() {
        let runtime = Runtime::new("long");
        // A dozen bytes left for a name, once the channel's folder is in it.
        let long = runtime
            .0
            .join("a".repeat(MOST_PATH - 29 - runtime.0.as_os_str().len() - 1));
        DirBuilder::new()
            .mode(0o700)
            .create(&long)
            .expect("a runtime folder");
        let folder = folder_in(&long).expect("made");
        let (socket, place, address) =
            Socket::bind_in(&folder, "a program whose name is long").expect("bound, its name cut");
        assert!(address.len() <= MOST_PATH, "{address}");
        let process = std::process::id().to_string();
        let name = Path::new(&address)
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        assert!(
            name.starts_with('a') && name.ends_with(&format!("-{process}.sock")),
            "{name}"
        );
        drop((socket, place));
        // A folder that leaves no room for a name refuses, saying why.
        let deeper = long.join("b".repeat(20));
        DirBuilder::new()
            .mode(0o700)
            .create(&deeper)
            .expect("a runtime folder");
        let folder = folder_in(&deeper).expect("made");
        let refused = Socket::bind_in(&folder, "game").err().expect("no room");
        assert_eq!(refused.kind(), io::ErrorKind::InvalidInput, "{refused}");
    }
}
