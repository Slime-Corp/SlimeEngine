//! The host's API: what the program that owns the event loop and the platform's objects gives uwui,
//! and what it reads back (`docs/adr/0249-the-hosts-api-its-items-and-their-table.md`,
//! `docs/adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md`).
//!
//! A *host*, the engine's `slime-app` or a platform's own, drives an interface through three
//! channels and one callback:
//!
//! - *events*, given one at a time by [`Ui::event`](crate::tree::Ui::event), each with its target
//!   and its time, each answered at once ([`Answer`]);
//! - *questions* that the host asks and that uwui answers from its live state, the edits of the
//!   same step included, as an input method asks them in the middle of a keystroke
//!   ([`Ui::text_around`](crate::tree::Ui::text_around),
//!   [`Ui::range_box`](crate::tree::Ui::range_box),
//!   [`Ui::character_at`](crate::tree::Ui::character_at),
//!   [`Ui::point_kind`](crate::tree::Ui::point_kind));
//! - *outputs*, which the host reads for each target after each frame and after each event that
//!   the interface took, inside the platform's handler of that event, only what changed since it
//!   last read them ([`Ui::outputs`](crate::tree::Ui::outputs)): the web lets a page write the
//!   clipboard only during the gesture's own event;
//! - the *waker*, which any thread calls to ask the host for a step
//!   ([`Ui::set_waker`](crate::tree::Ui::set_waker)).
//!
//! A *target* is where roots draw and where input comes from: a window, a region of the host's
//! image, a texture. Every event and output names its target, and each root its own
//! ([`RootSettings::target`](crate::tree::RootSettings::target)). Each target keeps its own
//! pointer, hover, focus, modal roots and layers, and its own outputs; the *active target*, that
//! of the last key or button or of the window's focus, serves what names no element
//! ([`Ui::active_target`](crate::tree::Ui::active_target),
//! `docs/adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md`).
//! An event for a target that the interface does not know, one that never had a root, is answered
//! [`Answer::NotTaken`] and changes nothing, but an answer of the clipboard, taken on any target;
//! [`TargetId::MAIN`] is known from the start
//! (`docs/adr/0257-targets-known-from-their-first-root-a-moved-root-below-its-new-targets-modal-root.md`).
//!
//! Positions are in the target's physical pixels, from its top left corner, as the platform's
//! pointer gives them; a host whose platform counts in logical pixels multiplies by the scale.
//! Places in a field's text are counted in the unit that the host names ([`TextUnit`]): uwui holds
//! text in UTF-8 and converts.
//!
//! The system's preferences that the interface reads, the size of text and less motion, come
//! through [`Ui::set_preferences`](crate::tree::Ui::set_preferences), a host's and a program's
//! door alike ([`crate::preferences`]). The system's resume after a suspend comes through
//! [`Ui::resumed`](crate::tree::Ui::resumed), which only a host calls, and reaches the program as
//! an action
//! (`docs/adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md`).
//!
//! The clipboard is the host's. uwui asks it to write a text and to read one through the outputs,
//! and takes each read's answer as an event, [`Input::ClipboardText`], so that a host whose
//! platform reads it later, the web's or Wayland's, serves it as well as one that reads it at
//! once.

use std::ops::Range;

use crate::input::{
    ButtonState, CursorShape, Ime, KeyEvent, Modifiers, MouseButton, Pointer, ScrollDelta,
};

use crate::Rect;
use crate::theme::{Color, Fallback, Length, Token, Tokens};
use crate::time::EventTime;
use slime_color::LinearColor;

/// A target of roots, named by the host: a window, a region of its image, a texture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TargetId(pub u32);

impl TargetId {
    /// The main target, which the interface knows from the start: the only one of a host of one
    /// window, and the first window of a host of several, which may remove it as any other
    /// ([`Ui::remove_target`](crate::tree::Ui::remove_target)). What names no element, a new
    /// notification among them, goes to it until a key, a button or the focus names another
    /// ([`Ui::active_target`](crate::tree::Ui::active_target)).
    pub const MAIN: Self = Self(0);
}

/// The size of a target's image, in physical pixels, and its scale, the physical pixels per logical
/// pixel: what its host gives ([`Ui::set_target_size`](crate::tree::Ui::set_target_size)), which
/// each root on the target fills. Each side is at least one pixel and the scale a finite number
/// above zero, which [`TargetSize::new`] checks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TargetSize {
    pixels: [u32; 2],
    scale: f32,
}

