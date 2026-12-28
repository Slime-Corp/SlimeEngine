//! The channel on Windows: a named pipe for each program, open to the user alone by an explicit
//! access list, refusing remote clients, claimed as its name's first instance; its peer's process
//! from the pipe, and the peer's user from that process's token.
//!
//! Every pipe is opened for overlapped I/O: a pipe opened otherwise does one operation at a time,
//! and a read that waits for the peer would hold back the write of another thread. Each operation
//! waits for its end or for the stream's shutdown, an event that every clone shares, so that a
//! shutdown ends the reads and writes of every clone at once, as a socket's does.

#![expect(unsafe_code, reason = "Win32's calls, through windows-sys")]

use std::io::{self, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_BROKEN_PIPE, ERROR_INSUFFICIENT_BUFFER, ERROR_IO_PENDING,
    ERROR_NO_DATA, ERROR_NO_MORE_FILES, ERROR_OPERATION_ABORTED, ERROR_PIPE_BUSY,
    ERROR_PIPE_CONNECTED, ERROR_PIPE_NOT_CONNECTED, GENERIC_READ, GENERIC_WRITE, GetLastError,
    HANDLE, INVALID_HANDLE_VALUE, LocalFree, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{
    GetLengthSid, GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY,
    TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FindClose, FindFirstFileW,
    FindNextFileW, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, SECURITY_IDENTIFICATION,
    SECURITY_SQOS_PRESENT, WIN32_FIND_DATAW, WriteFile,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientProcessId,
    GetNamedPipeServerProcessId, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, WaitNamedPipeW,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, INFINITE, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, SetEvent,
    WaitForMultipleObjects, WaitForSingleObject,
};

use super::{Listening, MOST_LISTENERS, Peer, read_stem, stem};

/// Where the system's pipes are named.
const PIPES: &str = r"\\.\pipe\";

/// What begins the name of each pipe of the channel, before its user.
const PREFIX: &str = "uwui-agents-";

/// The bytes that each end of a pipe holds for the other.
const BUFFER: u32 = 64 * 1024;

/// A user, by its security identifier's bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct User(Vec<u8>);

#[cfg(test)]
impl User {
    /// A user other than `self`.
    pub(crate) fn other(&self) -> Self {
        let mut other = self.0.clone();
        if let Some(last) = other.last_mut() {
            *last = last.wrapping_add(1);
        }
        Self(other)
    }
}

/// `text` as Windows' wide characters, ended by a zero.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The text of `wide`, wide characters ended by a zero or by its end.
fn narrow(wide: &[u16]) -> String {
    let end = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..end])
}

/// Takes `handle`, made by a call that gives null or `INVALID_HANDLE_VALUE` when it fails.
fn owned(handle: HANDLE) -> io::Result<OwnedHandle> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the handle was just made by the caller's call, and nothing else owns it.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// A new event that stays set until it is reset, unset.
fn event() -> io::Result<OwnedHandle> {
    // SAFETY: no attributes and no name; the call returns a new handle, or null.
    owned(unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) })
}

/// The user of the access token `token`, which allows a query.
fn token_user(token: &OwnedHandle) -> io::Result<User> {
    let mut size = 0;
    // SAFETY: no buffer, of size zero: the call writes only the size that it needs.
    unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            std::ptr::null_mut(),
            0,
            &raw mut size,
        )
    };
    // SAFETY: reads the calling thread's last error.
    if unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER {
        return Err(io::Error::last_os_error());
    }
    // Aligned for `TOKEN_USER`, whose first field is a pointer.
    let mut buffer = vec![0_u64; (size as usize).div_ceil(8)];
    // SAFETY: the buffer holds at least `size` bytes, aligned for `TOKEN_USER`.
    let read = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size,
            &raw mut size,
        )
    };
    if read == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call wrote a `TOKEN_USER` at the buffer's start, whose identifier points into
    // the same buffer, alive until the bytes are copied.
    let sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    // SAFETY: the identifier is a valid one, which the call wrote.
    let length = unsafe { GetLengthSid(sid) } as usize;
    // SAFETY: the identifier holds `length` bytes, in the buffer, alive here.
    Ok(User(unsafe {
        std::slice::from_raw_parts(sid.cast::<u8>(), length).to_vec()
    }))
}

