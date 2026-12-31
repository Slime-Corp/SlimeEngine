//! A file that does not read, moved aside rather than lost.

use std::io;
use std::path::{Path, PathBuf};

use crate::beside;
use crate::write::{parent, rename, sync_directory, write_new};

/// Moves `file` aside, to `<file>.<why>`, or `<file>.<why>.2`, `.3` and on, the first of these
/// names that nothing has, so that a file set aside later does not write over it, and returns where:
/// a game's save that it does not resume, an editor's journal that it does not recover. The program
/// that holds `file` ([`HeldFile`](crate::HeldFile)) is the one that takes the name. The new name is
/// forced to the disk where the system allows it; where it does not, the file is moved all the same,
/// which is no error, and a power cut may bring it back.
///
/// # Errors
///
/// As the file system's operations, `file` left where it was.
pub fn set_aside(file: &Path, why: &str) -> io::Result<PathBuf> {
    let aside = names(file, why)
        .find(|aside| std::fs::symlink_metadata(aside).is_err())
        .ok_or_else(taken)?;
    rename(file, &aside)?;
    // Moved: an error would say that it is not.
    let _ = sync_directory(parent(file));
    Ok(aside)
}

/// Writes `bytes`, what `file` holds, beside it under the names that [`set_aside`] gives, and returns
/// where: for a file that is about to be written over by what could be read of it, an editor's
/// journal that a crash cut. `file` stays where it is, so that a crash meanwhile loses neither.
///
/// # Errors
///
/// As [`write_new`].
pub fn copy_aside(file: &Path, why: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    for aside in names(file, why) {
        match write_new(&aside, bytes) {
            Err(error) if error.io_error().kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) if !error.is_written() => return Err(error.into()),
            _ => return Ok(aside),
        }
    }
    Err(taken())
}

/// The names under which `file` is set aside because of `why`, the first first.
fn names(file: &Path, why: &str) -> impl Iterator<Item = PathBuf> {
    (1..=u32::MAX).map(move |count| match count {
        1 => beside(file, why),
        _ => beside(file, &format!("{why}.{count}")),
    })
}

fn taken() -> io::Error {
    io::Error::other("every name to set it aside under is taken")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_set_aside_keep_names_of_their_own() {
        let directory = crate::test_directory("aside");
        let file = directory.join("save.toml");
        let mut names = Vec::new();
        for (text, why) in [
            ("first", "unreadable"),
            ("second", "unreadable"),
            ("third", "other-layout"),
            ("fourth", "unreadable"),
        ] {
            std::fs::write(&file, text).expect("written");
            let aside = set_aside(&file, why).expect("set aside");
            assert!(!file.exists());
            assert_eq!(std::fs::read_to_string(&aside).expect("kept"), text);
            names.push(
                aside
                    .file_name()
                    .expect("a name")
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        assert_eq!(
            names,
            [
                "save.toml.unreadable",
                "save.toml.unreadable.2",
                "save.toml.other-layout",
                "save.toml.unreadable.3"
            ]
        );
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    #[test]
    fn a_file_copied_aside_stays_and_its_copies_keep_names_of_their_own() {
        let directory = crate::test_directory("copied-aside");
        let file = directory.join("journal");
        for (text, name) in [("first", "journal.cut"), ("second", "journal.cut.2")] {
            std::fs::write(&file, text).expect("written");
            let aside = copy_aside(&file, "cut", text.as_bytes()).expect("copied aside");
            assert_eq!(aside, directory.join(name));
            assert_eq!(std::fs::read_to_string(&file).expect("there"), text);
        }
        let first = std::fs::read_to_string(directory.join("journal.cut"));
        assert_eq!(first.expect("kept"), "first");
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    #[cfg(unix)]
    #[test]
    fn a_file_moved_out_of_a_directory_that_cannot_be_synced_is_set_aside() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;
        let directory = crate::test_directory("aside-unsynced");
        let file = directory.join("save.toml");
        std::fs::write(&file, "text").expect("written");
        // Its user may move files there, but not read it, so not open it to sync.
        set_permissions(&directory, Permissions::from_mode(0o300)).expect("its mode");
        let aside = set_aside(&file, "unreadable");
        set_permissions(&directory, Permissions::from_mode(0o700)).expect("its mode");
        let aside = std::fs::read_to_string(aside.expect("set aside")).expect("kept");
        assert_eq!((aside.as_str(), file.exists()), ("text", false));
        std::fs::remove_dir_all(&directory).expect("removed");
    }
}