/// Why a target's size was refused ([`TargetSize::new`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TargetSizeError {
    /// A width or a height of zero: a window minimized has no area, and its host gives nothing
    /// while it has none, its target keeping the size it had.
    #[error("a target's width and height are one pixel at least")]
    Empty,
    /// A scale that is not a finite number above zero, or so small that a side in logical pixels
    /// is past every number.
    #[error("a target's scale is a finite number above zero")]
    Scale,
}

impl TargetSize {
    /// The size of `pixels`, width then height in physical pixels, at `scale`.
    ///
    /// # Errors
    ///
    /// [`TargetSizeError::Empty`] for a side of zero; [`TargetSizeError::Scale`] for a scale that
    /// is not a finite number above zero, or that makes a side in logical pixels infinite.
    pub fn new(pixels: [u32; 2], scale: f32) -> Result<Self, TargetSizeError> {
        if pixels.contains(&0) {
            return Err(TargetSizeError::Empty);
        }
        let size = Self { pixels, scale };
        // A scale so small that a side in logical pixels is past every number is refused too.
        if !(scale.is_finite() && scale > 0.0)
            || !size.logical().iter().all(|side| side.is_finite())
        {
            return Err(TargetSizeError::Scale);
        }
        Ok(size)
    }

    /// The size of a target whose host gave none: one pixel, at scale 1.
    pub(crate) const UNGIVEN: Self = Self {
        pixels: [1, 1],
        scale: 1.0,
    };

    /// Its width and height in physical pixels.
    pub fn pixels(self) -> [u32; 2] {
        self.pixels
    }

    /// Its physical pixels per logical pixel.
    pub fn scale(self) -> f32 {
        self.scale
    }

    /// Its width and height in logical pixels: its pixels divided by its scale.
    pub fn logical(self) -> [f32; 2] {
        self.pixels.map(|side| side as f32 / self.scale)
    }
}

/// An input event that the host gives ([`Ui::event`](crate::tree::Ui::event)): where it came, when,
/// and what it is.
#[derive(Clone, Copy, Debug)]
pub struct Event<'a> {
    /// The target that it came to.
    pub target: TargetId,
    /// When it came, on the host's clock, and where that time comes from. The interface's time
    /// moves to it, and never back: an event older than the latest time given moves nothing.
    pub time: EventTime,
    /// What it is.
    pub input: Input<'a>,
}

impl<'a> Event<'a> {
    /// `input`, come to `target` at `time`.
    pub const fn new(target: TargetId, time: EventTime, input: Input<'a>) -> Self {
        Self {
            target,
            time,
            input,
        }
    }
}

