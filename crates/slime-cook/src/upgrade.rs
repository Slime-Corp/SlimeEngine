//! Scene files of an earlier layout, converted where they are
//! (`docs/adr/0362-levels-of-several-files.md`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use slime_world::{SceneError, upgrade_scene};

use crate::cook::CookError;
use crate::scan::scene_files;

/// What follows the name of a scene file in that of the copy kept of it: `yard.scene.layout-1`,
/// which no importer reads.
const KEPT: &str = "layout-1";

/// The most bytes read of a scene file, as every reader of scenes reads.
const MOST: u64 = slime_serialize::MAX_SIZE as u64;

/// A scene file that [`upgrade`] converted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upgraded {
    /// The file.
    pub path: PathBuf,
    /// Where what it held before is kept, whole.
    pub kept: PathBuf,
}

/// Converts each scene file of layout 1 of the directory `root`, and of every directory inside it,
/// to the layout now ([`slime_world::upgrade_scene`]): its comments kept, but those inside a value
/// written on several lines or after its end, or in an array of tables; those of the list of removed
/// entities go before the file's first entity. What it held before is kept beside it,
/// `yard.scene.layout-1`, or `yard.scene.layout-1.2`, a name that nothing has. The files converted
/// are returned, in the order of their paths; those of the layout now are left alone, so a second
/// run writes nothing, and so are those that a cooker wrote, in the binary encoding. Files keep
/// their IDs, so nothing that names them changes.
///
/// Every file is converted in memory before one is written, so that one that cannot be leaves all as
/// they were. Each is written whole or not at all, its copy first: a run cut in its middle leaves
/// each file as it was or converted, and the next run goes on.
///
/// # Errors
///
/// [`CookError::Refused`] for a scene file that cannot be converted, nothing written;
/// [`CookError::Scan`] or [`CookError::Io`] when a directory or a file cannot be read, or one
/// written, as one that another program changed since it was read: those written before stay so.
pub fn upgrade(root: &Path) -> Result<Vec<Upgraded>, CookError> {
    let files = scene_files(root)?;
    let mut converted = Vec::new();
    for path in files {
        let io = |source| CookError::Io {
            path: path.clone(),
            source,
        };
        let refused = |reason| CookError::Refused {
            path: path.clone(),
            reason,
        };
        let before = slime_files::read(&path, MOST).map_err(io)?;
        if slime_serialize::is_binary(&before) {
            // Cooked: its source is converted, and cooked again.
            continue;
        }
        let text = std::str::from_utf8(&before).map_err(|error| refused(error.to_string()))?;
        // The error names the file: the scene's name would say it twice.
        let after = upgrade_scene("", text).map_err(|error| {
            refused(match error {
                SceneError::File { error, .. } => error.to_string(),
                error => error.to_string(),
            })
        })?;
        if let Some(after) = after {
            converted.push((path, before, after));
        }
    }
    let mut upgraded = Vec::with_capacity(converted.len());
    for (path, before, after) in converted {
        let kept = keep(&path, &before)?;
        upgraded.push(replace(path, kept, &before, after.as_bytes())?);
    }
    Ok(upgraded)
}

/// Keeps `bytes`, what the file `path` holds, beside it, and returns where: under the first name
/// that nothing has, or where a run cut before its end kept the same bytes.
fn keep(path: &Path, bytes: &[u8]) -> Result<PathBuf, CookError> {
    let named = |count: u32| {
        let mut name = path.as_os_str().to_owned();
        name.push(format!(".{KEPT}"));
        if count > 1 {
            name.push(format!(".{count}"));
        }
        PathBuf::from(name)
    };
    for kept in (1..).map(named) {
        if fs::symlink_metadata(&kept).is_err() {
            write(&kept, bytes)?;
            return Ok(kept);
        }
        if slime_files::read(&kept, MOST).is_ok_and(|held| held == bytes) {
            return Ok(kept);
        }
    }
    unreachable!("a directory holds fewer files than there are numbers")
}

/// Writes `after` to `path`, whole or not at all, in place of `before` alone: another text is one that
/// an editor saved since, which stays. It takes where `before` is `kept`, so that a program stopped
/// at any moment leaves it whole.
fn replace(
    path: PathBuf,
    kept: PathBuf,
    before: &[u8],
    after: &[u8],
) -> Result<Upgraded, CookError> {
    let still = || {
        if slime_files::read(&path, MOST)? == before {
            return Ok(());
        }
        Err(io::Error::other(
            "another program changed it meanwhile: it is left as it is; upgrade the directory again",
        ))
    };
    written(&path, slime_files::write_if(&path, after, still))?;
    Ok(Upgraded { path, kept })
}

/// Writes `bytes` to `path`, whole or not at all.
fn write(path: &Path, bytes: &[u8]) -> Result<(), CookError> {
    written(path, slime_files::write(path, bytes))
}

fn written(path: &Path, written: Result<(), slime_files::WriteError>) -> Result<(), CookError> {
    written.map_err(|error| CookError::Io {
        path: path.to_owned(),
        source: error.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_saved_while_it_is_converted_stays_as_it_was_saved() {
        let name = format!("slime-cook-replaced-{}.scene", std::process::id());
        let file = std::env::temp_dir().join(name);
        fs::write(&file, "saved since").expect("written");
        let replaced = |before| {
            replace(
                file.clone(),
                file.with_extension("kept"),
                before,
                b"converted",
            )
        };
        let error = replaced(b"as it was").expect_err("another's");
        assert!(error.to_string().contains("meanwhile"), "{error}");
        assert_eq!(fs::read(&file).expect("read"), b"saved since");
        replaced(b"saved since").expect("written");
        assert_eq!(fs::read(&file).expect("read"), b"converted");
        fs::remove_file(&file).expect("removed");
    }
}
