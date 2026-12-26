//! Fields of text and of numbers: what the user types, selects, copies and composes through an
//! input method, kept by the field and read by the program as actions
//! (`docs/adr/0145-text-edited.md`).
//!
//! A field's text is laid out as a label's, by [`Fonts::lay_out`](crate::text::Fonts::lay_out),
//! and parley moves its selection on that layout, by clusters, words and lines, in text of both
//! directions; the field keeps its own text, the text that an input method composes, and its undo.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;

use parley::{Affinity as ParleyAffinity, Cursor, Layout, Selection};
use slime_input::{CursorShape, Ime, Key, KeyEvent, NamedKey};

use super::meaning::{FieldText, RUN_CHARACTERS, RunCharacter, TextRun};
use super::{ElementId, Kind, Ui};
use crate::Rect;
use crate::action::{ActionKind, FieldValue};
use crate::host::{TargetId, TextCause, TextInput, TextUnit};
use crate::shortcuts::{self, Platform};
use crate::text::{Affinity, Alignment, TextBounds, TextLayout, TextPosition};

/// How many edits a field undoes.
const UNDO_DEPTH: usize = 100;

/// What a secret field draws, and screen readers read, for each character that it holds
/// ([`Kind::TextField`]'s `secret`), as GTK, AppKit and the web draw a password.
pub const MASK: char = '\u{2022}';

/// How far the pointer moves, in pixels of the screen, before a press on a field of numbers that
/// does not hold the focus drags its number rather than gives it the focus, and a press on a
/// draggable element drags it rather than presses it.
pub(super) const DRAG_THRESHOLD: f32 = 3.0;

/// What a field keeps between two events.
pub(crate) struct Field {
    /// What it holds, with the text that an input method composes while it composes.
    pub(crate) text: String,
    /// The program's text, as it last gave it, or the text that the field last committed: a field
    /// of numbers' number, as Rust writes it.
    given: String,
    /// The selection, as parley moves it on the layout of `text`; collapsed, the caret.
    selection: Selection,
    /// The selection that an edit leaves, by bytes, an anchor and a focus, set on the layout of
    /// the text that the edit made once it is laid out.
    pending: Option<(usize, usize)>,
    /// The bytes of `text` that an input method composes, not yet committed.
    pub(crate) compose: Option<Range<usize>>,
    /// The input method's cursor within what it composes, by bytes from its start: from one byte to
    /// another, the clause that it converts; none hides the caret. Read only while it composes.
    cursor: Option<(usize, usize)>,
    /// The box of the clause that the input method converts, as `caret`, on its first line.
    clause: Option<Rect>,
    /// Who changed the text without its composition, or the selection, since the host last read the
    /// outputs: told while the field holds the focus.
    pub(super) changed_by: Option<TextCause>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// Whether the last edit was typed, or a step of a drag, which the next typed edit, or the next
    /// step of the drag, joins in one undo.
    typing: bool,
    /// Whether the user changed it since it took the focus, or since its last commit.
    edited: bool,
    /// How far its text is scrolled to keep the caret in view, in pixels of the screen.
    pub(crate) offset: [f32; 2],
    /// The caret's box, in pixels of the surface, as the field was last laid out: where the input
    /// method places its window.
    pub(crate) caret: Rect,
    /// A press on a field of numbers that does not hold the focus, which drags its number once the
    /// pointer moves past [`DRAG_THRESHOLD`].
    drag: Option<Drag>,
    /// The numbers of the runs of its text, as whoever reads what the interface means reads them
    /// ([`TextRun::number`](super::TextRun::number)), the first run's first: a run keeps its number
    /// while the text changes.
    pub(crate) runs: Vec<u64>,
    /// Whether it holds a secret ([`Kind::TextField`]'s `secret`): its text is laid out as its
    /// mask, on which `selection` lies, and it keeps no undo.
    pub(crate) secret: bool,
    /// Whether it ever held a secret: its input method is told a secret even where the program
    /// shows it, as a password that the person asks to see.
    pub(super) was_secret: bool,
}

/// What a field held, which an undo gives back.
struct Snapshot {
    text: String,
    anchor: usize,
    focus: usize,
}

/// A press on a field of numbers.
#[derive(Clone, Copy)]
struct Drag {
    /// Where the pointer pressed, along x, in pixels of the screen, or where it was as the step
    /// last changed.
    x: f32,
    /// The number then.
    value: f64,
    /// Whether the pointer moved past the threshold: the number is dragged.
    moved: bool,
    /// The step that the drag goes by from there, finer or coarser as the modifiers held say.
    step: f64,
}

impl Field {
    /// A field of `kind` holding `text`, its caret at its end.
    pub(crate) fn new(text: String, kind: &Kind) -> Self {
        let end = text.len();
        Self {
            given: text.clone(),
            text,
            selection: Selection::default(),
            pending: Some((end, end)),
            compose: None,
            cursor: None,
            clause: None,
            changed_by: None,
            undo: Vec::new(),
            redo: Vec::new(),
            typing: false,
            edited: false,
            offset: [0.0; 2],
            caret: Rect::default(),
            drag: None,
            runs: Vec::new(),
            secret: is_secret(kind),
            was_secret: is_secret(kind),
        }
    }

    /// The program gives `text`, for a field of `kind`: it replaces what the field holds when it
    /// differs from the later of the text that the program gave before and the one that the field
    /// last committed, and from what the field holds, as the program reads it: a program that
    /// gives back each change keeps the user's spelling of a number and what an input method
    /// composes. The field forgets its undo then, and that the user changed it. Gives whether it
    /// replaced it. A field made secret forgets its undo too, whatever its text, and its selection
    /// is placed again on its mask.
    pub(crate) fn give(&mut self, text: &str, kind: &Kind) -> bool {
        let secret = is_secret(kind);
        if secret != self.secret {
            let (anchor, focus) = self.ends();
            self.secret = secret;
            self.was_secret |= secret;
            self.pending = Some((anchor, focus));
            // What the user types next starts an edit of its own: a secret kept none to join.
            self.typing = false;
            if secret {
                self.undo.clear();
                self.redo.clear();
            }
        }
        if self.given == text {
            return false;
        }
        self.given = text.to_owned();
        if self
            .value(kind)
            .is_some_and(|value| value_text(&value) == text)
        {
            return false;
        }
        self.text = text.to_owned();
        self.compose = None;
        self.undo.clear();
        self.redo.clear();
        self.typing = false;
        self.edited = false;
        self.pending = Some((text.len(), text.len()));
        self.changed_by = Some(TextCause::Other);
        true
    }

    /// The text selected; empty for a caret.
    pub(super) fn selected_text(&self) -> &str {
        &self.text[self.selected()]
    }

    /// The bytes selected, from the first to the last.
    fn selected(&self) -> Range<usize> {
        let (anchor, focus) = self.ends();
        anchor.min(focus)..anchor.max(focus)
    }