/// What an input event is.
///
/// A host gives the pointer's moves gathered: the moves of a frame as one, the last, given before
/// any other event that follows them and before the frame, as the web's and Android's coalesced
/// events are; each move given makes uwui find what lies under the pointer.
///
/// Each event of a pointer names its [`Pointer`], the mouse or a finger or a stylus. The interface
/// follows one pointer at a time on a target: the *primary* finger or stylus, the first to come
/// while none is followed, until it leaves; else the mouse, which is where it last moved once the
/// finger leaves. The events of another are not taken and change nothing, so a second finger on a
/// screen does nothing yet. A finger or a stylus that leaves while its press is held, as a touch
/// that the platform cancels, lets go of what it pressed without an action
/// (`docs/adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md`).
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Input<'a> {
    /// The pointer moved to `x` and `y`: the button or the field under it is hovered, the one
    /// before is no longer, an item of a menu that it comes over takes the focus, and what holds
    /// the pointer follows it, a field selecting or dragging its number, a slider, a splitter, a
    /// scroll bar's thumb, a floating panel, a drag. Taken alone where it asks the window's frame
    /// to move the window ([`WindowRequest::Move`]), which the host then serves at once, while
    /// the button is held; else never: a game follows the pointer too.
    PointerMoved {
        /// Which pointer.
        pointer: Pointer,
        /// Across, from the target's left.
        x: f32,
        /// Down, from the target's top.
        y: f32,
    },
    /// The pointer left the target, or a finger lifted: nothing is hovered any more. Never taken.
    PointerLeft {
        /// Which pointer.
        pointer: Pointer,
    },
    /// A button of the mouse went down or up. The primary button pressed over a button presses
    /// it, which then holds the pointer: let go over it, it gives an
    /// [`ActionKind::Press`](crate::action::ActionKind::Press); let go elsewhere, nothing. A
    /// button that can hold the focus takes it. Pressed over a field, it gives the field the focus
    /// and places its caret, Shift held extending the selection, and the field holds the pointer,
    /// which selects as it moves; over a field of numbers that does not hold the focus, a move
    /// past a few pixels drags its number instead. The primary button pressed elsewhere takes the
    /// focus away, a field committing, unless a modal root is open. Taken: a press of any button
    /// over what the interface draws, a panel's box or a label's text as well as a button or a
    /// field, and every press while a modal root is open; and the release of a press that it
    /// took.
    PointerButton {
        /// Which pointer: a finger or a stylus touching presses [`MouseButton::Left`].
        pointer: Pointer,
        /// Which button.
        button: MouseButton,
        /// Down or up.
        state: ButtonState,
    },
    /// The wheel scrolled: the box that scrolls or the list under the pointer scrolls, a line of
    /// the wheel some 40 logical pixels. Taken when such a box or list lies under the pointer,
    /// whether or not it had room to scroll, and, as a press, over what the interface draws or
    /// while a modal root is open.
    Wheel(ScrollDelta),
    /// The modifier keys held changed: shortcuts are read with them. Never taken.
    Modifiers(Modifiers),
    /// The target was given the system's keyboard focus (`true`), or it went to another window or
    /// program (`false`). Given, it makes its target the active one
    /// ([`Ui::active_target`](crate::tree::Ui::active_target)), as a key or a button there does.
    /// Taken, it ends what a key or a button let go in another window would end wrongly: Alt let
    /// go alone no longer reaches a bar of menus, and a drag in progress is given up, as Escape
    /// gives it up. A button pressed as the focus leaves is still pressed at the release that the
    /// platform makes, and a surface that held the pointer still gets it. The element in focus
    /// keeps the focus, and takes the keys again once its target has the focus back; the pointer
    /// keeps its place, and the active target stays. A host
    /// gives the loss before the releases of the keys and buttons still held that its platform
    /// makes, so that the interface hears it first
    /// (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
    /// Never taken.
    Focus(bool),
    /// A key went down or up. A press, or a repeat, reaches first the field that holds the focus,
    /// which takes what it types and edits with; then it gives the command of a shortcut whose
    /// chord it is, in the scopes of the focus, innermost first, then `global`
    /// ([`Ui::set_shortcuts`](crate::tree::Ui::set_shortcuts)), a press alone, its repeats taken
    /// and giving none, so that a chord that toggles does not flicker
    /// (`docs/adr/0154-floating-panels-and-held-keys.md`); else the intent that its key means: Tab
    /// and Shift+Tab next and previous, the arrows a direction, Enter and Space accept, Escape
    /// cancel. A focus that a press of the pointer gave to anything but a field takes none of these
    /// keys, nor the widget's own, the arrows of a slider or a list to choose from, unless it lies
    /// in a layer that closes as the user leaves it or in a modal root, or its widget's layer is
    /// open: they reach the program, as with no focus
    /// (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`). Tab and Shift+Tab, with no
    /// focus that takes the keys, give the focus to the interface only where it lets them
    /// ([`Ui::set_tab_enters`](crate::tree::Ui::set_tab_enters)); F6 and Shift+F6 give it to the
    /// first element of the next or the previous root that holds one, the top root first, then to
    /// nothing (`docs/adr/0153-tab-and-f6-in-a-games-interface.md`). The interface takes what a
    /// field takes, a shortcut's key, the key of an intent while an element holds the focus and
    /// takes the keys or once it gives the focus, F6 while a root holds an element that can take
    /// the focus, and every key while a modal root is open; the intent of a key that it does not
    /// take still reaches its queue. Its releases are left to the game, which pairs them with its
    /// presses, but Alt's, which, pressed and let go alone, gives a bar of menus the focus, as F10
    /// does ([`Kind::MenuBar`](crate::tree::Kind::MenuBar)). A press hides the tooltip that shows,
    /// which Escape does alone then, and the element that it gives the focus shows its tooltip
    /// ([`Element::tooltip`](crate::tree::Element::tooltip)).
    Key(&'a KeyEvent),
    /// An input method turned on or off, composed or committed text: the field that holds the
    /// focus shows what it composes, under a line, in place of its selection, which a composition
    /// deletes as it starts, and takes what it commits as typed text. The cursor that a composition
    /// gives places the caret at its end; from one byte to another it marks the clause being
    /// converted, under a thicker line; none hides the caret. An input method turned off
    /// ([`Ime::Disabled`]) leaves what it composed as typed text, as a field that loses the focus
    /// keeps it. A field of one line takes a line break as a space. Taken when a field holds the
    /// focus, and its input did not end since the host last read the outputs
    /// ([`InputMethod::On`]): the edit was for the input before.
    InputMethod(&'a Ime),
    /// The input method edits the text around the caret: it deletes `before` units before the
    /// selection, or before the composition while it composes, and `after` units after it, counted
    /// in `unit`, then writes `write_after` there, which the caret stays before. The composition
    /// stays, and the selection unless `selection` deletes it too; a count past the text's end
    /// stops there, and one that ends inside a character deletes up to that character alone, never
    /// half of it. One edit, which typing joins in one undo. Taken as [`Input::InputMethod`] is.
    EditAround {
        /// How many units before.
        before: usize,
        /// How many units after.
        after: usize,
        /// Whether the selected text goes too, with nothing written in its place.
        selection: bool,
        /// The text written after what stays; empty for none.
        write_after: &'a str,
        /// The unit counted.
        unit: TextUnit,
    },
    /// The platform's own copy: the web's `copy` event, the Edit menu's of macOS, UIKit's
    /// `copy(_:)`, Android's menu of the selection. Taken when a field holds the focus, which
    /// writes what it selects, if anything, to the outputs' [`Outputs::clipboard_write`], which
    /// the host reads before its handler ends: the web writes the clipboard during the gesture
    /// alone, and only when the page prevents the event's own copy.
    Copy,
    /// The platform's own cut: a [`Input::Copy`] whose field then deletes what it selected, one
    /// edit.
    Cut,
    /// The platform's own paste, carrying the clipboard's text: the web's `paste` event, the Edit
    /// menu's of macOS, UIKit's `paste(_:)`. Taken when a field holds the focus, which takes the
    /// text in place of its selection, a field of one line a line break as a space. While an
    /// input method composes, what it composed is kept as typed, its input ends, the host told
    /// [`InputMethod::On`] again, and the text is pasted after it.
    Paste(&'a str),
    /// The host's answer to a read of the clipboard that uwui asked ([`Outputs::clipboard_reads`]):
    /// its text, or none when the clipboard holds no text, cannot be read, the person refused, or
    /// the host has no clipboard. Taken when uwui awaits that read, which it then awaits no more;
    /// an answer to a read not awaited, given twice or dropped, is not taken and changes nothing.
    /// A field's read is pasted as [`Input::Paste`] is, if the field holds the focus and did not
    /// lose it since it asked; a program's read gives the program
    /// [`ActionKind::ClipboardText`](crate::action::ActionKind::ClipboardText).
    ClipboardText {
        /// The read that it answers.
        read: ReadId,
        /// The clipboard's text.
        text: Option<&'a str>,
    },
}

/// The unit in which a host counts text, as its platform does. uwui counts in UTF-8 bytes and
/// converts at the boundary, which counts from the text's start (`docs/measurements.md`,
/// M6d.5c2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextUnit {
    /// Bytes of UTF-8, as Wayland's text input and winit count.
    #[default]
    Utf8,
    /// Code units of UTF-16, as Android, Apple's systems, Windows and the web count.
    Utf16,
    /// Characters, Unicode's code points, as Android's deletions in code points count.
    CodePoint,
}

impl TextUnit {
    /// How many units `character` takes.
    pub(crate) fn of(self, character: char) -> usize {
        match self {
            Self::Utf8 => character.len_utf8(),
            Self::Utf16 => character.len_utf16(),
            Self::CodePoint => 1,
        }
    }

    /// How many units `text` takes.
    pub(crate) fn count(self, text: &str) -> usize {
        // A byte that starts a character counts one; one that starts a character of four bytes,
        // which UTF-16 writes in two units, one more. No decoding.
        let starts = |byte: &u8| byte & 0xC0 != 0x80;
        match self {
            Self::Utf8 => text.len(),
            Self::Utf16 => text
                .bytes()
                .map(|byte| usize::from(starts(&byte)) + usize::from(byte >= 0xF0))
                .sum(),
            Self::CodePoint => text.bytes().filter(starts).count(),
        }
    }

    /// The byte of `text` that `at` units from its start reach: the start of the character that
    /// they end inside, or its end when `up`; the text's end past it.
    pub(crate) fn byte(self, text: &str, at: usize, up: bool) -> usize {
        if self == Self::Utf8 {
            let mut byte = at.min(text.len());
            while !text.is_char_boundary(byte) {
                if up {
                    byte += 1;
                } else {
                    byte -= 1;
                }
            }
            return byte;
        }
        let mut counted = 0;
        for (start, character) in text.char_indices() {
            if counted >= at {
                return start;
            }
            counted += self.of(character);
            if counted > at {
                return if up {
                    start + character.len_utf8()
                } else {
                    start
                };
            }
        }
        text.len()
    }
}

/// A read of the clipboard that uwui asked its host for ([`Outputs::clipboard_reads`]), named so
/// that its answer finds it ([`Input::ClipboardText`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReadId(pub(crate) u64);

/// What the host asks of the text around the caret ([`Ui::text_around`](crate::tree::Ui::text_around)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextQuery {
    /// How many units before the selection, and the composition when the query counts it, at most.
    pub before: usize,
    /// How many units after the selection, and the composition when the query counts it, at most.
    pub after: usize,
    /// The unit counted, of the counts and of the answer's places.
    pub unit: TextUnit,
    /// Whether the text that an input method composes is part of the text, as Android and macOS
    /// count it; Wayland's and winit's surrounding text leave it out.
    pub composition: bool,
}

