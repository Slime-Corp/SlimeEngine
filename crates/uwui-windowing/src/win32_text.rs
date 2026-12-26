//! The layer's copy of the field that takes text, as Windows' Text Services Framework (TSF) reads
//! and edits it: in UTF-16, what an input method composes standing in the text at its place.
//!
//! TSF asks its questions, and makes its edits, in the middle of the layer's own calls, where no
//! host can answer (`crate::lent`). The copy answers, takes the edits at once, and works out what
//! the host is to be told and what TSF is. It knows neither Win32 nor COM, so that every platform
//! tests it; Windows' layer (`windows::text`) carries it.
//!
//! Two states are held side by side: the *text of TSF*, which its edits change, and the *host's
//! field*, as the host last told it and as the edits given since then leave it.
//!
//! - [`FieldCopy::fold`] compares the two and gives what TSF did, in however many calls, as one
//!   [`TextEdit`] around the caret, which writes again what lies between it and an edit further
//!   away.
//! - [`FieldCopy::tell`] takes the host's word, and [`FieldCopy::next_change`] then brings TSF's text
//!   to it, one change at a time, by which TSF keeps the ranges that input methods hold. While
//!   something is composed, that word waits: TSF takes what is written at the edge of a composition
//!   into it, and Microsoft's Pinyin method drops both.

use std::ops::Range;

use crate::text::{TextEdit, TextField};

/// A part of what is composed, in units from its start, and whether the input method converts it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Clause {
    pub(crate) range: Range<usize>,
    pub(crate) converted: bool,
}

/// A change of TSF's text: `old` its units before, which end at `new_end` now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) old: Range<usize>,
    pub(crate) new_end: usize,
}

/// The host's field, as told, then as each edit given leaves it.
#[derive(Clone, Default)]
struct Held {
    /// Where `text` starts in the whole field, in bytes.
    start: usize,
    text: String,
    anchor: usize,
    focus: usize,
    composing: String,
    marked: Option<Range<usize>>,
}

impl Held {
    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.focus)..self.anchor.max(self.focus)
    }

    /// Applies `edit`, as [`TextEdit`] says that a host does.
    fn apply(&mut self, edit: &TextEdit) {
        let Range { start, mut end } = self.selection();
        // A count that ends inside a character leaves it.
        let before = start.saturating_sub(edit.delete_before);
        let before = (before..start)
            .find(|&at| self.text.is_char_boundary(at))
            .unwrap_or(start);
        let after = floor(&self.text, end.saturating_add(edit.delete_after)).max(end);
        self.text.replace_range(end..after, &edit.write_after);
        let starts = self.composing.is_empty() && !edit.composing.is_empty();
        if starts || edit.delete_selection || !edit.commit.is_empty() {
            self.text.replace_range(start..end, "");
            end = start;
        }
        self.text.replace_range(before..start, &edit.commit);
        let shift = |at: usize| at - start + before + edit.commit.len();
        (self.anchor, self.focus) = if start == end {
            (shift(start), shift(start))
        } else {
            (shift(self.anchor), shift(self.focus))
        };
        self.composing.clone_from(&edit.composing);
        self.marked.clone_from(&edit.marked);
    }
}

/// The copy of one field, from its start to its end.
#[derive(Default)]
pub(crate) struct FieldCopy {
    /// TSF's text, what is composed in it.
    units: Vec<u16>,
    selection: Range<usize>,
    /// What TSF composes, which may be empty and yet alive.
    composition: Option<Range<usize>>,
    clauses: Vec<Clause>,
    /// Whether TSF changed something since the last fold.
    changed: bool,
    host: Held,
    /// The host's word since, not TSF's yet.
    owed: Option<Held>,
    /// What the host composed as it last took the edits given.
    composed: String,
    /// The edits given since, that the host has not taken: its word comes from before them.
    given: Vec<TextEdit>,
    /// Where TSF's text starts in the whole field, in bytes.
    start: usize,
}

impl FieldCopy {
    pub(crate) fn new(field: &TextField) -> Self {
        let mut copy = Self {
            start: field.start,
            ..Self::default()
        };
        copy.tell(field);
        while copy.next_change().is_some() {}
        copy.reselect();
        copy
    }

    /// TSF's text.
    pub(crate) fn units(&self) -> &[u16] {
        &self.units
    }

    pub(crate) fn selection(&self) -> Range<usize> {
        self.selection.clone()
    }

    /// Whether the selection's moving end is its first, as the host told it.
    pub(crate) fn backward(&self) -> bool {
        self.composition.is_none() && self.host.focus < self.host.anchor
    }

    /// Whether TSF changed something that no fold gave yet.
    pub(crate) fn changed(&self) -> bool {
        self.changed
    }

    /// `range` within the text, widened so that it cuts no surrogate pair.
    pub(crate) fn whole(&self, range: Range<usize>) -> Range<usize> {
        let end = range.end.min(self.units.len());
        let start = range.start.min(end);
        if start == end {
            let at = start + usize::from(cuts(&self.units, start));
            return at..at;
        }
        start - usize::from(cuts(&self.units, start))..end + usize::from(cuts(&self.units, end))
    }

