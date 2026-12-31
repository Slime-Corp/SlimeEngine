//! What a journal holds whole: up to where a crash of the system cut it, whose last writes may be
//! missing, in part or filled with zeros.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, Read as _, Seek, SeekFrom};

use slime_world::{PersistentId, World};

use super::{Entry, entries, readable, start_of};
use crate::editor::Editor;
use crate::error::EditError;

/// What starts the line that ends what the journal wrote at once, before its seal.
const END: &str = "# end ";

/// The bytes that a journal's entries take before its last save, from which the editor that goes on
/// with it no longer keeps them: some thousand steps, which take under a tenth of a second to play
/// again.
const KEPT_BEFORE_A_SAVE: usize = 256 << 10;

/// The seal of `text`, what a journal wrote at once: the start of its fingerprint, which tells
/// what a crash cut or left empty from what was written.
fn seal(text: &[u8]) -> String {
    let mut seal = slime_cook::ids::fingerprint(text);
    seal.truncate(16);
    seal
}

/// `text`, entries, each line ended, that the journal writes at once, ended by the line that says
/// that they are whole.
pub(crate) fn sealed(mut text: String) -> String {
    let seal = seal(text.as_bytes());
    text.push_str(END);
    text.push_str(&seal);
    text.push('\n');
    text
}

/// `entries`, those of an earlier version, each step sealed with its commands.
pub(super) fn sealed_each(entries: &str) -> String {
    let mut all = String::with_capacity(entries.len());
    let mut one = String::new();
    for line in entries.split_inclusive('\n') {
        if line.starts_with("# ") && kind(line) != "command" && !one.is_empty() {
            all.push_str(&sealed(std::mem::take(&mut one)));
        }
        one.push_str(line);
    }
    if !one.is_empty() {
        if !one.ends_with('\n') {
            one.push('\n');
        }
        all.push_str(&sealed(one));
    }
    all
}

/// The kind of the entry that `line`, which starts with `# `, names.
fn kind(line: &str) -> &str {
    line["# ".len()..].trim_end()
}

/// The lines of `text` that name an entry, from the first, each with the byte where it starts.
fn named(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let others = text.match_indices("\n# ").map(|(at, _)| at + 1);
    first_named(text)
        .chain(others)
        .map(|at| (at, kind_at(text, at)))
}

/// As [`named`], from the last.
fn named_from_the_end(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let others = text.rmatch_indices("\n# ").map(|(at, _)| at + 1);
    others
        .chain(first_named(text))
        .map(|at| (at, kind_at(text, at)))
}

/// The start of `text`, when it names an entry.
fn first_named(text: &str) -> impl Iterator<Item = usize> + use<> {
    text.starts_with("# ").then_some(0).into_iter()
}

/// The kind of the entry that the line of `text` from its byte `at` names.
fn kind_at(text: &str, at: usize) -> &str {
    kind(text[at..].split('\n').next().unwrap_or_default())
}

/// What a journal holds whole.
pub(crate) struct Whole<'t> {
    pub(crate) version: u64,
    /// Its text, up to the end of its last whole entry.
    pub(crate) text: &'t str,
    /// The entries of that text, each with the number of the line that names it.
    pub(crate) entries: Vec<(usize, Entry<'t>)>,
    /// Whether what follows is a mark `# written` that was cut, in a journal of an earlier version:
    /// the level was written.
    pub(crate) mark_cut: bool,
    /// The line from which it cannot be read, when what follows may be more than a mark.
    pub(crate) cut: Option<usize>,
}

impl Whole<'_> {
    /// Whether it holds a step that the level's files do not ([`unwritten`]).
    pub(crate) fn unwritten(&self) -> bool {
        !self.mark_cut && unwritten(self.text)
    }
}

/// What the journal `bytes` holds whole. This version seals what it writes at once, so that no step
/// is taken for whole which lacks a command. One of an earlier version is cut before its last entry
/// when that cannot be read and does not end as a journal does, or is a step without a command: a
/// step that lost whole lines of its end may read as one that never had them.
///
/// # Errors
///
/// As [`entries`], for what is not at the end; [`EditError::Journal`] for a journal whose start, the
/// level's entry, is not whole.
pub(crate) fn whole<'t>(world: &World, bytes: &'t [u8]) -> Result<Whole<'t>, EditError> {
    let text = readable(bytes);
    let version = start_of(text)?.version;
    let UpTo {
        end,
        entries,
        mark_cut,
        cut,
    } = if version == Editor::JOURNAL_VERSION {
        sealed_of(world, bytes)?
    } else {
        unsealed_of(world, bytes, version)?
    };
    let text = &text[..end];
    let cut = cut.then(|| text.matches('\n').count() + 1);
    Ok(Whole {
        version,
        text,
        entries,
        mark_cut,
        cut,
    })
}