/// The text around the caret of the field that holds the focus
/// ([`Ui::text_around`](crate::tree::Ui::text_around)): an excerpt, where it starts in the field's
/// whole text, and the selection and the composition within the excerpt, as Wayland and Android
/// count them; each place in the query's unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextAround {
    /// The text before the selection, up to the count asked, never cutting a character; the
    /// selection and the composition that the query counts, whole, which the host cuts where its
    /// platform bounds the whole, as Wayland's 4,000 bytes do; then the text after them, up to the
    /// count asked.
    pub text: String,
    /// Where `text` starts in the field's whole text.
    pub start: usize,
    /// The selection's side that stays as it grows, in `text`; for a caret, the caret.
    pub anchor: usize,
    /// The selection's side that moves, in `text`; for a caret, the caret.
    pub focus: usize,
    /// The text that the input method composes, in `text`, while it composes and the query counts
    /// it.
    pub composition: Option<Range<usize>>,
}

/// The box of the first line of a range of a field's text
/// ([`Ui::range_box`](crate::tree::Ui::range_box)).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeBox {
    /// The box, in the target's physical pixels; a caret's, one pixel wide, for an empty range.
    pub rect: Rect,
    /// Where the part of the range that the box holds ends, in the unit asked: the range's end
    /// when it lies on one line, else the end of its first line, from which the host asks again.
    pub end: usize,
}

