//! The sources of the game that Play builds, whose changes have it built again.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// How far ahead of this machine's clock a source saved during a build may be dated, by the clock of
/// the machine that holds it.
const SKEW: Duration = Duration::from_secs(2);

/// The sources of the game's program, as the file of its dependencies that cargo writes beside it
/// lists them, as they were once it ended: a source changed since is built again.
#[derive(Debug)]
pub(super) struct Sources {
    /// Each with the date and the size that it had, none if it could not be read.
    files: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
    /// Whether one was changed while the build ran, which it may not have read.
    during: bool,
}

impl Sources {
    /// The sources of `program`, made by a build that started at `since`, and the manifests and
    /// locks of cargo above them, which the file of its dependencies does not list: none when that
    /// file cannot be read.
    pub(super) fn of(program: &Path, since: SystemTime) -> Self {
        let mut files = fs::read_to_string(program.with_extension("d"))
            .map(|text| listed(&text))
            .unwrap_or_default();
        let directories: BTreeSet<&Path> = files
            .iter()
            .flat_map(|file| file.ancestors().skip(1))
            .collect();
        let manifests: Vec<PathBuf> = directories
            .into_iter()
            .flat_map(|directory| ["Cargo.toml", "Cargo.lock"].map(|name| directory.join(name)))
            .filter(|file| file.is_file())
            .collect();
        files.extend(manifests);
        let mut sources = Self {
            files: files.into_iter().map(|file| (file, None)).collect(),
            during: false,
        };
        sources.look(since);
        sources
    }

    /// Takes the sources as they are now, after a build that started at `since`. A date further ahead
    /// of the clock than [`SKEW`], as an archive may give, says nothing of when a source changed: it
    /// would have it built again for ever.
    pub(super) fn look(&mut self, since: SystemTime) {
        let now = SystemTime::now() + SKEW;
        self.during = false;
        for (file, seen) in &mut self.files {
            *seen = Self::seen(file);
            self.during |= seen.is_some_and(|(modified, _)| modified > since && modified <= now);
        }
    }

    /// Whether a source changed since the build started; a source that is gone is not counted, so
    /// that a build that fails for it is not run again until another source changes.
    pub(super) fn changed(&self) -> bool {
        self.during
            || self.files.iter().any(|(file, seen)| {
                let now = Self::seen(file);
                now.is_some() && now != *seen
            })
    }

    /// The date and the size of `file`.
    fn seen(file: &Path) -> Option<(SystemTime, u64)> {
        let metadata = fs::metadata(file).ok()?;
        Some((metadata.modified().ok()?, metadata.len()))
    }
}

/// The files that the file of dependencies `text` lists after each target, `target: a b c`, in
/// make's notation, a space in a path written `\ `: a target's colon is followed by a space, where
/// a drive's on Windows is not.
fn listed(text: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let Some((_, list)) = line.split_once(": ") else {
            continue;
        };
        let mut file = String::new();
        let mut characters = list.chars().peekable();
        while let Some(character) = characters.next() {
            match character {
                '\\' if characters.peek() == Some(&' ') => {
                    file.push(' ');
                    characters.next();
                }
                ' ' => {
                    if !file.is_empty() {
                        files.push(PathBuf::from(std::mem::take(&mut file)));
                    }
                }
                character => file.push(character),
            }
        }
        if !file.is_empty() {
            files.push(PathBuf::from(file));
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_of_dependencies_are_read_as_cargo_writes_them() {
        let text = "/w/target/debug/world: /w/examples/world.rs /w/crates/a\\ b/src/lib.rs \
                    /w/README.md\n";
        assert_eq!(
            listed(text),
            [
                PathBuf::from("/w/examples/world.rs"),
                PathBuf::from("/w/crates/a b/src/lib.rs"),
                PathBuf::from("/w/README.md"),
            ]
        );
        // Windows: a drive's colon, and backslashes that separate the parts of a path.
        let text = "C:\\w\\target\\debug\\game.exe: C:\\w\\src\\main.rs C:\\w\\my\\ game\\lib.rs\n";
        assert_eq!(
            listed(text),
            [
                PathBuf::from("C:\\w\\src\\main.rs"),
                PathBuf::from("C:\\w\\my game\\lib.rs"),
            ]
        );
        assert!(listed("# env-dep:A=1\n").is_empty());
    }

    #[test]
    fn a_source_changed_after_the_build_started_is_seen() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-sources-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory of the test's own");
        let source = directory.join("main.rs");
        fs::write(&source, "fn main() {}\n").expect("written");
        let program = directory.join("game");
        let gone = directory.join("gone.rs");
        fs::write(
            program.with_extension("d"),
            format!(
                "{}: {} {}\n",
                program.display(),
                source.display(),
                gone.display()
            ),
        )
        .expect("written");
        let later = SystemTime::now() + Duration::from_secs(60);
        let mut sources = Sources::of(&program, later);
        let files: Vec<&PathBuf> = sources.files.iter().map(|(file, _)| file).collect();
        assert_eq!(files, [&source, &gone]);
        assert!(
            !sources.changed(),
            "nothing changed since; a source gone not counted"
        );
        // Dated ahead of the clock: built again once, not for ever.
        let ahead = |by: u64| {
            let file = fs::File::options().write(true).open(&source);
            let date = SystemTime::now() + Duration::from_secs(by);
            file.and_then(|file| file.set_modified(date))
                .expect("dated");
        };
        ahead(3600);
        assert!(sources.changed());
        sources.look(SystemTime::now());
        assert!(!sources.changed(), "built since");
        ahead(7200);
        assert!(sources.changed());
        // Saved as the build ran, on a machine whose clock is a little ahead.
        let since = SystemTime::now();
        ahead(1);
        sources.look(since);
        assert!(sources.changed(), "the build may not have read it");
        fs::write(&source, "fn main() {}\n").expect("written");
        fs::write(&gone, "").expect("back");
        sources.look(later);
        fs::remove_file(&gone).expect("gone again");
        assert!(!sources.changed());
        assert!(Sources::of(&program, SystemTime::UNIX_EPOCH).changed());
        assert!(
            Sources::of(&directory.join("other"), later)
                .files
                .is_empty()
        );
        let _ = fs::remove_dir_all(&directory);
    }
}