/// What was read of a journal, up to the byte `end`.
struct UpTo<'t> {
    end: usize,
    entries: Vec<(usize, Entry<'t>)>,
    mark_cut: bool,
    /// Whether what follows may be more than a mark.
    cut: bool,
}

impl<'t> UpTo<'t> {
    /// All of a journal's text, `end` bytes.
    fn all(end: usize, entries: Vec<(usize, Entry<'t>)>) -> Self {
        Self {
            end,
            entries,
            mark_cut: false,
            cut: false,
        }
    }
}

/// What `bytes`, a journal of this version, holds up to its first broken seal.
fn sealed_of<'t>(world: &World, bytes: &'t [u8]) -> Result<UpTo<'t>, EditError> {
    let (mut end, mut at) = (0, 0);
    for line in bytes.split_inclusive(|&byte| byte == b'\n') {
        let start = at;
        at += line.len();
        let Some(said) = line.strip_prefix(END.as_bytes()) else {
            continue;
        };
        let said = said.strip_suffix(b"\n").unwrap_or(said);
        if said != seal(&bytes[end..start]).as_bytes() {
            break;
        }
        end = at;
    }
    if end == 0 {
        return Err(EditError::Journal(
            "its start, the level's entry, is not whole".to_owned(),
        ));
    }
    let text = readable(&bytes[..end]);
    if text.len() < end {
        return Err(EditError::Journal("it is not text".to_owned()));
    }
    // A mark is written after a selection, if that changed, and before its own seal. One that was cut
    // says no step: whether the level's files were written is seen on them.
    let rest = String::from_utf8_lossy(&bytes[end..]);
    let mut left = named(&rest)
        .map(|(_, kind)| kind.trim_end_matches('\0'))
        .skip_while(|kind| *kind == "select");
    let mark = left.next().unwrap_or_default();
    let is_mark = !mark.is_empty() && "written".starts_with(mark);
    let is_mark = is_mark && left.all(|kind| "end".starts_with(kind) || kind.starts_with("end "));
    Ok(UpTo {
        cut: end < bytes.len() && !is_mark,
        ..UpTo::all(end, entries(world, text)?)
    })
}

/// What `bytes`, a journal of the version `version`, before entries were sealed, holds whole.
fn unsealed_of<'t>(world: &World, bytes: &'t [u8], version: u64) -> Result<UpTo<'t>, EditError> {
    let text = readable(bytes);
    // Zeros after an entry whose last line is ended say nothing of it, nor does the first byte of the
    // line that names another.
    let zeros = bytes.iter().rev().take_while(|&&byte| byte == 0).count();
    let written = &bytes[..bytes.len() - zeros];
    let before = match text.trim_end_matches('\0').strip_suffix("\n#") {
        Some(before) => Some(before.len() + 1),
        None => (zeros > 0 && written.ends_with(b"\n")).then_some(written.len()),
    };
    if let Some(end) = before {
        let before = unsealed_of(world, &bytes[..end], version)?;
        return Ok(UpTo {
            cut: !before.mark_cut,
            ..before
        });
    }
    let read = entries(world, text);
    // A line cut as it named a command is of that command's step, whether zeros follow it or not.
    let last = named_from_the_end(text)
        .map(|(at, kind)| (at, kind.split('\0').next().unwrap_or_default()))
        .find(|(_, kind)| *kind != "file" && (kind.is_empty() || !"command".starts_with(kind)));
    let Some((last, kind)) = last.filter(|(_, kind)| *kind != "level") else {
        // Its start alone, which is written whole.
        if text.len() < bytes.len() {
            return Err(EditError::Journal("it is not text".to_owned()));
        }
        return read.map(|entries| UpTo::all(text.len(), entries));
    };
    let entry = &text[last..];
    let foreign = text.len() < bytes.len() || entry.contains('\0');
    let damaged = foreign || !text.ends_with('\n');
    let mark = kind == "written";
    let cut = match (&read, kind) {
        // Version 3 says the files of each mark that it writes.
        (Ok(read), "written") => {
            damaged
                || version == 3
                    && matches!(read.last(), Some((_, Entry::Written(mark))) if mark.files.is_empty())
        }
        (Ok(read), "do") => {
            damaged
                || matches!(read.last(), Some((_, Entry::Do { commands, .. })) if commands.is_empty())
        }
        // Whole once its line is, its signature unknown if that was cut.
        (Ok(_), "undo" | "redo") => foreign,
        _ => damaged,
    };
    if !cut {
        return read.map(|entries| UpTo::all(text.len(), entries));
    }
    match entries(world, &text[..last]) {
        Ok(entries) => Ok(UpTo {
            end: last,
            entries,
            mark_cut: mark,
            cut: !mark,
        }),
        // Something before it is wrong too, which no crash explains.
        Err(error) => Err(read.err().unwrap_or(error)),
    }
}