/// The program's own user.
pub(crate) fn user() -> io::Result<User> {
    let mut token = std::ptr::null_mut();
    // SAFETY: the current process's pseudo-handle; the call writes a new token's handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    token_user(&owned(token)?)
}

/// The user of the process `process`: refused for a process that the caller may not query, as one
/// of another user's.
fn process_user(process: u32) -> io::Result<User> {
    // SAFETY: the call returns a new handle, or null.
    let opened = owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process) })?;
    let mut token = std::ptr::null_mut();
    // SAFETY: a live handle of the process, which allows a query; the call writes a new token's.
    if unsafe { OpenProcessToken(opened.as_raw_handle(), TOKEN_QUERY, &raw mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    token_user(&owned(token)?)
}

/// The path of the executable that runs as the process `process`, as the system names it; none
/// where the system does not, as for a process that ended.
pub(crate) fn executable(process: u32) -> Option<String> {
    // SAFETY: the call returns a new handle, or null.
    let opened =
        owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process) }).ok()?;
    let mut path = vec![0u16; 32_768];
    let mut length = path.len() as u32;
    // SAFETY: a live handle of the process, which allows a query; the call writes at most
    // `length` units of the path into `path`, and their count into `length`.
    let named = unsafe {
        QueryFullProcessImageNameW(
            opened.as_raw_handle(),
            PROCESS_NAME_WIN32,
            path.as_mut_ptr(),
            &raw mut length,
        )
    };
    (named != 0).then(|| String::from_utf16_lossy(&path[..length as usize]))
}