    /// TSF writes `with` in place of `range`: the caret goes after it.
    pub(crate) fn write(&mut self, range: Range<usize>, with: &[u16]) -> Change {
        let old = self.whole(range);
        let new_end = old.start + with.len();
        if let Some(composition) = &mut self.composition {
            // TSF's own word of where it composes corrects this, as it comes (`compose`).
            *composition = moved(composition, &old, new_end);
        }
        self.units.splice(old.clone(), with.iter().copied());
        self.selection = new_end..new_end;
        self.changed = true;
        Change { old, new_end }
    }

    /// TSF moves the selection.
    pub(crate) fn select(&mut self, range: Range<usize>) {
        let range = self.whole(range);
        self.changed |= range != self.selection;
        self.selection = range;
    }

    /// TSF composes `range`, or nothing any more.
    pub(crate) fn compose(&mut self, range: Option<Range<usize>>) {
        let range = range.map(|range| self.whole(range));
        if range != self.composition {
            self.clauses.clear();
            self.composition = range;
            self.changed = true;
        }
    }

    /// The composition's clauses, as the input method last marked them.
    pub(crate) fn mark(&mut self, clauses: Vec<Clause>) {
        if self.composition.is_some() && clauses != self.clauses {
            self.clauses = clauses;
            self.changed = true;
        }
    }

    /// Where TSF composes, in units of its text.
    pub(crate) fn composition(&self) -> Option<Range<usize>> {
        self.composition.clone()
    }

    /// What TSF did since the last fold, as one edit, which the host is then taken to have applied;
    /// none where it did nothing that an edit says, as a selection moved alone. TSF's text is then
    /// brought to the host's by [`FieldCopy::next_change`] and [`FieldCopy::reselect`]. A line that
    /// it ends otherwise ends by a line feed there.
    pub(crate) fn fold(&mut self) -> Option<TextEdit> {
        if !std::mem::take(&mut self.changed) {
            return None;
        }
        let caret = self.selection.end;
        let composed = self.composition.clone().unwrap_or(caret..caret);
        let head = String::from_utf16_lossy(&self.units[..composed.start]);
        let raw = String::from_utf16_lossy(&self.units[composed.clone()]);
        let composing = lines(&raw);
        let tail = String::from_utf16_lossy(&self.units[composed.end..]);
        let marked = (!composing.is_empty())
            .then(|| self.marked(&composed))
            .flatten()
            .map(|marked| lines(&raw[..marked.start]).len()..lines(&raw[..marked.end]).len());

        let selected = self.host.selection();
        if composing == self.host.composing && marked == self.host.marked {
            let text = &self.host.text;
            let whole = head.len() + tail.len() == text.len()
                && text.starts_with(&head)
                && text.ends_with(&tail);
            // The text as it was: TSF moved its caret at most, which no edit says.
            if whole && (composing.is_empty() || head.len() == selected.end) {
                return None;
            }
        }
        let (before, after) = (
            &self.host.text[..selected.start],
            &self.host.text[selected.end..],
        );
        let kept = ending(&tail, after);
        let same = beginning(&head, before);
        let edit = TextEdit {
            delete_before: before.len() - same,
            delete_after: after.len() - kept,
            delete_selection: !selected.is_empty() && head.len() == same && composing.is_empty(),
            write_after: lines(&tail[..tail.len() - kept]),
            commit: lines(&head[same..]),
            composing,
            marked,
        };
        Some(self.give(edit))
    }

    /// What TSF composes, kept as typed text: the edit that writes it, none where nothing is
    /// composed. TSF's own part ends there: the copy is of no more use.
    pub(crate) fn leave(&mut self) -> Option<TextEdit> {
        self.composition = None;
        let commit = self.host.composing.clone();
        (!commit.is_empty()).then(|| {
            self.give(TextEdit {
                commit,
                ..TextEdit::default()
            })
        })
    }

    fn give(&mut self, edit: TextEdit) -> TextEdit {
        self.host.apply(&edit);
        if let Some(owed) = &mut self.owed {
            owed.apply(&edit);
        }
        self.given.push(edit.clone());
        edit
    }

    /// The host takes the edits given so far: what it tells from now on comes after them.
    pub(crate) fn taken(&mut self) {
        self.given.clear();
        self.composed.clone_from(&self.host.composing);
    }

    /// Takes the host's word of its field, told before the edits that it has not taken. TSF's text
    /// is then brought to it by [`FieldCopy::next_change`] and [`FieldCopy::reselect`].
    pub(crate) fn tell(&mut self, field: &TextField) {
        let mut told = Held {
            start: field.start,
            anchor: floor(&field.text, field.anchor),
            focus: floor(&field.text, field.focus),
            text: field.text.clone(),
            composing: self.composed.clone(),
            marked: self.host.marked.clone(),
        };
        for edit in &self.given {
            told.apply(edit);
        }
        self.owed = Some(told);
    }

