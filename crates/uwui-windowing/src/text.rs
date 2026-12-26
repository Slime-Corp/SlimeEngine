//! The text that an input method writes in a window's field: what the host tells of the field, what
//! the method asks of it, and the part of a long text that a platform's protocol carries
//! (`docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md`).

use std::ops::Range;

/// The field that takes text in a window, as its input method is told of it
/// ([`Layer::start_text`](crate::Layer::start_text)).
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct TextField {
    /// What it takes.
    pub purpose: TextPurpose,
    /// Whether it takes several lines.
    pub multiline: bool,
    /// The text around its selection, without what the input method composes: the selection and
    /// [`TextField::AROUND`] bytes at most on each side; empty for a secret, whose text the layer
    /// tells no one in any case. The layer tells as much of it as its platform carries.
    pub text: String,
    /// Where `text` starts in the whole field, in bytes: more than zero in a long text alone. Told
    /// so that a platform whose methods hold places in the text keeps them as the part told slides
    /// along it.
    pub start: usize,
    /// Where the selection started, in bytes of `text`.
    pub anchor: usize,
    /// Where its caret is, in bytes of `text`: the anchor's place where nothing is selected.
    pub focus: usize,
    /// The box beside which the input method places its window, the caret's or that of the clause
    /// being converted: its left, its top, its width and its height, in the window's physical
    /// pixels, from its image's top left, as [`Input`](crate::Input).
    pub area: [f32; 4],
}

/// The start of a field in a window ([`Layer::start_text`](crate::Layer::start_text)), which the
/// input method's edits name ([`Input::Text`](crate::Input::Text)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextStart(pub(crate) u64);

impl TextStart {
    /// The start that follows this one: the layer names them in this order, the default naming
    /// none. A host's tests, which have no layer, name theirs so.
    #[must_use]
    pub fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

impl TextField {
    /// The most bytes of text worth telling on each side of the selection: as many as Wayland
    /// carries in all, and more than any input method was seen to read.
    pub const AROUND: usize = 4000;
}

/// Without its text, which the person typed and no log may hold.
impl std::fmt::Debug for TextField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextField")
            .field("purpose", &self.purpose)
            .field("multiline", &self.multiline)
            .field("start", &self.start)
            .field("bytes", &self.text.len())
            .field("area", &self.area)
            .finish_non_exhaustive()
    }
}

/// What a field takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextPurpose {
    /// Any text.
    #[default]
    Text,
    /// A secret, a password. On Wayland, its input method is told so, which neither shows, keeps
    /// nor completes what is typed; on Windows, it has none.
    Secret,
}

/// Who changed a field ([`Layer::update_text`](crate::Layer::update_text)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(
    clippy::exhaustive_enums,
    reason = "the input method, or anything else"
)]
pub enum TextCause {
    /// The input method's own edits alone, or nothing but the box moved.
    InputMethod,
    /// Anything else: a key, the pointer, the program.
    Other,
}

/// An edit of the input method's, made whole, in this order: the text around the selection
/// deleted, and the selection where `delete_selection` says so, `write_after` written after it,
/// `commit` written in place of the selection or of what was composed, then `composing` shown at the
/// caret, in place of the selection too, which is not the field's text yet. Every count is in bytes
/// of UTF-8.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextEdit {
    /// How many bytes to delete before the selection, or before what was composed.
    pub delete_before: usize,
    /// How many to delete after it.
    pub delete_after: usize,
    /// Whether the selected text is deleted: an edit that writes nothing and composes nothing
    /// leaves it otherwise.
    pub delete_selection: bool,
    /// The text written after the selection, or after what was composed, in place of what is
    /// deleted there: the caret stays before it. Empty for none, but where a method composes in the
    /// middle of a word, or writes away from the caret.
    pub write_after: String,
    /// The text written, the caret after it; empty for none.
    pub commit: String,
    /// All that the method composes from now on; empty for nothing.
    pub composing: String,
    /// Where the caret is within `composing`, or, from one byte to another, the clause that the
    /// method converts; none where the caret is hidden. On characters' edges.
    pub marked: Option<Range<usize>>,
}

/// Without its texts, which the person typed and no log may hold.
impl std::fmt::Debug for TextEdit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextEdit")
            .field("delete_before", &self.delete_before)
            .field("delete_after", &self.delete_after)
            .field("delete_selection", &self.delete_selection)
            .field("write_after_bytes", &self.write_after.len())
            .field("commit_bytes", &self.commit.len())
            .field("composing_bytes", &self.composing.len())
            .finish_non_exhaustive()
    }
}