    /// The text as the field lays it out: its own, or a secret's mask.
    pub(crate) fn shown(&self) -> Cow<'_, str> {
        if self.secret {
            Cow::Owned(std::iter::repeat_n(MASK, self.text.chars().count()).collect())
        } else {
            Cow::Borrowed(&self.text)
        }
    }

    /// The byte of the text laid out where the byte `byte` of the field's text lies: a secret's
    /// [`MASK`] for each character that starts before it. It slices nothing: a panic's message
    /// would hold the text sliced.
    fn to_shown(&self, byte: usize) -> usize {
        if self.secret {
            self.text
                .char_indices()
                .take_while(|&(at, _)| at < byte)
                .count()
                * MASK.len_utf8()
        } else {
            byte
        }
    }

    /// The byte of the field's text where the byte `byte` of the text laid out lies.
    fn to_text(&self, byte: usize) -> usize {
        if self.secret {
            self.text
                .char_indices()
                .nth(byte / MASK.len_utf8())
                .map_or(self.text.len(), |(at, _)| at)
        } else {
            byte
        }
    }

    /// Sets the selection that an edit left on `layout`, the layout of the text as the field lays
    /// it out.
    fn settle_selection(&mut self, layout: &Layout<()>) {
        if let Some((anchor, focus)) = self.pending.take() {
            self.selection = selection(layout, self.to_shown(anchor), self.to_shown(focus));
        }
    }

    /// Keeps what the field holds to undo the edit that follows, unless it is typed after a typed
    /// one, which joins it. A secret keeps no copy of itself.
    fn remember(&mut self, typing: bool) {
        if !(typing && self.typing) && !self.secret {
            let (anchor, focus) = self.ends();
            self.undo.push(Snapshot {
                text: self.text.clone(),
                anchor,
                focus,
            });
            if self.undo.len() > UNDO_DEPTH {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.typing = typing;
    }

    /// The selection's anchor and focus, by bytes of the field's text.
    pub(super) fn ends(&self) -> (usize, usize) {
        self.pending.unwrap_or((
            self.to_text(self.selection.anchor().index()),
            self.to_text(self.selection.focus().index()),
        ))
    }

    /// Replaces the bytes `range` with `with`, the caret after it, and marks the field edited.
    fn replace(&mut self, range: Range<usize>, with: &str) {
        self.text.replace_range(range.clone(), with);
        let caret = range.start + with.len();
        self.pending = Some((caret, caret));
        self.edited = true;
    }

    /// Takes out the text that an input method composes, the caret where it began; gives where it
    /// began, if it composed any.
    fn uncompose(&mut self) -> Option<usize> {
        let range = self.compose.take()?;
        self.text.replace_range(range.clone(), "");
        self.pending = Some((range.start, range.start));
        Some(range.start)
    }

    /// Keeps what an input method composes as typed text, the caret after it, as a commit of it
    /// would; gives whether it composed.
    fn keep_composed(&mut self) -> bool {
        let Some(range) = self.compose.clone() else {
            return false;
        };
        let composed = self.text[range].to_owned();
        self.insert(&composed, true)
    }

    /// The bytes of `text` that the input method converts, while it marks them in what it
    /// composes.
    fn converted(&self) -> Option<Range<usize>> {
        let (composed, (from, to)) = (self.compose.as_ref()?, self.cursor?);
        (from < to).then(|| composed.start + from..composed.start + to)
    }

    /// The box beside which an input method places its window: the clause's that it converts, else
    /// the caret's.
    pub(super) fn area(&self) -> Rect {
        self.clause.unwrap_or(self.caret)
    }

    /// Replaces the selection, or the text being composed, with `with`, as typing or a paste does;
    /// gives whether that changed the text, the text composed left aside.
    fn insert(&mut self, with: &str, typing: bool) -> bool {
        // The text being composed goes first, so that an undo gives back the text before it.
        let range = match self.uncompose() {
            Some(start) => start..start,
            None => self.selected(),
        };
        if range.is_empty() && with.is_empty() {
            return false;
        }
        self.remember(typing);
        self.replace(range, with);
        true
    }

    /// Deletes the selection, or, collapsed, the bytes `otherwise`; gives whether it deleted any.
    fn delete(&mut self, otherwise: Range<usize>) -> bool {
        let range = match self.selected() {
            range if !range.is_empty() => range,
            _ => otherwise,
        };
        if range.is_empty() {
            return false;
        }
        self.remember(false);
        self.replace(range, "");
        true
    }

    /// Gives back what the field held before its last edit, or after its last undo; gives whether
    /// there was one to give back.
    fn undo(&mut self, redo: bool) -> bool {
        let (anchor, focus) = self.ends();
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(snapshot) = from.pop() else {
            return false;
        };
        to.push(Snapshot {
            text: std::mem::replace(&mut self.text, snapshot.text),
            anchor,
            focus,
        });
        self.compose = None;
        self.pending = Some((snapshot.anchor, snapshot.focus));
        self.typing = false;
        self.edited = true;
        true
    }

    /// Whether it holds what the user typed and has not committed.
    pub(crate) fn is_half_typed(&self) -> bool {
        self.edited || self.compose.is_some()
    }

    /// Commits what the field of `kind` holds, as [`Ui::commit`] says: gives the value committed,
    /// if the user changed it, and whether its text changed, to be laid out again. What an input
    /// method composes is kept as typed.
    pub(crate) fn commit(&mut self, kind: &Kind) -> (Option<FieldValue>, bool) {
        let mut relaid = self.keep_composed();
        let mut committed = None;
        if std::mem::take(&mut self.edited) {
            match self.value(kind) {
                Some(value) => {
                    // An expression shows its result once committed; a number typed keeps the
                    // user's spelling of it.
                    if let FieldValue::Number(number) = value
                        && self.text.trim().parse::<f64>().is_err()
                    {
                        self.text = number_text(number);
                        self.pending = Some((self.text.len(), self.text.len()));
                        relaid = true;
                    }
                    self.given = value_text(&value);
                    committed = Some(value);
                }
                None => {
                    self.text = self.given.clone();
                    self.pending = Some((self.text.len(), self.text.len()));
                    self.undo.clear();
                    self.redo.clear();
                    relaid = true;
                }
            }
        }
        (committed, relaid)
    }

    /// What the field holds, as the program reads it: a field of numbers' number, if its text
    /// reads as an expression of a finite one.
    fn value(&self, kind: &Kind) -> Option<FieldValue> {
        let text = match &self.compose {
            Some(range) => {
                let mut text = self.text.clone();
                text.replace_range(range.clone(), "");
                text
            }
            None => self.text.clone(),
        };
        match kind {
            // An expression, its numbers in units of the field's family.
            Kind::NumberField { units, .. } => {
                super::expression::evaluate(&text, *units).map(FieldValue::Number)
            }
            _ => Some(FieldValue::Text(text)),
        }
    }
}

/// What an input method is told of a field of `kind`. A field of numbers is one of text: its
/// expressions take letters and signs that a keyboard of digits lacks.
pub(crate) fn input_of(kind: &Kind) -> TextInput {
    let mut input = TextInput::default();
    if let Kind::TextField {
        secret, multiline, ..
    } = kind
    {
        input.secret = *secret;
        input.multiline = *multiline;
    }
    input
}

/// Whether a field of `kind` holds a secret.
pub(crate) fn is_secret(kind: &Kind) -> bool {
    matches!(kind, Kind::TextField { secret: true, .. })
}

/// The text that the program gives a field of `kind`; none for an element that is no field.
pub(crate) fn given(kind: &Kind) -> Option<String> {
    match kind {
        Kind::TextField { text, .. } => Some(text.clone()),
        Kind::NumberField {
            value,
            single_precision,
            ..
        } => Some(if *single_precision {
            single_text(*value)
        } else {
            number_text(*value)
        }),
        _ => None,
    }
}

/// `value` as a field of numbers shows it: whole, as Rust writes it.
pub(crate) fn number_text(value: f64) -> String {
    format!("{value}")
}

/// `value`, which a program holds in an `f32`, as a field of numbers shows it: the shortest text
/// that reads back to the nearest `f32`, as Rust writes an `f32`.
fn single_text(value: f64) -> String {
    format!("{}", value as f32)
}

/// The text that the program gives to keep a field as `value` left it.
fn value_text(value: &FieldValue) -> String {
    match value {
        FieldValue::Text(text) => text.clone(),
        FieldValue::Number(number) => number_text(*number),
        FieldValue::Checked(checked) => checked.to_string(),
        FieldValue::Chosen(place) => place.to_string(),
        FieldValue::Color(color) => super::color::hex(*color),
    }
}

/// `value`, a sum of `terms` and their multiples, as a drag or a slider's steps give it, rounded to
/// as many decimals as the term written with the most has, as Rust writes them shortest: what
/// adding them up in binary leaves past them, `0.30000000000000004`, is dropped. Terms of more than
/// 15 decimals, and a value too large to round, leave it as it is.
pub(crate) fn rounded(value: f64, terms: &[f64]) -> f64 {
    let decimals = terms
        .iter()
        .map(|term| {
            number_text(term.abs())
                .split_once('.')
                .map_or(0, |(_, decimals)| decimals.len())
        })
        .max()
        .unwrap_or(0);
    // Past 15 decimals, a power of ten loses what it is meant to keep.
    if decimals > 15 {
        return value;
    }
    let scale = 10f64.powi(decimals as i32);
    let rounded = (value * scale).round() / scale;
    if rounded.is_finite() { rounded } else { value }
}

impl Ui {
    /// The text that the field `id` holds now, as the user left it, the text that an input
    /// method composes included; none for an element that is no field.
    pub fn field_text(&self, id: ElementId) -> Option<&str> {
        self.node(id)?
            .field
            .as_ref()
            .map(|field| field.text.as_str())
    }

    /// Gives the field `id` the text `text`, as a person who replaced all that it holds and
    /// committed would: the text that an input method composes goes, the replacement is one edit,
    /// which the field's undo takes back, then the field commits, the program reading
    /// [`ActionKind::Changed`] then [`ActionKind::Committed`], the same text given again included;
    /// an empty text given to an empty field changes nothing, and is read as nothing. A field of
    /// one line takes a line
    /// break as a space, as a paste does. Gives whether the field took it: not an element that is
    /// no field, nor a field that cannot hold the focus now, disabled, hidden or below a modal
    /// root, nor a field of numbers given a text that reads as no expression of a finite number in
    /// its family of units, `2.5`, `sqrt(2)/2`, `10cm`, which keeps what it holds. A slider takes a text that reads as a finite number, kept within its bounds and on
    /// its steps, the program reading the change, if any, then the commit; two panels, the share of
    /// the first, kept from 0 to 1, which tells the program nothing; a splitter, the share of the two
    /// children beside it that the first is to take, kept so that neither goes below its least
    /// size, the program reading the change, if any, then the commit; a list to choose from, one of
    /// its options, or else the place of one, from 0, the program reading the change and the commit
    /// when the choice changed; a color well, a hexadecimal code, `#ff8000`, the program reading the
    /// change, if any, then the commit. The focus stays where it is. Nothing takes a value while it
    /// waits for the person, nor from an agent what is the person's alone
    /// ([`Element::guarded`](super::Element::guarded)).
    pub fn set_value(&mut self, id: ElementId, text: &str) -> bool {
        if !self.focusable(id) || !self.in_scope(id) || !self.may_change(id) {
            return false;
        }
        let Some(node) = self.node(id) else {
            return false;
        };
        // A slider takes a finite number, kept within its bounds and on its steps; two panels,
        // their first panel's share.
        match node.element.kind {
            Kind::Slider { .. } => {
                return match text.trim().parse::<f64>() {
                    Ok(number) if number.is_finite() => self.set_slider(id, number, true),
                    _ => false,
                };
            }
            Kind::Split { .. } => {
                return match text.trim().parse::<f32>() {
                    Ok(share) if share.is_finite() => self.set_share(id, share),
                    _ => false,
                };
            }
            Kind::Splitter { .. } => {
                return match text.trim().parse::<f32>() {
                    Ok(share) if share.is_finite() => self.set_splitter(id, share, true),
                    _ => false,
                };
            }
            // A list to choose from takes one of its options, or the place of one.
            Kind::Choice { ref options, .. } => {
                let place = options
                    .iter()
                    .position(|option| option.label == text)
                    .or_else(|| text.trim().parse::<usize>().ok());
                return place.is_some_and(|place| self.choose(id, place));
            }
            // A color well takes a hexadecimal code, `#ff8000`.
            Kind::ColorWell { .. } => {
                return super::color::parse_hex(text)
                    .is_some_and(|color| self.commit_color(id, color));
            }
            _ => {}
        }
        let kind = &node.element.kind;
        let multiline = matches!(
            kind,
            Kind::TextField {
                multiline: true,
                ..
            }
        );
        let units = match kind {
            Kind::NumberField { units, .. } => Some(*units),
            _ => None,
        };
        if node.field.is_none()
            || units.is_some_and(|units| super::expression::evaluate(text, units).is_none())
        {
            return false;
        }
        let text = if multiline {
            text.to_owned()
        } else {
            text.replace(['\r', '\n'], " ")
        };
        self.replace_all(id, &text);
        self.commit(id);
        true
    }

    /// Gives the field `id` the text `text` as the person's own, typed and not committed: what the
    /// field holds and what an input method composes are replaced in one edit, the caret at its
    /// end, the program reading [`ActionKind::Changed`]; the field commits it later as it commits
    /// what the person types, by Enter or as the focus leaves it. It brings back, into a field
    /// that the program made in the place of another, what the person typed there, which the field
    /// that went gave as [`ActionKind::Committed`]
    /// (`docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md`).
    /// Gives whether `id` is a field of text, and not the person's alone within an agent's origin
    /// ([`Ui::as_origin`]).
    pub fn restore_typed(&mut self, id: ElementId, text: &str) -> bool {
        if !self.agent_reaches(id)
            || !self
                .node(id)
                .is_some_and(|node| matches!(node.element.kind, Kind::TextField { .. }))
        {
            return false;
        }
        self.replace_all(id, text);
        true
    }

    /// Replaces all that the field `id` holds with `text`, in one edit, as typed.
    /// What an input method composed goes, and its input with it: what it composes next would land
    /// in the new text.
    fn replace_all(&mut self, id: ElementId, text: &str) {
        if self.composes(id) {
            self.input_ended(id);
        }
        self.edit_text(id, |field, _| {
            field.uncompose();
            field.pending = Some((0, field.text.len()));
            field.insert(text, false)
        });
    }

    /// Selects the bytes of the field `id` from `anchor` to `focus`, as the pointer or the keys
    /// would, each moved back to the start of the character that it falls in, and kept within the
    /// text; collapsed, it places the caret. Gives whether `id` is a field, whether or not it could
    /// hold the focus now: the caller checks that it takes
    /// [`ElementAction::SetValue`](super::ElementAction::SetValue) when a person's rules apply.
    /// The focus stays where it is.
    pub fn select_text(&mut self, id: ElementId, anchor: usize, focus: usize) -> bool {
        self.leave_composition(id);
        self.edit_field(id, |field, layout| {
            let start = |byte: usize| {
                let mut byte = byte.min(field.text.len());
                while !field.text.is_char_boundary(byte) {
                    byte -= 1;
                }
                byte
            };
            let (anchor, focus) = (start(anchor), start(focus));
            field.selection = selection(layout, field.to_shown(anchor), field.to_shown(focus));
            field.typing = false;
        })
        .is_some()
    }

    /// The text of the field `id` as a screen reader reads it: its runs, line by line, and its
    /// selection, laid out as the field draws it, from its box as last laid out. A run that the
    /// field did not have before is given a number never given before, which it keeps. None for an
    /// element that is no field, and for a secret field, whose characters no reader takes apart.
    pub fn field_runs(&mut self, id: ElementId) -> Option<FieldText> {
        if self.node(id)?.field.as_ref()?.secret {
            return None;
        }
        let (layout, origin) = self.field_layout(id)?;
        let field = self.node(id)?.field.as_ref()?;
        let (anchor, focus) = field.ends();
        let mut runs = text_runs(&layout, origin);
        let field = self.node_mut(id)?.field.as_mut()?;
        let mut numbers = std::mem::take(&mut field.runs);
        while numbers.len() < runs.len() {
            numbers.push(self.number());
        }
        for (run, &number) in runs.iter_mut().zip(&numbers) {
            run.number = number;
        }
        self.node_mut(id)?.field.as_mut()?.runs = numbers;
        Some(FieldText {
            anchor: place_in(&runs, anchor),
            focus: place_in(&runs, focus),
            runs,
        })
    }

    /// The shape that the pointer takes where it is: the I-beam over a field of text and over a
    /// field of numbers that holds the focus, the arrows of a drag over one that does not, or
    /// while one is dragged; the arrow elsewhere.
    pub(super) fn cursor(&self, t: TargetId) -> CursorShape {
        // Over an edge of the window's frame: its arrows.
        if let Some([x, y]) = self.interaction.of(t).pointer
            && let Some(shape) = self.frame_cursor(t, x, y)
        {
            return shape;
        }
        if let Some(captured) = self.interaction.of(t).captured
            && self
                .node(captured)
                .and_then(|node| node.field.as_ref())
                .is_some_and(|field| field.drag.is_some_and(|drag| drag.moved))
        {
            return CursorShape::ResizeHorizontal;
        }
        // Over the handle between two panels or a splitter, or while it is dragged: the arrows
        // along it.
        let split = self.interaction.of(t).captured.or_else(|| {
            self.pointer_target(t, |kind| {
                matches!(kind, Kind::Split { .. } | Kind::Splitter { .. })
            })
        });
        if let Some(Kind::Split { side_by_side, .. } | Kind::Splitter { side_by_side, .. }) = split
            .and_then(|id| self.node(id))
            .map(|node| &node.element.kind)
        {
            return if *side_by_side {
                CursorShape::ResizeHorizontal
            } else {
                CursorShape::ResizeVertical
            };
        }
        let over = self.pointer_target(t, |kind| {
            matches!(kind, Kind::TextField { .. } | Kind::NumberField { .. })
        });
        match over.and_then(|id| Some((id, self.node(id)?))) {
            Some((_, node)) if matches!(node.element.kind, Kind::TextField { .. }) => {
                CursorShape::Text
            }
            Some((id, _)) if self.interaction.of(t).focus == Some(id) => CursorShape::Text,
            Some(_) => CursorShape::ResizeHorizontal,
            None => CursorShape::Default,
        }
    }

    /// What [`Input::InputMethod`](crate::host::Input::InputMethod) does; gives whether a field
    /// took it: not the edit of an input that ended since the host last read the outputs, which the
    /// host has not ended yet for its method.
    pub(super) fn ime_input(&mut self, t: TargetId, ime: &Ime) -> bool {
        let Some(focus) = self.focused_field(t) else {
            return false;
        };
        if matches!(ime, Ime::Disabled) {
            self.end_composition(focus);
            return true;
        }
        if self.interaction.of(t).told.ends() {
            return false;
        }
        let one_line = self.of_one_line(focus);
        let taken = |text: &str| written(text, one_line);
        self.edit_by_method(focus, |field| match ime {
            Ime::Preedit { text, cursor } => {
                let text = taken(text);
                let mut changed = false;
                let start = match field.uncompose() {
                    Some(start) => start,
                    // An empty composition where none was, which input methods send before each
                    // commit, changes nothing.
                    None if text.is_empty() => return false,
                    None => {
                        // A composition that starts over a selection deletes it, as typing does:
                        // an edit, which the commit joins.
                        let selected = field.selected();
                        if !selected.is_empty() {
                            field.remember(false);
                            field.replace(selected.clone(), "");
                            field.typing = true;
                            changed = true;
                        }
                        selected.start
                    }
                };
                field.text.insert_str(start, &text);
                field.compose = (!text.is_empty()).then(|| start..start + text.len());
                // The method's cursor kept within its text, at the start of the character that it
                // falls in: a method may give any byte.
                let within = |byte: usize| {
                    let mut byte = byte.min(text.len());
                    while !text.is_char_boundary(byte) {
                        byte -= 1;
                    }
                    byte
                };
                field.cursor = cursor.map(|(from, to)| (within(from), within(to)));
                let caret = start + field.cursor.map_or(text.len(), |(_, end)| end);
                field.pending = Some((caret, caret));
                changed
            }
            Ime::Commit(text) => field.insert(&taken(text), true),
            Ime::Enabled => false,
            // An event of input methods that `slime-input` gained changes no field yet.
            _ => false,
        });
        true
    }

    /// Whether the field `id` is of one line.
    fn of_one_line(&self, id: ElementId) -> bool {
        let input = self.node(id).map(|node| input_of(&node.element.kind));
        input.is_some_and(|input| !input.multiline)
    }

    /// What [`Input::EditAround`](crate::host::Input::EditAround) does; gives whether a field took
    /// it, as [`Ui::ime_input`].
    pub(super) fn edit_around(
        &mut self,
        t: TargetId,
        [before, after]: [usize; 2],
        selection: bool,
        write_after: &str,
        unit: TextUnit,
    ) -> bool {
        let Some(focus) = self.focused_field(t) else {
            return false;
        };
        if self.interaction.of(t).told.ends() {
            return false;
        }
        let write_after = written(write_after, self.of_one_line(focus));
        self.edit_by_method(focus, |field| {
            // As winit asks it: what the input method composes taken out, the text around edited,
            // what it composes put back, so that an undo gives back the text without it.
            let composed = field.compose.clone().map(|range| {
                let (_, caret) = field.ends();
                // The caret lies before it where its first character joins the one before.
                (
                    field.text[range.clone()].to_owned(),
                    caret.saturating_sub(range.start),
                )
            });
            field.uncompose();
            let (anchor, caret) = field.ends();
            let kept = field.selected();
            let from =
                kept.start - whole_characters(field.text[..kept.start].chars().rev(), before, unit);
            let to = kept.end + whole_characters(field.text[kept.end..].chars(), after, unit);
            let selection = selection && !kept.is_empty();
            let edited = selection || from != kept.start || field.text[kept.end..to] != write_after;
            if edited {
                field.remember(true);
                field.text.replace_range(kept.end..to, &write_after);
                if selection {
                    field.text.replace_range(kept.clone(), "");
                }
                field.text.replace_range(from..kept.start, "");
                field.edited = true;
            }
            let shift = kept.start - from;
            field.pending = Some(if selection {
                (from, from)
            } else {
                (anchor - shift, caret - shift)
            });
            if let Some((text, caret)) = composed {
                let start = kept.start - shift;
                field.text.insert_str(start, &text);
                field.compose = Some(start..start + text.len());
                field.pending = Some((start + caret, start + caret));
            }
            edited
        });
        true
    }

    /// Runs `edit`, an edit of the input method, on the field `id` as [`Ui::edit_text`] does. The
    /// host is told that the method changed the text around the caret where `edit` gives so, and
    /// where nothing else did since it last read.
    fn edit_by_method(&mut self, id: ElementId, edit: impl FnOnce(&mut Field) -> bool) {
        let mut before = None;
        let mut changed = false;
        self.edit_text(id, |field, _| {
            before = field.changed_by;
            changed = edit(field);
            changed
        });
        if let Some(field) = self.node_mut(id).and_then(|node| node.field.as_mut()) {
            field.changed_by = before.or(changed.then_some(TextCause::InputMethod));
        }
    }

    /// Commits the field `id`, as Enter, the focus leaving, the release of a drag or an agent's
    /// `Accept` does: the text that an input method composes is kept as typed, and what the field
    /// holds reaches the queue as [`ActionKind::Committed`] if the user changed it since it took the
    /// focus or since its last commit; the program's text is compared with it from then on
    /// ([`Kind::TextField`]). A field of numbers whose text reads as no number shows again the
    /// number that the program gave or that it last committed, the later of the two, and gives
    /// none. A field that [takes no action yet](Ui::may_change) keeps what was typed, not committed:
    /// a later commit gives it.
    pub(crate) fn commit(&mut self, id: ElementId) {
        if !self.agent_reaches(id) {
            return;
        }
        // Before the wait is asked about: the field may be losing the focus, which its input
        // method does not outlive.
        self.leave_composition(id);
        if !self.may_change(id) {
            return;
        }
        let Some(node) = self.node_mut(id) else {
            return;
        };
        let Some(field) = node.field.as_mut() else {
            return;
        };
        let (committed, relaid) = field.commit(&node.element.kind);
        if relaid {
            self.mark_layout(id);
            self.mark_paint(id);
            self.mark_meaning(id);
            if let Some(field) = self.node_mut(id).and_then(|node| node.field.as_mut()) {
                field.changed_by = Some(TextCause::Other);
            }
        }
        if let Some(value) = committed {
            self.queue(Some(id), ActionKind::Committed(value));
        }
    }

    /// A key reached the field `id`, which holds the focus: gives whether the field took it. It
    /// takes what it types and edits with, a dead key and a key that the engine does not name,
    /// which type through an input method, and leaves Tab, Escape, the keys that it has no use
    /// for and, in a field of one line, the up and down arrows, but ⌘ and them on macOS, which go
    /// to the text's ends, to the focus and the shortcuts.
    /// While
    /// an input method composes, the keys that reach the field are the input method's: it takes
    /// them all, and edits with none.
    pub(crate) fn field_key(&mut self, id: ElementId, event: &KeyEvent) -> bool {
        let t = self.input_target(id);
        let Some(node) = self.node(id) else {
            return false;
        };
        if node
            .field
            .as_ref()
            .is_some_and(|field| field.compose.is_some())
        {
            return true;
        }
        let multiline = matches!(
            node.element.kind,
            Kind::TextField {
                multiline: true,
                ..
            }
        );
        let secret = is_secret(&node.element.kind);
        let modifiers = self.interaction.of(t).modifiers;
        let platform = self.interaction.platform;
        let shift = modifiers.shift;
        // The platform's modifier of shortcuts, Ctrl or ⌘, which copies, pastes and undoes, and its
        // modifier of words, Ctrl or Option, which moves and deletes by words.
        let primary = platform.primary_held(modifiers);
        let word = platform.word_held(modifiers);
        let mac = platform == Platform::Mac;
        // The letter of a chord, as shortcuts read it.
        let letter = match &event.logical {
            Key::Character(character) if character.is_ascii() => character.to_lowercase(),
            Key::Character(_) => shortcuts::position_letter(event).unwrap_or_default(),
            _ => String::new(),
        };
        if primary {
            match letter.as_str() {
                "a" => {
                    self.edit_field(id, |field, layout| {
                        field.selection = Selection::new(
                            Cursor::from_byte_index(layout, 0, ParleyAffinity::Downstream),
                            Cursor::from_byte_index(
                                layout,
                                field.to_shown(field.text.len()),
                                ParleyAffinity::Upstream,
                            ),
                        );
                        field.typing = false;
                    });
                    return true;
                }
                "c" | "x" | "v" => {
                    self.clipboard_key(id, &letter);
                    return true;
                }
                // Redo is Shift and Z, or Y, as Primary gives them (ADR-0145).
                "z" | "y" => {
                    let redo = letter == "y" || shift;
                    self.edit_text(id, |field, _| field.undo(redo));
                    return true;
                }
                _ => {}
            }
        }
        if let Key::Named(named) = &event.logical {
            type Move = fn(&Selection, &Layout<()>, bool) -> Selection;
            let moved: Option<Move> = match named {
                // A secret's words would tell what it holds: a word is the whole of it.
                NamedKey::ArrowLeft if word && secret => Some(Selection::line_start),
                NamedKey::ArrowRight if word && secret => Some(Selection::line_end),
                NamedKey::ArrowLeft if word => Some(Selection::previous_visual_word),
                // ⌘ and an arrow go to the line's ends on macOS, and up or down to the text's.
                NamedKey::ArrowLeft if mac && primary => Some(Selection::line_start),
                NamedKey::ArrowLeft => Some(Selection::previous_visual),
                NamedKey::ArrowRight if word => Some(Selection::next_visual_word),
                NamedKey::ArrowRight if mac && primary => Some(Selection::line_end),
                NamedKey::ArrowRight => Some(Selection::next_visual),
                NamedKey::ArrowUp if mac && primary => Some(text_start),
                NamedKey::ArrowDown if mac && primary => Some(text_end),
                NamedKey::ArrowUp if multiline => Some(Selection::previous_line),
                NamedKey::ArrowDown if multiline => Some(Selection::next_line),
                NamedKey::Home if primary && !mac => Some(text_start),
                NamedKey::Home => Some(Selection::line_start),
                NamedKey::End if primary && !mac => Some(text_end),
                NamedKey::End => Some(Selection::line_end),
                _ => None,
            };
            if let Some(moved) = moved {
                self.edit_field(id, |field, layout| {
                    field.selection = moved(&field.selection, layout, shift);
                    field.typing = false;
                });
                return true;
            }
            match named {
                NamedKey::Backspace | NamedKey::Delete => {
                    let back = *named == NamedKey::Backspace;
                    self.edit_text(id, |field, layout| {
                        let caret = field.selection.focus();
                        let other = match (back, word) {
                            (true, true) if secret => 0,
                            (false, true) if secret => field.to_shown(field.text.len()),
                            (true, true) => caret.previous_logical_word(layout).index(),
                            (true, false) => caret
                                .upstream_cluster(layout)
                                .map_or(caret.index(), |cluster| cluster.text_range().start),
                            (false, true) => caret.next_logical_word(layout).index(),
                            (false, false) => caret
                                .downstream_cluster(layout)
                                .map_or(caret.index(), |cluster| cluster.text_range().end),
                        };
                        let (from, to) = (caret.index().min(other), caret.index().max(other));
                        field.delete(field.to_text(from)..field.to_text(to))
                    });
                    return true;
                }
                NamedKey::Enter if multiline && !primary => {
                    self.edit_text(id, |field, _| field.insert("\n", true));
                    return true;
                }
                NamedKey::Enter => {
                    self.commit(id);
                    return true;
                }
                _ => {}
            }
        }
        // Text typed: without the modifiers of shortcuts, as the platform has them (Ctrl and Alt
        // held together type as AltGr does on Windows, and Option types on macOS).
        let typed = event
            .text
            .as_deref()
            .filter(|text| !text.is_empty() && !text.chars().any(char::is_control));
        if let Some(text) = typed
            && platform.types(modifiers)
        {
            let text = text.to_owned();
            self.edit_text(id, |field, _| field.insert(&text, true));
            return true;
        }
        // The keys that type through an input method without text of their own: a dead key, which
        // the key after it combines with, and one that the engine does not name, with which an
        // input method begins to compose on Windows, before it says so.
        matches!(event.logical, Key::Dead(_) | Key::Unidentified)
    }

    /// The pointer pressed on the field `id`, at `x` and `y` in pixels of the surface, `shift`
    /// held or not: a field of text, or of numbers that holds the focus, takes the focus and
    /// places its caret there, or extends its selection; a field of numbers that does not hold
    /// it, or whose prefix the press falls on while no input method composes in it, waits to see
    /// whether the press drags its number.
    pub(crate) fn field_press(&mut self, id: ElementId, x: f32, y: f32, shift: bool) {
        let t = self.input_target(id);
        let number = self
            .node(id)
            .is_some_and(|node| matches!(node.element.kind, Kind::NumberField { .. }));
        // Its prefix drags its number, whether or not it holds the focus, unless an input method
        // composes in it, which the drag's text would cut.
        let composing = self
            .node(id)
            .and_then(|node| node.field.as_ref())
            .is_some_and(|field| field.compose.is_some());
        let on_prefix = !composing
            && self
                .prefix_area(id)
                .is_some_and(|area| super::interact::inside(area, x, y));
        if number && (self.interaction.of(t).focus != Some(id) || on_prefix) {
            let value = self.field_number(id);
            if let Some(field) = self.node_mut(id).and_then(|node| node.field.as_mut()) {
                field.drag = Some(Drag {
                    x,
                    value,
                    moved: false,
                    step: 0.0,
                });
                field.typing = false;
            }
            return;
        }
        self.focus_on(t, Some(id));
        self.place_caret(id, x, y, shift);
    }

    /// The pointer moved to `x` and `y` while the field `id` holds it: a drag selects, or, on a
    /// field of numbers past the threshold, changes the number by its step for each logical pixel.
    pub(crate) fn field_drag(&mut self, id: ElementId, x: f32, y: f32) {
        let t = self.input_target(id);
        let scale = self.scale_of(id);
        let Some(node) = self.node_mut(id) else {
            return;
        };
        let step = match node.element.kind {
            Kind::NumberField { step, .. } => step,
            _ => 0.0,
        };
        let Some(field) = node.field.as_mut() else {
            return;
        };
        let Some(drag) = field.drag.as_mut() else {
            self.place_caret(id, x, y, true);
            return;
        };
        if !drag.moved && (x - drag.x).abs() < DRAG_THRESHOLD {
            return;
        }
        if !self.may_change(id) {
            return;
        }
        let Some(drag) = self
            .node_mut(id)
            .and_then(|node| node.field.as_mut()?.drag.as_mut())
        else {
            return;
        };
        drag.moved = true;
        // A method may have begun to compose since the press: the drag's text takes the place of
        // all that the field holds.
        self.leave_composition(id);
        // Finer with Shift, coarser with Control.
        let modifiers = self.interaction.of(t).modifiers;
        let step = if modifiers.shift {
            step / 10.0
        } else if modifiers.control {
            step * 10.0
        } else {
            step
        };
        let Some(field) = self.node_mut(id).and_then(|node| node.field.as_mut()) else {
            return;
        };
        let Some(drag) = field.drag.as_mut() else {
            return;
        };
        // A modifier held or let go goes on from the number that the drag reached, by the new
        // step, rather than going back over the way with it.
        if drag.step != step {
            if drag.step != 0.0 {
                let steps = ((x - drag.x) / scale).round() as f64;
                drag.value = rounded(drag.value + steps * drag.step, &[drag.value, drag.step]);
                drag.x = x;
            }
            drag.step = step;
        }
        let steps = ((x - drag.x) / scale).round() as f64;
        let text = number_text(rounded(drag.value + steps * step, &[drag.value, step]));
        if text == field.text {
            return;
        }
        // The steps of one drag, one undo.
        field.remember(true);
        field.pending = Some((text.len(), text.len()));
        field.text = text;
        field.edited = true;
        field.changed_by = Some(TextCause::Other);
        self.mark_layout(id);
        self.mark_paint(id);
        self.mark_meaning(id);
        self.changed(id);
    }

    /// The pointer let go of the field `id`, which held it: a drag of a field of numbers commits
    /// its number; a press that did not drag gives the field the focus, its caret where it was,
    /// when the pointer is let go over the field, and nothing elsewhere, as a button.
    pub(crate) fn field_release(&mut self, id: ElementId, x: f32, y: f32) {
        let t = self.input_target(id);
        match self.field_let_go(id) {
            Some(drag) if drag.moved => self.commit(id),
            Some(_) if self.pointer_target(t, Kind::takes_pointer) == Some(id) => {
                self.focus_on(t, Some(id));
                self.place_caret(id, x, y, false);
            }
            _ => {}
        }
    }

    /// The next press came without the release of the one on the field `id`: a drag of its number
    /// commits what it gave, as its release would.
    pub(crate) fn field_press_lost(&mut self, id: ElementId) {
        if self.field_let_go(id).is_some_and(|drag| drag.moved) {
            self.commit(id);
        }
    }

    /// Forgets the press on the field `id`; gives the drag that it began, for a field of numbers.
    fn field_let_go(&mut self, id: ElementId) -> Option<Drag> {
        let field = self.node_mut(id)?.field.as_mut()?;
        field.typing = false;
        field.drag.take()
    }

    /// Places the caret of the field `id` at `x` and `y`, in pixels of the surface, or extends its
    /// selection there.
    fn place_caret(&mut self, id: ElementId, x: f32, y: f32, extend: bool) {
        self.leave_composition(id);
        let Some(origin) = self.field_origin(id) else {
            return;
        };
        let (x, y) = (x - origin[0], y - origin[1]);
        self.edit_field(id, |field, layout| {
            field.selection = if extend {
                field.selection.extend_to_point(layout, x, y)
            } else {
                Selection::from_point(layout, x, y)
            };
            field.typing = false;
        });
    }

    /// The field that holds `t`'s focus, if one does.
    pub(crate) fn focused_field(&self, t: TargetId) -> Option<ElementId> {
        let focus = self.interaction.of(t).focus?;
        self.node(focus)?.field.as_ref().map(|_| focus)
    }

    /// The number that the field of numbers `id` holds, or the program's where its text reads as
    /// none.
    fn field_number(&self, id: ElementId) -> f64 {
        let Some(node) = self.node(id) else {
            return 0.0;
        };
        let given = match node.element.kind {
            Kind::NumberField { value, .. } => value,
            _ => 0.0,
        };
        match node
            .field
            .as_ref()
            .and_then(|field| field.value(&node.element.kind))
        {
            Some(FieldValue::Number(number)) => number,
            _ => given,
        }
    }

    /// Runs `edit` on the field `id` as [`Ui::edit_field`] does, and queues what the field holds
    /// then when `edit` gives that it changed it.
    fn edit_text(&mut self, id: ElementId, edit: impl FnOnce(&mut Field, &Layout<()>) -> bool) {
        if self.edit_field(id, edit) == Some(true) {
            self.changed(id);
        }
    }

    /// Ends what an input method composes in the field `id`, before the selection moves out of
    /// it, or a text comes in that the method did not compose: kept as typed, its input ends, the
    /// host told that it starts again ([`Ui::outputs`]), as a press on a platform's own field ends
    /// it.
    pub(super) fn leave_composition(&mut self, id: ElementId) {
        if self.end_composition(id) {
            self.input_ended(id);
        }
    }

    /// Whether an input method composes in the field `id`.
    fn composes(&self, id: ElementId) -> bool {
        self.node(id)
            .and_then(|node| node.field.as_ref())
            .is_some_and(|field| field.compose.is_some())
    }

    /// The input of the field `id` ends, and starts again if the field still takes text, which the
    /// host is told ([`Ui::outputs`]).
    pub(super) fn input_ended(&mut self, id: ElementId) {
        let t = self.input_target(id);
        self.interaction.of_mut(t).told.input_ended();
    }

    /// Keeps what an input method composes in the field `id` as typed text, the caret after it,
    /// as a commit of it would; gives whether it composed.
    fn end_composition(&mut self, id: ElementId) -> bool {
        if !self.composes(id) {
            return false;
        }
        self.edit_text(id, |field, _| field.keep_composed());
        true
    }

    /// Deletes what the field `id` selects, as a cut does: one edit.
    pub(super) fn delete_selection(&mut self, id: ElementId) {
        self.edit_text(id, |field, _| field.delete(0..0));
    }

    /// Puts `text` in the field `id` in place of its selection, as a paste does: one edit.
    pub(super) fn insert_pasted(&mut self, id: ElementId, text: &str) {
        self.edit_text(id, |field, _| field.insert(text, false));
    }

    /// Queues what the field `id` holds as [`ActionKind::Changed`], unless it reads as nothing.
    fn changed(&mut self, id: ElementId) {
        let Some(node) = self.node(id) else {
            return;
        };
        let value = node
            .field
            .as_ref()
            .and_then(|field| field.value(&node.element.kind));
        if let Some(value) = value {
            self.queue(Some(id), ActionKind::Changed(value));
        }
    }

    /// The layout of what the field `id` holds, as it draws it, and where its origin lies, in
    /// pixels of the surface.
    pub(crate) fn field_layout(&mut self, id: ElementId) -> Option<(Arc<TextLayout>, [f32; 2])> {
        let scale = self.scale_of(id);
        let node = self.node(id)?;
        let field = node.field.as_ref()?;
        let multiline = matches!(
            node.element.kind,
            Kind::TextField {
                multiline: true,
                ..
            }
        );
        let content = node.content_box();
        let bounds = if multiline {
            TextBounds::width(content.width / scale)
        } else {
            TextBounds::default()
        };
        let text = field.shown().into_owned();
        let offset = field.offset;
        let style = node.style.text.style.clone();
        let layout = self
            .texts
            .get(&mut self.fonts, &text, &style, scale, bounds)
            .clone();
        if multiline {
            return Some((layout, [content.x - offset[0], content.y - offset[1]]));
        }
        // One line, laid out as wide as its text, placed across its box as its alignment says,
        // from the end of a text written from right to left, the caret's width kept in the box,
        // and in the middle of its height, as a button's label.
        let room = (content.width - layout.width() - scale.max(1.0)).max(0.0);
        let x = match (style.alignment, layout.is_right_to_left()) {
            (Alignment::Center, _) => room / 2.0,
            (Alignment::End, false) | (Alignment::Start | Alignment::Justify, true) => room,
            _ => 0.0,
        };
        let y = (content.height - layout.height()) / 2.0;
        Some((
            layout,
            [content.x + x - offset[0], content.y + y - offset[1]],
        ))
    }

    /// Where the text of the field `id` starts, in pixels of the surface.
    fn field_origin(&mut self, id: ElementId) -> Option<[f32; 2]> {
        self.field_layout(id).map(|(_, origin)| origin)
    }

    /// Runs `edit` on the field `id`, with the layout of what it holds; then lays out again what
    /// it holds, if `edit` changed it, sets the selection that the edit left, scrolls the text to
    /// keep the caret in view, and marks the field drawn again, and laid out again for a new text.
    /// Gives what `edit` gives; none for an element that is no field.
    fn edit_field<R>(
        &mut self,
        id: ElementId,
        edit: impl FnOnce(&mut Field, &Layout<()>) -> R,
    ) -> Option<R> {
        let (layout, _) = self.field_layout(id)?;
        let field = self.node_mut(id)?.field.as_mut()?;
        field.settle_selection(layout.shown_layout());
        let before = field.text.len();
        let result = edit(field, layout.shown_layout());
        field.changed_by = Some(TextCause::Other);
        let relaid = field.pending.is_some() || field.text.len() != before;
        if relaid {
            self.mark_layout(id);
        }
        self.settle_field(id);
        self.mark_paint(id);
        // Its text or its selection, which whoever reads it without seeing it follows.
        self.mark_meaning(id);
        Some(result)
    }

    /// Sets the selection that an edit of the field `id` left, on the layout of its new text, and
    /// scrolls its text to keep the caret in view, from the field's box as last laid out; a field
    /// that does not hold the focus shows the start of its text.
    pub(crate) fn settle_field(&mut self, id: ElementId) {
        let t = self.input_target(id);
        let scale = self.scale_of(id);
        let focused = self.interaction.of(t).focus == Some(id);
        let Some((layout, origin)) = self.field_layout(id) else {
            return;
        };
        let Some(node) = self.node_mut(id) else {
            return;
        };
        let multiline = matches!(
            node.element.kind,
            Kind::TextField {
                multiline: true,
                ..
            }
        );
        let content = node.content_box();
        let Some(field) = node.field.as_mut() else {
            return;
        };
        field.settle_selection(layout.shown_layout());
        let focus = field.selection.focus();
        let position = if focused {
            TextPosition {
                index: focus.index(),
                affinity: match focus.affinity() {
                    ParleyAffinity::Downstream => Affinity::Downstream,
                    ParleyAffinity::Upstream => Affinity::Upstream,
                },
            }
        } else {
            TextPosition {
                index: 0,
                affinity: Affinity::Downstream,
            }
        };
        let caret = layout.caret(position);
        // Where the caret would be, the text not scrolled: the caret, as wide as it is drawn, kept
        // within the box; a single line, in the middle of its box, does not scroll up and down.
        let unscrolled = [origin[0] + field.offset[0], origin[1] + field.offset[1]];
        let axes = if multiline { 2 } else { 1 };
        if !multiline {
            field.offset[1] = 0.0;
        }
        for (axis, offset) in field.offset.iter_mut().enumerate().take(axes) {
            let (at, size, extent, room) = match axis {
                0 => (
                    caret.x,
                    caret.width.max(scale.max(1.0)),
                    layout.width(),
                    content.width,
                ),
                _ => (caret.y, caret.height, layout.height(), content.height),
            };
            if at - *offset < 0.0 {
                *offset = at;
            } else if at + size - *offset > room {
                *offset = at + size - room;
            }
            *offset = offset.clamp(0.0, (extent + size - room).max(0.0));
        }
        field.caret = Rect::new(
            unscrolled[0] - field.offset[0] + caret.x,
            unscrolled[1] - field.offset[1] + caret.y,
            caret.width,
            caret.height,
        );
        let clause = field
            .converted()
            .map(|range| layout.selection(field.to_shown(range.start)..field.to_shown(range.end)));
        field.clause = clause.and_then(|boxes| boxes.first().copied()).map(|rect| {
            Rect::new(
                unscrolled[0] - field.offset[0] + rect.x,
                unscrolled[1] - field.offset[1] + rect.y,
                rect.width,
                rect.height,
            )
        });
    }

    /// Marks `id` drawn again.
    pub(crate) fn mark_paint(&mut self, id: ElementId) {
        if let Some(node) = self.node_mut(id) {
            node.changed.paint = true;
            let drawn_on = node.drawn_on;
            self.changed_on(drawn_on);
        }
    }

    /// What a field draws, besides its box: the selection's fill, its text, the line under what an
    /// input method composes, twice as thick under the clause that it converts, and, while it holds
    /// the focus, its caret, but where an input method hides it, each cut to its content box.
    pub(crate) fn field_primitives(&mut self, id: ElementId) -> Vec<crate::display::Primitive> {
        let t = self.input_target(id);
        use crate::display::{BoxPrimitive, Primitive, TextPrimitive};

        let focused = self.interaction.of(t).focus == Some(id);
        let scale = self.scale_of(id);
        let Some((layout, origin)) = self.field_layout(id) else {
            return Vec::new();
        };
        let Some(node) = self.node(id) else {
            return Vec::new();
        };
        let Some(field) = node.field.as_ref() else {
            return Vec::new();
        };
        let look = &node.style.text;
        let shifted = |rect: Rect| {
            Rect::new(
                rect.x + origin[0],
                rect.y + origin[1],
                rect.width,
                rect.height,
            )
        };
        let filled = |rect: Rect, fill| {
            Primitive::Box(BoxPrimitive {
                rect,
                radii: [0.0; 4],
                fill,
                border_width: 0.0,
                border: fill,
            })
        };
        let mut primitives = Vec::new();
        let selected = field.selection.text_range();
        if focused && !selected.is_empty() {
            for rect in layout.selection(selected) {
                primitives.push(filled(shifted(rect), look.selection));
            }
        }
        primitives.push(Primitive::Text(TextPrimitive {
            origin,
            layout: layout.clone(),
            color: look.color,
        }));
        let lines = [
            (field.compose.clone(), scale),
            (field.converted(), 2.0 * scale),
        ];
        for (range, thick) in lines {
            let Some(range) = range else { continue };
            for rect in layout.selection(field.to_shown(range.start)..field.to_shown(range.end)) {
                let rect = shifted(rect);
                let line = Rect::new(rect.x, rect.y + rect.height - thick, rect.width, thick);
                primitives.push(filled(line, look.color));
            }
        }
        let hidden = field.compose.is_some() && field.cursor.is_none();
        let caret = (focused && !hidden).then_some(field.caret);
        let caret_color = look.color;
        // An empty field shows its placeholder in its quieter color, from its start.
        let placeholder = node
            .element
            .placeholder
            .clone()
            .filter(|_| field.text.is_empty() && field.compose.is_none());
        if let Some(placeholder) = placeholder {
            let (style, color) = (look.style.clone(), node.style.control.track);
            let content = node.content_box();
            let layout = self
                .texts
                .get(
                    &mut self.fonts,
                    &placeholder,
                    &style,
                    scale,
                    TextBounds::default(),
                )
                .clone();
            // Placed as the field would place it as its text: by its alignment, from the end of a
            // text written from right to left.
            let room = (content.width - layout.width() - scale.max(1.0)).max(0.0);
            let x = content.x
                + match (style.alignment, layout.is_right_to_left()) {
                    (Alignment::Center, _) => room / 2.0,
                    (Alignment::End, false) | (Alignment::Start | Alignment::Justify, true) => room,
                    _ => 0.0,
                };
            primitives.push(Primitive::Text(TextPrimitive {
                origin: [x, origin[1]],
                layout,
                color,
            }));
        }
        if let Some(caret) = caret {
            primitives.push(filled(
                Rect::new(caret.x, caret.y, scale.max(1.0), caret.height),
                caret_color,
            ));
        }
        primitives
    }
}

impl Ui {
    /// The mark that empties the field of search `id`, in pixels of the surface, after its text,
    /// while it holds something; none otherwise.
    pub(crate) fn search_clear(&self, id: ElementId) -> Option<Rect> {
        let node = self.node(id)?;
        if !matches!(
            node.element.kind,
            Kind::TextField {
                search: true,
                multiline: false,
                ..
            }
        ) || node.field.as_ref()?.text.is_empty()
        {
            return None;
        }
        let size = node.style.control.size * self.scale_of(id);
        let content = node.content_box();
        let x = match self.root_settings(id)?.direction {
            super::LayoutDirection::LeftToRight => content.x + content.width + size / 2.0,
            super::LayoutDirection::RightToLeft => content.x - size * 1.5,
        };
        Some(Rect::new(
            x,
            content.y + (content.height - size) / 2.0,
            size,
            size,
        ))
    }

    /// The prefix of the field of numbers `id`, in pixels of the surface: the room before its
    /// text, from its box's edge; none for a field without one.
    pub(crate) fn prefix_area(&self, id: ElementId) -> Option<Rect> {
        let node = self.node(id)?;
        let Kind::NumberField { prefix, .. } = &node.element.kind else {
            return None;
        };
        if prefix.is_empty() {
            return None;
        }
        let (rect, content) = (node.rect, node.content_box());
        Some(match self.root_settings(id)?.direction {
            super::LayoutDirection::LeftToRight => {
                Rect::new(rect.x, rect.y, content.x - rect.x, rect.height)
            }
            super::LayoutDirection::RightToLeft => {
                let end = content.x + content.width;
                Rect::new(end, rect.y, rect.x + rect.width - end, rect.height)
            }
        })
    }

    /// What a field draws besides its text, out of its content box: a field of search's
    /// magnifier and the mark that empties it, a field of numbers' prefix, in its control's mark
    /// color, and the symbol of its unit, in its track color.
    pub(crate) fn field_marks(&mut self, id: ElementId) -> Vec<crate::display::Primitive> {
        use crate::display::{BoxPrimitive, Primitive, TextPrimitive};

        let scale = self.scale_of(id);
        let rtl = self.root_settings(id).map(|root| root.direction)
            == Some(super::LayoutDirection::RightToLeft);
        let clear = self.search_clear(id);
        let prefix_area = self.prefix_area(id);
        let Some(node) = self.node(id) else {
            return Vec::new();
        };
        let (control, icons, look) = (
            node.style.control,
            node.style.icons.clone(),
            node.style.text.style.clone(),
        );
        let content = node.content_box();
        let size = control.size * scale;
        let shape = |rect: Rect| {
            Primitive::Box(BoxPrimitive {
                rect,
                radii: [rect.width / 2.0; 4],
                fill: control.mark,
                border_width: 0.0,
                border: control.mark,
            })
        };
        let mut primitives = Vec::new();
        match &node.element.kind {
            Kind::TextField {
                search: true,
                multiline: false,
                ..
            } => {
                let x = if rtl {
                    content.x + content.width + size / 2.0
                } else {
                    content.x - size * 1.5
                };
                let place = Rect::new(x, content.y + (content.height - size) / 2.0, size, size);
                let inset = size * 0.3;
                let ring = Rect::new(
                    place.x + inset,
                    place.y + inset,
                    size - 2.0 * inset,
                    size - 2.0 * inset,
                );
                let magnifier = self.icon(&icons, &icons.search, place, size, scale, control.mark);
                primitives.push(magnifier.unwrap_or_else(|| shape(ring)));
                if let Some(clear) = clear {
                    let cross = self.icon(&icons, &icons.clear, clear, size, scale, control.mark);
                    let dot = Rect::new(
                        clear.x + inset,
                        clear.y + inset,
                        size - 2.0 * inset,
                        size - 2.0 * inset,
                    );
                    primitives.push(cross.unwrap_or_else(|| shape(dot)));
                }
            }
            Kind::NumberField { prefix, units, .. } => {
                let (prefix, suffix) = (prefix.clone(), super::expression::symbol(*units));
                let text = |ui: &mut Ui, text: &str| {
                    ui.texts
                        .get(&mut ui.fonts, text, &look, scale, TextBounds::default())
                        .clone()
                };
                if let Some(area) = prefix_area {
                    let layout = text(self, &prefix);
                    let x = if rtl {
                        area.x + size / 2.0
                    } else {
                        content.x - size / 2.0 - layout.width()
                    };
                    primitives.push(Primitive::Text(TextPrimitive {
                        origin: [x, content.y + (content.height - layout.height()) / 2.0],
                        layout,
                        color: control.mark,
                    }));
                }
                // The symbol of its unit after its number, in its quieter color.
                if let Some(suffix) = suffix {
                    let layout = text(self, suffix);
                    let x = if rtl {
                        content.x - size / 2.0 - layout.width()
                    } else {
                        content.x + content.width + size / 2.0
                    };
                    primitives.push(Primitive::Text(TextPrimitive {
                        origin: [x, content.y + (content.height - layout.height()) / 2.0],
                        layout,
                        color: control.track,
                    }));
                }
            }
            _ => {}
        }
        primitives
    }
}

/// The most bytes that a character of a [`TextRun`] holds: screen readers count a character's
/// length in a byte.
const CHARACTER_BYTES: usize = 255;

/// The runs of the text laid out in `layout`, its origin at `origin` in pixels of the surface,
/// numbered 0 ([`Ui::field_runs`]): each line's pieces of one direction, in the order of the text,
/// cut every [`RUN_CHARACTERS`] characters, and an empty run for an empty line.
fn text_runs(layout: &TextLayout, origin: [f32; 2]) -> Vec<TextRun> {
    let text = layout.shown();
    let parley = layout.shown_layout();
    let mut runs = Vec::new();
    for line in parley.lines() {
        let metrics = line.metrics();
        let (top, height) = (
            metrics.block_min_coord,
            metrics.block_max_coord - metrics.block_min_coord,
        );
        // Each run's clusters as they lie, left to right from the line's start, as its glyphs are
        // placed; then in the order they are read.
        let mut x = metrics.offset + metrics.inline_min_coord;
        let mut pieces = Vec::new();
        for run in line.runs() {
            let mut clusters = Vec::new();
            for cluster in run.visual_clusters() {
                let advance = cluster.advance();
                // Where the field's moves by words stop.
                let word = cluster.is_word_boundary() && !cluster.is_space_or_nbsp();
                // A cluster longer than a byte counts, which only marks heaped on a letter make, is
                // cut into characters at the boundaries of its code points, the first advancing.
                let range = cluster.text_range();
                let mut start = range.start;
                while start < range.end {
                    let mut end = (start + CHARACTER_BYTES).min(range.end);
                    while !text.is_char_boundary(end) {
                        end -= 1;
                    }
                    let first = start == range.start;
                    clusters.push((
                        start..end,
                        x,
                        if first { advance } else { 0.0 },
                        word && first,
                    ));
                    start = end;
                }
                x += advance;
            }
            clusters.sort_by_key(|(range, ..)| range.start);
            if !clusters.is_empty() {
                pieces.push((run.is_rtl(), clusters));
            }
        }
        pieces.sort_by_key(|(_, clusters)| clusters[0].0.start);
        if pieces.is_empty() {
            let x = metrics.offset + metrics.inline_min_coord;
            runs.push(TextRun {
                number: 0,
                text: String::new(),
                start: line.text_range().start,
                right_to_left: parley.is_rtl(),
                bounds: Rect::new(origin[0] + x, origin[1] + top, 0.0, height),
                characters: Vec::new(),
                word_starts: Vec::new(),
            });
            continue;
        }
        for (right_to_left, clusters) in pieces {
            for chunk in clusters.chunks(RUN_CHARACTERS) {
                let left = chunk
                    .iter()
                    .map(|(_, x, ..)| *x)
                    .fold(f32::INFINITY, f32::min);
                let right = chunk
                    .iter()
                    .map(|(_, x, advance, _)| x + advance)
                    .fold(f32::NEG_INFINITY, f32::max);
                runs.push(TextRun {
                    number: 0,
                    text: chunk
                        .iter()
                        .map(|(range, ..)| &text[range.clone()])
                        .collect(),
                    start: chunk[0].0.start,
                    right_to_left,
                    bounds: Rect::new(origin[0] + left, origin[1] + top, right - left, height),
                    characters: chunk
                        .iter()
                        .map(|(range, x, advance, _)| RunCharacter {
                            length: range.len(),
                            position: if right_to_left {
                                right - (x + advance)
                            } else {
                                x - left
                            },
                            width: *advance,
                        })
                        .collect(),
                    word_starts: chunk
                        .iter()
                        .enumerate()
                        .filter(|(_, (.., word))| *word)
                        .map(|(place, _)| place)
                        .collect(),
                });
            }
        }
    }
    runs
}

/// The place of the byte `byte` of a field's text among its runs `runs`: the run whose text holds
/// it and the character that it starts, or falls in; at the text's end, the last run's end.
fn place_in(runs: &[TextRun], byte: usize) -> (usize, usize) {
    for (index, run) in runs.iter().enumerate() {
        let mut at = run.start;
        for (place, character) in run.characters.iter().enumerate() {
            if byte < at + character.length {
                if byte >= run.start {
                    return (index, place);
                }
                break;
            }
            at += character.length;
        }
    }
    let last = runs.len().saturating_sub(1);
    (last, runs.last().map_or(0, |run| run.characters.len()))
}

/// The selection from `anchor` to `focus`, bytes of the text laid out in `layout`.
fn selection(layout: &Layout<()>, anchor: usize, focus: usize) -> Selection {
    let affinity = |index: usize, other: usize| {
        if index > other {
            ParleyAffinity::Upstream
        } else {
            ParleyAffinity::Downstream
        }
    };
    Selection::new(
        Cursor::from_byte_index(layout, anchor, affinity(anchor, focus)),
        Cursor::from_byte_index(layout, focus, affinity(focus, anchor)),
    )
}

/// `selection` moved to the text's start, or extended to it.
fn text_start(selection: &Selection, layout: &Layout<()>, extend: bool) -> Selection {
    let start = Cursor::from_byte_index(layout, 0, ParleyAffinity::Downstream);
    if extend {
        selection.extend(start)
    } else {
        start.into()
    }
}

/// `selection` moved to the text's end, where its last line ends, or extended to it.
fn text_end(selection: &Selection, layout: &Layout<()>, extend: bool) -> Selection {
    let length = layout
        .lines()
        .last()
        .map_or(0, |line| line.text_range().end);
    let end = Cursor::from_byte_index(layout, length, ParleyAffinity::Upstream);
    if extend {
        selection.extend(end)
    } else {
        end.into()
    }
}

/// `text` as an input method writes it in a field: a line break in a field of one line is a space,
/// as pasted, of as many bytes, so that a place within stays true.
fn written(text: &str, one_line: bool) -> String {
    if one_line {
        text.replace(['\r', '\n'], " ")
    } else {
        text.to_owned()
    }
}

/// How many bytes the characters of `characters` take, taken in their order while their units,
/// counted in `unit`, stay within `count`: never half a character.
fn whole_characters(characters: impl Iterator<Item = char>, count: usize, unit: TextUnit) -> usize {
    let mut counted = 0;
    let mut bytes = 0;
    for character in characters {
        counted += unit.of(character);
        if counted > count {
            break;
        }
        bytes += character.len_utf8();
    }
    bytes
}