/// The text that names `user`, `S-1-5-21-…`.
fn user_text(user: &User) -> io::Result<String> {
    let mut text = std::ptr::null_mut();
    // SAFETY: the bytes are a valid identifier, which a token gave; the call writes a string that
    // it allocates, freed below.
    if unsafe { ConvertSidToStringSidW(user.0.as_ptr().cast_mut().cast(), &raw mut text) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut length = 0;
    // SAFETY: the string is ended by a zero, read up to it.
    while unsafe { *text.add(length) } != 0 {
        length += 1;
    }
    // SAFETY: `length` characters, read before the string is freed.
    let read = narrow(unsafe { std::slice::from_raw_parts(text, length) });
    // SAFETY: the string was allocated by the call above, and is freed once.
    unsafe { LocalFree(text.cast()) };
    Ok(read)
}

/// What begins the names of the pipes of the program's own user: `uwui-agents-S-1-5-21-…-`.
fn own_prefix() -> io::Result<String> {
    Ok(format!("{PREFIX}{}-", user_text(&user()?)?))
}

/// A pipe's end, and the event that shuts it down for every stream that shares it.
struct Pipe {
    handle: OwnedHandle,
    /// Set once the pipe is shut down: every operation ends then.
    shut: OwnedHandle,
    /// Whether it is the program's end, whose peer is a client.
    program: bool,
}

/// A connection, on a pipe's end.
pub(crate) struct Stream {
    pipe: Arc<Pipe>,
    /// This stream's own event, which its operations wait on.
    done: OwnedHandle,
    read_timeout: Option<Duration>,
}

impl Stream {
    fn new(handle: OwnedHandle, program: bool) -> io::Result<Self> {
        Ok(Self {
            pipe: Arc::new(Pipe {
                handle,
                shut: event()?,
                program,
            }),
            done: event()?,
            read_timeout: None,
        })
    }

    /// Connects to the program that listens at `address`, a pipe's name, waiting at most
    /// `within` while each of its instances is taken. The program may only identify the client,
    /// never act as it.
    pub(crate) fn connect(address: &str, within: Duration) -> io::Result<Self> {
        let name = wide(address);
        let until = Instant::now() + within;
        loop {
            // SAFETY: the name ends with a zero, and lives during the call; no attributes, no
            // template; the call returns a new handle, or `INVALID_HANDLE_VALUE`.
            let handle = unsafe {
                CreateFileW(
                    name.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                    std::ptr::null_mut(),
                )
            };
            if handle != INVALID_HANDLE_VALUE {
                return Self::new(owned(handle)?, false);
            }
            // SAFETY: reads the calling thread's last error.
            let error = unsafe { GetLastError() };
            let left = until.saturating_duration_since(Instant::now());
            if error != ERROR_PIPE_BUSY || left.is_zero() {
                return Err(io::Error::from_raw_os_error(error as i32));
            }
            // SAFETY: the name ends with a zero, and lives during the call.
            unsafe { WaitNamedPipeW(name.as_ptr(), milliseconds(Some(left)).max(1)) };
        }
    }

    pub(crate) fn try_clone(&self) -> io::Result<Self> {
        Ok(Self {
            pipe: Arc::clone(&self.pipe),
            done: event()?,
            read_timeout: self.read_timeout,
        })
    }

    /// Ends the reads and writes of every clone. The peer reads what was written, then the
    /// pipe's end, once every clone is dropped.
    pub(crate) fn shutdown(&self) {
        // SAFETY: a live event of the pipe's.
        unsafe { SetEvent(self.pipe.shut.as_raw_handle()) };
    }

    pub(crate) fn set_read_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> {
        self.read_timeout = timeout;
        Ok(())
    }

    /// The peer's process, as the pipe names it, and its user, as that process's token does.
    pub(crate) fn peer(&self) -> io::Result<Peer> {
        let mut process = 0;
        let handle = self.pipe.handle.as_raw_handle();
        // SAFETY: a live pipe's handle; the call writes the process's number.
        let named = unsafe {
            if self.pipe.program {
                GetNamedPipeClientProcessId(handle, &raw mut process)
            } else {
                GetNamedPipeServerProcessId(handle, &raw mut process)
            }
        };
        if named == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Peer {
            user: process_user(process)?,
            process,
        })
    }

    /// Runs the operation that `start` starts with the overlapped structure that it is given, and
    /// waits at most `timeout` for its end, or for the pipe's shutdown, which cancel it: the bytes
    /// that it moved.
    fn run(
        &self,
        timeout: Option<Duration>,
        start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> i32,
    ) -> io::Result<u32> {
        let handle = self.pipe.handle.as_raw_handle();
        let shut = self.pipe.shut.as_raw_handle();
        // SAFETY: a live event, not waited for.
        if unsafe { WaitForSingleObject(shut, 0) } == WAIT_OBJECT_0 {
            return Err(io::ErrorKind::NotConnected.into());
        }
        // SAFETY: an overlapped structure of zeros is one that starts no operation yet.
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        overlapped.hEvent = self.done.as_raw_handle();
        let mut timed_out = false;
        if start(handle, &raw mut overlapped) == 0 {
            // SAFETY: reads the calling thread's last error.
            let error = unsafe { GetLastError() };
            if error != ERROR_IO_PENDING {
                return Err(io::Error::from_raw_os_error(error as i32));
            }
            let events = [overlapped.hEvent, shut];
            // SAFETY: two live events, which this stream and its pipe hold during the wait.
            let waited =
                unsafe { WaitForMultipleObjects(2, events.as_ptr(), 0, milliseconds(timeout)) };
            if waited != WAIT_OBJECT_0 {
                timed_out = waited == WAIT_TIMEOUT;
                // SAFETY: cancels this operation alone, whose structure lives until its end below.
                unsafe { CancelIoEx(handle, &raw const overlapped) };
            }
        }
        let mut moved = 0;
        // SAFETY: waits for the operation's end, done or cancelled, so that the structure and the
        // caller's bytes outlive it.
        let ended =
            unsafe { GetOverlappedResult(handle, &raw const overlapped, &raw mut moved, 1) };
        if ended == 0 {
            // SAFETY: reads the calling thread's last error.
            let error = unsafe { GetLastError() };
            return Err(if error == ERROR_OPERATION_ABORTED {
                if timed_out {
                    io::ErrorKind::TimedOut.into()
                } else {
                    io::ErrorKind::NotConnected.into()
                }
            } else {
                io::Error::from_raw_os_error(error as i32)
            });
        }
        Ok(moved)
    }
}