    /// Brings TSF's text one change nearer to the host's field: the change to tell TSF, whose text
    /// is then as it says; none once both are alike, or while something is composed. What slid out
    /// of a long text's told part, or into it, comes first.
    pub(crate) fn next_change(&mut self) -> Option<Change> {
        if self.composition.is_some() {
            return None;
        }
        if let Some(told) = self.owed.take() {
            self.host = told;
        }
        if let Some(change) = self.slide() {
            return Some(change);
        }
        let new: Vec<u16> = self.host.text.encode_utf16().collect();
        self.replace(&new)
    }

    /// Drops the front of TSF's text that slid out of what the host tells, or adds what slid into
    /// it, where the two still share some text.
    fn slide(&mut self) -> Option<Change> {
        let new = self.host.start;
        let old = std::mem::replace(&mut self.start, new);
        if old < new {
            let mut bytes = new - old;
            let mut units = 0;
            for character in char::decode_utf16(self.units.iter().copied()) {
                if bytes == 0 {
                    break;
                }
                let character = character.unwrap_or(char::REPLACEMENT_CHARACTER);
                bytes = bytes.checked_sub(character.len_utf8())?;
                units += character.len_utf16();
            }
            if bytes > 0 {
                return None;
            }
            self.units.drain(..units);
            let left = |at: usize| at.saturating_sub(units);
            self.selection = left(self.selection.start)..left(self.selection.end);
            return Some(Change {
                old: 0..units,
                new_end: 0,
            });
        }
        // None where nothing slid, or where all of the text is new.
        let front = self.host.text.get(..old - new)?;
        if front.is_empty() || front.len() == self.host.text.len() {
            return None;
        }
        let front: Vec<u16> = front.encode_utf16().collect();
        let units = front.len();
        self.units.splice(..0, front);
        self.selection = self.selection.start + units..self.selection.end + units;
        Some(Change {
            old: 0..0,
            new_end: units,
        })
    }