/// The part of `text` that `most` bytes hold around its selection, from `anchor` to its caret at
/// `focus`, and where both lie in it: the selection whole where it fits, as much text on each side
/// as there is room for; else the part of the selection that its caret ends, its other end brought
/// to the part's edge. No character is cut.
#[cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Wayland's protocol alone carries a part of the text told"
    )
)]
pub(crate) fn excerpt(
    text: &str,
    focus: usize,
    anchor: usize,
    most: usize,
) -> (&str, usize, usize) {
    let edge = |mut byte: usize| {
        byte = byte.min(text.len());
        while !text.is_char_boundary(byte) {
            byte -= 1;
        }
        byte
    };
    let (focus, anchor) = (edge(focus), edge(anchor));
    if text.len() <= most {
        return (text, focus, anchor);
    }
    let selected = focus.min(anchor)..focus.max(anchor);
    let (from, to) = match most.checked_sub(selected.len()) {
        Some(room) => {
            let after = (text.len() - selected.end).min(room / 2);
            let before = selected.start.min(room - after);
            let after = (text.len() - selected.end).min(room - before);
            (selected.start - before, selected.end + after)
        }
        None if focus < anchor => (focus, focus + most),
        None => (focus - most, focus),
    };
    // Inwards, so that the part never holds more: an edge of the selection is a character's.
    let from = (from..=to).find(|&byte| text.is_char_boundary(byte));
    let from = from.unwrap_or(focus);
    let to = edge(to).max(from);
    let within = |byte: usize| byte.clamp(from, to) - from;
    (&text[from..to], within(focus), within(anchor))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_fits_is_told_whole() {
        assert_eq!(excerpt("héllo", 3, 0, 6), ("héllo", 3, 0));
        assert_eq!(excerpt("", 0, 0, 0), ("", 0, 0));
        // Places past the text, or inside a character, are brought to a character's edge.
        assert_eq!(excerpt("é", 9, 1, 10), ("é", 2, 0));
    }

    #[test]
    fn a_long_text_is_cut_around_its_selection() {
        let text = "0123456789";
        assert_eq!(excerpt(text, 5, 5, 4), ("3456", 2, 2));
        // The room that one side has no text for goes to the other.
        assert_eq!(excerpt(text, 1, 1, 4), ("0123", 1, 1));
        assert_eq!(excerpt(text, 10, 10, 4), ("6789", 4, 4));
        assert_eq!(excerpt(text, 4, 6, 4), ("3456", 1, 3));
        // A selection longer than the room: the part that its caret ends.
        assert_eq!(excerpt(text, 9, 1, 4), ("5678", 4, 0));
        assert_eq!(excerpt(text, 1, 9, 4), ("1234", 0, 4));
    }

    #[test]
    fn a_cut_falls_on_a_characters_edge_and_never_holds_more() {
        // Characters of one to four bytes, cut everywhere.
        let text = "aé日😀bü本🎉".repeat(3);
        let edges: Vec<usize> = (0..=text.len())
            .filter(|&byte| text.is_char_boundary(byte))
            .collect();
        for &focus in &edges {
            for &anchor in &edges {
                for most in 0..text.len() + 2 {
                    let (part, at, other) = excerpt(&text, focus, anchor, most);
                    assert!(part.len() <= most, "{focus} {anchor} {most}");
                    assert!(part.is_char_boundary(at) && part.is_char_boundary(other));
                    let selected = &text[focus.min(anchor)..focus.max(anchor)];
                    if selected.len() <= most {
                        assert_eq!(&part[at.min(other)..at.max(other)], selected);
                    }
                    // The caret stays beside the text that it was beside.
                    assert!(text[..focus].ends_with(&part[..at]));
                    assert!(text[focus..].starts_with(&part[at..]));
                }
            }
        }
    }

    #[test]
    fn no_text_is_written_in_a_log() {
        let field = TextField {
            text: "my words".to_owned(),
            ..TextField::default()
        };
        let edit = TextEdit {
            write_after: "my words".to_owned(),
            commit: "my words".to_owned(),
            composing: "my words".to_owned(),
            ..TextEdit::default()
        };
        assert!(!format!("{field:?} {edit:?}").contains("words"));
    }
}
