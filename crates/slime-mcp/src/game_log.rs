//! The file that takes what a game started by the server logs.

use std::fs::File;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::TAIL;

/// The last bytes of the file at `path`, as text.
pub(crate) fn tail(path: &PathBuf) -> String {
    let Ok(mut file) = File::open(path) else {
        return String::new();
    };
    let length = file.metadata().map_or(0, |metadata| metadata.len());
    let _ = file.seek(SeekFrom::Start(length.saturating_sub(TAIL)));
    let mut bytes = Vec::new();
    let _ = file.read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The file that a game's log goes to, removed once the game is no longer the server's.
#[derive(Debug)]
pub(crate) struct Log(pub(crate) PathBuf);

impl Log {
    /// A file of its own in the system's temporary directory, which another account of the machine
    /// can neither have made before nor read.
    pub(crate) fn create() -> std::io::Result<(Self, File)> {
        let path = std::env::temp_dir().join(format!(
            "slime-mcp-{}-{}.log",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos())
        ));
        let mut options = File::options();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(&path)?;
        Ok((Self(path), file))
    }
}

impl Drop for Log {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