/// What an event answers at once, inside the platform's handler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "an event that the interface took is the game's no more"]
#[non_exhaustive]
pub enum Answer {
    /// The interface left it: the program, a game, handles it.
    NotTaken,
    /// The interface took it: the program, a game, leaves it.
    Taken,
    /// The interface took it, and leaves the platform its own handling, which the host does not
    /// prevent: a key of copy, cut or paste in a field, where the platform fires its own events
    /// for them ([`Ui::set_clipboard_events`](crate::tree::Ui::set_clipboard_events)), which the
    /// host then gives as [`Input::Copy`], [`Input::Cut`] and [`Input::Paste`].
    TakenLeftToPlatform,
}

impl Answer {
    /// Whether the interface took the event, left to the platform or not.
    pub const fn taken(self) -> bool {
        matches!(self, Self::Taken | Self::TakenLeftToPlatform)
    }

    /// [`Answer::Taken`] when `taken`, else [`Answer::NotTaken`].
    pub(crate) const fn of(taken: bool) -> Self {
        if taken { Self::Taken } else { Self::NotTaken }
    }
}

/// What the host reads of a target after each frame ([`Ui::outputs`](crate::tree::Ui::outputs)):
/// each field what changed since it last read them, none where nothing did.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Outputs {
    /// The pointer's shape over the target.
    pub cursor: Option<CursorShape>,
    /// The input method's state: [`InputMethod::On`] each time a field's input starts.
    pub input_method: Option<InputMethod>,
    /// The box beside which an input method places its window, in the target's physical pixels, as
    /// the field was last laid out: the caret's in the field that takes text, or that of the
    /// clause being converted while the input method marks one ([`Input::InputMethod`]); told with
    /// each [`InputMethod::On`], and when it moves.
    pub input_area: Option<Rect>,
    /// Who changed the text around the caret of the field that takes text, or its selection, since
    /// the host last read: what a host gives its platform's input method again, asked through
    /// [`Ui::text_around`](crate::tree::Ui::text_around). What the input method composes is not
    /// that text, and is not told. None with an [`InputMethod::On`], whose input the host gives
    /// whole.
    pub text_changed: Option<TextCause>,
    /// The text to put on the clipboard, the last written since the host read: a field's copy or
    /// cut, by its keys or the platform's [`Input::Copy`] and [`Input::Cut`], or the program's
    /// ([`Ui::write_clipboard`](crate::tree::Ui::write_clipboard)). The host writes it before it
    /// answers the reads beside it, so that a read asked after a write reads what it wrote.
    pub clipboard_write: Option<String>,
    /// The reads of the clipboard asked since the host read, oldest first: each answered once, by
    /// [`Input::ClipboardText`].
    pub clipboard_reads: Vec<ReadId>,
    /// What the window's frame asks of the platform, oldest first, each once: a press on its bar,
    /// its edges or its buttons ([`Ui::set_window_frame`](crate::tree::Ui::set_window_frame)).
    pub window: Vec<WindowRequest>,
}

