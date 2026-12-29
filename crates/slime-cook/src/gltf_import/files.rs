//! The files that a glTF file names beside it: their paths, and the bytes of its buffers.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use super::ImportError;

/// `path` with its `.` and `..` components resolved, without asking the file system.
pub(crate) fn lexical(path: &Path) -> PathBuf {
    let mut resolved = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !resolved.pop() {
                    resolved.push("..");
                }
            }
            other => resolved.push(other),
        }
    }
    resolved
}

/// `uri`, a relative URI, with its `%XX` escapes decoded, as glTF writes paths with spaces.
pub(super) fn decode_uri(uri: &str) -> String {
    let bytes = uri.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = bytes
            .get(index + 1..index + 3)
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        match (bytes[index], hex) {
            (b'%', Some(byte)) => {
                decoded.push(byte);
                index += 3;
            }
            (byte, _) => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// The refusal of `name`, a buffer or an image given as a data URI, which can hold megabytes of
/// text and is therefore not quoted.
pub(super) fn data_uri(name: &str) -> ImportError {
    ImportError(format!(
        "{name} is given as a data URI, which the importer does not decode"
    ))
}

/// The first `length` bytes of the buffer file `file`, which must be a file inside `sources`, and
/// none of those `read` already, to which it is added; or why it cannot be read.
pub(super) fn read_buffer(
    file: &Path,
    sources: &Path,
    length: usize,
    read: &mut HashSet<PathBuf>,
) -> Result<Vec<u8>, String> {
    let cannot = |error: io::Error| format!("cannot be read: {error}");
    let canonical = fs::canonicalize(file).map_err(cannot)?;
    if !canonical.starts_with(fs::canonicalize(sources).map_err(cannot)?) {
        return Err("is outside the directory of sources".to_owned());
    }
    if !fs::metadata(&canonical).map_err(cannot)?.is_file() {
        return Err("is not a file".to_owned());
    }
    let mut bytes = Vec::new();
    File::open(&canonical)
        .and_then(|opened| opened.take(length as u64).read_to_end(&mut bytes))
        .map_err(cannot)?;
    if !read.insert(canonical) {
        return Err("is that of another buffer too: write them as one".to_owned());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uris_are_decoded_and_paths_resolved() {
        assert_eq!(decode_uri("rock%20face.png"), "rock face.png");
        assert_eq!(decode_uri("100%"), "100%");
        assert_eq!(
            lexical(Path::new("a/b/../c/./d.png")),
            PathBuf::from("a/c/d.png")
        );
        assert_eq!(lexical(Path::new("../x.bin")), PathBuf::from("../x.bin"));
    }
}
