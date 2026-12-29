//! A file read within a bound.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

/// The bytes of the file `path`, `most` at most, whatever the system says its size is. A folder made
/// by someone else may hold a pipe or a device where a file is expected, whose reading never ends:
/// neither is opened.
///
/// # Errors
///
/// The file system's; [`io::ErrorKind::InvalidInput`] for what is not a file;
/// [`io::ErrorKind::FileTooLarge`] past `most`: nothing is read of a file whose size says so.
pub fn read(path: &Path, most: u64) -> io::Result<Vec<u8>> {
    let found = fs::metadata(path)?;
    if !found.is_file() {
        let why = "it is not a file, but a directory, a pipe or a device";
        return Err(io::Error::new(io::ErrorKind::InvalidInput, why));
    }
    let too_large = || {
        let why = format!("it holds more than {most} bytes, the most that is read of it");
        io::Error::new(io::ErrorKind::FileTooLarge, why)
    };
    if found.len() > most {
        return Err(too_large());
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(most.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > most {
        return Err(too_large());
    }
    Ok(bytes)
}

/// The text of the file `path`, as [`read()`] reads its bytes.
///
/// # Errors
///
/// As [`read()`], and [`io::ErrorKind::InvalidData`] for bytes that are not UTF-8.
pub fn read_text(path: &Path, most: u64) -> io::Result<String> {
    String::from_utf8(read(path, most)?)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.utf8_error()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_read_within_its_bound_and_nothing_else_is_opened() {
        let directory = crate::test_directory("read");
        let file = directory.join("file");
        fs::write(&file, "sept é").expect("written");
        assert_eq!(read_text(&file, 7).expect("as long as the bound"), "sept é");
        let kind = |error: io::Error| error.kind();
        let long = read(&file, 6).map_err(kind);
        assert_eq!(long, Err(io::ErrorKind::FileTooLarge));
        fs::write(&file, b"\xff").expect("written");
        assert_eq!(read(&file, 7).expect("bytes"), b"\xff");
        let text = read_text(&file, 7).map_err(kind);
        assert_eq!(text, Err(io::ErrorKind::InvalidData));
        let folder = read(&directory, 7).map_err(kind);
        assert_eq!(folder, Err(io::ErrorKind::InvalidInput));
        let missing = read(&directory.join("missing"), 7).map_err(kind);
        assert_eq!(missing, Err(io::ErrorKind::NotFound));
        fs::remove_dir_all(&directory).expect("removed");
    }

    /// Opened, a pipe that nobody writes to would hold the program for good.
    #[cfg(unix)]
    #[test]
    fn a_pipe_is_refused_without_waiting_for_who_writes_to_it() {
        let directory = crate::test_directory("pipe");
        let pipe = directory.join("yard.scene");
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.expect("mkfifo runs").success());
        let error = read(&pipe, 7).expect_err("a pipe");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        fs::remove_dir_all(&directory).expect("removed");
    }
}
