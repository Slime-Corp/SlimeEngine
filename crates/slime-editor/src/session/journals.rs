//! Which of the journals of a directory is a level's.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use slime_world::World;

use crate::journal;

/// Whose a journal found in a directory of journals is, as [`journal_in`] reads it.
pub(crate) enum Whose {
    /// The level's of that whole path, as its first entry says.
    Level {
        level: String,
        /// Whether it holds steps that the level's files do not ([`journal::unwritten_at_its_end`]).
        unwritten: bool,
    },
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
    /// The other journals that hold steps never saved, each with the level that it names: this one, or
    /// one that is no longer there.
    pub(crate) others: Vec<(String, PathBuf)>,
}

/// Whose the journal `file` is, `world` holding the program's types. Its start and its end alone are
/// read, however long it is: whether what is between them reads is looked at as it is opened.
pub(super) fn whose(world: &World, file: &Path) -> Whose {
    ends_of(world, file).unwrap_or(Whose::Unreadable)
}

/// What the start and the end of the journal `file` say of it.
fn ends_of(world: &World, file: &Path) -> io::Result<Whose> {
    let mut file = fs::File::open(file)?;
    let start = journal::first_entry(&mut file)?;
    let start = journal::readable(&start);
    Ok(match journal::level_of(world, start) {
        Ok(Some((_, level))) => Whose::Level {
            level,
            unwritten: journal::unwritten_at_its_end(
                &mut file,
                start.starts_with(&journal::version_line()),
            )?,
        },
        Ok(None) => Whose::Unknown,
        Err(_) => Whose::Unreadable,
    })
}

/// What the person who opened the level `whole` is told of `journal`, another, which holds what the
/// level `of` did not save. When `of` is no longer there, it may be the level open, moved or renamed
/// since, or a copy of it deleted, whose steps would be another's: the editor cannot tell.
pub(super) fn left(of: &str, whole: &Path, journal: &Path) -> String {
    let journal = journal.display();
    let whose = if of == whole.display().to_string() {
        "this level, which has a journal beside. To have them".to_owned()
    } else {
        format!("{of}, which is no longer there. If this level is that one, moved or renamed")
    };
    format!(
        "{journal} holds steps never saved of {whose}, quit without a change, and start the editor on \
         it with --journal {journal}, which brings them back; with --discard too, they are given up \
         and set aside"
    )
}

/// The journal of the level whose whole path is `whole` and whose asset ID is `id`, in `directory`:
/// among `<id>.journal`, `<id>.2.journal` and on, whichever are missing, the one that `whose` says is
/// that level's, one that holds steps never saved before the others; else the first that cannot be read, which may be its own and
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
    let (mut own, mut unreadable, mut others) = (None, None, Vec::new());
    for journal in numbers.iter().map(|&number| candidate(number)) {
        match whose(&journal) {
            Whose::Level { level, unwritten } if level == shown => match own {
                Some((_, true)) if unwritten => others.push((level, journal)),
                Some((_, held)) if held || !unwritten => {}
                _ => own = Some((journal, unwritten)),
            },
            Whose::Level {
                level,
                unwritten: true,
            } if journal::may_be_of(&level, whole) => others.push((level, journal)),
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
        journal: own
            .map(|(journal, _)| journal)
            .or(unreadable)
            .unwrap_or_else(free),
        others,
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
        // A journal here holds the level it names, whose steps were not saved, or `later`.
        let level_of = |journal: &Path| match fs::read_to_string(journal) {
            Ok(text) if text == "later" => Whose::Unreadable,
            Ok(level) => Whose::Level {
                level,
                unwritten: true,
            },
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
            assert_eq!(found.others, []);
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
            found.others,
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

    /// A start without `--journal` may have made an empty journal beside the one brought back.
    #[test]
    fn the_journal_that_holds_steps_never_saved_is_taken_first() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-beside-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory");
        let level = Path::new("/levels/yard.scene");
        let names = ["id.journal", "id.2.journal", "id.3.journal"].map(|name| directory.join(name));
        for (unsaved, taken, others) in [
            ([false, false, false], 0, vec![]),
            ([false, true, false], 1, vec![]),
            ([true, false, true], 0, vec![2]),
            ([false, true, true], 1, vec![2]),
        ] {
            for (name, unsaved) in names.iter().zip(unsaved) {
                fs::write(name, unsaved.to_string()).expect("written");
            }
            let found = journal_in(&directory, "id", level, |journal| Whose::Level {
                level: level.display().to_string(),
                unwritten: fs::read_to_string(journal).expect("read") == "true",
            });
            assert_eq!(found.journal, names[taken], "{unsaved:?}");
            let told: Vec<_> = found
                .others
                .into_iter()
                .map(|(_, journal)| journal)
                .collect();
            let others: Vec<_> = others
                .into_iter()
                .map(|at: usize| names[at].clone())
                .collect();
            assert_eq!(told, others, "{unsaved:?}");
        }
        fs::remove_dir_all(&directory).expect("removed");
    }
}