/// `timeout` in milliseconds, as a wait of Win32 takes it: rounded up, none for ever.
fn milliseconds(timeout: Option<Duration>) -> u32 {
    timeout.map_or(INFINITE, |timeout| {
        u32::try_from(timeout.as_nanos().div_ceil(1_000_000))
            .unwrap_or(INFINITE)
            .min(INFINITE - 1)
    })
}

/// Whether `error` says that the peer closed the pipe: the end of what it sends.
fn closed(error: &io::Error) -> bool {
    [ERROR_BROKEN_PIPE, ERROR_PIPE_NOT_CONNECTED, ERROR_NO_DATA]
        .iter()
        .any(|&code| error.raw_os_error() == Some(code as i32))
}

impl Read for Stream {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
        let buffer = bytes.as_mut_ptr();
        // SAFETY: the bytes live, and are not otherwise used, until `run` returns, after the
        // operation's end.
        let read = self.run(self.read_timeout, |handle, overlapped| unsafe {
            ReadFile(handle, buffer, length, std::ptr::null_mut(), overlapped)
        });
        match read {
            Ok(read) => Ok(read as usize),
            Err(error) if closed(&error) => Ok(0),
            Err(error) => Err(error),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
        let buffer = bytes.as_ptr();
        // SAFETY: the bytes live until `run` returns, after the operation's end.
        let written = self.run(None, |handle, overlapped| unsafe {
            WriteFile(handle, buffer, length, std::ptr::null_mut(), overlapped)
        });
        match written {
            Ok(written) => Ok(written as usize),
            Err(error) if closed(&error) => Err(io::ErrorKind::BrokenPipe.into()),
            Err(error) => Err(error),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// An access list that opens a pipe to one user alone, every right to it, nothing to anyone else.
struct Descriptor(PSECURITY_DESCRIPTOR);

// SAFETY: the descriptor is read alone, by the calls that make pipes, and freed once on drop.
unsafe impl Send for Descriptor {}
// SAFETY: as above: nothing writes it once made.
unsafe impl Sync for Descriptor {}

impl Descriptor {
    fn for_user(user: &User) -> io::Result<Self> {
        let rules = wide(&format!("D:P(A;;GA;;;{})", user_text(user)?));
        let mut descriptor = std::ptr::null_mut();
        // SAFETY: the rules end with a zero and live during the call, which writes a descriptor
        // that it allocates, freed on drop.
        let made = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                rules.as_ptr(),
                SDDL_REVISION_1,
                &raw mut descriptor,
                std::ptr::null_mut(),
            )
        };
        if made == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(descriptor))
    }
}

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: allocated by the call that made it, freed once.
        unsafe { LocalFree(self.0) };
    }
}

/// Where a program listens: its pipe's name, its access list, and the instance that waits for the
/// next client.
pub(crate) struct Socket {
    name: Vec<u16>,
    descriptor: Descriptor,
    waiting: Mutex<Option<OwnedHandle>>,
    /// The event that the wait for a client waits on.
    connected: OwnedHandle,
}

/// What keeps a pipe's name: its instances, which go with their program.
pub(crate) struct Place;