/// The height of the bar of a window's frame, in logical pixels: what a host adds to a window's
/// size where uwui draws the bar, so that the program's roots keep the size that it asked
/// ([`WindowFrame`]).
pub const BAR_HEIGHT: f32 = 36.0;

/// A window's frame, which uwui draws where the platform draws none: its bar, with the window's
/// title and its buttons, and the edges that resize it, around the program's roots
/// (`docs/adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md`).
/// The host tells it the window's title, states and what the platform allows, again as they change
/// ([`Ui::set_window_frame`](crate::tree::Ui::set_window_frame)).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct WindowFrame {
    /// The window's title, which the bar shows.
    pub title: String,
    /// Whether the window fills its display's work area: no edge resizes it, and its button of
    /// maximizing restores it.
    pub maximized: bool,
    /// Whether it fills its display without borders: no bar, no edges.
    pub fullscreen: bool,
    /// The sides that touch another window or the display's side, as a tiling of the compositor's
    /// leaves them, which resize from no edge there.
    pub tiled: Tiled,
    /// Whether the window holds the system's focus: an inactive window's bar is drawn dimmed.
    pub active: bool,
    /// Whether the platform minimizes the window; else the bar shows no button to.
    pub minimize: bool,
    /// Whether the platform maximizes the window; else the bar shows no button to, and a double
    /// click on it does nothing.
    pub maximize: bool,
    /// Whether the platform shows a menu of the window's at a point; else a secondary click on the
    /// bar does nothing.
    pub menu: bool,
    /// Whether the frame is solid: no margins, no shadow, no rounded corners, its edges a band of
    /// the window's own pixels. A host makes it solid where the platform cannot show what lies
    /// behind the window, or on the lowest tier; the user's less transparency makes it solid too
    /// (`docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md`).
    pub solid: bool,
    /// Whether the platform keeps a frame of its own around the bar: its shadow, and its borders,
    /// which resize the window on its sides and bottom. The frame then has no margins, shadow or
    /// rounded corners, whatever the surface, resizes the window by its top edge alone, and takes a
    /// press on its caption or an edge without asking anything, as the platform acts on it itself:
    /// Windows'
    /// (`docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md`).
    pub platform_frame: bool,
}

impl WindowFrame {
    /// The frame of an active window titled `title`, neither maximized, filling its display nor
    /// tiled, that the platform minimizes, maximizes and gives a menu: what a platform that tells
    /// nothing of what it allows allows.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            maximized: false,
            fullscreen: false,
            tiled: Tiled::default(),
            active: true,
            minimize: true,
            maximize: true,
            menu: true,
            solid: false,
            platform_frame: false,
        }
    }
}

/// The whole logical pixels on each side of a window between its edge and its image's: the
/// frame's margins, which hold its shadow and the edges that resize it ([`WindowShape`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(clippy::exhaustive_structs, reason = "a window has four sides")]
pub struct Margins {
    /// Above the window.
    pub top: u32,
    /// Below it.
    pub bottom: u32,
    /// On its left.
    pub left: u32,
    /// On its right.
    pub right: u32,
}

/// The shape of a window that uwui's frame draws, which a host gives the platform: the margins
/// around the window within its image, how far its edges reach into them, and the radii of its
/// corners
/// ([`Ui::window_shape`](crate::tree::Ui::window_shape)). The window's geometry is the image less
/// the margins; the image is opaque within the window but at its rounded corners.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct WindowShape {
    /// The margins, none on a side of a maximized or fullscreen window, a tiled side, or a solid
    /// frame's.
    pub margins: Margins,
    /// How far into each margin, from the window, the pointer reaches the frame's edges: the
    /// margin's width at most. Beyond, the pointer passes through to what lies behind the window,
    /// which a host asks of the platform by the window's input region.
    pub reach: Margins,
    /// The radii of the window's corners, in logical pixels: top left, top right, bottom right,
    /// bottom left; 0 on a corner beside a side without a margin.
    pub radii: [f32; 4],
}

