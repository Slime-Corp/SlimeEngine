//! The channel where it is not written: no program listens, and no tool connects.

use std::io::{self, Read, Write};
use std::time::Duration;

use super::{Listening, Peer};

fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "the channel for agents runs on Linux, macOS and Windows alone",
    )
}

/// A user: none here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct User;

#[cfg(test)]
impl User {
    pub(crate) fn other(&self) -> Self {
        Self
    }
}

pub(crate) fn executable(_process: u32) -> Option<String> {
    None
}

pub(crate) fn user() -> io::Result<User> {
    Err(unsupported())
}

/// A connection: none is ever made here.
pub(crate) struct Stream;

impl Stream {
    pub(crate) fn connect(_address: &str, _within: Duration) -> io::Result<Self> {
        Err(unsupported())
    }

    pub(crate) fn try_clone(&self) -> io::Result<Self> {
        Err(unsupported())
    }

    pub(crate) fn shutdown(&self) {}

    pub(crate) fn set_read_timeout(&mut self, _timeout: Option<Duration>) -> io::Result<()> {
        Err(unsupported())
    }

    pub(crate) fn peer(&self) -> io::Result<Peer> {
        Err(unsupported())
    }
}

impl Read for Stream {
    fn read(&mut self, _bytes: &mut [u8]) -> io::Result<usize> {
        Err(unsupported())
    }
}

impl Write for Stream {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(unsupported())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(unsupported())
    }
}

/// Where a program listens: nowhere here.
pub(crate) struct Socket;

/// What keeps a socket's name: nothing here.
pub(crate) struct Place;

impl Socket {
    pub(crate) fn bind(_program: &str) -> io::Result<(Self, Place, String)> {
        Err(unsupported())
    }

    pub(crate) fn accept(&self) -> io::Result<Stream> {
        Err(unsupported())
    }
}

pub(crate) fn find() -> io::Result<Vec<Listening>> {
    Err(unsupported())
}
