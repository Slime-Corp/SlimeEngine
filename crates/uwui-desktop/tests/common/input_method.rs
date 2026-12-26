//! The input method that a test drives, `scripts/compositor-input.py method`, through the socket
//! that `SLIME_INPUT_METHOD` names.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// The input method.
pub struct Method {
    socket: PathBuf,
}

impl Method {
    /// The compositor's input method; none where the environment names none.
    pub fn of_the_environment() -> Option<Self> {
        let socket = std::env::var_os("SLIME_INPUT_METHOD")?;
        Some(Self {
            socket: socket.into(),
        })
    }

    /// Whether it is Yuna's, which deletes nothing, marks no clause and tells no text, or KWin's,
    /// which marks none.
    pub fn is(&self, compositor: &str) -> bool {
        std::env::var("SLIME_SERIES").as_deref() == Ok(compositor)
    }

    fn ask(&self, command: &str) -> String {
        let mut stream = UnixStream::connect(&self.socket).expect("the input method's server");
        writeln!(stream, "{command}").expect("the command is sent");
        let mut answer = String::new();
        BufReader::new(stream)
            .read_line(&mut answer)
            .expect("the input method answers");
        answer.trim_end().to_owned()
    }

    /// Has it do `command`: `edit ...`, `leave` or `come`.
    pub fn does(&self, command: &str) {
        assert_eq!(self.ask(command), "done", "the input method's {command:?}");
    }

    /// Waits until what the compositor tells it holds each of `parts`, for 5 s at most.
    pub fn is_told(&self, parts: &[&str]) {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let told = self.ask("told");
            if parts.iter().all(|part| told.contains(part)) {
                return;
            }
            assert!(Instant::now() < deadline, "{parts:?} not in {told:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