impl Socket {
    /// Makes an instance of the pipe, the name's first or not.
    fn instance(&self, first: bool) -> io::Result<OwnedHandle> {
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.descriptor.0,
            bInheritHandle: 0,
        };
        let first = if first {
            FILE_FLAG_FIRST_PIPE_INSTANCE
        } else {
            0
        };
        // SAFETY: the name ends with a zero, the attributes and their descriptor live during the
        // call; it returns a new handle, or `INVALID_HANDLE_VALUE`.
        owned(unsafe {
            CreateNamedPipeW(
                self.name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | first,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                BUFFER,
                BUFFER,
                0,
                &raw const attributes,
            )
        })
    }

    /// Listens at a pipe named after the user, `program` and this process, open to the user alone:
    /// a name that a pipe holds already, another listener of this process's or anyone's, is
    /// passed for the next.
    pub(crate) fn bind(program: &str) -> io::Result<(Self, Place, String)> {
        let user = user()?;
        let prefix = format!("{PIPES}{PREFIX}{}-", user_text(&user)?);
        let mut descriptor = Descriptor::for_user(&user)?;
        let mut connected = event()?;
        for instance in 0..MOST_LISTENERS {
            let Some(stem) = stem(program, std::process::id(), instance, usize::MAX) else {
                break;
            };
            let address = format!("{prefix}{stem}");
            let socket = Self {
                name: wide(&address),
                descriptor,
                waiting: Mutex::new(None),
                connected,
            };
            match socket.instance(true) {
                Ok(first) => {
                    *crate::locked(&socket.waiting) = Some(first);
                    return Ok((socket, Place, address));
                }
                // A pipe of that name is there: its first instance is not this one.
                Err(error) if error.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32) => {
                    Self {
                        descriptor,
                        connected,
                        ..
                    } = socket;
                }
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AddrInUse,
            format!("this process listens at {MOST_LISTENERS} pipes already"),
        ))
    }

    /// The next connection: waits for a client on the instance made last, then makes the next.
    pub(crate) fn accept(&self) -> io::Result<Stream> {
        let mut waiting = crate::locked(&self.waiting);
        let instance = match waiting.take() {
            Some(instance) => instance,
            None => self.instance(false)?,
        };
        let handle = instance.as_raw_handle();
        loop {
            // SAFETY: an overlapped structure of zeros is one that starts no operation yet.
            let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
            overlapped.hEvent = self.connected.as_raw_handle();
            // SAFETY: a live instance, and a structure that lives until the operation's end below.
            let error = if unsafe { ConnectNamedPipe(handle, &raw mut overlapped) } == 0 {
                // SAFETY: reads the calling thread's last error.
                match unsafe { GetLastError() } {
                    ERROR_PIPE_CONNECTED => break,
                    ERROR_IO_PENDING => {
                        let mut moved = 0;
                        // SAFETY: waits for the operation's end, so that the structure outlives
                        // it.
                        let ended = unsafe {
                            GetOverlappedResult(handle, &raw const overlapped, &raw mut moved, 1)
                        };
                        if ended != 0 {
                            break;
                        }
                        // SAFETY: reads the calling thread's last error.
                        unsafe { GetLastError() }
                    }
                    error => error,
                }
            } else {
                break;
            };
            // A client that connected and closed before it was taken: the instance is made free
            // again and waits on, so that the pipe's name is never without an instance.
            if error != ERROR_NO_DATA {
                return Err(io::Error::from_raw_os_error(error as i32));
            }
            // SAFETY: a live instance, whose client closed.
            unsafe { DisconnectNamedPipe(handle) };
        }
        // The next client finds an instance while this one is served.
        *waiting = self.instance(false).ok();
        Stream::new(instance, true)
    }
}

/// The programs of the user's that listen, as their pipes' names say.
pub(crate) fn find() -> io::Result<Vec<Listening>> {
    let prefix = own_prefix()?;
    let pattern = wide(&format!("{PIPES}*"));
    // SAFETY: a structure of zeros, which the calls fill.
    let mut data: WIN32_FIND_DATAW = unsafe { std::mem::zeroed() };
    // SAFETY: the pattern ends with a zero; the call fills `data`, and returns a search's handle,
    // or `INVALID_HANDLE_VALUE`.
    let search = unsafe { FindFirstFileW(pattern.as_ptr(), &raw mut data) };
    if search == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let mut found = Vec::new();
    loop {
        let name = narrow(&data.cFileName);
        if let Some((program, process)) = name.strip_prefix(&prefix).and_then(read_stem) {
            found.push(Listening {
                address: format!("{PIPES}{name}"),
                program,
                process,
            });
        }
        // SAFETY: a live search's handle; the call fills `data`.
        if unsafe { FindNextFileW(search, &raw mut data) } == 0 {
            // SAFETY: reads the calling thread's last error.
            let error = unsafe { GetLastError() };
            // SAFETY: a live search's handle, closed once.
            unsafe { FindClose(search) };
            if error != ERROR_NO_MORE_FILES {
                return Err(io::Error::from_raw_os_error(error as i32));
            }
            break;
        }
    }
    found.sort_by_key(|listening| listening.process);
    Ok(found)
}