/// The last save of a journal, when it can go on from there.
pub(crate) struct LastSave<'e> {
    /// Its place among the entries.
    pub(crate) index: usize,
    /// The files that it wrote, and the fingerprint of the text of each.
    pub(crate) files: &'e [(String, String)],
    /// What was selected then.
    pub(crate) selection: &'e [PersistentId],
    /// The byte of the journal's text where what was done since starts.
    pub(crate) since: usize,
}

/// The last save of `journal`, if more than [`KEPT_BEFORE_A_SAVE`] of entries come before it, if the files hold
/// all that the level held then, and if nothing done since undoes, or does again, a step made
/// before: what was done since can then be played on the level's files.
pub(crate) fn last_save<'e>(journal: &'e Whole<'_>) -> Option<LastSave<'e>> {
    if journal.version != Editor::JOURNAL_VERSION {
        return None;
    }
    let index = journal
        .entries
        .iter()
        .rposition(|(_, entry)| matches!(entry, Entry::Written(_)))?;
    let (line, Entry::Written(mark)) = &journal.entries[index] else {
        return None;
    };
    if mark.left_out != Some(0) {
        return None;
    }
    let (mut done, mut undone) = (0_usize, 0_usize);
    for (_, entry) in &journal.entries[index + 1..] {
        match entry {
            Entry::Do { .. } => (done, undone) = (done + 1, 0),
            Entry::Undo(_) => (done, undone) = (done.checked_sub(1)?, undone + 1),
            Entry::Redo(_) => (done, undone) = (done + 1, undone.checked_sub(1)?),
            _ => {}
        }
    }
    let start = after_the_seal(journal.text, 0);
    let mark_at = start_of_line(journal.text, *line);
    (mark_at.saturating_sub(start) > KEPT_BEFORE_A_SAVE).then(|| LastSave {
        index,
        files: &mark.files,
        selection: &mark.selection,
        since: after_the_seal(journal.text, mark_at),
    })
}

/// What is to be kept of `journal` when one of the level's files, whose fingerprints `now` gives by their
/// paths, holds what it did before the last save, as after a crash of the system that brought it back,
/// or a program that did. Nothing when the files hold that save, or what the journal knows
/// nothing of: another program changed, moved or removed them since.
pub(crate) fn brought_back(
    journal: &Whole<'_>,
    now: impl Fn(&str) -> Option<String>,
) -> Option<BroughtBack> {
    // The line of each entry after which the files are known, and what they held then.
    let mut known: Vec<(usize, Vec<(String, String)>)> = Vec::new();
    for (line, entry) in &journal.entries {
        match entry {
            Entry::Level { files, .. } => {
                let print = |text: &str| slime_cook::ids::fingerprint(text.as_bytes());
                let files = files.iter();
                let files = files.map(|file| (file.path.clone(), print(&file.text)));
                known.push((*line, files.collect()));
            }
            Entry::Written(mark) => known.push((*line, mark.files.clone())),
            _ => {}
        }
    }
    let (_, last) = known.pop()?;
    let read = RefCell::new(HashMap::new());
    let now = |path: &str| {
        let mut read = read.borrow_mut();
        let print = read.entry(path.to_owned()).or_insert_with(|| now(path));
        print.clone()
    };
    let differs = |(path, print): &&(String, String)| now(path).as_ref() != Some(print);
    let held = |path: &str, print: &str| {
        let mut files = known.iter().flat_map(|(_, files)| files);
        files.any(|(then, held)| then == path && held == print)
    };
    let mut differ = last.iter().filter(differs);
    if !differ.any(|(path, _)| now(path).is_some_and(|print| held(path, &print))) {
        return None;
    }
    // As a whole, they are what one save before left: the journal without the saves since is one
    // whose steps are to be recovered.
    let since = known.iter().rev().find(|(_, files)| {
        !files.is_empty()
            && !files.iter().any(|file| differs(&file))
            && last
                .iter()
                .all(|(path, _)| files.iter().any(|(then, _)| then == path) || now(path).is_none())
    });
    Some(match since {
        Some((line, _)) => BroughtBack::Steps(without_saves_after(journal, *line)),
        None => BroughtBack::Apart,
    })
}

