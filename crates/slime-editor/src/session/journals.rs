//! Which of the journals of a directory is a level's.

use std::fs;
use std::path::{Path, PathBuf};

use crate::journal;

/// Whose a journal found in a directory of journals is, as [`journal_in`] reads it.
pub(crate) enum Whose {
    /// The level's of that whole path, as its first entry says.
    Level(String),
    /// Of a level that this editor cannot tell: a journal of a later version, or a file that the
    /// system does not let it read.
    Unreadable,
    /// One that does not say its level: another file, or one torn in its first entry.
    Unknown,
}

/// What [`journal_in`] found.
#[derive(Debug, PartialEq)]
pub(crate) struct Found {
    /// The level's journal, or where it goes.
    pub(crate) journal: PathBuf,
    /// The levels that are no longer where their journals say, each with its journal.
    pub(crate) of_moved: Vec<(String, PathBuf)>,
}

/// What the person is told of `journal`, which holds what the level `of`, no longer there, did not
/// save. It may be the level open, moved or renamed since, or a copy of it deleted, whose steps would
/// be another's: the editor cannot tell.
pub(super) fn moved(of: &str, journal: &Path) -> String {
    let journal = journal.display();
    format!(
        "{journal} holds steps never saved of {of}, which is no longer there. If this level is that \
         one, moved or renamed, quit without a change, and start the editor on it with --journal \
         {journal}, which brings them back; with --discard too, they are given up and set aside"
    )
}

/// The journal of the level whose whole path is `whole` and whose asset ID is `id`, in `directory`:
/// among `<id>.journal`, `<id>.2.journal` and on, whichever are missing, the one that `whose` says is
/// that level's; else the first that cannot be read, which may be its own and
/// whose opening is refused, so that what it holds is not passed by; else the first free name.
/// One that says no level is kept. A copy of a level, which has its asset ID, has a journal of its
/// own so.
pub(crate) fn journal_in(
    directory: &Path,
    id: &str,
    whole: &Path,
    whose: impl Fn(&Path) -> Whose,
) -> Found {
    let candidate = |count: u32| match count {
        1 => directory.join(format!("{id}.journal")),
        _ => directory.join(format!("{id}.{count}.journal")),
    };
    let number = |name: &str| {
        let number = name.strip_prefix(id)?.strip_suffix(".journal")?;
        match number.strip_prefix('.') {
            None => number.is_empty().then_some(1),
            Some(number) => number.parse::<u32>().ok().filter(|&number| number > 1),
        }
    };
    let entries = fs::read_dir(directory).into_iter().flatten().flatten();
    let mut numbers: Vec<u32> = entries
        .filter_map(|entry| number(entry.file_name().to_str()?))
        .collect();
    numbers.sort_unstable();
    let shown = whole.display().to_string();
    let (mut own, mut unreadable, mut of_moved) = (None, None, Vec::new());
    for journal in numbers.iter().map(|&number| candidate(number)) {
        match whose(&journal) {
            Whose::Level(level) if level == shown => {
                own.get_or_insert(journal);
            }
            Whose::Level(level) if journal::may_be_of(&level, whole) => {
                of_moved.push((level, journal));
            }
            Whose::Unreadable => {
                unreadable.get_or_insert(journal);
            }
            _ => {}
        }
    }
    let free = || {
        let mut names = (1..).map(candidate);
        let free = names.find(|name| fs::symlink_metadata(name).is_err());
        free.expect("a name is free past every journal")
    };
    Found {
        journal: own.or(unreadable).unwrap_or_else(free),
        of_moved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_of_a_level_take_journals_of_their_own() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-copies-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory");
        // A journal here holds the level it names, or `later`.
        let level_of = |journal: &Path| match fs::read_to_string(journal) {
            Ok(text) if text == "later" => Whose::Unreadable,
            Ok(text) => Whose::Level(text),
            Err(_) => Whose::Unknown,
        };
        let copies = ["a", "b", "c"].map(|copy| directory.join(copy).join("yard.scene"));
        for copy in &copies {
            fs::create_dir_all(copy.parent().expect("its folder")).expect("a directory");
            fs::write(copy, "").expect("written");
        }
        let [a, b, c] = &copies;
        let journal_of = |level: &Path| {
            let found = journal_in(&directory, "id", level, level_of);
            assert_eq!(found.of_moved, []);
            found.journal
        };
        let first = journal_of(a);
        assert_eq!(first, directory.join("id.journal"));
        fs::write(&first, a.display().to_string()).expect("the journal of a");
        assert_eq!(journal_of(a), first);
        let second = journal_of(b);
        assert_eq!(second, directory.join("id.2.journal"));
        fs::write(&second, b.display().to_string()).expect("the journal of b");
        assert_eq!(journal_of(b), second);
        // Set aside or deleted, the first leaves its name free, and b's is still b's.
        fs::remove_file(&first).expect("removed");
        assert_eq!(journal_of(b), second);
        assert_eq!(journal_of(c), first);
        // A copy no longer there may be this level, moved.
        fs::write(&first, "/levels/gone/yard.scene").expect("the journal of one gone");
        let found = journal_in(&directory, "id", c, level_of);
        assert_eq!(found.journal, directory.join("id.3.journal"));
        assert_eq!(
            found.of_moved,
            [("/levels/gone/yard.scene".to_owned(), first.clone())]
        );
        // A later editor wrote a's journal anew: b still finds its own past it; a level without a
        // journal is given the later one, whose opening refuses it, rather than a name that would
        // pass it by.
        fs::write(&first, "later").expect("a later journal");
        assert_eq!(journal_of(b), second);
        assert_eq!(journal_of(c), first);
        fs::remove_dir_all(&directory).expect("removed");
    }
}