impl WindowShape {
    /// Whether the window's image shows what lies behind it somewhere: in its margins or at its
    /// rounded corners. A host draws it into a surface with alpha then.
    pub fn translucent(&self) -> bool {
        self.margins != Margins::default() || self.radii.iter().any(|&radius| radius > 0.0)
    }
}

/// The color that fills a window that uwui's frame draws, opaque, its alpha taken as whole: the
/// image is cleared with it. A token of the frame's ([`WINDOW_TOKENS`]), a near black when the themes
/// lack it.
pub const WINDOW_BACKGROUND: Token<Color> = Token::new(
    "window_background",
    Fallback::Value(LinearColor::rgba(0.008, 0.008, 0.01, 1.0)),
);

/// The shadow that a window casts into its frame's margins, while it holds the focus; half as dark
/// while it does not. A token of the frame's, black at a third when the themes lack it.
pub const WINDOW_SHADOW: Token<Color> = Token::new(
    "window_shadow",
    Fallback::Value(LinearColor::rgba(0.0, 0.0, 0.0, 0.33)),
);

/// How far the window's shadow fades, in logical pixels, as a [`Shadow`](crate::style::Shadow)'s
/// blur: the margins hold one and a half times as much. A token of the frame's, 16 when the themes
/// lack it.
pub const WINDOW_SHADOW_BLUR: Token<Length> =
    Token::new("window_shadow_blur", Fallback::Value(16.0));

/// How far down the window's shadow lies, in logical pixels. A token of the frame's, 2 when the
/// themes lack it.
pub const WINDOW_SHADOW_Y: Token<Length> = Token::new("window_shadow_y", Fallback::Value(2.0));

/// The line of one logical pixel around a window, drawn over its shadow. A token of the frame's,
/// black at a fifth when the themes lack it.
pub const WINDOW_OUTLINE: Token<Color> = Token::new(
    "window_outline",
    Fallback::Value(LinearColor::rgba(0.0, 0.0, 0.0, 0.2)),
);

/// The radius of a window's rounded corners, in logical pixels. A token of the frame's, 12 when the
/// themes lack it.
pub const WINDOW_RADIUS: Token<Length> = Token::new("window_radius", Fallback::Value(12.0));

/// The tokens of the window's frame, which a host that gives frames declares
/// ([`Ui::declare_tokens`](crate::tree::Ui::declare_tokens)), so that the themes give them; an
/// interface that does not declare them draws its frames with their fallbacks.
pub const WINDOW_TOKENS: Tokens = Tokens::new(&[
    &WINDOW_BACKGROUND,
    &WINDOW_SHADOW,
    &WINDOW_SHADOW_BLUR,
    &WINDOW_SHADOW_Y,
    &WINDOW_OUTLINE,
    &WINDOW_RADIUS,
]);

/// The sides of a window that touch another window or its display's side, by a tiling of the
/// compositor's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(clippy::exhaustive_structs, reason = "a window has four sides")]
pub struct Tiled {
    /// The top side.
    pub top: bool,
    /// The bottom side.
    pub bottom: bool,
    /// The left side.
    pub left: bool,
    /// The right side.
    pub right: bool,
}

/// An edge of a window, a side or a corner, by which a press resizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(
    clippy::exhaustive_enums,
    reason = "a rectangle has four sides and four corners"
)]
pub enum Edge {
    /// The top side.
    Top,
    /// The bottom side.
    Bottom,
    /// The left side.
    Left,
    /// The right side.
    Right,
    /// The top left corner.
    TopLeft,
    /// The top right corner.
    TopRight,
    /// The bottom left corner.
    BottomLeft,
    /// The bottom right corner.
    BottomRight,
}

/// A button of a window's bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WindowButton {
    /// Minimizes the window.
    Minimize,
    /// Maximizes the window, or restores it while it is maximized.
    Maximize,
    /// Asks the window closed.
    Close,
}

/// What a point of a target is, for the platform: the interface's, which a press there reaches,
/// or a part of the window's frame, which the platform acts on, or neither, which the host lets
/// through ([`Ui::point_kind`](crate::tree::Ui::point_kind)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PointKind {
    /// Not the interface's: a click there goes to what lies beneath a window that lets it, or a
    /// drop.
    Through,
    /// The interface's: what it draws there, or what takes the pointer there.
    Interface,
    /// The bar's caption, where no element takes the pointer: a drag moves the window.
    Caption,
    /// A button of the bar.
    Button(WindowButton),
    /// An edge of the frame, which resizes the window.
    Edge(Edge),
}