    /// Makes the units those of `new` by the smallest change: none where they are alike.
    fn replace(&mut self, new: &[u16]) -> Option<Change> {
        let old = &self.units;
        if old == new {
            return None;
        }
        let mut start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
        if cuts(old, start) || cuts(new, start) {
            start -= 1;
        }
        let mut same = old[start..]
            .iter()
            .rev()
            .zip(new[start..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        if cuts(old, old.len() - same) || cuts(new, new.len() - same) {
            same -= 1;
        }
        let change = Change {
            old: start..old.len() - same,
            new_end: new.len() - same,
        };
        let with = new[start..new.len() - same].iter().copied();
        self.units.splice(change.old.clone(), with);
        self.selection = moved(&self.selection, &change.old, change.new_end);
        Some(change)
    }

    /// Puts TSF's selection where the host has it, or within what is composed; whether it moved.
    /// To be called once [`FieldCopy::next_change`] gives none.
    pub(crate) fn reselect(&mut self) -> bool {
        let selection = match &self.composition {
            Some(composed) => {
                let within = |at: usize| at.clamp(composed.start, composed.end);
                within(self.selection.start)..within(self.selection.end)
            }
            None => {
                let selected = self.host.selection();
                let units = |bytes: usize| self.host.text[..bytes].encode_utf16().count();
                units(selected.start)..units(selected.end)
            }
        };
        let moves = selection != self.selection;
        self.selection = selection;
        moves
    }

    /// What of the composition at `composed` the method marks, in bytes from its start: the clauses
    /// that it converts, else its caret or its selection; none where that lies elsewhere.
    fn marked(&self, composed: &Range<usize>) -> Option<Range<usize>> {
        let mut converted = self.clauses.iter().filter(|clause| clause.converted);
        let marked = match converted.next() {
            Some(first) => {
                let last = converted.next_back().unwrap_or(first);
                composed.start + first.range.start..composed.start + last.range.end
            }
            None => self.selection.clone(),
        };
        if marked.start < composed.start || composed.end < marked.end {
            return None;
        }
        let marked = self.whole(marked);
        // Half a pair at the composition's edge, whose other half lies outside, stays half.
        let within = |at: usize| at.clamp(composed.start, composed.end);
        let marked = within(marked.start)..within(marked.end);
        let bytes = |at: usize| String::from_utf16_lossy(&self.units[composed.start..at]).len();
        Some(bytes(marked.start)..bytes(marked.end))
    }
}

/// Where `range` lies once the units of `old` were replaced by others that end at `new_end`: what
/// is written at its edge joins it.
fn moved(range: &Range<usize>, old: &Range<usize>, new_end: usize) -> Range<usize> {
    let start = if range.start <= old.start {
        range.start
    } else if range.start >= old.end {
        range.start - old.end + new_end
    } else {
        old.start
    };
    let end = if range.end < old.start || range.end == old.start && !old.is_empty() {
        range.end
    } else if range.end >= old.end {
        range.end - old.end + new_end
    } else {
        new_end
    };
    start..end
}

/// `text` with a line feed alone at each line's end, as a host's fields hold them.
fn lines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Whether `at` lies in the middle of a surrogate pair.
fn cuts(units: &[u16], at: usize) -> bool {
    at > 0
        && at < units.len()
        && (0xD800..0xDC00).contains(&units[at - 1])
        && (0xDC00..0xE000).contains(&units[at])
}

/// The byte of `text` at `at` or before it, that no character holds within it.
fn floor(text: &str, at: usize) -> usize {
    let at = at.min(text.len());
    (0..=at)
        .rev()
        .find(|&at| text.is_char_boundary(at))
        .unwrap_or(0)
}

/// How many bytes the two texts begin with alike, in whole characters.
fn beginning(a: &str, b: &str) -> usize {
    let alike = a.chars().zip(b.chars()).take_while(|(a, b)| a == b);
    alike.map(|(a, _)| a.len_utf8()).sum()
}

/// How many bytes they end with alike.
fn ending(a: &str, b: &str) -> usize {
    let alike = a.chars().rev().zip(b.chars().rev());
    alike
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field as a host tells it: `text` with its selection between two bars, or a caret at one.
    fn field(text: &str) -> TextField {
        let anchor = text.find('|').expect("a caret");
        let text = text.replacen('|', "", 1);
        let focus = text.find('|').unwrap_or(anchor);
        TextField {
            text: text.replacen('|', "", 1),
            anchor,
            focus,
            ..TextField::default()
        }
    }

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    /// TSF's text, its selection between bars, or its caret at one.
    fn shown(copy: &FieldCopy) -> String {
        let Range { start, end } = copy.selection();
        let text = |range: Range<usize>| String::from_utf16_lossy(&copy.units()[range]);
        let mut shown = text(0..start) + "|";
        if start != end {
            shown += &(text(start..end) + "|");
        }
        shown + &text(end..copy.units().len())
    }

    /// The copy brought to the host's field: what TSF is told.
    fn brought(copy: &mut FieldCopy) -> (Vec<(usize, usize, usize)>, bool) {
        let mut changes = Vec::new();
        while let Some(change) = copy.next_change() {
            changes.push((change.old.start, change.old.end, change.new_end));
        }
        (changes, copy.reselect())
    }

    fn edit(commit: &str, composing: &str, marked: Option<Range<usize>>) -> TextEdit {
        TextEdit {
            commit: commit.to_owned(),
            composing: composing.to_owned(),
            marked,
            ..TextEdit::default()
        }
    }

    /// TSF composes `text` at its selection, as an input method does.
    fn composed(copy: &mut FieldCopy, text: &str) {
        let at = copy.composition().unwrap_or(copy.selection());
        copy.compose(Some(at.clone()));
        let change = copy.write(at.clone(), &units(text));
        copy.compose(Some(at.start..change.new_end));
    }

    #[test]
    fn what_is_composed_then_committed_is_given_whole() {
        let mut copy = FieldCopy::new(&field("é|b"));
        assert_eq!(copy.fold(), None, "nothing yet");
        composed(&mut copy, "に");
        assert_eq!(copy.fold(), Some(edit("", "に", Some(3..3))));
        assert_eq!(brought(&mut copy), (vec![], false), "as the host has it");
        assert_eq!(copy.fold(), None, "given once");
        // A part of it converted, by the method's marks.
        composed(&mut copy, "日本語");
        copy.select(1..1);
        let clause = |range, converted| Clause { range, converted };
        copy.mark(vec![clause(0..2, true), clause(2..3, false)]);
        assert_eq!(copy.fold(), Some(edit("", "日本語", Some(0..6))));
        // The first part accepted, the rest still composed.
        copy.compose(Some(3..4));
        copy.select(4..4);
        assert_eq!(copy.fold(), Some(edit("日本", "語", Some(3..3))));
        copy.compose(None);
        assert_eq!(copy.fold(), Some(edit("語", "", None)));
        assert_eq!(shown(&copy), "é日本語|b");
        // The host's word, which says the same, changes nothing.
        copy.taken();
        copy.tell(&field("é日本語|b"));
        assert_eq!(brought(&mut copy), (vec![], false));
    }

    #[test]
    fn what_is_composed_and_dropped_is_an_empty_edit() {
        let mut copy = FieldCopy::new(&field("a|"));
        composed(&mut copy, "x");
        assert!(copy.fold().is_some());
        copy.write(1..2, &[]);
        assert_eq!(copy.fold(), Some(TextEdit::default()));
        assert_eq!(copy.composition(), Some(1..1), "alive, though empty");
        copy.compose(None);
        assert_eq!(copy.fold(), None);
    }

    #[test]
    fn what_is_composed_is_kept_as_its_field_is_left() {
        let mut copy = FieldCopy::new(&field("a|"));
        composed(&mut copy, "に");
        assert!(copy.fold().is_some());
        assert_eq!(copy.leave(), Some(edit("に", "", None)));
        assert_eq!(copy.composition(), None);
        let mut copy = FieldCopy::new(&field("a|"));
        assert_eq!(copy.leave(), None);
    }

    #[test]
    fn a_selection_is_replaced_deleted_or_left() {
        let mut copy = FieldCopy::new(&field("one |two| three"));
        copy.compose(Some(4..7));
        copy.compose(None);
        assert_eq!(copy.fold(), None, "nothing written");
        // Composed again as it stands: the composition deletes the selection as it starts.
        copy.compose(Some(4..7));
        assert_eq!(copy.fold(), Some(edit("", "two", Some(0..3))));
        let mut copy = FieldCopy::new(&field("one |two| three"));
        copy.write(4..7, &units("2"));
        assert_eq!(copy.fold(), Some(edit("2", "", None)));
        let mut copy = FieldCopy::new(&field("one |two| three"));
        copy.write(4..7, &[]);
        let deleted = TextEdit {
            delete_selection: true,
            ..TextEdit::default()
        };
        assert_eq!(copy.fold(), Some(deleted));
        assert_eq!(brought(&mut copy), (vec![], false));
        copy.taken();
        copy.tell(&field("one | three"));
        assert_eq!(brought(&mut copy), (vec![], false));
        // Composed over, then dropped: it is gone all the same.
        let mut copy = FieldCopy::new(&field("one |two| three"));
        composed(&mut copy, "2");
        assert_eq!(copy.fold(), Some(edit("", "2", Some(1..1))));
        copy.write(4..5, &[]);
        copy.compose(None);
        assert_eq!(copy.fold(), Some(TextEdit::default()));
        assert_eq!(brought(&mut copy), (vec![], false));
        assert_eq!(shown(&copy), "one | three");
        // Moved alone: the host's comes back.
        let mut copy = FieldCopy::new(&field("one |two| three"));
        copy.select(0..3);
        assert_eq!(copy.fold(), None);
        assert_eq!(brought(&mut copy), (vec![], true));
        assert_eq!(shown(&copy), "one |two| three");
    }

    #[test]
    fn an_edit_away_from_the_caret_writes_again_what_lies_between() {
        // A word corrected once a space ended it.
        let mut copy = FieldCopy::new(&field("teh cat |sat"));
        copy.write(0..3, &units("the"));
        copy.select(8..8);
        let corrected = TextEdit {
            delete_before: 7,
            commit: "he cat ".to_owned(),
            ..TextEdit::default()
        };
        assert_eq!(copy.fold(), Some(corrected));
        assert_eq!(shown(&copy), "the cat |sat");
        let mut copy = FieldCopy::new(&field("a|bcd"));
        copy.write(2..3, &units("X"));
        copy.select(1..1);
        let after = TextEdit {
            delete_after: 2,
            write_after: "bX".to_owned(),
            ..TextEdit::default()
        };
        assert_eq!(copy.fold(), Some(after));
        assert_eq!(brought(&mut copy), (vec![], false));
        assert_eq!(shown(&copy), "a|bXd");
    }

    #[test]
    fn a_part_of_the_word_before_the_caret_is_composed_in_its_place() {
        // As Microsoft's Korean method does to write a syllable as a Chinese character.
        let mut copy = FieldCopy::new(&field("한글|."));
        copy.compose(Some(0..1));
        copy.select(0..1);
        let first = TextEdit {
            delete_before: 6,
            write_after: "글".to_owned(),
            composing: "한".to_owned(),
            marked: Some(0..3),
            ..TextEdit::default()
        };
        assert_eq!(copy.fold(), Some(first));
        copy.write(0..1, &units("漢"));
        copy.compose(None);
        copy.select(2..2);
        let written = TextEdit {
            delete_after: 3,
            commit: "漢글".to_owned(),
            ..TextEdit::default()
        };
        assert_eq!(copy.fold(), Some(written));
        assert_eq!(brought(&mut copy), (vec![], false));
        assert_eq!(shown(&copy), "漢글|.");
    }

    #[test]
    fn a_word_around_the_caret_is_composed_again() {
        let mut copy = FieldCopy::new(&field("a 日|本 b"));
        copy.compose(Some(2..4));
        let again = TextEdit {
            delete_before: 3,
            delete_after: 3,
            composing: "日本".to_owned(),
            marked: Some(3..3),
            ..TextEdit::default()
        };
        assert_eq!(copy.fold(), Some(again));
        assert_eq!(brought(&mut copy), (vec![], false));
    }

    #[test]
    fn the_hosts_word_waits_for_the_end_of_what_is_composed() {
        let mut copy = FieldCopy::new(&field("ab|cd"));
        composed(&mut copy, "xy");
        assert!(copy.fold().is_some());
        copy.taken();
        copy.tell(&field("a3|d"));
        assert_eq!(brought(&mut copy), (vec![], false));
        composed(&mut copy, "z");
        assert_eq!(copy.fold(), Some(edit("", "z", Some(1..1))));
        copy.taken();
        assert_eq!(brought(&mut copy), (vec![], false));
        assert_eq!(shown(&copy), "abz|cd");
        copy.compose(None);
        assert_eq!(copy.fold(), Some(edit("z", "", None)));
        assert_eq!(brought(&mut copy).0, vec![(1, 4, 3)]);
        assert_eq!(shown(&copy), "a3z|d");
        assert_eq!(copy.fold(), None);
        // What the program selects meanwhile is not what the composition replaced.
        composed(&mut copy, "x");
        assert!(copy.fold().is_some());
        copy.taken();
        copy.tell(&field("a|3|d"));
        composed(&mut copy, "xy");
        assert!(copy.fold().is_some());
        copy.write(3..5, &[]);
        copy.compose(None);
        assert_eq!(copy.fold(), Some(TextEdit::default()));
        assert_eq!(shown_after(&mut copy), "a|3|d");
    }

    #[test]
    fn an_edit_not_taken_yet_stands_over_the_hosts_word() {
        // The host tells a key's letter, written before it takes what the method composed since.
        let mut copy = FieldCopy::new(&field("|"));
        composed(&mut copy, "k");
        assert!(copy.fold().is_some());
        copy.tell(&field("a|"));
        copy.compose(None);
        assert_eq!(copy.fold(), Some(edit("k", "", None)));
        assert_eq!(brought(&mut copy).0, vec![(0, 0, 1)]);
        assert_eq!(shown(&copy), "ak|");
        // Then its word of before both, again.
        copy.tell(&field("a|"));
        assert_eq!(brought(&mut copy), (vec![], false));
        assert_eq!(shown(&copy), "ak|");
        copy.taken();
        // What the host refused of it is taken back.
        copy.tell(&field("a|"));
        assert_eq!(brought(&mut copy), (vec![(1, 2, 1)], false));
    }

    #[test]
    fn a_line_ends_by_a_line_feed() {
        let mut copy = FieldCopy::new(&field("a|"));
        copy.write(1..1, &units("\r\nb\rc"));
        assert_eq!(copy.fold(), Some(edit("\nb\nc", "", None)));
        assert!(!brought(&mut copy).1);
        assert_eq!(shown(&copy), "a\nb\nc|");
        composed(&mut copy, "d\r\ne");
        assert_eq!(copy.fold(), Some(edit("", "d\ne", Some(3..3))));
        let mut copy = FieldCopy::new(&field("a|b"));
        copy.write(2..2, &units("\r\n"));
        copy.select(1..1);
        assert_eq!(copy.fold().expect("an edit").write_after, "b\n");
        // The host's own stay.
        let mut copy = FieldCopy::new(&field("a\r\n|"));
        copy.write(3..3, &units("b"));
        assert_eq!(copy.fold(), Some(edit("b", "", None)));
    }

    #[test]
    fn a_long_text_slides_without_a_word_of_what_stays() {
        let told = |start, text: &str| TextField {
            start,
            ..field(text)
        };
        let mut copy = FieldCopy::new(&told(10, "日bcd|efgh"));
        // Forward by the first character alone, and back.
        copy.tell(&told(13, "bcd|efgh"));
        assert_eq!(brought(&mut copy), (vec![(0, 1, 0)], false));
        copy.tell(&told(10, "日bcd|efgh"));
        assert_eq!(brought(&mut copy), (vec![(0, 0, 1)], false));
        // Forward again, a letter written, another at the end.
        copy.tell(&told(13, "bcdX|efghi"));
        assert_eq!(brought(&mut copy), (vec![(0, 1, 0), (3, 7, 9)], true));
        assert_eq!(shown(&copy), "bcdX|efghi");
        // Back.
        copy.tell(&told(10, "日bcdX|efghi"));
        assert_eq!(brought(&mut copy), (vec![(0, 0, 1)], false));
        // Elsewhere: all of it is another.
        copy.tell(&told(900, "zz|z"));
        assert_eq!(shown_after(&mut copy), "zz|z");
        copy.tell(&told(0, "|"));
        assert_eq!(shown_after(&mut copy), "|");
    }

    fn shown_after(copy: &mut FieldCopy) -> String {
        let _ = brought(copy);
        shown(copy)
    }

    #[test]
    fn no_place_cuts_a_surrogate_pair() {
        let mut copy = FieldCopy::new(&field("a😀|b"));
        assert_eq!((copy.whole(2..2), copy.whole(1..2)), (3..3, 1..3));
        assert_eq!(copy.whole(0..99), 0..4);
        copy.write(1..2, &units("🎉"));
        let written = copy.fold().expect("an edit");
        assert_eq!((written.delete_before, written.commit.as_str()), (4, "🎉"));
        copy.taken();
        copy.tell(&field("a😀|b"));
        assert_eq!(brought(&mut copy).0, vec![(1, 3, 3)]);
        // From one emoji to another that shares its first half, then its second.
        for other in ["a😁|b", "a🨁|b"] {
            copy.tell(&field(other));
            assert_eq!(brought(&mut copy).0, vec![(1, 3, 3)], "{other}");
        }
        // A clause that the method ends within one, and a host's caret within a character.
        copy.compose(Some(1..3));
        copy.mark(vec![Clause {
            range: 0..1,
            converted: true,
        }]);
        assert_eq!(copy.fold().expect("an edit").marked, Some(0..4));
        let within = TextField {
            anchor: 1,
            focus: 3,
            ..field("é日|")
        };
        assert_eq!(FieldCopy::new(&within).selection(), 0..1);
        // Half a pair written alone takes the place of a character that is none.
        let mut copy = FieldCopy::new(&field("a😀|b"));
        copy.write(3..3, &[0xD83C]);
        assert_eq!(copy.fold().expect("an edit").commit, "\u{FFFD}");
    }

    #[test]
    fn half_a_pair_beside_what_is_composed_stays_out_of_it() {
        // The first half before it, or the second after it.
        for (text, at, composed) in [(0xD83D, 1, 0xDE00), (0xDE00, 0, 0xD83D)] {
            let mut copy = FieldCopy::new(&field("|"));
            copy.write(0..0, &[text]);
            copy.compose(Some(at..at));
            copy.write(at..at, &[composed]);
            copy.mark(vec![Clause {
                range: 0..1,
                converted: true,
            }]);
            let edit = copy.fold().expect("an edit");
            assert_eq!(edit.composing, "\u{FFFD}");
            assert_eq!(edit.marked, Some(0..3));
        }
    }

    #[test]
    fn what_moves_without_a_text_is_told_where_an_edit_says_it() {
        let mut copy = FieldCopy::new(&field("a|b"));
        copy.compose(Some(1..1));
        copy.write(1..1, &units("wxyz"));
        assert_eq!(copy.fold().expect("an edit").marked, Some(4..4));
        // Its caret alone, then its clauses alone, several of them converted.
        copy.select(2..2);
        assert_eq!(copy.fold(), Some(edit("", "wxyz", Some(1..1))));
        let clause = |range, converted| Clause { range, converted };
        copy.mark(vec![
            clause(0..1, false),
            clause(1..2, true),
            clause(2..3, true),
            clause(3..4, false),
        ]);
        assert_eq!(copy.fold().expect("the clauses").marked, Some(1..3));
        assert_eq!(copy.fold(), None, "the same again");
        // A caret put beside what is composed, which no edit says, is told back within it.
        copy.mark(Vec::new());
        copy.select(6..6);
        assert_eq!(copy.fold().expect("no caret").marked, None);
        assert!(copy.reselect(), "it moves");
        assert_eq!(copy.selection(), 5..5);
        assert!(!copy.reselect(), "once");
        // What is written beside it leaves it where it is.
        copy.write(5..6, &units("c"));
        assert_eq!(copy.composition(), Some(1..5));
        // Composed elsewhere, though every text stays the same.
        let mut copy = FieldCopy::new(&field("x|x"));
        assert!(!copy.changed());
        copy.mark(vec![clause(0..1, true)]);
        assert!(!copy.changed(), "nothing is composed");
        composed(&mut copy, "x");
        assert_eq!(copy.fold(), Some(edit("", "x", Some(1..1))));
        copy.compose(Some(0..1));
        copy.select(1..1);
        let elsewhere = TextEdit {
            delete_before: 1,
            write_after: "x".to_owned(),
            ..edit("", "x", Some(1..1))
        };
        assert_eq!(copy.fold(), Some(elsewhere));
    }

    #[test]
    fn a_selection_tells_its_moving_end() {
        let told = |anchor, focus| TextField {
            text: "abc".to_owned(),
            anchor,
            focus,
            ..TextField::default()
        };
        let mut copy = FieldCopy::new(&told(2, 1));
        assert_eq!((copy.selection(), copy.backward()), (1..2, true));
        copy.compose(Some(1..2));
        assert!(!copy.backward(), "a method's own selection");
        assert!(!FieldCopy::new(&told(1, 2)).backward());
    }

    /// A generator of numbers that repeats from its seed: xorshift.
    struct Random(u64);

    impl Random {
        fn below(&mut self, most: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            usize::try_from(self.0 % most.max(1) as u64).expect("small")
        }

        fn text(&mut self) -> String {
            const PIECES: [&str; 5] = ["a", "b", "é", "日", "😀"];
            (0..self.below(4)).map(|_| PIECES[self.below(5)]).collect()
        }

        fn part(&mut self, length: usize) -> Range<usize> {
            let (a, b) = (self.below(length + 1), self.below(length + 1));
            a.min(b)..a.max(b)
        }
    }

    /// A host's field, whole, as characters, which knows nothing of the copy.
    #[derive(Default)]
    struct Host {
        before: Vec<char>,
        selected: Vec<char>,
        composing: String,
        after: Vec<char>,
    }

    impl Host {
        /// Applies `edit` in the contract's order, a character that a count cuts left.
        fn take(&mut self, edit: &TextEdit) {
            let mut bytes = edit.delete_before;
            while let Some(last) = self.before.pop_if(|last| last.len_utf8() <= bytes) {
                bytes -= last.len_utf8();
            }
            let mut bytes = edit.delete_after;
            while let Some(first) = self.after.first().filter(|c| c.len_utf8() <= bytes) {
                bytes -= first.len_utf8();
                self.after.remove(0);
            }
            self.after.splice(..0, edit.write_after.chars());
            let writes = !edit.commit.is_empty() || !edit.composing.is_empty();
            if writes || edit.delete_selection {
                self.selected.clear();
            }
            self.before.extend(edit.commit.chars());
            self.composing.clone_from(&edit.composing);
        }

        fn text(&self) -> String {
            [&self.before, &self.selected, &self.after]
                .into_iter()
                .flatten()
                .collect()
        }

        /// What it tells: a few characters on each side.
        fn field(&self) -> TextField {
            const AROUND: usize = 5;
            let (out, before) = self
                .before
                .split_at(self.before.len().saturating_sub(AROUND));
            let after = &self.after[..self.after.len().min(AROUND)];
            let text = |characters: &[char]| characters.iter().collect::<String>();
            let (before, selected) = (text(before), text(&self.selected));
            TextField {
                start: text(out).len(),
                anchor: before.len(),
                focus: before.len() + selected.len(),
                text: before + &selected + &text(after),
                ..TextField::default()
            }
        }
    }

    /// Tells TSF, whose text is `tsf`, each change of the host's.
    fn bring(copy: &mut FieldCopy, tsf: &mut Vec<u16>, at: &str) {
        while let Some(change) = copy.next_change() {
            assert_eq!(copy.composition(), None, "{at}: told beside a composition");
            let new = copy.units()[change.old.start..change.new_end].to_vec();
            tsf.splice(change.old, new);
            assert_eq!(copy.units(), tsf, "{at}: a change told is the change made");
        }
    }

    #[test]
    fn whatever_tsf_and_the_host_do_their_texts_come_out_alike() {
        for seed in 1..4_000_u64 {
            let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut host = Host::default();
            let mut copy = FieldCopy::new(&host.field());
            // TSF's text as it holds it by what it did and what it was told.
            let mut tsf: Vec<u16> = Vec::new();
            let mut way: Vec<TextEdit> = Vec::new();
            for step in 0..60 {
                let at = format!("seed {seed}, step {step}");
                match random.below(8) {
                    // TSF edits, in several calls.
                    0..=3 => {
                        for _ in 0..=random.below(3) {
                            let length = copy.units().len();
                            match random.below(5) {
                                0 | 1 => {
                                    let (part, with) = (random.part(length), random.text());
                                    let change = copy.write(part, &units(&with));
                                    tsf.splice(change.old, units(&with));
                                }
                                2 => copy.select(random.part(length)),
                                3 => copy.compose(Some(random.part(length))),
                                _ => copy.compose(None),
                            }
                            assert_eq!(copy.units(), tsf, "{at}");
                        }
                    }
                    4 => {
                        let mut whole = host.text();
                        let same = |told: &Held| {
                            let known = &copy.host;
                            (told.start, &told.text, told.selection())
                                == (known.start, &known.text, known.selection())
                        };
                        let known = copy.owed.as_ref().is_none_or(same);
                        let folded = copy.fold();
                        way.extend(folded.clone());
                        // Given to a host up to date: its text is TSF's.
                        if known && way.len() == 1 && folded.is_some() {
                            let told = host.field();
                            let after = told.start + told.text.len();
                            for edit in way.drain(..) {
                                host.take(&edit);
                            }
                            copy.taken();
                            whole.replace_range(told.start..after, "");
                            let mut now: String = host.before.iter().collect();
                            now.push_str(&host.composing);
                            now.extend(&host.after);
                            whole.insert_str(told.start, &String::from_utf16_lossy(&tsf));
                            assert_eq!(now, whole, "{at}");
                        }
                    }
                    // The host takes what it was given, then may tell.
                    5 => {
                        way.extend(copy.fold());
                        for edit in way.drain(..) {
                            host.take(&edit);
                        }
                        copy.taken();
                    }
                    // The person or the program changes the field, where nothing is composed.
                    _ if host.composing.is_empty() => {
                        let text = host.text();
                        let characters: Vec<char> = text.chars().collect();
                        let part = random.part(characters.len());
                        host.before = characters[..part.start].to_vec();
                        host.selected = characters[part.clone()].to_vec();
                        host.after = characters[part.end..].to_vec();
                        if random.below(2) == 0 {
                            host.selected.clear();
                            host.before.extend(random.text().chars());
                        }
                        way.extend(copy.fold());
                        copy.tell(&host.field());
                    }
                    // Beside what is composed, as a program may.
                    _ => {
                        let side = [&mut host.before, &mut host.after];
                        let side = &mut side.into_iter().nth(random.below(2)).expect("two");
                        side.splice(random.part(side.len()), random.text().chars());
                        way.extend(copy.fold());
                        copy.tell(&host.field());
                    }
                }
                if copy.changed() {
                    continue;
                }
                bring(&mut copy, &mut tsf, &at);
                let _ = copy.reselect();
                if !way.is_empty() {
                    continue;
                }
                copy.tell(&host.field());
                bring(&mut copy, &mut tsf, &at);
                let _ = copy.reselect();
                if copy.composition().is_none() {
                    let field = host.field();
                    assert_eq!(host.composing, "", "{at}");
                    assert_eq!(String::from_utf16_lossy(&tsf), field.text, "{at}");
                    assert_eq!(copy.units(), tsf, "{at}");
                }
            }
        }
    }
}