/// What [`brought_back`] gives.
#[derive(Debug, PartialEq)]
pub(crate) enum BroughtBack {
    /// A journal that brings the steps since back.
    Steps(String),
    /// The files hold what several saves left: no journal plays on them.
    Apart,
}

/// `journal` without its marks of a save after its line `after`.
fn without_saves_after(journal: &Whole<'_>, after: usize) -> String {
    let sealed = journal.version == Editor::JOURNAL_VERSION;
    let (start, entries) = journal.text.split_at(after_the_start(journal.text));
    let first = start.matches('\n').count() + 1;
    let (mut rest, mut left_out) = (String::new(), false);
    for (index, line) in entries.split_inclusive('\n').enumerate() {
        if line.starts_with("# ") {
            let kind = kind(line);
            left_out =
                sealed && kind.starts_with("end ") || kind == "written" && first + index > after;
        }
        if !left_out {
            rest.push_str(line);
        }
    }
    let rest = if sealed { sealed_each(&rest) } else { rest };
    format!("{start}{rest}")
}

/// The byte where the line `line` of `text` starts, counted from 1.
pub(crate) fn start_of_line(text: &str, line: usize) -> usize {
    match line.checked_sub(2) {
        None => 0,
        Some(before) => text
            .match_indices('\n')
            .nth(before)
            .map_or(text.len(), |(at, _)| at + 1),
    }
}

/// The byte of `text`, a sealed journal's, past the first seal from its byte `from`.
fn after_the_seal(text: &str, from: usize) -> usize {
    let end = text[from..].find(&format!("\n{END}"));
    let end = end.map(|at| from + at + 1);
    end.and_then(|end| text[end..].find('\n').map(|at| end + at + 1))
        .unwrap_or(text.len())
}

/// The byte of `text`, a journal's, where what follows its start does: the level's entry, those of its
/// files, and their seal.
pub(super) fn after_the_start(text: &str) -> usize {
    let next = named(text)
        .find(|(_, kind)| !matches!(kind.split(' ').next(), Some("journal" | "level" | "file")));
    match next {
        Some((at, kind)) if kind.starts_with("end ") => after_the_seal(text, at.saturating_sub(1)),
        Some((at, _)) => at,
        None => text.len(),
    }
}

/// Whether the entry `kind` leaves a step that the level's files do not hold, or none; nothing for
/// one that changes neither.
fn moves(kind: &str) -> Option<bool> {
    match kind {
        "do" | "undo" | "redo" => Some(true),
        "written" | "level" => Some(false),
        _ => None,
    }
}

/// Whether `journal` holds a step made, undone or done again after the level was last written, or
/// opened if it never was: what a crash, or a stop without writing, leaves.
pub(crate) fn unwritten(journal: &str) -> bool {
    named_from_the_end(journal)
        .find_map(|(_, kind)| moves(kind))
        .unwrap_or(false)
}

/// The bytes that a journal's file is first read by, from its start and from its end.
const PIECE: u64 = 16 << 10;

/// The start of `file`, a journal's: its first entry whole, whatever its size, and little more.
pub(crate) fn first_entry(file: &mut (impl io::Read + Seek)) -> io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(0))?;
    let (mut start, mut piece) = (Vec::new(), PIECE);
    loop {
        let read = file.by_ref().take(piece).read_to_end(&mut start)?;
        // The level's entry comes after the version's line, or first.
        let entries = start.windows(3).filter(|bytes| bytes == b"\n# ").count();
        if entries >= 2 || (read as u64) < piece {
            return Ok(start);
        }
        piece *= 2;
    }
}

