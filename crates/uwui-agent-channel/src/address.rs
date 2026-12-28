//! Where a program listens, and the programs that a tool finds.

use std::fmt;
use std::str::FromStr;

use crate::error::ChannelError;
use crate::sys;

/// Where a program listens: on Linux and macOS, its Unix socket's path, as
/// `/run/user/1000/uwui-agents/my-game-4242.sock`; on Windows, its named pipe's name,
/// `\\.\pipe\uwui-agents-S-1-5-21-…-my-game-4242`. Each is named after the program and its
/// process, in a place of the user's own (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
/// Its `Display` form is the text that a program announces and that [`FromStr`] reads.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Address(String);

impl Address {
    /// The address's text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn new(text: String) -> Self {
        Self(text)
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Address {
    type Err = ChannelError;

    /// The address that `text` writes: an absolute path on Unix, a pipe's name, `\\.\pipe\…`, on
    /// Windows, its name of ASCII letters, digits, `-`, `.` and `_`, on one line.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let well_formed = !text.contains(['\n', '\r', '\0'])
            && if cfg!(windows) {
                // A pipe's name as the channel makes it, which no character leads out of the
                // pipes' namespace: letters, digits, `-`, `.` and `_`.
                text.strip_prefix(r"\\.\pipe\").is_some_and(|name| {
                    !name.is_empty()
                        && name != "."
                        && name != ".."
                        && name
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || b"-._".contains(&byte))
                })
            } else {
                text.starts_with('/')
            };
        if well_formed {
            Ok(Self(text.to_owned()))
        } else {
            Err(ChannelError::MalformedAddress(text.to_owned()))
        }
    }
}

/// A program of the user's that listens, as [`find`] found it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Where it listens.
    pub address: Address,
    /// Its name, as its socket's or pipe's name writes it: each character but an ASCII letter, a
    /// digit, `.` or `_` written `-`, cut to 40 bytes. Its welcome gives its whole name.
    pub program: String,
    /// Its process's number.
    pub process: u32,
}

/// The programs of the user's that listen, by their process's number. On Linux and macOS, it reads
/// the folder `uwui-agents`, in `$XDG_RUNTIME_DIR` on Linux and in the system's folder of the user's
/// caches on macOS, which it refuses unless it is the user's alone, of mode 0700, and removes each
/// socket that a program left behind as it ended, told by its lock, which the system let go; on
/// Windows, the pipes whose names begin with `uwui-agents-` and the user's identifier. A program
/// that starts or ends meanwhile may be found or not. A program found is not proven yet:
/// [`Client::connect`](crate::Client::connect) checks that it runs as the user.
///
/// # Errors
///
/// [`ChannelError::Io`] when the folder cannot be read or is not the user's alone, as on Linux
/// without `XDG_RUNTIME_DIR`, `NotFound`, and on a system where the channel is not written,
/// `Unsupported`.
pub fn find() -> Result<Vec<Found>, ChannelError> {
    Ok(sys::find()?
        .into_iter()
        .map(|listening| Found {
            address: Address(listening.address),
            program: listening.program,
            process: listening.process,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_from_its_text_on_one_line() {
        let text = if cfg!(windows) {
            r"\\.\pipe\uwui-agents-S-1-5-21-1-game-42"
        } else {
            "/run/user/1000/uwui-agents/game-42.sock"
        };
        let address: Address = text.parse().expect("an address");
        assert_eq!(address.to_string(), text);
        for wrong in [
            "",
            "game",
            "127.0.0.1:41234",
            &format!("{text}\n"),
            r"\\.\pipe\..\x",
            r"\\.\pipe\a/b",
        ] {
            assert!(wrong.parse::<Address>().is_err(), "{wrong:?}");
        }
    }
}