/// What a window's frame asks of the platform ([`Outputs::window`]). Those that start from a press
/// name the pointer that pressed, whose press the platform's own move, resize or menu then takes:
/// the interface has given it up, and its release, if it comes, asks nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum WindowRequest {
    /// Moves the window with `pointer`, held on its caption, until it is let go.
    Move {
        /// The pointer held.
        pointer: Pointer,
    },
    /// Resizes the window by `edge` with `pointer`, held there, until it is let go.
    Resize {
        /// The pointer held.
        pointer: Pointer,
        /// The edge that it holds.
        edge: Edge,
    },
    /// Shows the platform's menu of the window at `at`, in the target's physical pixels, where
    /// `pointer` pressed.
    Menu {
        /// The pointer that pressed.
        pointer: Pointer,
        /// Where, in the target's physical pixels.
        at: [f32; 2],
    },
    /// Minimizes the window.
    Minimize,
    /// Maximizes the window.
    Maximize,
    /// Restores the maximized window.
    Restore,
    /// Asks the window closed, as the platform's own button would.
    Close,
}

/// Whether the target takes text through an input method.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(clippy::exhaustive_enums, reason = "an input method is on or off")]
pub enum InputMethod {
    /// No field holds the focus: the host turns the input method off.
    #[default]
    Off,
    /// A field's input starts: another field took the focus, or the one that held it lost it and
    /// took it again, took a text that the input method did not compose while it composed, or
    /// became another kind of input. What the input method composed before is over: the host ends
    /// it, writes none of it that comes late, and turns the input method on for the input given,
    /// off then on where its platform has no other way, as winit has none.
    On(TextInput),
}

/// What an input method is told of the field whose input starts ([`InputMethod::On`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct TextInput {
    /// Whether the field holds a secret ([`Kind::TextField`](crate::tree::Kind::TextField)'s
    /// `secret`), or ever held one, as a password that the program shows since: the host tells the
    /// input method so, which then neither learns nor shows what is typed, and never gives it the
    /// text around the caret, which [`Ui::text_around`](crate::tree::Ui::text_around) refuses.
    pub secret: bool,
    /// Whether it takes several lines.
    pub multiline: bool,
}

/// Who changed the text around the caret ([`Outputs::text_changed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(
    clippy::exhaustive_enums,
    reason = "the input method, or anything else"
)]
pub enum TextCause {
    /// The input method's own edits alone: a commit, a deletion.
    InputMethod,
    /// Anything else: a key, the pointer, a paste, the program, an agent.
    Other,
}

#[cfg(feature = "test-input")]
/// A person's input on [`TargetId::MAIN`], each event given through
/// [`Ui::event`](crate::tree::Ui::event) at the interface's latest time, which it does not move:
/// what a test, a benchmark or a headless run gives an interface as a person would, where the time
/// that an event came does not matter. A test of time gives its events their time through
/// `Ui::event`. Each method answers whether the interface took the event, where an event can be
/// taken. Built with the feature `test-input` alone, which tests and benchmarks turn on, so that a
/// host has one way to give input
/// (`docs/adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md`).
pub trait Person {
    /// The pointer moved to `x` and `y` ([`Input::PointerMoved`]).
    fn pointer_moved(&mut self, x: f32, y: f32);
    /// The pointer left the target ([`Input::PointerLeft`]).
    fn pointer_left(&mut self);
    /// A button of the mouse went down or up ([`Input::PointerButton`]).
    fn pointer_button(&mut self, button: MouseButton, state: ButtonState) -> bool;
    /// The wheel scrolled ([`Input::Wheel`]).
    fn wheel(&mut self, delta: ScrollDelta) -> bool;
    /// The modifier keys held changed ([`Input::Modifiers`]).
    fn modifiers(&mut self, modifiers: Modifiers);
    /// A key went down or up ([`Input::Key`]).
    fn key(&mut self, key: &KeyEvent) -> bool;
    /// An input method turned on or off, composed or committed ([`Input::InputMethod`]).
    fn ime(&mut self, ime: &Ime) -> bool;
    /// Serves the clipboard as a host would, from `board`, a test's clipboard: reads the main
    /// target's outputs, puts on `board` the text written, then answers each read with what
    /// `board` holds. Gives the outputs that it read, which the interface tells only once.
    fn serve_clipboard(&mut self, board: &mut Option<String>) -> Outputs;
}