/// Whether `file`, a journal, holds steps that the level's files do not ([`unwritten`]), read from
/// its end, no further than the last entry that tells; `is_sealed` says whether it is of this
/// version, whose last entry counts once sealed.
pub(crate) fn unwritten_at_its_end(
    file: &mut (impl io::Read + Seek),
    is_sealed: bool,
) -> io::Result<bool> {
    let mut from = file.seek(SeekFrom::End(0))?;
    let (mut tail, mut piece) = (Vec::new(), PIECE);
    while from > 0 {
        let size = piece.min(from);
        from -= size;
        file.seek(SeekFrom::Start(from))?;
        let mut read = Vec::with_capacity(size as usize + tail.len());
        file.by_ref().take(size).read_to_end(&mut read)?;
        read.append(&mut tail);
        tail = read;
        piece *= 2;
        // From the start of a line on, but at the file's start, where one starts.
        let line = match from {
            0 => 0,
            _ => match tail.iter().position(|&byte| byte == b'\n') {
                Some(at) => at + 1,
                None => continue,
            },
        };
        let text = String::from_utf8_lossy(&tail[line..]);
        let mut kinds = named_from_the_end(&text).map(|(_, kind)| kind);
        if is_sealed && !kinds.any(|kind| kind.starts_with("end ")) {
            continue;
        }
        if let Some(unwritten) = kinds.find_map(moves) {
            return Ok(unwritten);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    /// A file that counts the bytes read of it.
    struct Counted(Cursor<Vec<u8>>, u64);

    impl io::Read for Counted {
        fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
            let read = self.0.read(into)?;
            self.1 += read as u64;
            Ok(read)
        }
    }

    impl Seek for Counted {
        fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
            self.0.seek(to)
        }
    }

    #[test]
    fn a_journal_holds_steps_unwritten_after_its_last_writing_or_its_start() {
        for (journal, unwritten_steps) in [
            ("", false),
            ("# level\n", false),
            ("# level\n# do\n# command\n", true),
            ("# level\n# do\n# written\n", false),
            ("# level\n# do\n# written\n# undo\n", true),
            ("# level\n# do\n# written\n# redo\n", true),
            (
                "# level\n# do\n# written\n# select\nselection = []\n",
                false,
            ),
            ("# level\r\n# do\r\n", true),
        ] {
            assert_eq!(unwritten(journal), unwritten_steps, "{journal:?}");
            let mut file = Cursor::new(journal.as_bytes());
            let at_its_end = unwritten_at_its_end(&mut file, false).expect("read");
            assert_eq!(at_its_end, unwritten_steps, "{journal:?}");
        }
    }

    /// The search of a level's journal reads the start and the end of each, whatever its length; a
    /// last entry that a crash cut does not count.
    #[test]
    fn a_long_journal_says_its_level_and_its_steps_by_its_ends() {
        let level = sealed("# journal 4\n# level\nkey = \"yard\"\nfile = \"/yard.scene\"\n".into());
        let step = sealed("# do\nlabel = \"A step\"\n# command\n[Delete]\n".into());
        let mark = sealed("# written\nfiles = []\n".into());
        let steps = step.repeat(100_000);
        for (journal, expected) in [
            (format!("{level}{steps}"), true),
            (format!("{level}{steps}{mark}"), false),
            (format!("{level}{steps}{mark}# do\nlabel = \"cut"), false),
        ] {
            let mut file = Counted(Cursor::new(journal.into_bytes()), 0);
            let start = first_entry(&mut file).expect("read");
            assert!(start.starts_with(level.as_bytes()));
            let unwritten = unwritten_at_its_end(&mut file, true).expect("read");
            assert_eq!(unwritten, expected);
            assert!(file.1 <= 4 * PIECE, "{} bytes read", file.1);
        }
        // An entry longer than a piece, first or last, is read whole.
        let long = "x".repeat(5 * PIECE as usize);
        let level = format!("# level\ntext = \"{long}\"\n");
        let journal = format!("{level}# do\nlabel = \"{long}\"\n");
        let mut file = Cursor::new(journal.into_bytes());
        assert!(
            first_entry(&mut file)
                .expect("read")
                .starts_with(level.as_bytes())
        );
        assert!(unwritten_at_its_end(&mut file, false).expect("read"));
    }
}
