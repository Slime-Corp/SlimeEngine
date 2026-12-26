//! The tree of elements: an interface that lasts from one frame to the next, built by code when
//! what it shows changes, laid out by flexbox and grid, and drawn as a display list
//! (`docs/adr/0132-the-engines-ui-framework.md`, `docs/adr/0140-the-tree-of-elements.md`).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::ops::Range;
use std::panic::Location;
use std::sync::Arc;
use std::task::Waker;

use slime_color::LinearColor;

use crate::DocumentErrors;
use crate::Rect;
use crate::declaration::Call;
use crate::display::{DisplayList, ImageKey, ImageKind, Primitive};
use crate::host::TargetId;
use crate::layout;
use crate::paint;
use crate::preferences::Preferences;
use crate::style::{
    Display, OWN_STATES, OwnStyle, Same, Style, StyleBuilder, StyleDeclaration,
    TextLookDeclaration, state_bit,
};
use crate::text::{Fonts, TEXT_CACHE_BUDGET, TextCache, TextStyleDeclaration};
use crate::theme::{
    self, Erased, KindName, Rule, StateName, StyleSheet, Theme, TokenError, TokenValues, Tokens,
};
use crate::time::{FrameShown, Instant, RootClock};

#[cfg(test)]
mod cascade_tests;
mod choice;
mod clipboard;
mod clock;
mod color;
mod control;
pub(crate) mod expression;
mod field;
mod frame;
#[cfg(all(test, feature = "agents"))]
mod guard_tests;
#[cfg(all(test, feature = "agents"))]
mod guarded_control_tests;
#[cfg(all(test, feature = "agents"))]
mod guarded_layer_tests;
mod host;
mod interact;
mod layer;
mod meaning;
mod menu;
mod motion;
mod notify;
mod palette;
mod panel;
mod person;
mod questions;
#[cfg(all(test, feature = "editor-look"))]
mod reads_tests;
#[cfg(all(test, feature = "editor-look"))]
mod roles_tests;
mod scroll_bar;
mod size;
pub(crate) use size::RootBox;
mod tooltip;

pub use field::MASK;
pub use interact::Dragging;
use interact::Interaction;
pub use layer::{Along, Layer, Place, Side};
#[cfg(feature = "agents")]
pub(crate) use meaning::WaitView;
pub use meaning::{
    ElementAction, FieldText, MEANING_READERS, Meaning, MeaningChanges, MeaningNode, MeaningReader,
    RUN_CHARACTERS, Role, RunCharacter, TextRun, ValueRange,
};
pub use notify::{Notification, NotificationId, NotificationKind};
pub use person::PERSON_ROOT_DELAY;

/// An element of a [`Ui`]: the place it holds in the tree's arena, and the generation of that
/// place, so that the id of an element removed names no other that takes its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ElementId {
    index: u32,
    generation: u32,
}

impl ElementId {
    /// Its place in the arena, which taffy names it by.
    pub(crate) fn index(self) -> usize {
        self.index as usize
    }

    /// Its place and its generation, as a cursor of a list writes them.
    #[cfg(feature = "agents")]
    pub(crate) fn parts(self) -> (u32, u32) {
        (self.index, self.generation)
    }

    /// The id of `parts` ([`ElementId::parts`]), which names an element only if its interface
    /// holds one there of that generation ([`Ui::node`]).
    #[cfg(feature = "agents")]
    pub(crate) fn from_parts((index, generation): (u32, u32)) -> Self {
        Self { index, generation }
    }
}

/// What names an element among its siblings, which whoever builds it gives: a name, or a number,
/// as the rows of a list are named by theirs. Keys are unique among siblings; the keys from a root
/// down to an element are its path, which names it for agents, tests and saved layouts.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Key {
    /// A name.
    Name(Arc<str>),
    /// A number.
    Index(u64),
}

impl From<&str> for Key {
    fn from(name: &str) -> Self {
        Self::Name(name.into())
    }
}

impl From<String> for Key {
    fn from(name: String) -> Self {
        Self::Name(name.into())
    }
}

impl From<u64> for Key {
    fn from(index: u64) -> Self {
        Self::Index(index)
    }
}

impl From<usize> for Key {
    fn from(index: usize) -> Self {
        Self::Index(index as u64)
    }
}

impl fmt::Display for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(name) => formatter.write_str(name),
            Self::Index(index) => write!(formatter, "#{index}"),
        }
    }
}

/// What an element is.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Kind {
    /// A box that holds others, laid out as its style says.
    Container,
    /// A text, laid out in the element's box, less its padding, from its top: the box is as
    /// large as the text unless its style or its parent says otherwise, and lines break at its
    /// width.
    Label(String),
    /// A part of an image, drawn into the element's box, less its padding.
    Image {
        /// The image, which the program that draws the display list gives.
        image: ImageKey,
        /// The part drawn, in fractions of the image's width and height.
        part: Rect,
        /// How its texels are drawn.
        kind: ImageKind,
        /// The color of a coverage, or, of an image of colors, its alpha alone.
        color: LinearColor,
    },
    /// A button: its label, in the middle of its box from top to bottom, its lines aligned as its
    /// text's style says. Rules style its states ([`ElementState`]).
    Button {
        /// Its label.
        label: String,
    },
    /// A box whose children scroll inside it, cut at its edges.
    Scroll,
    /// A list of rows of one height, of which only those that show are built: its builder asks
    /// [`Children::rows`] which, and adds each under its number, a [`Key::Index`]. Each row is
    /// laid out alone, at the list's width and the height of a row, and placed by its number. When
    /// other rows show, the builder that gives the rows runs again: the list's own, for a list in
    /// a slot ([`Children::add_slot`]), which then costs what it shows, or the one that made it. A
    /// new list shows its rows from the frame after it is first laid out, when that builder runs
    /// again; so does a list that scrolls to other rows, unless it scrolls before [`Ui::build`].
    List {
        /// How many rows it has.
        rows: usize,
        /// The height of each, in logical pixels.
        row_height: f32,
    },
    /// A field of text, which the user types in, selects, copies and composes through an input
    /// method, its text laid out as a label's: one line, which scrolls to keep the caret in view,
    /// or several, broken at its width. The field keeps what the user types; the program reads it
    /// as actions ([`ActionKind::Changed`](crate::action::ActionKind::Changed),
    /// [`ActionKind::Committed`](crate::action::ActionKind::Committed)).
    TextField {
        /// Its text, as the program gives it: it replaces what the field holds only when it
        /// differs from the later of the text that the program gave before and the one that the
        /// field last committed, and from what the field holds. Building the field again keeps
        /// what the user typed, and so does giving back each change or commit; giving the text
        /// given before, an empty one after a message sent, or the one that the program had for
        /// a text that it refuses, replaces what was committed.
        text: String,
        /// Whether it holds several lines, Enter typing a line break.
        multiline: bool,
        /// Whether it is a field of search (`docs/adr/0151-rich-widgets.md`): a magnifier before
        /// its text and, once it holds something, a mark after it that a press empties it by, as a
        /// person who deleted its text and committed would. A field of several lines is none.
        search: bool,
        /// Whether what it holds is a secret, as a password: drawn masked, one [`MASK`] for each
        /// character, read by screen readers as the mask, by agents by its role and name alone,
        /// copied by no one and kept by no undo; the program reads it as any
        /// field's (`docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md`).
        /// A field of several lines, or of search, is none.
        secret: bool,
    },
    /// A field of a number, which shows the number whole, as Rust writes it, and which the user
    /// types in, or drags left and right, a tenth of its step for each logical pixel while Shift is
    /// held and ten steps while Control is, going on from the number reached as they change. What is typed reads as an expression, `sqrt(2)/2`, its
    /// numbers in any unit of its family, `10cm`, which shows its result once committed
    /// (`docs/adr/0151-rich-widgets.md`). As a field of text, it keeps what the user types, and
    /// the program reads it as actions, a number.
    NumberField {
        /// Its number, as the program gives it, under the same rule as a field of text's text.
        value: f64,
        /// How much a drag of one logical pixel adds to it; a drag gives multiples of it.
        step: f64,
        /// A short text before its number, `X`, in its control's mark color, which the pointer
        /// drags to change the number whether or not the field holds the focus
        /// (`docs/adr/0151-rich-widgets.md`); empty for none.
        prefix: String,
        /// The family of units of its number, whose base unit it shows after the number, and whose
        /// every unit it reads in what is typed (`docs/adr/0151-rich-widgets.md`).
        units: Units,
        /// Whether the program holds the number in an `f32`: the field shows the shortest text
        /// that reads back to that `f32`, `0.1` rather than the `0.10000000149011612` that its
        /// `f64` is, and keeps the `0.1` that the user committed when the program gives it back
        /// (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`).
        single_precision: bool,
    },
    /// A check box: its box, checked or not, then its label, in the middle of its box from top to
    /// bottom. A press, or Enter or Space while it holds the focus, toggles it, which the program
    /// reads as actions ([`FieldValue::Checked`](crate::action::FieldValue::Checked)). It keeps
    /// what the user toggled; the program's state replaces it when it differs from the state that
    /// the program gave before. Rules select it checked by the state `Checked`.
    CheckBox {
        /// Its label.
        label: String,
        /// Whether it is checked, as the program gives it.
        checked: bool,
    },
    /// A slider: a track from its least value to its most, or from its most to its least, linear or
    /// logarithmic, the part from its least value to its value filled, and a thumb at its value,
    /// which the pointer drags, or presses elsewhere on the track, and the arrows, Home, End, Page
    /// Up and Page Down move while it holds the focus, by multiples of its step from its least
    /// value. It keeps the user's value, as a field of numbers does, which the
    /// program reads as actions, a number.
    Slider {
        /// Its value, as the program gives it, under the same rule as a check box's state; kept
        /// within its least and most values.
        value: f64,
        /// Its least value.
        min: f64,
        /// Its most value, at least its least.
        max: f64,
        /// The values it takes are its least value and multiples of this from it; 0 for any.
        step: f64,
        /// Whether its track maps its values on a logarithmic scale, each part of the track
        /// multiplying the value by as much, as a speed's or a distance's slider wants
        /// (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`); a slider whose least
        /// value is not above 0 maps them linearly.
        logarithmic: bool,
        /// Whether its track runs from its most value at its start to its least at its end, as an
        /// exposure's does.
        reversed: bool,
    },
    /// A section that folds: a header, its title after a mark that shows whether it is open,
    /// then, while it is open, its children, laid out as a container's below the header. A press
    /// on the header, or Enter or Space while it holds the focus, opens or folds it; what it holds
    /// is then not laid out, drawn nor reached. It keeps whether the user opened it, as a check box
    /// keeps its state, and rules select it open by the state `Expanded`.
    Section {
        /// Its title.
        title: String,
        /// Whether it is open, as the program gives it.
        open: bool,
    },
    /// A bar of tabs, laid out as a container, whose children are its tabs
    /// ([`Kind::Tab`]): one is chosen, which a press on another, or the arrows, Home and End while
    /// a tab holds the focus, changes. It keeps the user's choice, as a check box keeps its state;
    /// a new choice runs again the builder that made the bar, which shows the chosen tab's panel
    /// ([`Children::chosen`]).
    TabBar {
        /// The place of the chosen tab among the bar's, as the program gives it.
        chosen: usize,
    },
    /// A tab of a bar of tabs ([`Kind::TabBar`]): its title, in the middle of its box, as a
    /// button's label, and its count after it, in a small box, where it has one. Rules select the
    /// chosen one by the state `Selected`.
    Tab {
        /// Its title.
        title: String,
        /// A count that it shows after its title, in a small box, which its name holds too
        /// (`docs/adr/0151-rich-widgets.md`); none for none.
        count: Option<u64>,
    },
    /// Two panels, its first two children, side by side or one above the other, and a handle
    /// between them, as thick as half its control's size, which the pointer drags, and the arrows
    /// move while it holds the focus: the share of its length that the first takes. It keeps the
    /// user's share, as a slider keeps its value; children past the second are not laid out.
    Split {
        /// Whether its panels lie side by side, the handle upright; one above the other otherwise.
        side_by_side: bool,
        /// The share of its length that its first panel takes, from 0 to 1, as the program gives
        /// it; the second takes the rest, less the handle.
        share: f32,
    },
    /// A border between the child of its box before it and the child after it, as thick as its
    /// style makes it, which the pointer drags and the arrows move while it holds the focus
    /// (`docs/adr/0172-regions-of-tabs.md`). It holds no share of its own: the program reads, as
    /// [`ActionKind::Changed`](crate::action::ActionKind::Changed) while it moves and
    /// [`ActionKind::Committed`](crate::action::ActionKind::Committed) as it ends, the share of the
    /// two children's length that the first is to take, kept so that neither goes below its least
    /// size, and gives it back at its next build, laying the two children out by it.
    Splitter {
        /// Whether the children that it parts lie side by side, it upright; one above the other
        /// otherwise.
        side_by_side: bool,
        /// The share of the two children's length that the first takes, from 0 to 1, as the
        /// program gives it.
        share: f32,
    },
    /// A menu, laid out as a container, that holds its items ([`Kind::MenuItem`]), and boxes
    /// between them that only part them (`docs/adr/0150-layers.md`). The arrows up and down move
    /// the focus among its items, around, Home and End to the first and the last. A layer that the
    /// program opens holds it, beside what opens it or at the pointer ([`Ui::open_layer`]).
    Menu,
    /// A bar of menus, laid out as a container, whose items ([`Kind::MenuItem`]) open its menus
    /// below them: their labels alone, in the middle of their boxes, as buttons' (`docs/adr/0150-
    /// layers.md`). A press on an item opens its menu, the program opening it beside the item, and
    /// closes it once open; while a menu of the bar is open, the pointer over another item opens
    /// that one's. The arrows towards a line's start and end move the focus among its items,
    /// around, and between its menus while one is open; the arrows up and down open the menu of
    /// the item that holds the focus. F10, or Alt pressed and let go alone, gives its first item
    /// the focus, and Escape gives it back to what held it; a press on an item of its menus gives
    /// it back too. Its items take the focus from the keys alone.
    MenuBar,
    /// An item of a menu: a mark, its label, the shortcut of its command, then a chevron where it
    /// opens a submenu, in the middle of its box from top to bottom. The pointer over it gives it
    /// the focus. A press, or Enter or Space while it holds the focus, reaches the program, and
    /// closes the menus that the program opened, from the first that led to it, telling the
    /// program that they closed ([`ActionKind::Dismissed`](crate::action::ActionKind::Dismissed)),
    /// so that the item that the press names no longer exists as the program reads it;
    /// an item that opens a submenu stays, and the arrow towards the end of a line presses it too,
    /// the program opening the submenu beside it. In a submenu, the arrow towards the start closes
    /// it, the focus back on its item. Rules select it checked by the state `Checked`, and an item
    /// whose submenu is open by the state `Expanded`.
    MenuItem {
        /// Its label.
        label: String,
        /// The chord of its command's shortcut, as the user reads it, `Ctrl+S`; empty for none.
        shortcut: String,
        /// What it shows besides its label.
        mark: ItemMark,
    },
    /// The box of a section's header (`docs/adr/0151-rich-widgets.md`): laid out as a container,
    /// its section, or a floating panel, lays it in its header, after its title, at the end of the
    /// line, as tall as the header, and never folds it; its builder fills it with what it likes, an
    /// icon, the type of what the section shows, a button of a menu or of reset, whose presses do
    /// not fold the section. Elsewhere, a container.
    SectionHeader,
    /// A panel that floats over a window: a bar of its title, after a mark that shows whether it
    /// is open, then, while it is open, its children, laid out as a container's below the bar, as
    /// a section's are (`docs/adr/0150-layers.md`). The program opens a floating layer
    /// ([`Place::Floating`]) and builds the panel as its only child, which fills it. The pointer
    /// drags the bar to move the layer, and the corner at the end of its bottom to size it; a
    /// press on its mark, or Enter or Space while it holds the focus, folds it to its bar, the
    /// layer as tall as the bar then, and opens it again; a press anywhere on it raises its layer
    /// above the others. The place and the size that the user leaves are the layer's
    /// ([`Ui::layer_place`], [`Ui::set_layer_place`]); whether it is open is kept as a section's,
    /// and rules select it open by the state `Expanded`.
    FloatingPanel {
        /// Its title.
        title: String,
        /// Whether it is open, as the program gives it.
        open: bool,
    },
    /// A button that stays pressed (`docs/adr/0151-rich-widgets.md`): its label, in the middle of
    /// its box, as a button's. A press, or Enter or Space while it holds the focus, turns it on or
    /// off, which the program reads as actions
    /// ([`FieldValue::Checked`](crate::action::FieldValue::Checked)); it keeps what the user
    /// turned under a check box's rule, and rules select it on by the state `Checked`.
    ToggleButton {
        /// Its label.
        label: String,
        /// Whether it is on, as the program gives it.
        on: bool,
    },
    /// A control of segments, laid out as a container, whose children are its segments
    /// ([`Kind::Segment`]), of which one is chosen (`docs/adr/0151-rich-widgets.md`): a press on
    /// another, or the arrows, Home and End while a segment holds the focus, chooses it, as a bar
    /// of tabs does, and the program reads the place of the chosen segment as actions
    /// ([`FieldValue::Chosen`](crate::action::FieldValue::Chosen)), under a check box's rule.
    Segments {
        /// The place of the chosen segment among its segments, as the program gives it.
        chosen: usize,
    },
    /// A segment of a control of segments ([`Kind::Segments`]): its title, in the middle of its
    /// box. Rules select the chosen one by the state `Selected`.
    Segment {
        /// Its title.
        title: String,
    },
    /// A button of a window's frame, which the interface builds alone ([`Ui::set_window_frame`]):
    /// the glyph of its button, of the style's icons, in the middle of its box, drawn at its
    /// text's size and in its color. It takes no focus.
    WindowButton {
        /// What it does.
        button: crate::host::WindowButton,
        /// Whether its window is maximized: the button of maximizing restores it, and shows so.
        restore: bool,
    },
    /// A bar of progress (`docs/adr/0151-rich-widgets.md`): a track, its part up to its share
    /// filled; without a share, a part of it that moves across it with the host's clock, while
    /// what it shows does not know how far it went. It takes neither the pointer nor the focus.
    Progress {
        /// How far it went, from 0 to 1; none while it is not known.
        share: Option<f32>,
    },
    /// A list to choose from: its chosen option, in the middle of its box from top to bottom, as
    /// wide as its widest, and a mark at its end. A press, or Enter, Space, Alt+Down or F4 while it
    /// holds the focus, opens the list of its options below it, in a layer of its own, a menu
    /// ([`Kind::Menu`]) whose items are its options, the chosen one marked and given the focus when
    /// the keyboard opened it; the arrows and the pointer move through it, a press or Enter
    /// chooses, Escape, a press outside or a press on the list to choose from closes it unchanged.
    /// Closed, the arrows up and down choose the option before or after it, Home and End the first
    /// and the last, each passing over the options that are disabled. It keeps the user's choice,
    /// which the program reads as actions
    /// ([`FieldValue::Chosen`](crate::action::FieldValue::Chosen)), under a check box's rule; rules
    /// select it open by the state `Expanded`.
    Choice {
        /// Its options.
        options: Vec<ChoiceOption>,
        /// The place of the chosen option among them, as the program gives it; kept within them.
        chosen: usize,
    },
    /// A color well (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`): a swatch of its
    /// color, over a checkerboard where its alpha shows it, which a press, or Enter or Space while it
    /// holds the focus, opens a picker below, in a layer of its own, as a list to choose from opens
    /// its list, the picker of another well closing; the keyboard finds the picker's square under
    /// the focus. The picker holds a square of saturation and value, a strip of hue and one of alpha
    /// ([`Kind::ColorPart`]), each dragged by the pointer and moved by the arrows, the color's four
    /// channels as fields of numbers, shown to three decimals, and its hexadecimal code, which gives
    /// it whole; Escape, a press outside or a press on the well closes it, the field typed in
    /// committing and the part dragged committing its color. Hue, saturation and value are read on
    /// the color's sRGB encoding, and the well keeps the hue of a gray and the saturation of black,
    /// which the color cannot give back. The square and the strip of hue hold the color within 0
    /// and 1; the strip of alpha changes its alpha alone; a field of a channel takes a finite number
    /// from 0, past 1 too, an alpha up to 1, and gives back another, as the field of the code gives
    /// back a text that names no color. It keeps the user's color, which the program reads as
    /// actions ([`FieldValue::Color`](crate::action::FieldValue::Color)), changed while the pointer
    /// drags and committed once it lets go or a field commits, under a check box's rule; the open
    /// picker shows the program's color as it gives another. Rules select it open by the state
    /// `Expanded`.
    ColorWell {
        /// Its color, as the program gives it.
        color: LinearColor,
    },
    /// A part of a color well's picker, which the interface builds in it: the square of saturation
    /// and value, or the strip of hue or of alpha, drawn in the colors that it chooses among.
    ColorPart(ColorPart),
    /// A surface that the program draws and moves through with the pointer, an editor's viewport:
    /// its image drawn into its whole box, as an image of colors, over its border and padding, if
    /// any, and the pointer's
    /// presses, moves and wheel over it given to the program as actions
    /// ([`ActionKind::Surface`](crate::action::ActionKind::Surface)), which the interface takes. A
    /// button pressed over it holds the pointer until it is let go, wherever it goes: the surface's
    /// moves come meanwhile, and the keys without Control, Alt or Super reach the program, typing
    /// in no field and running no shortcut, so that the keys that fly through it fly
    /// (`docs/adr/0158-the-viewport.md`).
    Surface {
        /// The image that the program draws, which the program that draws the display list gives.
        image: ImageKey,
    },
}

/// A part of a color well's picker ([`Kind::ColorPart`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ColorPart {
    /// The square of saturation, along it, and value, up it, in the well's hue.
    Square,
    /// The strip of hue, from 0° at its left to 360° at its right, whatever the direction of its
    /// root: colors are not text.
    Hue,
    /// The strip of alpha, from clear at its left to opaque at its right.
    Alpha,
}

/// An option of a list to choose from ([`Kind::Choice`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChoiceOption {
    /// Its label.
    pub label: String,
    /// Whether it is disabled: the keys and the pointer pass over it, and neither the user nor an
    /// agent chooses it; the program may still give it chosen, as the variant that a value holds
    /// is chosen whether or not a new value can start in it
    /// (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`).
    pub disabled: bool,
    /// Its tooltip in the open list, if it has one.
    pub help: Option<Tooltip>,
}

impl From<String> for ChoiceOption {
    fn from(label: String) -> Self {
        Self {
            label,
            ..Self::default()
        }
    }
}

impl From<&str> for ChoiceOption {
    fn from(label: &str) -> Self {
        Self::from(label.to_owned())
    }
}

/// What an element's tooltip shows ([`Element::tooltip`](Element::tooltip)): a title, which may be
/// empty, above a text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tooltip {
    /// Its title, empty for none: the name of what the element edits.
    pub title: String,
    /// Its text.
    pub text: String,
}

impl Tooltip {
    /// What screen readers read of it, as its element's description: its title, then its text,
    /// `Roughness: how rough the surface is`.
    pub fn description(&self) -> String {
        if self.title.is_empty() {
            self.text.clone()
        } else {
            format!("{}: {}", self.title, self.text)
        }
    }
}

/// The family of units of a field of numbers ([`Kind::NumberField`]): its number is in the family's
/// base unit, which the field shows after it, and what is typed in it may be written in any unit
/// of the family, `10cm`, converted to the base unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Units {
    /// No unit: what is typed holds none.
    #[default]
    None,
    /// Lengths, in meters: millimeters `mm`, centimeters `cm`, meters `m`, kilometers `km`.
    Length,
    /// Angles, in degrees: degrees `°` or `deg`, radians `rad`.
    Angle,
    /// Times, in seconds: milliseconds `ms`, seconds `s`.
    Time,
}

/// What an item of a menu ([`Kind::MenuItem`]) shows besides its label and its shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemMark {
    /// Nothing: an item that runs its command.
    None,
    /// A tick, where it is checked, as the program gives it: an item that turns something on or
    /// off, which the program turns as it reads the press.
    Check(bool),
    /// A chevron: an item that opens a submenu.
    Submenu,
}

impl Kind {
    /// Whether a press of the pointer reaches it, and the focus: a button, a field, a check box, a
    /// slider, a section, a tab, two panels and their handle, a splitter, an item of a menu, a list to choose
    /// from, a floating panel, a button that toggles, a segment, a color well or a part of its
    /// picker.
    pub(crate) fn takes_pointer(&self) -> bool {
        matches!(
            self,
            Self::Button { .. }
                | Self::TextField { .. }
                | Self::NumberField { .. }
                | Self::CheckBox { .. }
                | Self::Slider { .. }
                | Self::Section { .. }
                | Self::Tab { .. }
                | Self::Split { .. }
                | Self::Splitter { .. }
                | Self::MenuItem { .. }
                | Self::Choice { .. }
                | Self::FloatingPanel { .. }
                | Self::ToggleButton { .. }
                | Self::Segment { .. }
                | Self::WindowButton { .. }
                | Self::ColorWell { .. }
                | Self::ColorPart(_)
        )
    }
}

/// The state of an element that its builder does not give: whether the pointer is over it, it is
/// pressed, disabled or holds the focus. The interface's input sets whether it is hovered, pressed
/// and focused, the action that it runs whether it is unavailable, and the program whether it is
/// disabled ([`Ui::set_state`]); rules select elements by it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ElementState {
    /// The pointer is over it.
    pub hovered: bool,
    /// It is pressed.
    pub pressed: bool,
    /// The program disabled it: it takes no input ([`ElementState::shows_disabled`]).
    pub disabled: bool,
    /// The action that it runs cannot run now ([`Ui::set_unavailable`]): it takes no input either.
    /// The interface sets it.
    pub unavailable: bool,
    /// It holds the focus: the keys reach it first. The interface sets it ([`Ui::set_focus`]).
    pub focused: bool,
    /// It holds a focus that shows: one that the keyboard, an agent or the program gave, not a
    /// press of the pointer (`docs/adr/0149-the-looks-foundations.md`). The interface sets it.
    pub focus_visible: bool,
    /// It is checked: a check box, as the program gave it or the user toggled it.
    pub checked: bool,
    /// It is open: a section, as the program gave it or the user opened it.
    pub expanded: bool,
    /// It is the chosen tab of its bar.
    pub selected: bool,
}

impl ElementState {
    /// Whether it takes no input, and shows so: the program disabled it, or the action that it runs
    /// cannot run now.
    pub fn shows_disabled(&self) -> bool {
        self.disabled || self.unavailable
    }
}

/// An element as a builder describes it: what it is, its classes and its style. The tree keeps
/// the element it built before for the same key and kind, and redoes of it only what changed.
///
/// Its style starts from its kind's defaults, whose colors the themes' roles give; then come the
/// rules that select it, in their order, then its own style, which its code writes
/// ([`Element::style`]), in the *mask order* ([`Ui::set_style`]): what the code sets is kept,
/// whatever its value, but where the last rule that set a field names a state, which the code's
/// base gives way to; the code's own states come last. A color, a list and an option are each one
/// field, set whole; an array's elements are each one: a width set leaves the height alone.
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// What it is.
    pub kind: Kind,
    /// The classes that rules select it by.
    pub classes: Vec<String>,
    /// What its code wrote of its style ([`Element::style`]).
    pub style: OwnStyle,
    /// What it is to whoever reads the interface without seeing it; `None` for what its kind
    /// makes it ([`Ui::meaning`]).
    pub role: Option<Role>,
    /// Its name to whoever reads the interface without seeing it; `None` for a button's label or a
    /// text's, or no name.
    pub name: Option<String>,
    /// What shows below it once the pointer has rested on it for half a second of the interface's
    /// clock, or once the keys gave it the focus, and that screen readers read as its description
    /// (`docs/adr/0150-layers.md`); `None` for none.
    pub tooltip: Option<Tooltip>,
    /// The text that a field shows, in its control's track color, while it holds nothing, and that
    /// screen readers read as its placeholder (`docs/adr/0151-rich-widgets.md`); `None` for none,
    /// and for an element that is no field.
    pub placeholder: Option<String>,
    /// Its level in a tree, from 1 for the tree's top items, which screen readers read
    /// (`docs/adr/0167-the-hierarchy.md`); `None` for an element that has none.
    pub level: Option<usize>,
    /// Whether it opens and closes, open or not as its state says ([`ElementState::expanded`]), as
    /// an item of a tree that holds others: screen readers say so of it.
    pub expandable: bool,
    /// Whether the pointer drags it once pressed and moved a few pixels, rather than press it
    /// (`docs/adr/0168-rearranging-the-hierarchy.md`).
    pub draggable: bool,
    /// Whether what is dragged drops on it ([`ActionKind::Dropped`](crate::action::ActionKind::Dropped)).
    pub drop_target: bool,
    /// Whether it is a pane, one of the places of its root that F6 moves the focus between
    /// (`docs/adr/0172-regions-of-tabs.md`).
    pub pane: bool,
    /// The number of the answer that it and what it holds ask of the person alone, whom no agent
    /// answers for ([`Element::guarded`]); `None` for an element that asks nothing so.
    pub guard: Option<u64>,
    /// The action that a press of it runs ([`Element::runs`]); `None` for an element whose press
    /// the program reads itself.
    pub runs: Option<Box<Call>>,
}

impl Element {
    /// A box that holds others.
    pub fn container() -> Self {
        Self::of(Kind::Container)
    }

    /// A text.
    pub fn label(text: impl Into<String>) -> Self {
        Self::of(Kind::Label(text.into()))
    }

    /// The whole of an image of colors, drawn as it is.
    pub fn image(image: ImageKey) -> Self {
        let kind = Kind::Image {
            image,
            part: Rect::new(0.0, 0.0, 1.0, 1.0),
            kind: ImageKind::Color,
            color: LinearColor::WHITE,
        };
        Self::of(kind)
    }

    /// A surface that the program draws into `image` and moves through with the pointer
    /// ([`Kind::Surface`]).
    pub fn surface(image: ImageKey) -> Self {
        Self::of(Kind::Surface { image })
    }

    /// A button with its label.
    pub fn button(label: impl Into<String>) -> Self {
        Self::of(Kind::Button {
            label: label.into(),
        })
    }

    /// A box whose children scroll inside it.
    pub fn scroll() -> Self {
        Self::of(Kind::Scroll)
    }

    /// A list of `rows` rows of `row_height` logical pixels, of which only those that show are
    /// built. Its rows grow with the user's size of text at the list's own text, each whole in
    /// pixels of the screen ([`Ui::set_preferences`]).
    pub fn list(rows: usize, row_height: f32) -> Self {
        Self::of(Kind::List { rows, row_height })
    }

    /// A field of one line of text, holding `text`.
    pub fn text_field(text: impl Into<String>) -> Self {
        let kind = Kind::TextField {
            text: text.into(),
            multiline: false,
            search: false,
            secret: false,
        };
        Self::of(kind)
    }

    /// A field of several lines of text, holding `text`.
    pub fn text_area(text: impl Into<String>) -> Self {
        let kind = Kind::TextField {
            text: text.into(),
            multiline: true,
            search: false,
            secret: false,
        };
        Self::of(kind)
    }

    /// A field of search, of one line, holding `text`.
    pub fn search_field(text: impl Into<String>) -> Self {
        let kind = Kind::TextField {
            text: text.into(),
            multiline: false,
            search: true,
            secret: false,
        };
        Self::of(kind)
    }

    /// A field of one line of a secret, holding `text`, as a password: drawn masked, its text read
    /// by the program alone ([`Kind::TextField`]'s `secret`). To show it, as the person asks, build
    /// an [`Element::text_field`] in its place under the same key: the input method is still told a
    /// secret, which it is not of a field that was never one.
    pub fn secret_field(text: impl Into<String>) -> Self {
        let kind = Kind::TextField {
            text: text.into(),
            multiline: false,
            search: false,
            secret: true,
        };
        Self::of(kind)
    }

    /// A field of a number, holding `value`, which a drag of one logical pixel changes by `step`.
    /// What the user types reads as an expression: the four operations, parentheses, a sign, `pi`,
    /// and `sqrt`, `sin`, `cos`, `abs`, `min` and `max`, whose angles are in radians; its numbers
    /// as Rust writes them, their decimals after a full stop: `2,5` reads as none.
    pub fn number_field(value: f64, step: f64) -> Self {
        let kind = Kind::NumberField {
            value,
            step,
            prefix: String::new(),
            units: Units::None,
            single_precision: false,
        };
        Self::of(kind)
    }

    /// A check box with its label, checked or not.
    pub fn check_box(label: impl Into<String>, checked: bool) -> Self {
        let kind = Kind::CheckBox {
            label: label.into(),
            checked,
        };
        Self::of(kind)
    }

    /// A bar of tabs, the tab at `chosen` among those that its builder adds chosen.
    pub fn tab_bar(chosen: usize) -> Self {
        Self::of(Kind::TabBar { chosen })
    }

    /// A tab of a bar of tabs, with its title.
    pub fn tab(title: impl Into<String>) -> Self {
        Self::of(Kind::Tab {
            title: title.into(),
            count: None,
        })
    }

    /// A tab of a bar of tabs, with its title and the count that it shows after it.
    pub fn counted_tab(title: impl Into<String>, count: u64) -> Self {
        Self::of(Kind::Tab {
            title: title.into(),
            count: Some(count),
        })
    }

    /// A button that stays pressed, with its label, on or off.
    pub fn toggle_button(label: impl Into<String>, on: bool) -> Self {
        let kind = Kind::ToggleButton {
            label: label.into(),
            on,
        };
        Self::of(kind)
    }

    /// A control of segments, the segment at `chosen` among those that its builder adds chosen.
    pub fn segments(chosen: usize) -> Self {
        Self::of(Kind::Segments { chosen })
    }

    /// A segment of a control of segments, with its title.
    pub fn segment(title: impl Into<String>) -> Self {
        Self::of(Kind::Segment {
            title: title.into(),
        })
    }

    /// A bar of progress at `share`, from 0 to 1, or moving without one, for none.
    pub fn progress(share: Option<f32>) -> Self {
        Self::of(Kind::Progress { share })
    }

    /// Two panels side by side, or one above the other, the first taking `share` of its length;
    /// its builder adds them.
    pub fn split(side_by_side: bool, share: f32) -> Self {
        Self::of(Kind::Split {
            side_by_side,
            share,
        })
    }

    /// A border between the child of its box before it and the child after it, the two side by
    /// side or one above the other, the first taking `share` of their length
    /// (`docs/adr/0172-regions-of-tabs.md`).
    pub fn splitter(side_by_side: bool, share: f32) -> Self {
        Self::of(Kind::Splitter {
            side_by_side,
            share,
        })
    }

    /// The box of a section's header, whose builder adds what it holds.
    pub fn section_header() -> Self {
        Self::of(Kind::SectionHeader)
    }

    /// A section that folds, with its title, open or not.
    pub fn section(title: impl Into<String>, open: bool) -> Self {
        let kind = Kind::Section {
            title: title.into(),
            open,
        };
        Self::of(kind)
    }

    /// A slider from `min` to `max`, at `value`, by multiples of `step` from `min`, 0 for any
    /// value.
    pub fn slider(value: f64, min: f64, max: f64, step: f64) -> Self {
        Self::of(Kind::Slider {
            value,
            min,
            max,
            step,
            logarithmic: false,
            reversed: false,
        })
    }

    /// A menu, whose builder adds its items.
    pub fn menu() -> Self {
        Self::of(Kind::Menu)
    }

    /// A bar of menus, whose builder adds its items, each of [`ItemMark::Submenu`], which opens its
    /// menu: an item of another mark in a bar is pressed as a menu's item is, opening nothing.
    pub fn menu_bar() -> Self {
        Self::of(Kind::MenuBar)
    }

    /// An item of a menu, with its label, the chord of its shortcut as the user reads it, empty for
    /// none, and its mark. It stands in an [`Element::menu`] or an [`Element::menu_bar`], which the
    /// arrows move in.
    pub fn menu_item(
        label: impl Into<String>,
        shortcut: impl Into<String>,
        mark: ItemMark,
    ) -> Self {
        let kind = Kind::MenuItem {
            label: label.into(),
            shortcut: shortcut.into(),
            mark,
        };
        Self::of(kind)
    }

    /// A panel that floats over a window, with its title, open or not.
    pub fn floating_panel(title: impl Into<String>, open: bool) -> Self {
        let kind = Kind::FloatingPanel {
            title: title.into(),
            open,
        };
        Self::of(kind)
    }

    /// A color well of `color` ([`Kind::ColorWell`]).
    pub fn color_well(color: LinearColor) -> Self {
        Self::of(Kind::ColorWell { color })
    }

    /// A list to choose from, of `options`, the one at `chosen` chosen: each a label, or a
    /// [`ChoiceOption`] that may be disabled and carry help.
    pub fn choice(
        options: impl IntoIterator<Item = impl Into<ChoiceOption>>,
        chosen: usize,
    ) -> Self {
        let options = options.into_iter().map(Into::into).collect();
        Self::of(Kind::Choice { options, chosen })
    }

    /// An element of `kind`, of no class and no style of its own.
    pub fn of(kind: Kind) -> Self {
        Self {
            kind,
            classes: Vec::new(),
            style: OwnStyle::default(),
            role: None,
            name: None,
            tooltip: None,
            placeholder: None,
            level: None,
            expandable: false,
            draggable: false,
            drop_target: false,
            pane: false,
            guard: None,
            runs: None,
        }
    }

    /// The element, its own style written by `write` after what it held: the declarations that
    /// `write` sets, whatever their values, for its base and its states, with the place of this
    /// call ([`OwnStyle`], `docs/adr/0231-an-elements-own-style-written-in-code.md`).
    #[must_use]
    #[track_caller]
    pub fn style(mut self, write: impl FnOnce(StyleBuilder) -> StyleBuilder) -> Self {
        self.style
            .extend(write(StyleBuilder::new(Location::caller())));
        self
    }

    /// The element, holding the class `class` too. A style sheet's rule never selects a class that
    /// starts with `$`: a name there never starts so
    /// (`docs/adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md`).
    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.classes.push(class.into());
        self
    }

    /// The element, of the role `role` ([`Ui::meaning`]).
    #[must_use]
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    /// The element at `level` in a tree, from 1 for the tree's top items, as an item of a tree
    /// ([`Role::TreeItem`]) is: screen readers read it (`docs/adr/0167-the-hierarchy.md`).
    #[must_use]
    pub fn level(mut self, level: usize) -> Self {
        self.level = Some(level);
        self
    }

    /// The element, which the pointer drags once pressed and moved a few pixels, rather than press
    /// it, onto an element that takes drops ([`Element::drop_target`], [`Ui::dragging`]); agents
    /// drop it through [`Ui::drop`] (`docs/adr/0168-rearranging-the-hierarchy.md`).
    #[must_use]
    pub fn draggable(mut self) -> Self {
        self.draggable = true;
        self
    }

    /// The element, a pane: one of the places of its root that F6 moves the focus between, to its
    /// first element that takes the focus (`docs/adr/0172-regions-of-tabs.md`).
    #[must_use]
    pub fn pane(mut self) -> Self {
        self.pane = true;
        self
    }

    /// The element, which asks something of the person alone, through the buttons that it holds: a
    /// change that an agent proposes, to keep or to refuse. No agent acts on it nor on what it
    /// holds, nor moves the focus into it, though it reads them as any element. It holds the layers
    /// that stand beside or over it, or over what it holds, too: the list of a choice, the picker of
    /// a color well, the menu of a button; no agent acts in one whose opener is gone either, which the
    /// next frame closes. The person's presses there act only once half a second
    /// passed ([`PERSON_ROOT_DELAY`]) since it first showed, moved, asked for another answer, since
    /// its window took the focus, since what covered it was pressed, moved or went, or since a layer
    /// of its window, a tooltip aside, was dismissed or gave the focus back, so that a click or a key
    /// meant for something else answers nothing: nor does a press begun before then, however late it
    /// is let go, nor a key held, nor what a press dragged. A submenu that closes keeps the menus that
    /// led to it at work, not what lies beside them; and a layer that it holds, pressed or gone where
    /// it covered the element, has only the pointer on the element itself wait, not what the person
    /// does in its layers. A layer that an agent closes makes only what it covered wait, and what
    /// takes the focus back: an agent whose own list lies over the element can still keep it waiting,
    /// by opening and closing it, never answer it.
    /// A layer has no half second of its own: its buttons act as soon as it shows or is uncovered,
    /// where the element's own time passed. A program that opens one under the pointer by itself
    /// guards what it holds. A control that takes no action yet keeps what it shows; a field keeps
    /// what the person types there, which a later commit gives; a code typed in a color's picker that
    /// closes meanwhile is given up. The program's own calls set at any time what only the interface
    /// keeps, an open section, the share of two panels ([`Ui::set_open`], [`Ui::set_share`]): an
    /// agent's never do. `answer` names what is asked:
    /// the program gives another number whenever what a press would answer changes, or what the
    /// element holds moves inside it. One guarded element may hold another, which then counts its own
    /// half second alone.
    ///
    /// Unlike a root of the person's ([`RootSettings::person`]), it stands among the program's
    /// elements, below its dialogs and its menus, and its actions are the program's
    /// ([`Ui::take_actions`])
    /// (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).
    #[must_use]
    pub fn guarded(mut self, answer: u64) -> Self {
        self.guard = Some(answer);
        self
    }

    /// The element, a button or an item of a menu, whose press runs `call`: the program reads
    /// [`ActionKind::Run`](crate::action::ActionKind::Run) in place of a press. It shows disabled
    /// while the program says that the action cannot run ([`Ui::set_unavailable`]). Where the action
    /// asks the person ([`Asks::Person`](crate::declaration::Asks)), it is guarded as
    /// [`Element::guarded`] says, in a program that serves agents (the feature `agents`): no agent
    /// presses it nor gives it the focus, for the person's next key to press, and the person's own
    /// press waits for its half second.
    /// An item that opens a submenu, and any other element, is pressed as without it.
    #[must_use]
    pub fn runs(mut self, call: Call) -> Self {
        self.runs = Some(Box::new(call));
        self
    }

    /// The element, on which what is dragged drops, as
    /// [`ActionKind::Dropped`](crate::action::ActionKind::Dropped) gives it
    /// (`docs/adr/0168-rearranging-the-hierarchy.md`).
    #[must_use]
    pub fn drop_target(mut self) -> Self {
        self.drop_target = true;
        self
    }

    /// The element, which opens and closes, open or not as its state says
    /// ([`ElementState::expanded`]), as an item of a tree that holds others: screen readers say
    /// so of it (`docs/adr/0167-the-hierarchy.md`).
    #[must_use]
    pub fn expandable(mut self) -> Self {
        self.expandable = true;
        self
    }

    /// The element, named `name` for whoever reads the interface without seeing it: a container
    /// so named means something, a [`Role::Group`] unless it has another role ([`Ui::meaning`]).
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The element, with a tooltip of `text` (the field [`tooltip`](Self::tooltip)): the
    /// interface shows it in a layer below the element, which the pointer passes through, a
    /// container of the class `tooltip` holding a label.
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(Tooltip {
            title: String::new(),
            text: text.into(),
        });
        self
    }

    /// The element, with a tooltip of a title and a text (the field [`tooltip`](Self::tooltip)),
    /// as a program gives one from the documentation of what a field edits
    /// (`docs/adr/0151-rich-widgets.md`): the title in a label of the class `tooltip-title`, above
    /// the text.
    #[must_use]
    pub fn help(mut self, title: impl Into<String>, text: impl Into<String>) -> Self {
        self.tooltip = Some(Tooltip {
            title: title.into(),
            text: text.into(),
        });
        self
    }

    /// The element, a field of numbers, with `prefix` before its number, which the pointer drags:
    /// `X` for a vector's first component ([`Kind::NumberField`]). Nothing changes for another
    /// element.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        if let Kind::NumberField { prefix: held, .. } = &mut self.kind {
            *held = prefix.into();
        }
        self
    }

    /// The element, a slider, mapping its values on a logarithmic scale ([`Kind::Slider`]).
    /// Nothing changes for another element.
    #[must_use]
    pub fn logarithmic(mut self) -> Self {
        if let Kind::Slider { logarithmic, .. } = &mut self.kind {
            *logarithmic = true;
        }
        self
    }

    /// The element, a slider, running from its most value to its least ([`Kind::Slider`]).
    /// Nothing changes for another element.
    #[must_use]
    pub fn reversed(mut self) -> Self {
        if let Kind::Slider { reversed, .. } = &mut self.kind {
            *reversed = true;
        }
        self
    }

    /// The element, a field of numbers, of the family of units `units` ([`Kind::NumberField`]).
    /// Nothing changes for another element.
    #[must_use]
    pub fn units(mut self, units: Units) -> Self {
        if let Kind::NumberField { units: held, .. } = &mut self.kind {
            *held = units;
        }
        self
    }

    /// The element, a field of numbers, holding a number that the program keeps in an `f32`
    /// ([`Kind::NumberField`]). Nothing changes for another element.
    #[must_use]
    pub fn single_precision(mut self) -> Self {
        if let Kind::NumberField {
            single_precision, ..
        } = &mut self.kind
        {
            *single_precision = true;
        }
        self
    }

    /// The element, a field, showing `text` while it holds nothing (the field
    /// [`placeholder`](Self::placeholder)).
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }
}

/// The direction in which a root lays out its lines: its children's start and end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LayoutDirection {
    /// The start is at the left.
    #[default]
    LeftToRight,
    /// The start is at the right: the layout mirrored.
    RightToLeft,
}

/// A root of the tree: the target it draws on, a window or any image that the host draws its display
/// list into, whose content area it fills, below the bar of the window's frame where uwui draws one
/// ([`Ui::set_window_frame`]), at its target's size and scale ([`Ui::set_target_size`]); how it
/// lays out its lines; whether it is modal.
///
/// Roots are stacked in the order they are added, the last on top, drawn last; a root over another
/// takes the pointer where it acts, and lets it through elsewhere, as [`Ui::element_at`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RootSettings {
    /// The direction of its lines.
    pub direction: LayoutDirection,
    /// Whether it is modal, as the root is added: while it is there, the roots below it on its
    /// target take no input, and the focus of its target stays among its elements, given back to
    /// the element that held it when it is removed. The roots of other targets go on as before.
    pub modal: bool,
    /// The target that it draws on, and whose input reaches it: a window, a region of the host's
    /// image, a texture ([`TargetId::MAIN`] for a host of one). A layer draws on the target of the
    /// root that it opens over, whatever this says
    /// (`docs/adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md`).
    pub target: TargetId,
    /// Whether it is the person's alone, as the root is added: the host's prompt that asks the
    /// person, or its mark of the agents attached. It stands above the program's roots, no agent
    /// reaches it ([`Origin::Agent`](crate::action::Origin::Agent)), and its elements take no
    /// action in the half second after its first frame or its window's focus
    /// ([`PERSON_ROOT_DELAY`]), but for what takes a right away from an agent, which does not wait
    /// for the focus, and waits again where it moved. A style sheet gives its elements the fonts of
    /// their texts, before every family registered, and nothing else: their own styles lay them out
    /// and draw them
    /// (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
    pub person: bool,
}

impl RootSettings {
    /// A root on `target`, laid out from left to right, not modal.
    pub fn on(target: TargetId) -> Self {
        Self {
            direction: LayoutDirection::LeftToRight,
            modal: false,
            target,
            person: false,
        }
    }
}

/// What changed in an element since it was last laid out and drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Changed {
    /// Its style: the rules that select it are matched again, and its style made again.
    pub(crate) style: bool,
    /// Its layout, or its children's: the root is laid out again.
    pub(crate) layout: bool,
    /// How it is drawn.
    pub(crate) paint: bool,
    /// What it means: its role, name, value, states, actions, bounds, the elements that mean
    /// something nearest below it, or a field's text. One bit for each reader of meaning that
    /// holds it among its marks ([`Ui::add_meaning_reader`]), so that a reader lists it once.
    pub(crate) meaning: u64,
}

/// What a frame of one target did ([`Ui::frame`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameStats {
    /// The builders that ran, of those that [`Ui::build`] was given, since the last frame of any
    /// target.
    pub built: usize,
    /// The target's elements whose rules were matched again, and their style made again.
    pub styled: usize,
    /// The target's roots laid out again.
    pub layouts: usize,
    /// The target's lists whose rows alone were laid out again, their roots not.
    pub lists: usize,
    /// The target's elements drawn again.
    pub painted: usize,
    /// The elements in the tree, of every target.
    pub elements: usize,
    /// The elements that the frame's walks reached: each element of the target's roots, to find
    /// what to draw again, and each one shown, to gather its display list, even when nothing
    /// changed. What a frame costs grows with it; an element hidden is reached, what it holds is
    /// not.
    pub visited: usize,
    /// Whether, on the target, a transition goes on after this frame, the pointer rests where a
    /// tooltip will show or a submenu open, a bar of progress without a share moves, or, on
    /// [`TargetId::MAIN`], a notification waits for its time to end: a program that draws only
    /// when something changes draws the next frame too.
    pub animating: bool,
    /// The time that the host gave the target's frame, as given, with its source
    /// ([`Ui::set_frame_shown`]).
    pub shown: FrameShown,
}

/// An element in the arena.
pub(crate) struct Node {
    /// The number that names it to whoever reads what the interface means, given to no other
    /// element of the interface ([`MeaningNode::number`]).
    pub(crate) number: u64,
    pub(crate) key: Key,
    pub(crate) parent: Option<ElementId>,
    pub(crate) children: Vec<ElementId>,
    pub(crate) element: Element,
    pub(crate) state: ElementState,
    /// The root's settings, for a root.
    pub(crate) root: Option<RootSettings>,
    /// The target that it draws on, its root's, kept here so that a frame finds what is its own
    /// without walking up to each element's root. A root's settings name it too; a move to another
    /// target changes both (`Ui::move_to_target`).
    pub(crate) drawn_on: TargetId,
    /// The revision its children were last built for, for an element that a builder fills.
    pub(crate) built: Option<u64>,
    /// Whether its builder runs again whatever the revision: a list below it shows other rows.
    pub(crate) rebuild: bool,
    /// The element whose builder made it, which runs again when it is a list that shows other rows.
    pub(crate) owner: Option<ElementId>,
    /// The rows that a list built.
    pub(crate) rows_built: Range<usize>,
    /// How far its content is scrolled, in logical pixels, for a box that scrolls or a list.
    pub(crate) scroll: [f32; 2],
    /// How far its content was scrolled as it was last laid out, which the boxes of its content
    /// were placed by.
    pub(crate) laid_scroll: [f32; 2],
    pub(crate) changed: Changed,
    /// What flexbox and grid know of it.
    pub(crate) taffy: taffy::Style,
    pub(crate) cache: taffy::Cache,
    pub(crate) unrounded: taffy::Layout,
    pub(crate) layout: taffy::Layout,
    /// Its box on its root, in pixels of the screen, and the rectangle it is cut to.
    pub(crate) rect: Rect,
    pub(crate) clip: Option<Rect>,
    /// Its style: the rules' that select it, and its element's.
    pub(crate) style: Arc<Style>,
    /// What it draws, kept until it changes, each with the rectangle it is cut to besides its
    /// element's clip: a field's text, cut to its content box.
    pub(crate) primitives: Vec<(Primitive, Option<Rect>)>,
    /// What a field keeps: the text that the user types, its selection and its undo.
    pub(crate) field: Option<Box<field::Field>>,
    /// What a check box or a slider keeps: the value that the program last gave, and a slider's
    /// own.
    pub(crate) control: Option<control::Control>,
    /// Whether it was styled once: a new element shows its style at once, without a transition.
    pub(crate) styled: bool,
    /// The states that answer a person, `Hovered`, `Pressed` and `FocusVisible`, that held when it
    /// was last styled, by their bits, whether its style changed or not: a transition that they
    /// start follows the host's clock.
    pub(crate) person_states: u8,
    /// What the user's size of text multiplied its text by, which a list's rows grow by.
    pub(crate) text_ratio: f32,
    /// The transition of its colors and opacity under way, its style its interpolation.
    pub(crate) motion: Option<Box<motion::Motion>>,
    /// A section's growing or shrinking under way.
    pub(crate) reveal: Option<motion::Reveal>,
    /// What the interface keeps of a layer, for a root that it places.
    pub(crate) layer: Option<Box<layer::Held>>,
}

/// A place in the arena.
struct Slot {
    generation: u32,
    node: Option<Node>,
}

/// An interface: its roots, their trees of elements, the fonts their texts are laid out with, and
/// what each element lays out and draws, kept from one frame to the next.
///
/// A program builds its elements with [`Ui::build`] each frame, which runs a builder only when the
/// revision it gives moved; elements built again are matched with those before by their keys, so
/// that what the builder does not give, a scroll, a state, survives. [`Ui::frame`] then lays out
/// the roots where something changed, places again what scrolled, draws again the elements that
/// changed or moved, and gives the display list. A frame where nothing changed lays out and draws
/// nothing; it gathers the display list from what each element drew before.
///
/// Lengths are logical pixels in styles and pixels of the screen, logical pixels times the scale of
/// the root's target ([`Ui::set_target_size`]), in what a frame gives: boxes, clips and the display
/// list.
///
/// A person's input reaches it as events that the host gives, the pointer's moves and buttons, the
/// wheel, the modifiers, the keys and input methods ([`Ui::event`]), which become *actions*; an
/// agent sends actions themselves ([`Ui::act`]). The program reads them from a queue
/// ([`Ui::take_actions`]).
///
/// ```
/// use uwui::Rect;
/// use uwui::style::Dimension;
/// use uwui::text::Fonts;
/// use uwui::host::{TargetId, TargetSize};
/// use uwui::tree::{Element, LayoutDirection, RootSettings, Ui};
///
/// let mut ui = Ui::new(Fonts::new());
/// // The host gives its target the size of its image, 400 × 300 logical pixels at scale 2.
/// let size = TargetSize::new([800, 600], 2.0).expect("a size above zero, a valid scale");
/// ui.set_target_size(TargetId::MAIN, size);
/// let settings = RootSettings {
///     direction: LayoutDirection::RightToLeft,
///     ..RootSettings::on(TargetId::MAIN)
/// };
/// let root = ui.add_root("main", settings, |s| s);
/// let panel_box = Element::container().style(|s| {
///     s.width(Dimension::Pixels(100.0))
///         .height(Dimension::Pixels(50.0))
/// });
/// let mut panel = None;
/// ui.build(root, 1, |children| {
///     panel = Some(children.add("panel", panel_box, |_| {}));
/// });
/// let (_list, stats) = ui.frame(uwui::host::TargetId::MAIN);
/// assert_eq!(stats.layouts, 1);
/// // At the start of a line laid out from right to left, in pixels of the screen.
/// assert_eq!(ui.rect(panel.unwrap()), Some(Rect::new(600.0, 0.0, 200.0, 100.0)));
/// // Nothing changed: nothing laid out nor drawn.
/// let (_list, stats) = ui.frame(uwui::host::TargetId::MAIN);
/// assert_eq!((stats.layouts, stats.painted), (0, 0));
/// ```
pub struct Ui {
    slots: Vec<Slot>,
    free: Vec<u32>,
    roots: Vec<ElementId>,
    pub(crate) fonts: Fonts,
    pub(crate) texts: TextCache,
    built: usize,
    /// The lists whose rows changed, and nothing else: their rows are laid out again alone.
    relaid: Vec<ElementId>,
    /// The builders asked to run again though their revision did not move: a list that shows rows
    /// that its builder has not built, a bar of tabs whose chosen tab changed.
    asked: Vec<ElementId>,
    /// The elements whose content scrolled: what lies below them is placed again.
    scrolled: Vec<ElementId>,
    /// The elements whose style is to be made again.
    restyled: Vec<ElementId>,
    /// The rules of the style sheets that style the elements, their theme's values in them.
    rules: Vec<Rule>,
    /// What a person's input reached, and the actions that wait for the program.
    interaction: Interaction,
    /// The clipboard as the host serves it: what waits to be written, the reads awaited.
    clipboard: clipboard::Clipboard,
    /// The tokens that the interface declared, the core's roles first
    /// (`docs/adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md`).
    declared: Vec<Erased>,
    /// The value of each token declared, which own styles and each kind's defaults take.
    tokens: TokenValues,
    /// The table that the next [`Ui::set_style`] reads the tokens into, the one before kept for its
    /// room, so that reading them again allocates nothing.
    spare_tokens: TokenValues,
    /// The styles that elements start from, under every rule: one for each set of kinds whose
    /// defaults are the same.
    bases: Vec<Style>,
    /// The place in `bases` of each kind's, by [`KindName::index`].
    base_of: [u8; KindName::ALL.len()],
    /// The tokens that the themes lacked and that a warning told, each once.
    warned: Vec<&'static str>,
    /// The tokens that own styles named and that no list declared, which a warning told, each once.
    undeclared: Vec<&'static str>,
    /// The kinds and states of the pointer that an own style wrote for a kind that the pointer
    /// never reaches, which a debug build told, each once.
    vain_states: Vec<(KindName, StateName)>,
    /// The styles made, by the rules that select their elements, then the base that they start
    /// from and the elements' own styles.
    styles: HashMap<Vec<u32>, Vec<Made>>,
    /// The rules that select the element being styled, a list kept to be filled again.
    selected: Vec<u32>,
    /// The number that the next element, or run of a field's text, is given: from 1, so that 0
    /// names none.
    next_number: u64,
    /// The number that names this interface among others, which its readers of meaning carry.
    identity: u64,
    /// The readers of meaning, each in its slot, with what changed for it since it last took its
    /// changes ([`Ui::add_meaning_reader`]).
    readers: Vec<meaning::ReaderSlot>,
    /// The bars of progress without a share that the last frame drew, which move with the clock and
    /// are drawn again each frame.
    spinning: Vec<ElementId>,
    /// The palette of commands, while it is open; the sheet of shortcuts's layer, while it is; the
    /// notifications that show.
    palette: Option<palette::Palette>,
    sheet: Option<ElementId>,
    /// The picker of colors that a color well opened, while one is open.
    picker: Option<color::Picker>,
    notices: notify::Notices,
    /// The roots of the person's alone, above the program's (`tree/person.rs`).
    persons: person::PersonRoots,
    /// The host's clock: the latest time that the host gave, of any target's frame or of an event,
    /// which never goes back ([`Ui::set_frame_shown`], [`Ui::event`]): what waits counts on it.
    now: Instant,
    /// The windows' frames that the interface draws ([`Ui::set_window_frame`]).
    window_frames: frame::Frames,
    /// Each target's frames' time, and whether it holds a change to draw.
    frames: Vec<clock::TargetFrame>,
    /// The clocks that the host gave roots ([`Ui::set_root_clock`]); a root that it gave none
    /// follows the host's.
    clocks: Vec<(ElementId, RootClock)>,
    /// The host's waker ([`Ui::set_waker`]).
    waker: Waker,
    /// What the user chose over every look ([`Ui::set_preferences`]).
    preferences: Preferences,
    /// The elements whose transition is under way.
    moving: Vec<ElementId>,
    /// The styles that transitions show at this frame, one for the elements that move alike,
    /// emptied at each frame (`docs/adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md`).
    shown: motion::ShownStyles,
    /// Whether Tab enters the interface while no focus takes the keys ([`Ui::set_tab_enters`]).
    tab_enters: bool,
}

impl Ui {
    /// An interface without roots, whose texts are laid out with `fonts`, and kept within
    /// [`TEXT_CACHE_BUDGET`].
    pub fn new(fonts: Fonts) -> Self {
        let declared = theme::core_tokens();
        let mut ui = Self {
            slots: Vec::new(),
            free: Vec::new(),
            roots: Vec::new(),
            fonts,
            texts: TextCache::new(TEXT_CACHE_BUDGET),
            built: 0,
            relaid: Vec::new(),
            asked: Vec::new(),
            scrolled: Vec::new(),
            restyled: Vec::new(),
            interaction: Interaction::default(),
            clipboard: clipboard::Clipboard::default(),
            rules: Vec::new(),
            tokens: TokenValues::fallbacks(&declared),
            declared,
            spare_tokens: TokenValues::default(),
            bases: Vec::new(),
            base_of: [0; KindName::ALL.len()],
            warned: Vec::new(),
            undeclared: Vec::new(),
            vain_states: Vec::new(),
            styles: HashMap::new(),
            selected: Vec::new(),
            next_number: 1,
            identity: meaning::next_identity(),
            readers: Vec::new(),
            spinning: Vec::new(),
            palette: None,
            sheet: None,
            picker: None,
            notices: notify::Notices::default(),
            persons: person::PersonRoots::default(),
            now: Instant::ZERO,
            window_frames: frame::Frames::default(),
            frames: Vec::new(),
            clocks: Vec::new(),
            waker: Waker::noop().clone(),
            preferences: Preferences::default(),
            moving: Vec::new(),
            shown: motion::ShownStyles::default(),
            tab_enters: true,
        };
        ui.make_bases();
        ui
    }

    /// The fonts that its texts are laid out with, which the program that draws its display list
    /// rasterizes them with.
    pub fn fonts(&self) -> &Fonts {
        &self.fonts
    }

    /// The fonts, to register more.
    pub fn fonts_mut(&mut self) -> &mut Fonts {
        &mut self.fonts
    }

    /// Adds a root, named `key` in the paths of its elements ([`Ui::path_text`]): of `settings`,
    /// its element a container whose own style `write` writes, as [`Element::style`] does, and
    /// whose size is its target's content area's ([`Ui::set_target_size`],
    /// [`Ui::set_window_frame`]). A key that an open root holds already
    /// is followed by `-2`, `-3` and on, a number by the next number free, so that each root's is
    /// its own.
    ///
    /// # Panics
    ///
    /// If `settings` names a target removed ([`Ui::remove_target`]).
    #[track_caller]
    pub fn add_root(
        &mut self,
        key: impl Into<Key>,
        settings: RootSettings,
        write: impl FnOnce(StyleBuilder) -> StyleBuilder,
    ) -> ElementId {
        let element = Element::container().style(write);
        self.add_root_element(key.into(), settings, element)
    }

    /// Adds a root of `element`, as [`Ui::add_root`] says.
    fn add_root_element(
        &mut self,
        key: Key,
        settings: RootSettings,
        element: Element,
    ) -> ElementId {
        assert!(
            !self.interaction.is_removed(settings.target),
            "a root added on a target removed"
        );
        let key = self.free_root_key(key);
        let mut node = Node::new(key, element, settings.target);
        node.root = Some(settings);
        let id = self.insert(node);
        self.roots.push(id);
        self.person_root_added(id, settings);
        // A target's input is kept from its first root, so that what its host was told outlives it.
        self.interaction.of_mut(settings.target);
        self.leave_removed_active(settings.target);
        self.restyled.push(id);
        self.changed_on(settings.target);
        self.top_changed_on(settings.target);
        if settings.modal {
            self.opened_modal(id, self.interaction.origin);
        }
        id
    }

    /// Once every target was removed, the active one is one of them: `target`, the first to have a
    /// root since, becomes active, and what waited without a window, the notifications and the
    /// program's text and reads of the clipboard, moves to it.
    fn leave_removed_active(&mut self, target: TargetId) {
        let gone = self.interaction.active();
        if self.interaction.is_removed(gone) {
            self.interaction.activate(target);
            self.clipboard.move_to(gone, target);
            self.move_notices(gone);
        }
    }

    /// `key`, or, when an open root holds it, the first of its variants that none holds, as
    /// [`Ui::add_root`] says.
    fn free_root_key(&self, key: Key) -> Key {
        let held = |key: &Key| {
            self.roots
                .iter()
                .any(|&root| self.node(root).is_some_and(|node| node.key == *key))
        };
        if !held(&key) {
            return key;
        }
        (2..)
            .map(|count: u64| match &key {
                Key::Name(name) => Key::from(format!("{name}-{count}")),
                Key::Index(index) => Key::Index(index + count - 1),
            })
            .find(|variant| !held(variant))
            .expect("a variant is free past every root")
    }

    /// Changes a root's direction or target: it is laid out again, and, for another direction, or a
    /// target of another scale, drawn again whole. Whether it is modal is set as it is added: this
    /// changes nothing of it.
    ///
    /// Another target moves it there with the layers that stand over it, at once. What the old
    /// target's input held in them lets go, as if that input had left: a held control commits, a
    /// surface is told its buttons were let go, a field that held the focus commits and its input
    /// ends, the hover leaves them; a modal root gives back the focus it took there, and takes the
    /// new target's. Without a modal root of its own, it stands below the new target's lowest
    /// modal root, which keeps its window. A layer keeps its target, whatever the settings say: it
    /// follows the root that it opens over.
    ///
    /// # Panics
    ///
    /// If `root` is not a root of this interface, or `settings` names a target removed
    /// ([`Ui::remove_target`]).
    pub fn set_root(&mut self, root: ElementId, settings: RootSettings) {
        assert!(
            !self.interaction.is_removed(settings.target),
            "a root moved to a target removed"
        );
        let from = self
            .node(root)
            .and_then(|node| node.root)
            .expect("a root of this interface")
            .target;
        let is_layer = self.node(root).is_some_and(|node| node.layer.is_some());
        let settings = if is_layer {
            RootSettings {
                target: from,
                ..settings
            }
        } else {
            settings
        };
        if from != settings.target {
            let group = self.with_layers_over(root);
            self.move_to_target(&group, from, settings.target);
        }
        let node = self.node_mut(root).expect("a root of this interface");
        let before = node.root.expect("a root of this interface");
        // Whether it is modal was settled as it was added.
        let settings = RootSettings {
            modal: before.modal,
            ..settings
        };
        node.root = Some(settings);
        // A move to a target of another scale marked it whole already.
        if before.direction != settings.direction {
            // Every length that taffy holds, and every primitive, is in pixels of the screen, and
            // every corner and shadow mirrored by the direction.
            self.mark_all(root);
        } else if before != settings {
            self.mark_layout(root);
        }
    }

    /// Removes `id`, a root or an element, with its children; their ids name nothing from then
    /// on. A layer goes with the layers that stand over what it holds, telling the program nothing
    /// ([`Ui::open_layer`]); the layers that stood beside or over what another removal took close
    /// at the next frame, which tells it ([`ActionKind::Dismissed`](crate::action::ActionKind::Dismissed)).
    /// A field among them that holds what the user typed commits it
    /// ([`ActionKind::Committed`](crate::action::ActionKind::Committed)), as one that a build
    /// leaves out does. Nothing happens for an id that names nothing.
    pub fn remove(&mut self, id: ElementId) {
        self.window_frames.forget_root(id);
        let Some(node) = self.node(id) else {
            return;
        };
        // A layer goes with the layers that stand over what it holds.
        if node.layer.is_some() {
            self.close_layer(id, false);
            return;
        }
        if let Some(parent) = node.parent {
            if let Some(parent) = self.node_mut(parent) {
                parent.children.retain(|&child| child != id);
            }
            self.children_changed(parent);
        } else {
            let drawn_on = node.drawn_on;
            self.top_changed_on(drawn_on);
            // The roots above it take the numbers below theirs, which their elements' paths begin
            // with.
            let above: Vec<ElementId> = self
                .roots
                .iter()
                .skip_while(|&&root| root != id)
                .skip(1)
                .copied()
                .collect();
            for root in above {
                self.mark_place_below(root);
            }
        }
        if self.roots.contains(&id) {
            let drawn_on = self.root_target(id);
            self.changed_on(drawn_on);
        }
        self.roots.retain(|&root| root != id);
        self.person_root_removed(id);
        self.forget_clock(id);
        self.free_subtree(id);
        self.forget(id);
    }

    /// Removes `target`, as its host lets its window go: the roots that stand on it go, the layers
    /// over them first, as [`Ui::remove`] takes them, a field that holds what the user typed
    /// committing it; what the interface keeps of the target goes, its input, its size, its frames'
    /// record and what waits in its outputs, which a host reads before ([`Ui::outputs`]). The
    /// program's reads of the clipboard asked there are told on the active target's outputs, and
    /// its notifications move there. Once the active target is removed, the active one is the
    /// latest active of those left; where none is left, what waits, with the notifications and the
    /// clipboard's text and reads that the program gives meanwhile, goes to the next target that
    /// has a root.
    ///
    /// The target is refused from then on: an event there is not taken, a size or a time given
    /// there changes nothing, its frame gives an empty list, and a root added or moved there
    /// panics. A host never names it again; [`TargetId::MAIN`] may be removed as any other. The
    /// interface keeps each removed target's number for its life, and leaves the readers of meaning
    /// that agents and screen readers made on it, which read nothing from then on, until their
    /// owner drops them ([`Ui::add_meaning_reader`]). Nothing happens for a target removed already
    /// (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`).
    pub fn remove_target(&mut self, target: TargetId) {
        if self.interaction.is_removed(target) {
            return;
        }
        // From the top, so that each layer goes before the root that it stands over.
        for root in self.roots_on(target).into_iter().rev() {
            self.remove(root);
        }
        self.interaction.remove(target);
        self.frames.retain(|each| each.target != target);
        self.window_frames.forget(target);
        let active = self.interaction.active();
        self.clipboard.forget(target, active);
        self.move_notices(target);
    }

    /// Builds the children of `parent` with `build`, unless they were built for `revision`
    /// already, and no list among them shows rows that it did not build: what the builder reads,
    /// the world's tick or a counter of the program's, moves the revision. The children that it
    /// adds are matched by their keys with those it added before: one of the same key and kind is
    /// kept, with its state, and gets the new description, laid out or drawn again only where it
    /// changed; the others are made, and those it no longer adds are removed.
    ///
    /// # Panics
    ///
    /// If `parent` names nothing, or the builder gives two siblings the same key.
    pub fn build(
        &mut self,
        parent: ElementId,
        revision: u64,
        build: impl FnOnce(&mut Children<'_>),
    ) {
        let node = self.node(parent).expect("a parent in this interface");
        if node.built == Some(revision) && !node.rebuild {
            return;
        }
        self.built += 1;
        let mut children = Children::new(self, parent, parent);
        build(&mut children);
        children.finish();
        let node = self.node_mut(parent).expect("built above");
        node.built = Some(revision);
        node.rebuild = false;
        self.asked.retain(|&asked| asked != parent);
    }

    /// Styles the elements with the rules of `sheets`, in their order and the order of their
    /// files, their names given the values of `themes`, stacked: of the themes that give a name, the
    /// last gives its value, and the values that name it follow it. Every element's style is made
    /// again at the next [`Ui::frame`]. Each *token* that the interface declared
    /// ([`Ui::declare_tokens`]), the core's *roles* among them ([`theme`]), is read here once, in
    /// its kind (`docs/adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md`); a token
    /// that the themes lack takes its fallback, the values that an interface given no theme draws
    /// in, with a warning once for each token, given only when themes are given. An element's style
    /// starts from its kind's defaults, whose colors are the roles' values
    /// (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`). A rule that selects an element sets
    /// the fields of its style that it gives; a later rule, those it gives in turn; then the
    /// element's own style ([`Element::style`]), in the *mask order*
    /// (`docs/adr/0231-an-elements-own-style-written-in-code.md`): its base sets each field that
    /// it writes, but where the last rule that set it names a state, then its states that hold
    /// set theirs, in the order hovered, focused, focus shown, pressed, checked, expanded,
    /// selected, disabled; last, the user's size of text scales the text's size
    /// ([`Ui::set_preferences`]). A color, a list and an option are each one field; an array's elements
    /// are each one. The styles made are kept and shared, for up to 64 of a kind's defaults, an
    /// element's own style and its own states that hold, that the same rules select: past them,
    /// the style of such an element is made again each time, more slowly.
    ///
    /// # Errors
    ///
    /// [`DocumentErrors`], each error at its line, the errors of every document gathered: if a
    /// theme or a style sheet is of a later version of its format than this crate reads
    /// ([`Theme::VERSION`](crate::theme::Theme::VERSION),
    /// [`StyleSheet::VERSION`](crate::theme::StyleSheet::VERSION)), which the error keeps
    /// ([`DocumentError::later`](crate::DocumentError::later)), or writes its version wrongly; if
    /// a theme is not a document of KDL, gives a value outside its groups or not of its group's
    /// kind, gives a name twice, or in another group than a theme below it gave it, writes
    /// `#null`, a duration without its unit or negative, a unit on a name, a number that is not
    /// finite or past an `f32`, names a value that no theme gives or of another kind, a chain of
    /// names that comes back to itself or passes its bound, or a color function unknown, given what
    /// it does not take, nested past its bound or computing a color that is no finite number; if a
    /// theme gives a declared token a value of another group; if a style
    /// sheet is not a document of its types, names a value that no theme gives or of a kind that its
    /// field does not hold, sets some of a color's channels and not all, or a rule that names a kind
    /// sets what that kind does not read ([`theme`]): the interface keeps the style it had.
    pub fn set_style(
        &mut self,
        sheets: &[StyleSheet],
        themes: &[Theme],
    ) -> Result<(), DocumentErrors> {
        let styling = theme::read(sheets, themes, &self.declared, &mut self.spare_tokens)?;
        self.rules = styling.rules;
        std::mem::swap(&mut self.tokens, &mut self.spare_tokens);
        // An interface given no theme draws in the fallbacks by choice: only themes that lack a
        // token are told of it.
        if !themes.is_empty() {
            for name in styling.left {
                if !self.warned.contains(&name) {
                    self.warned.push(name);
                    tracing::warn!(
                        token = name,
                        "the themes give this color of the prompt and the mark, and not all of \
                         them: its fallback is taken, as theirs, so that they stay legible together"
                    );
                }
            }
            for name in styling.lacking {
                if !self.warned.contains(&name) {
                    self.warned.push(name);
                    tracing::warn!(
                        token = name,
                        "the themes give no value for this token: its fallback is taken"
                    );
                }
            }
        }
        self.make_bases();
        self.styles.clear();
        for root in self.roots.clone() {
            self.mark_style_subtree(root);
        }
        // The frame's tokens give the windows' shapes.
        self.reshape_frames();
        Ok(())
    }

    /// Declares the tokens of `tokens`, a crate's list, which [`Ui::set_style`] then reads in their
    /// kinds from the themes that it takes, from its next call
    /// (`docs/adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md`): a program declares
    /// each list once, before it gives its themes; until then, its tokens take their fallbacks. The
    /// core's roles are always declared. A token declared again, of the same name, kind and
    /// fallback, is the same token, and declared once. A token that an own style names and that no
    /// list declared takes its fallback, the themes unread, with one warning: its list was not
    /// declared.
    ///
    /// # Errors
    ///
    /// [`TokenError::DeclaredTwice`] if the list declares a name that a token of another kind or
    /// another fallback already holds, the core's roles among them, or holds such a name twice;
    /// [`TokenError::FallbackCycle`] if a token's fallbacks come back to it, which tokens written as
    /// `static` allow: none of its tokens is declared.
    pub fn declare_tokens(&mut self, tokens: &Tokens) -> Result<(), TokenError> {
        let mut added: Vec<Erased> = Vec::new();
        for token in tokens.each() {
            match self
                .declared
                .iter()
                .chain(&added)
                .find(|declared| declared.name == token.name)
            {
                Some(declared) if declared.same(&token) => {}
                Some(_) => return Err(TokenError::DeclaredTwice { name: token.name }),
                None if token.falls_back_in_a_cycle() => {
                    return Err(TokenError::FallbackCycle { name: token.name });
                }
                None => added.push(token),
            }
        }
        self.declared.extend(added);
        Ok(())
    }

    /// Applies what the user chose over every look
    /// (`docs/adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md`).
    ///
    /// - The size of text scales every text's size, whether a rule or the element's own style gave
    ///   it, after the own states, the fourth step of the mask order ([`Ui::set_style`]). A text
    ///   whose first font is its style's font of icons (`icons.font`) keeps its size, so that icons
    ///   stay in their boxes; a control's marks take its control's size. A list's rows grow by
    ///   the curve's ratio at the list's own size of text, each whole in pixels of the screen.
    ///   Other lengths stay: a box of fixed size that holds a text should take a least size
    ///   instead. A change of it styles every element again at the next [`Ui::frame`], and lays out
    ///   what it changed.
    /// - Less motion ends every transition at once, those under way included, as
    ///   `prefers-reduced-motion` asks of a web page.
    /// - Less transparency makes every window's frame solid, without margins, shadow or rounded
    ///   corners ([`Ui::window_shape`]), as `prefers-reduced-transparency` asks of a web page.
    pub fn set_preferences(&mut self, preferences: Preferences) {
        let text_changed = preferences.text_size != self.preferences.text_size;
        let transparency_changed =
            preferences.reduced_transparency != self.preferences.reduced_transparency;
        self.preferences = preferences;
        if transparency_changed {
            self.reshape_frames();
        }
        if self.preferences.reduced_motion {
            for id in std::mem::take(&mut self.moving) {
                self.finish_motion(id);
            }
        }
        if text_changed {
            self.styles.clear();
            for root in self.roots.clone() {
                self.mark_style_subtree(root);
            }
        }
    }

    /// What the user chose over every look ([`Ui::set_preferences`]).
    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    /// Sets the state of `id`, which rules select elements by: its style is made again. Whether it
    /// holds the focus, and whether its focus shows, stay as they were, the focus's
    /// ([`Ui::set_focus`]), and so does whether its action cannot run
    /// ([`Ui::set_unavailable`]); whether it is hovered or pressed, which the input sets too, holds until
    /// the input next changes it. A disabled element loses the focus at the next [`Ui::frame`].
    /// Nothing happens for an id that names nothing.
    pub fn set_state(&mut self, id: ElementId, state: ElementState) {
        if let Some(node) = self.node_mut(id) {
            let state = ElementState {
                focused: node.state.focused,
                focus_visible: node.state.focus_visible,
                unavailable: node.state.unavailable,
                ..state
            };
            if node.state == state {
                return;
            }
            node.state = state;
            self.mark_style(id);
            self.mark_meaning(id);
        }
    }

    /// Scrolls the content of `id`, a box that scrolls or a list, to `offset` logical pixels from
    /// its start and top, kept within its content as last laid out, and again when it is next laid
    /// out: an element not laid out yet keeps it until then. A list that then shows other rows has
    /// its builder run again at the next [`Ui::build`]. Nothing happens for an id that names
    /// nothing.
    pub fn scroll_to(&mut self, id: ElementId, offset: [f32; 2]) {
        let Some(node) = self.node(id) else {
            return;
        };
        // An element not laid out yet has no content to keep the offset within: its layout will.
        let offset = if node.changed.layout {
            offset
        } else {
            layout::within(self, id, offset)
        };
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.scroll != offset {
            node.scroll = offset;
            let drawn_on = node.drawn_on;
            if !self.scrolled.contains(&id) {
                self.scrolled.push(id);
            }
            self.changed_on(drawn_on);
            self.update_rows(id);
        }
    }

    /// The state of `id`.
    pub fn state(&self, id: ElementId) -> Option<ElementState> {
        self.node(id).map(|node| node.state)
    }

    /// How far the content of `id` is scrolled, in logical pixels.
    pub fn scroll(&self, id: ElementId) -> Option<[f32; 2]> {
        self.node(id).map(|node| node.scroll)
    }

    /// Scrolls `list`, a list, as little as it can so that its row `row` shows whole, as the list
    /// was last laid out, whether the row is built or not, or to the row's top for a list not laid
    /// out yet (`docs/adr/0167-the-hierarchy.md`): a list that then shows other rows has its
    /// builder run again at the next [`Ui::build`].
    /// Nothing happens for an id that names no list, nor for a row past its end.
    pub fn show_row(&mut self, list: ElementId, row: usize) {
        let Some(node) = self.node(list) else {
            return;
        };
        let Kind::List { rows, .. } = node.element.kind else {
            return;
        };
        if row >= rows {
            return;
        }
        let scale = self.scale_of(list);
        let row_height = self.row_pixels(list).unwrap_or(0.0) / scale;
        let height = node.rect.height / scale;
        let [x, y] = node.scroll;
        let top = row as f32 * row_height;
        // A list not laid out yet shows the row at its top.
        let offset = if top < y || height <= 0.0 {
            top
        } else if top + row_height > y + height {
            top + row_height - height
        } else {
            return;
        };
        self.scroll_to(list, [x, offset]);
    }

    /// Scrolls the boxes that scroll around `id`, and the lists, as little as each can so that
    /// `id` shows whole, its start and top first where it is larger than one, as the last
    /// [`Ui::frame`] laid them out (`docs/adr/0167-the-hierarchy.md`); the focus that the keys move
    /// is scrolled into view so. Nothing happens for an id that names nothing.
    pub fn scroll_into_view(&mut self, id: ElementId) {
        let Some(mut rect) = self.rect(id) else {
            return;
        };
        let mut at = self.node(id).and_then(|node| node.parent);
        while let Some(ancestor) = at {
            let Some(node) = self.node(ancestor) else {
                return;
            };
            at = node.parent;
            if !matches!(node.element.kind, Kind::Scroll | Kind::List { .. }) {
                continue;
            }
            let view = node.rect;
            // The content placed as it was last laid out, moved by the scroll asked since.
            let scale = self.scale_of(ancestor);
            let [x, y] = node.scroll;
            rect.x -= (x - node.laid_scroll[0]) * scale;
            rect.y -= (y - node.laid_scroll[1]) * scale;
            // How far the element is out of the view along an axis, in pixels of the screen.
            let along = |start: f32, size: f32, view_start: f32, view_size: f32| {
                if start < view_start || size > view_size {
                    start - view_start
                } else if start + size > view_start + view_size {
                    start + size - view_start - view_size
                } else {
                    0.0
                }
            };
            let dx = along(rect.x, rect.width, view.x, view.width);
            let dy = along(rect.y, rect.height, view.y, view.height);
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            self.scroll_to(ancestor, [x + dx / scale, y + dy / scale]);
            // The element moved within its ancestor, as the ancestors further out see it.
            rect.x -= dx;
            rect.y -= dy;
        }
    }

    /// The box of `id` on its root after the last [`Ui::frame`], in pixels of the screen.
    pub fn rect(&self, id: ElementId) -> Option<Rect> {
        self.node(id).map(|node| node.rect)
    }

    /// The style of `id` after the last [`Ui::frame`]: the rules' that select it, and its
    /// element's.
    pub fn style(&self, id: ElementId) -> Option<&Style> {
        self.node(id).map(|node| &*node.style)
    }

    /// What `id` is, as its builder last described it.
    pub fn element(&self, id: ElementId) -> Option<&Element> {
        self.node(id).map(|node| &node.element)
    }

    /// The children of `id`, in their order.
    pub fn children(&self, id: ElementId) -> &[ElementId] {
        self.node(id).map_or(&[], |node| node.children.as_slice())
    }

    /// The keys from `id`'s root down to it, the root's left out: its path.
    pub fn path(&self, id: ElementId) -> Option<Vec<Key>> {
        let mut path = Vec::new();
        let mut at = id;
        loop {
            let node = self.node(at)?;
            match node.parent {
                Some(parent) => {
                    path.push(node.key.clone());
                    at = parent;
                }
                None => break,
            }
        }
        path.reverse();
        Some(path)
    }

    /// The element at `path` below `root`.
    pub fn find(&self, root: ElementId, path: &[Key]) -> Option<ElementId> {
        let mut at = root;
        for key in path {
            at = *self
                .node(at)?
                .children
                .iter()
                .find(|&&child| self.node(child).is_some_and(|node| node.key == *key))?;
        }
        Some(at)
    }

    /// How many elements the tree holds, its roots included.
    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    /// Whether it holds no element.
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    /// Draws `target`'s frame: lays out its roots where something changed, draws again what
    /// changed, and gives what its roots draw, in the order they were added, without what a clip
    /// hides whole ([`Primitive::hidden_by`](crate::display::Primitive::hidden_by)), and what it did.
    /// The host gives its time first ([`Ui::set_frame_shown`]), and its size whenever it changed
    /// ([`Ui::set_target_size`]), which the frame lays its roots out at.
    ///
    /// Only `target`'s roots are styled, stepped, laid out, drawn and gathered; what another
    /// target holds, its changes, its transitions and its waiting bars, waits for that target's
    /// frame, which [`Ui::needs_frame`] asks for. The notifications on it settle in its frame. A
    /// target that the interface does not know, that has no roots, or that was removed
    /// ([`Ui::remove_target`]), gives an empty list
    /// (`docs/adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md`).
    pub fn frame(&mut self, target: TargetId) -> (DisplayList, FrameStats) {
        let t = target;
        if self.interaction.is_removed(t) {
            return (DisplayList::default(), FrameStats::default());
        }
        let mut stats = FrameStats {
            built: std::mem::take(&mut self.built),
            elements: self.len(),
            shown: self.frame_shown(t),
            ..FrameStats::default()
        };
        // The builders asked that are gone, or that a build ran, are asked no more.
        let mut asked = std::mem::take(&mut self.asked);
        asked.retain(|&id| self.node(id).is_some_and(|node| node.rebuild));
        self.asked = asked;
        // The size that the host gave is the one this frame lays out at.
        self.settle_size(t);
        // A person's root shown for the first time counts its half second from this frame.
        self.person_roots_framed(t);
        // Transitions move on to the clock; then styles: a style that changed lays its element
        // out again. The input's states follow what they made, a focus hidden or disabled dropped,
        // and are styled in turn.
        self.step_motions(t);
        // A bar of progress without a share moves with the clock; another target's waits for its
        // own frame.
        for id in std::mem::take(&mut self.spinning) {
            match self.target_of(id) {
                Some(on) if on == t => self.mark_paint(id),
                Some(_) => self.spinning.push(id),
                None => {}
            }
        }
        // The pointer resting long enough shows a tooltip or opens a submenu; notifications whose
        // time ended go.
        self.settle_rest(t);
        self.settle_notices(t);
        self.settle_palette(t);
        self.settle_picker(t);
        // Layers take their surface from the root that they stand over, those whose anchor went
        // close, and those opened by the keyboard give their first element the focus.
        self.settle_layers();
        self.focus_new_layers(t);
        stats.styled += self.restyle_marked(t);
        self.settle_input(t);
        stats.styled += self.restyle_marked(t);
        let mut laid_out = Vec::new();
        let mut lists = Vec::new();
        for root in self.roots.clone() {
            if self
                .node(root)
                .is_some_and(|node| node.drawn_on == t && node.changed.layout)
            {
                layout::lay_out(self, root);
                stats.layouts += 1;
                laid_out.push(root);
                lists.extend(self.lists(root));
            }
        }
        for list in std::mem::take(&mut self.relaid) {
            match self.target_of(list) {
                Some(on) if on != t => self.relaid.push(list),
                // A list of a root laid out above has had its rows laid out with it.
                Some(_)
                    if self
                        .root_of(list)
                        .is_some_and(|root| !laid_out.contains(&root)) =>
                {
                    lists.extend(layout::lay_out_list(self, list));
                    stats.lists += 1;
                }
                _ => {}
            }
        }
        for id in std::mem::take(&mut self.scrolled) {
            match self.target_of(id) {
                Some(on) if on == t => {
                    layout::place_below(self, id);
                    lists.push(id);
                }
                Some(_) => self.scrolled.push(id),
                None => {}
            }
        }
        // A layer follows its anchor, which a layout or a scroll may have moved.
        let followed = self.follow_anchors(t);
        stats.layouts += followed.len();
        lists.extend(followed);
        if stats.layouts + stats.lists > 0 || !lists.is_empty() {
            self.moved(t);
        }
        // What takes a right away from an agent waits again where this frame moved it.
        self.person_roots_laid_out(t);
        let let_go = self.guards_laid_out(t);
        for list in lists {
            self.update_rows(list);
        }
        for root in self.roots.clone() {
            if self.root_target(root) == t {
                let (painted, visited) = paint::paint(self, root);
                stats.painted += painted;
                stats.visited += visited;
            }
        }
        let mut list = DisplayList::new();
        list.set_window(self.window_primitive(t));
        stats.visited += self.gather(t, false, &mut list);
        self.drew(t);
        if let_go {
            self.changed_on(t);
        }
        stats.animating = self.animating(t) || self.next_frame_due(t).is_some();
        (list, stats)
    }

    /// What the person's roots of `target` draw, the prompt that asks whether an agent may drive
    /// the program and the mark that names the agents attached, as the last [`Ui::frame`] of the
    /// target laid them out; none where it holds none. [`Ui::frame`]'s list leaves them out: the
    /// host draws this list over the image that holds that one, in a pass of its own, once the
    /// image was read for an agent that captures it, so that no capture shows them
    /// (`docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`).
    /// It is kept within the window that the frame draws, its corners rounded
    /// ([`DisplayList::within`]).
    pub fn person_frame(&self, target: TargetId) -> Option<DisplayList> {
        if self.interaction.is_removed(target) || !self.has_person_roots(target) {
            return None;
        }
        let mut list = DisplayList::new();
        if let Some(window) = self.window_primitive(target) {
            list.keep_within(window.rect, window.radii);
        }
        self.gather(target, true, &mut list);
        Some(list)
    }

    /// Gathers into `list` what the roots of `target` draw, the person's alone or the others, as
    /// `persons` says; gives the elements that it reached.
    fn gather(&self, target: TargetId, persons: bool, list: &mut DisplayList) -> usize {
        self.roots
            .iter()
            .filter(|&&root| self.root_target(root) == target && self.is_persons(root) == persons)
            .map(|&root| paint::gather(self, root, list))
            .sum()
    }

    /// Whether `target` moves on its own and needs every frame though nothing else changes: a
    /// transition of its elements goes on, or a bar of progress without a share moves. A
    /// transition of a paused root's clock holds where it is, and does not count. A program that
    /// draws only when something changes asks for the next frame while it holds, and for one at
    /// [`Ui::next_frame_due`].
    pub fn animating(&self, target: TargetId) -> bool {
        self.motions_go_on(target)
            || self
                .spinning
                .iter()
                .any(|&id| self.target_of(id) == Some(target))
    }

    /// Whether `target` needs its next frame, though nothing else changes: it moves
    /// ([`Ui::animating`]); it holds a change that its frame would draw, made since its last frame
    /// by the program, by an event or by another target's frame, as a layer of its closed; or a
    /// builder of its must run again, a list showing rows that its builder has not built since it
    /// scrolled or was laid out, which the program's next [`Ui::build`] runs. A program that draws
    /// only when something changes asks for the next frame while it holds, and for one at
    /// [`Ui::next_frame_due`].
    pub fn needs_frame(&self, target: TargetId) -> bool {
        self.animating(target)
            || self.holds_change(target)
            || self.asked.iter().any(|&id| {
                self.node(id)
                    .is_some_and(|node| node.rebuild && node.drawn_on == target)
            })
    }

    /// The number of this interface among those that the process made, never given to another:
    /// what a cursor of its elements is bound to, as an interface that took another's place starts
    /// its elements' ids again.
    pub fn number_in_process(&self) -> u64 {
        self.identity
    }

    /// The roots, in the order that they are drawn, the last on top.
    #[cfg(feature = "agents")]
    pub(crate) fn roots(&self) -> &[ElementId] {
        &self.roots
    }

    pub(crate) fn node(&self, id: ElementId) -> Option<&Node> {
        let slot = self.slots.get(id.index as usize)?;
        (slot.generation == id.generation)
            .then_some(slot.node.as_ref())
            .flatten()
    }

    /// The node of `id` beside the interface's fonts and laid-out texts, borrowed apart, so that
    /// its text is laid out without being copied.
    pub(crate) fn node_and_texts(
        &mut self,
        id: ElementId,
    ) -> Option<(&Node, &mut Fonts, &mut TextCache)> {
        let slot = self.slots.get(id.index as usize)?;
        let node = (slot.generation == id.generation)
            .then_some(slot.node.as_ref())
            .flatten()?;
        Some((node, &mut self.fonts, &mut self.texts))
    }

    pub(crate) fn node_mut(&mut self, id: ElementId) -> Option<&mut Node> {
        let slot = self.slots.get_mut(id.index as usize)?;
        (slot.generation == id.generation)
            .then_some(slot.node.as_mut())
            .flatten()
    }

    /// The node at an arena index that taffy names, which holds one.
    pub(crate) fn node_at(&self, index: usize) -> &Node {
        self.slots[index].node.as_ref().expect("an element there")
    }

    pub(crate) fn node_at_mut(&mut self, index: usize) -> &mut Node {
        self.slots[index].node.as_mut().expect("an element there")
    }

    fn insert(&mut self, mut node: Node) -> ElementId {
        node.number = self.number();
        let guard = self.asked_by(&node.element);
        let id = match self.free.pop() {
            Some(index) => {
                let slot = &mut self.slots[index as usize];
                slot.node = Some(node);
                ElementId {
                    index,
                    generation: slot.generation,
                }
            }
            None => {
                self.slots.push(Slot {
                    generation: 0,
                    node: Some(node),
                });
                ElementId {
                    index: (self.slots.len() - 1) as u32,
                    generation: 0,
                }
            }
        };
        self.guard_given(id, guard);
        self.grey_as_its_action(id);
        self.mark_meaning(id);
        id
    }

    /// A number that names an element, or a run of a field's text, to whoever reads what the
    /// interface means, never given before.
    pub(crate) fn number(&mut self) -> u64 {
        let number = self.next_number;
        self.next_number += 1;
        number
    }

    /// Frees `id` and the elements below it. A field among them that holds what the person typed
    /// and did not commit gives it to the program as [`ActionKind::Committed`], as the focus
    /// leaving it would, though it no longer exists
    /// (`docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md`).
    ///
    /// [`ActionKind::Committed`]: crate::action::ActionKind::Committed
    fn free_subtree(&mut self, id: ElementId) {
        let Some(slot) = self.slots.get_mut(id.index as usize) else {
            return;
        };
        if slot.generation != id.generation {
            return;
        }
        let Some(mut node) = slot.node.take() else {
            return;
        };
        slot.generation = slot.generation.wrapping_add(1);
        if let Some(field) = node.field.as_mut()
            && let (Some(value), _) = field.commit(&node.element.kind)
        {
            self.queue(Some(id), crate::action::ActionKind::Committed(value));
        }
        self.free.push(id.index);
        self.removed_for_waits(id, &node);
        self.guard_given(id, None);
        for &child in &node.children {
            self.free_subtree(child);
        }
    }

    /// Makes again the styles of `t`'s elements marked to be, and counts those that it made;
    /// another target's stay marked for its own frame.
    fn restyle_marked(&mut self, t: TargetId) -> usize {
        let mut made = 0;
        for id in std::mem::take(&mut self.restyled) {
            match self.target_of(id) {
                Some(on) if on != t => self.restyled.push(id),
                Some(_) => made += usize::from(self.restyle(id)),
                None => {}
            }
        }
        made
    }

    /// Marks the style of `id` made again at the next frame.
    fn mark_style(&mut self, id: ElementId) {
        if let Some(node) = self.node_mut(id)
            && !node.changed.style
        {
            node.changed.style = true;
            let drawn_on = node.drawn_on;
            self.restyled.push(id);
            self.changed_on(drawn_on);
        }
    }

    /// Marks the style of `id` and of every element below it made again: rules may select them by
    /// an ancestor.
    fn mark_style_subtree(&mut self, id: ElementId) {
        let mut stack = vec![id];
        while let Some(id) = stack.pop() {
            self.mark_style(id);
            if let Some(node) = self.node(id) {
                stack.extend(node.children.iter().copied());
            }
        }
    }

    /// Makes the style of `id` again from the rules that select it and its element's own, and marks
    /// it laid out or drawn again as the style changed; `false` for an id that names nothing.
    fn restyle(&mut self, id: ElementId) -> bool {
        if self.node(id).is_none() {
            return false;
        }
        let persons = self.is_persons(id);
        // The rules that select it, gathered in a list kept from one element to the next, so that
        // styling an element allocates nothing when its style was made before.
        let mut selected = std::mem::take(&mut self.selected);
        selected.clear();
        selected.extend(
            (0..self.rules.len())
                .filter(|&rule| self.selects(&self.rules[rule], id))
                .map(|rule| rule as u32),
        );
        let node = self.node(id).expect("styled above");
        let kind = kind_name(&node.element.kind);
        let base = self.base_of[kind.index()];
        let written = node.element.style.states();
        let takes_pointer = node.element.kind.takes_pointer();
        // The own states that hold, of those that the own style writes.
        let held = OWN_STATES
            .iter()
            .filter(|&&state| holds(&node.state, state))
            .fold(0, |held, &state| held | state_bit(state))
            & written;
        if cfg!(debug_assertions) && !takes_pointer {
            self.tell_vain_states(kind, written);
        }
        let own = &self.node(id).expect("styled above").element.style;
        // Elements of one own style, of kinds of one base, in the same own states, that the same
        // rules select share what they make; those of a person's root, few, share nothing.
        let made = self
            .styles
            .get(selected.as_slice())
            .filter(|_| !persons)
            .and_then(|made| {
                made.iter()
                    .find(|made| made.base == base && made.held == held && made.own.same(own))
            })
            .map(|made| (Arc::clone(&made.style), made.text_ratio));
        let (mut style, text_ratio) = match made {
            Some(made) => made,
            None => {
                let own = own.clone();
                self.tell_undeclared(&own);
                let (style, text_ratio) = self.compose(base, &selected, &own, held, persons);
                let style = Arc::new(style);
                if !persons {
                    let made = self.styles.entry(selected.clone()).or_default();
                    if made.len() < STYLES_PER_RULES {
                        made.push(Made {
                            base,
                            held,
                            own,
                            style: Arc::clone(&style),
                            text_ratio,
                        });
                    }
                }
                (style, text_ratio)
            }
        };
        self.selected = selected;
        // What a folded section holds is not laid out, drawn nor reached, as an element of no
        // display: its style says so, which every walk of the tree reads.
        if self.folded(id) && style.layout.display != Display::None {
            let mut hidden = (*style).clone();
            hidden.layout.display = Display::None;
            style = Arc::new(hidden);
        }
        let node = self.node_mut(id).expect("styled above");
        node.changed.style = false;
        if node.text_ratio != text_ratio {
            node.text_ratio = text_ratio;
            // A list's rows take the ratio of its text.
            if matches!(node.element.kind, Kind::List { .. }) {
                self.mark_layout(id);
            }
        }
        let node = self.node_mut(id).expect("styled above");
        // The states that answer a person, kept at every styling, so that a later change of
        // another state is not taken for theirs.
        let person = person_states(&node.state);
        let by_person = person != node.person_states;
        node.person_states = person;
        let target = Arc::clone(node.target());
        if *target != *style {
            // The border's width cuts what scrolls inside, and a control's size lays out its
            // marks: placed again with a layout.
            let layout = target.layout != style.layout
                || target.text.style != style.text.style
                || target.paint.border_width != style.paint.border_width
                || target.control.size != style.control.size;
            let shown = target.layout.display != style.layout.display;
            let first = !node.styled;
            node.styled = true;
            node.changed.paint = true;
            self.show_style(id, style, first, by_person);
            if layout {
                self.mark_layout(id);
            }
            // A field's text is laid out in its style; an element hidden or shown again takes
            // what it holds out of the meaning, or puts it back.
            self.mark_meaning(id);
            if shown {
                self.mark_meaning_below(id);
                self.mark_meaning_above(id);
            }
        } else {
            node.styled = true;
            if node.motion.is_none() {
                node.style = style;
            }
        }
        true
    }

    /// The style that the rules `selected` and `own`, in the own states `held`, make over the base
    /// of the place `base`, in the mask order
    /// (`docs/adr/0231-an-elements-own-style-written-in-code.md`): the rules' declarations in their
    /// order; then the own base's, each where the last rule that set its leaf names no state; then
    /// the own states' that hold, in the order of [`OWN_STATES`]; then the user's size of text
    /// (`docs/adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md`).
    /// Gives the style and what the size of text multiplied its text by.
    ///
    /// An element of a person's root (`persons`) takes nothing from the rules but its text's fonts,
    /// those of the rules that name no state, followed by every family registered: no rule of the program's draws, moves or hides a
    /// question put to the person, and a font that the rules forget leaves it no blank words
    /// (`docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`).
    fn compose(
        &self,
        base: u8,
        selected: &[u32],
        own: &OwnStyle,
        held: u8,
        persons: bool,
    ) -> (Style, f32) {
        const _: () = assert!(
            Style::LEAVES <= 128,
            "a style's leaves fit in a mask of 128"
        );
        let mut style = self.bases[usize::from(base)].clone();
        // The leaves that a rule naming a state set last.
        let mut by_state = 0u128;
        for &rule in selected {
            let rule = &self.rules[rule as usize];
            let stateful = !rule.selector.states.is_empty();
            for declaration in &rule.declarations {
                if persons && (stateful || !sets_fonts(declaration)) {
                    continue;
                }
                declaration.apply(&mut style);
                let bit = 1u128 << declaration.leaf();
                if stateful {
                    by_state |= bit;
                } else {
                    by_state &= !bit;
                }
            }
        }
        if persons {
            let fonts = &mut style.text.style.fonts;
            for family in self.fonts.registered() {
                if !fonts.contains(family) {
                    fonts.push(family.clone());
                }
            }
        }
        for declaration in own.base() {
            if by_state & (1u128 << declaration.leaf()) == 0 {
                own.declaration(declaration, &self.tokens).apply(&mut style);
            }
        }
        for state in OWN_STATES {
            if held & state_bit(state) != 0 {
                for declaration in own.in_state(state) {
                    own.declaration(declaration, &self.tokens).apply(&mut style);
                }
            }
        }
        let ratio = self.text_ratio(&style);
        if ratio != 1.0 {
            style.text.style.size *= ratio;
        }
        (style, ratio)
    }

    /// What the user's size of text multiplies the text of `style` by: 1 for an icon, a text whose
    /// first font is the style's font of icons, which stays in its box.
    fn text_ratio(&self, style: &Style) -> f32 {
        let text_size = &self.preferences.text_size;
        let icons = &style.icons.font;
        let icon = !icons.is_empty() && style.text.style.fonts.first() == Some(icons);
        if icon || text_size.is_identity() {
            1.0
        } else {
            text_size.ratio(style.text.style.size)
        }
    }

    /// Tells once of each token that `own` names and that no list declared, in its kind: it takes
    /// its fallback, the themes unread.
    fn tell_undeclared(&mut self, own: &OwnStyle) {
        for token in own.tokens() {
            let declared = self
                .declared
                .iter()
                .any(|declared| declared.name == token.name && declared.kind == token.kind);
            if declared || self.undeclared.contains(&token.name) {
                continue;
            }
            self.undeclared.push(token.name);
            tracing::warn!(
                token = token.name,
                kind = token.kind.name(),
                "an own style names a token that no list declared to the interface: its fallback \
                 is taken (`Ui::declare_tokens`)"
            );
        }
    }

    /// Tells once, for each kind and state of the pointer, of an own style that writes a hover or
    /// a press for a kind that the pointer never hovers nor presses: what it writes shows only
    /// where the program sets that state itself ([`Ui::set_state`]).
    fn tell_vain_states(&mut self, kind: KindName, states: u8) {
        for state in [StateName::Hovered, StateName::Pressed] {
            if states & state_bit(state) == 0 || self.vain_states.contains(&(kind, state)) {
                continue;
            }
            self.vain_states.push((kind, state));
            tracing::warn!(
                kind = ?kind,
                state = ?state,
                "an own style writes a state of the pointer for a kind that the pointer never \
                 reaches: it shows only where the program sets that state"
            );
        }
    }

    /// Makes each kind's base from the roles, those of kinds whose defaults are the same shared
    /// (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`).
    fn make_bases(&mut self) {
        self.bases.clear();
        for kind in KindName::ALL {
            let base = theme::base(kind, &self.tokens);
            let place = match self.bases.iter().position(|made| made.same(&base)) {
                Some(place) => place,
                None => {
                    self.bases.push(base);
                    self.bases.len() - 1
                }
            };
            self.base_of[kind.index()] = u8::try_from(place).expect("fewer bases than kinds");
        }
    }

    /// Whether `rule` selects `id`.
    fn selects(&self, rule: &Rule, id: ElementId) -> bool {
        let Some(node) = self.node(id) else {
            return false;
        };
        let selector = &rule.selector;
        let kind = kind_name(&node.element.kind);
        if selector.kind.is_some_and(|wanted| wanted != kind)
            || !selector
                .classes
                .iter()
                .all(|class| node.element.classes.contains(class))
            || selector
                .key
                .as_ref()
                .is_some_and(|key| !named(&node.key, key))
            || !selector
                .states
                .iter()
                .all(|&state| holds(&node.state, state))
        {
            return false;
        }
        let Some(ancestor) = &selector.inside else {
            return true;
        };
        let mut at = node.parent;
        while let Some(id) = at {
            let Some(node) = self.node(id) else {
                return false;
            };
            if ancestor
                .kind
                .is_none_or(|wanted| wanted == kind_name(&node.element.kind))
                && ancestor
                    .class
                    .as_ref()
                    .is_none_or(|class| node.element.classes.contains(class))
            {
                return true;
            }
            at = node.parent;
        }
        false
    }

    /// Marks `id` laid out again, with its ancestors, up to its root, or up to the list it is a
    /// row of: a list lays out its rows alone.
    pub(crate) fn mark_layout(&mut self, id: ElementId) {
        if let Some(drawn_on) = self.node(id).map(|node| node.drawn_on) {
            self.changed_on(drawn_on);
        }
        let mut at = id;
        loop {
            let Some(node) = self.node_mut(at) else {
                return;
            };
            node.changed.layout = true;
            node.cache.clear();
            let Some(parent) = node.parent else {
                return;
            };
            if self.row_pixels(parent).is_some() {
                self.relay(parent);
                return;
            }
            at = parent;
        }
    }

    /// Marks `id` and every element below it laid out and drawn again.
    fn mark_all(&mut self, id: ElementId) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        let drawn_on = node.drawn_on;
        self.changed_on(drawn_on);
        let node = self.node_mut(id).expect("marked above");
        node.changed.layout = true;
        node.changed.paint = true;
        node.cache.clear();
        for child in node.children.clone() {
            self.mark_all(child);
        }
    }

    /// Marks `parent` laid out again, its children having changed: or only its rows, for a list;
    /// and the elements that mean something nearest below the one above it that does.
    fn children_changed(&mut self, parent: ElementId) {
        self.mark_meaning_up(parent);
        if self.row_pixels(parent).is_some() {
            self.relay(parent);
        } else {
            self.mark_layout(parent);
        }
    }

    /// Asks for the rows of the list `list` to be laid out again at the next frame.
    fn relay(&mut self, list: ElementId) {
        if let Some(drawn_on) = self.node(list).map(|node| node.drawn_on) {
            self.changed_on(drawn_on);
        }
        if !self.relaid.contains(&list) {
            self.relaid.push(list);
        }
    }

    /// The height of the rows of `id`, a list, in pixels of the screen: its element's, in logical
    /// pixels, grown by the user's size of text at the list's own text and by its target's scale,
    /// whole, so that rows never overlap nor leave a gap; one pixel at least for rows of some
    /// height. Every reader of a row's height reads it here.
    pub(crate) fn row_pixels(&self, id: ElementId) -> Option<f32> {
        let node = self.node(id)?;
        let Kind::List { row_height, .. } = node.element.kind else {
            return None;
        };
        let pixels = (row_height * node.text_ratio * self.scale_of(id)).round();
        Some(if row_height > 0.0 {
            pixels.max(1.0)
        } else {
            0.0
        })
    }

    /// The lists below `id`, itself included.
    pub(crate) fn lists(&self, id: ElementId) -> Vec<ElementId> {
        let mut lists = Vec::new();
        let mut stack = vec![id];
        while let Some(at) = stack.pop() {
            let Some(node) = self.node(at) else {
                continue;
            };
            if matches!(node.element.kind, Kind::List { .. }) {
                lists.push(at);
            }
            stack.extend(node.children.iter().copied());
        }
        lists
    }

    /// The rows that the list `id` shows, from its box when last laid out and its scroll.
    pub(crate) fn visible_rows(&self, id: ElementId) -> Range<usize> {
        let Some(node) = self.node(id) else {
            return 0..0;
        };
        let Kind::List { rows, .. } = node.element.kind else {
            return 0..0;
        };
        let pixels = self.row_pixels(id).unwrap_or(0.0);
        if pixels <= 0.0 || rows == 0 {
            return 0..0;
        }
        let scale = self.scale_of(id);
        let top = node.scroll[1] * scale - node.layout.padding.top;
        let bottom = top + node.layout.size.height;
        let first = ((top / pixels).floor().max(0.0) as usize).min(rows);
        let last = ((bottom / pixels).ceil().max(0.0) as usize).min(rows);
        first..last.max(first)
    }

    /// Asks the builder of the list `id` to run again when it shows other rows than it built.
    fn update_rows(&mut self, id: ElementId) {
        let visible = self.visible_rows(id);
        let Some(node) = self.node(id) else {
            return;
        };
        if !matches!(node.element.kind, Kind::List { .. }) || node.rows_built == visible {
            return;
        }
        // The builder that gives its rows: its own, for a list in a slot, or the one that made it.
        let builder = if node.built.is_some() {
            Some(id)
        } else {
            node.owner
        };
        if let Some(builder) = builder {
            self.ask_build(builder);
        }
    }

    /// Asks the builder of `id` to run again at the next [`Ui::build`] of it, whatever its revision.
    pub(crate) fn ask_build(&mut self, id: ElementId) {
        if let Some(node) = self.node_mut(id) {
            node.rebuild = true;
            if !self.asked.contains(&id) {
                self.asked.push(id);
            }
        }
    }

    /// The scale of the target that `id` draws on, as its roots were last laid out.
    pub(crate) fn scale_of(&self, id: ElementId) -> f32 {
        self.node(id)
            .map_or(1.0, |node| self.laid_out_size(node.drawn_on).scale())
    }

    /// The settings of the root that `id` lies under: its direction and its target among them.
    pub fn root_settings(&self, id: ElementId) -> Option<RootSettings> {
        self.node(self.root_of(id)?)?.root
    }

    /// The root that `id` lies under.
    pub(crate) fn root_of(&self, id: ElementId) -> Option<ElementId> {
        let mut at = id;
        loop {
            match self.node(at)?.parent {
                Some(parent) => at = parent,
                None => return Some(at),
            }
        }
    }

    /// The target that `id` draws on, its root's; none for an id that names nothing.
    pub(crate) fn target_of(&self, id: ElementId) -> Option<TargetId> {
        self.node(id).map(|node| node.drawn_on)
    }

    /// Gives `root` and every element below it `to`, the target that they draw on now, their
    /// transitions ended at once: they were placed on the old target's time, which the new
    /// target's frames do not read
    /// (`docs/adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md`).
    pub(crate) fn draw_on(&mut self, root: ElementId, to: TargetId) {
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            let Some(node) = self.node_mut(id) else {
                continue;
            };
            node.drawn_on = to;
            let moves = node.motion.is_some() || node.reveal.is_some();
            stack.extend(node.children.iter().copied());
            if moves {
                self.finish_motion(id);
            }
        }
    }

    /// The target whose input `id` follows: its own, or the active target for an element that is
    /// in no root, whose input changes nothing.
    pub(crate) fn input_target(&self, id: ElementId) -> TargetId {
        self.target_of(id).unwrap_or(self.interaction.active())
    }

    /// The target that the root `root` draws on; [`TargetId::MAIN`] for an id that names no root.
    pub(crate) fn root_target(&self, root: ElementId) -> TargetId {
        self.target_of(root).unwrap_or(TargetId::MAIN)
    }

    /// The roots that draw on `target`, from the bottom.
    pub(crate) fn roots_on(&self, target: TargetId) -> Vec<ElementId> {
        self.roots
            .iter()
            .copied()
            .filter(|&root| self.root_target(root) == target)
            .collect()
    }
}

impl Node {
    fn new(key: Key, element: Element, drawn_on: TargetId) -> Self {
        let field = field::given(&element.kind)
            .map(|text| Box::new(field::Field::new(text, &element.kind)));
        let mut state = ElementState::default();
        let control = control::Control::new(&element.kind, &mut state);
        Self {
            number: 0,
            key,
            parent: None,
            children: Vec::new(),
            style: Arc::new(Style::default()),
            element,
            state,
            root: None,
            drawn_on,
            built: None,
            rebuild: false,
            owner: None,
            rows_built: 0..0,
            scroll: [0.0; 2],
            laid_scroll: [0.0; 2],
            changed: Changed {
                style: true,
                layout: true,
                paint: true,
                meaning: 0,
            },
            taffy: taffy::Style::default(),
            cache: taffy::Cache::new(),
            unrounded: taffy::Layout::with_order(0),
            layout: taffy::Layout::with_order(0),
            rect: Rect::default(),
            clip: None,
            primitives: Vec::new(),
            field,
            control,
            styled: false,
            person_states: 0,
            text_ratio: 1.0,
            motion: None,
            reveal: None,
            layer: None,
        }
    }

    /// The style that it goes to: its own, or the end of its transition under way.
    pub(crate) fn target(&self) -> &Arc<Style> {
        self.motion
            .as_ref()
            .map_or(&self.style, |motion| &motion.target)
    }

    /// Its content box, its box less its padding, in pixels of the screen.
    pub(crate) fn content_box(&self) -> Rect {
        let padding = self.layout.padding;
        Rect::new(
            self.rect.x + padding.left,
            self.rect.y + padding.top,
            self.layout.content_box_width(),
            self.layout.content_box_height(),
        )
    }
}

/// The children that a builder gives an element ([`Ui::build`]), matched with those it gave
/// before by their keys.
pub struct Children<'a> {
    ui: &'a mut Ui,
    parent: ElementId,
    /// The element whose builder runs.
    owner: ElementId,
    /// The children before, by their keys.
    before: HashMap<Key, ElementId>,
    /// The children given, in their order.
    given: Vec<ElementId>,
    /// Their keys.
    keys: HashSet<Key>,
}

impl<'a> Children<'a> {
    fn new(ui: &'a mut Ui, parent: ElementId, owner: ElementId) -> Self {
        let before = ui
            .node(parent)
            .map(|node| node.children.clone())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|child| Some((ui.node(child)?.key.clone(), child)))
            .collect();
        Self {
            ui,
            parent,
            owner,
            before,
            given: Vec::new(),
            keys: HashSet::new(),
        }
    }

    /// Adds the child `element` under `key`, its own children given by `children`: the child of
    /// that key and kind built before, kept, or a new one.
    ///
    /// # Panics
    ///
    /// If a sibling given before has the same key.
    pub fn add(
        &mut self,
        key: impl Into<Key>,
        element: Element,
        children: impl FnOnce(&mut Children<'_>),
    ) -> ElementId {
        let id = self.place(key.into(), element);
        let mut grandchildren = Children::new(self.ui, id, self.owner);
        children(&mut grandchildren);
        grandchildren.finish();
        id
    }

    /// Adds the child `element` under `key`, as [`Children::add`] does, whose children another
    /// builder gives, through [`Ui::build`] on the id it returns: a panel that its own revision
    /// builds again. Its children are kept as they are.
    ///
    /// # Panics
    ///
    /// If a sibling given before has the same key.
    pub fn add_slot(&mut self, key: impl Into<Key>, element: Element) -> ElementId {
        self.place(key.into(), element)
    }

    /// Puts the child `element` under `key` among the children given.
    fn place(&mut self, key: Key, element: Element) -> ElementId {
        assert!(
            self.keys.insert(key.clone()),
            "two siblings of the key `{key}`"
        );
        // One of another kind under the key is removed, and another made.
        let kept = self.before.remove(&key).and_then(|before| {
            let same = self.ui.node(before).is_some_and(|node| {
                std::mem::discriminant(&node.element.kind) == std::mem::discriminant(&element.kind)
            });
            if !same {
                self.ui.free_subtree(before);
                self.ui.forget(before);
            }
            same.then_some(before)
        });
        let id = match kept {
            Some(id) => {
                let meant_before = self.ui.means(id);
                let node = self.ui.node_mut(id).expect("kept");
                // A field takes the program's text when it differs from the later of what the
                // program gave before and what the field last committed, and keeps the user's
                // otherwise. It is read at each build, the element unchanged too: the text that
                // the program gave before, given again once the user committed another, replaces
                // it.
                // An input method that composes there goes on in no text but its own, and in no
                // other kind of input.
                let given = field::given(&element.kind);
                let other_input =
                    field::input_of(&node.element.kind) != field::input_of(&element.kind);
                if let (Some(text), Some(field)) = (given, node.field.as_mut()) {
                    let composed = field.compose.is_some();
                    let taken = field.give(&text, &element.kind);
                    if taken {
                        self.ui.mark_layout(id);
                        self.ui.mark_paint(id);
                        self.ui.mark_meaning(id);
                    }
                    if composed && taken {
                        self.ui.input_ended(id);
                    } else if other_input {
                        self.ui.leave_composition(id);
                    }
                }
                // A check box's or a slider's value, under the same rule.
                let node = self.ui.node_mut(id).expect("kept");
                if let Some(control) = node.control.as_mut()
                    && control.give(&element.kind, &mut node.state)
                {
                    self.ui.mark_style(id);
                    self.ui.mark_paint(id);
                    self.ui.mark_meaning(id);
                }
                let node = self.ui.node_mut(id).expect("kept");
                if node.element != element {
                    let layout = lays_out_again(&node.element, &element);
                    let style = node.element.style != element.style;
                    let classes = node.element.classes != element.classes;
                    // Its role, its name and its tooltip, which it does not draw, change only what
                    // it means.
                    let drawn = node.element.kind != element.kind
                        || style
                        || classes
                        || node.element.placeholder != element.placeholder;
                    let meant = node.element.kind != element.kind
                        || node.element.role != element.role
                        || node.element.name != element.name
                        || node.element.tooltip != element.tooltip
                        || node.element.placeholder != element.placeholder;
                    let runs = node.element.runs != element.runs;
                    let before = self.ui.asked_by(&self.ui.node(id).expect("kept").element);
                    let guard = self.ui.asked_by(&element);
                    self.ui.node_mut(id).expect("kept").element = element;
                    if guard != before {
                        self.ui.guard_given(id, guard);
                    }
                    if runs {
                        self.ui.grey_as_its_action(id);
                    }
                    if meant {
                        self.ui.mark_meaning(id);
                        // Made to mean something, or nothing, it changes what the element above it
                        // that means something holds.
                        if self.ui.means(id) != meant_before {
                            self.ui.mark_meaning_above(id);
                        }
                    }
                    let node = self.ui.node_mut(id).expect("kept");
                    if drawn {
                        node.changed.paint = true;
                        let drawn_on = node.drawn_on;
                        self.ui.changed_on(drawn_on);
                    }
                    if layout {
                        self.ui.mark_layout(id);
                    }
                    // Rules may select the elements below by an ancestor's class.
                    if classes {
                        self.ui.mark_style_subtree(id);
                    } else if style {
                        self.ui.mark_style(id);
                    }
                }
                id
            }
            None => {
                let drawn_on = self
                    .ui
                    .node(self.parent)
                    .map_or(TargetId::MAIN, |parent| parent.drawn_on);
                let mut node = Node::new(key, element, drawn_on);
                node.parent = Some(self.parent);
                node.owner = Some(self.owner);
                let id = self.ui.insert(node);
                self.ui.restyled.push(id);
                id
            }
        };
        self.given.push(id);
        id
    }

    /// For the children of a list, the rows that show: those to add, keyed by their numbers.
    /// Empty for another element, or a list not yet laid out.
    pub fn rows(&self) -> Range<usize> {
        self.ui.visible_rows(self.parent)
    }

    /// The place of the chosen tab of `bar`, a bar of tabs that this builder added, among its
    /// tabs: the builder shows its panel. A control of segments' and a list to choose from's choice
    /// too; 0 for another element.
    pub fn chosen(&self, bar: ElementId) -> usize {
        self.ui.chosen(bar).unwrap_or(0)
    }

    /// Puts the children given in place, removes those not given, and marks the parent laid out
    /// again if they changed.
    fn finish(self) {
        let Self {
            ui,
            parent,
            before,
            given,
            ..
        } = self;
        let removed = !before.is_empty();
        for (_, child) in before {
            ui.free_subtree(child);
            ui.forget(child);
        }
        let node = ui.node_mut(parent).expect("the parent is there");
        if removed || node.children != given {
            node.children = given;
            ui.children_changed(parent);
        }
        // A bar's tabs show which is chosen.
        ui.mark_chosen(parent);
        // A list's builder gave the rows that it shows.
        if ui.row_pixels(parent).is_some() {
            let visible = ui.visible_rows(parent);
            ui.node_mut(parent).expect("the parent is there").rows_built = visible;
        }
    }
}

/// Whether changing what `before` holds into what `after` holds lays the element out again, rather
/// than drawing it again alone: a change of style is weighed once the style is made again.
fn lays_out_again(before: &Element, after: &Element) -> bool {
    match (&before.kind, &after.kind) {
        (Kind::Label(before), Kind::Label(after)) => before != after,
        (Kind::Button { label: before }, Kind::Button { label: after }) => before != after,
        (Kind::CheckBox { label: before, .. }, Kind::CheckBox { label: after, .. })
        | (Kind::Section { title: before, .. }, Kind::Section { title: after, .. })
        | (Kind::FloatingPanel { title: before, .. }, Kind::FloatingPanel { title: after, .. })
        | (Kind::Segment { title: before }, Kind::Segment { title: after })
        | (Kind::ToggleButton { label: before, .. }, Kind::ToggleButton { label: after, .. }) => {
            before != after
        }
        (
            Kind::Tab {
                title: before,
                count: count_before,
            },
            Kind::Tab {
                title: after,
                count: count_after,
            },
        ) => before != after || count_before != count_after,
        (
            Kind::MenuItem {
                label: before,
                shortcut: shortcut_before,
                ..
            },
            Kind::MenuItem {
                label: after,
                shortcut: shortcut_after,
                ..
            },
        ) => before != after || shortcut_before != shortcut_after,
        (
            Kind::Choice {
                options: before, ..
            },
            Kind::Choice { options: after, .. },
        ) => before != after,
        (Kind::List { .. }, Kind::List { .. }) => before.kind != after.kind,
        // The room that a field keeps for its marks and its prefix.
        (
            Kind::TextField {
                search: before,
                multiline: lines_before,
                secret: secret_before,
                ..
            },
            Kind::TextField {
                search: after,
                multiline: lines_after,
                secret: secret_after,
                ..
            },
        ) => before != after || lines_before != lines_after || secret_before != secret_after,
        (
            Kind::NumberField {
                prefix: before,
                units: units_before,
                ..
            },
            Kind::NumberField {
                prefix: after,
                units: units_after,
                ..
            },
        ) => before != after || units_before != units_after,
        _ => false,
    }
}

/// Whether `text` names `key`, as a rule names a key: a name as it is, a number after `#`.
fn named(key: &Key, text: &str) -> bool {
    match key {
        Key::Name(name) => **name == *text,
        Key::Index(index) => {
            text.strip_prefix('#')
                .and_then(|digits| digits.parse::<u64>().ok())
                == Some(*index)
        }
    }
}

/// The kind of an element, as a rule names it.
fn kind_name(kind: &Kind) -> KindName {
    match kind {
        Kind::Container => KindName::Container,
        Kind::Label(_) => KindName::Label,
        Kind::Image { .. } => KindName::Image,
        Kind::Button { .. } => KindName::Button,
        Kind::Scroll => KindName::Scroll,
        Kind::List { .. } => KindName::List,
        Kind::TextField { .. } => KindName::TextField,
        Kind::NumberField { .. } => KindName::NumberField,
        Kind::CheckBox { .. } => KindName::CheckBox,
        Kind::Slider { .. } => KindName::Slider,
        Kind::Section { .. } => KindName::Section,
        Kind::TabBar { .. } => KindName::TabBar,
        Kind::Tab { .. } => KindName::Tab,
        Kind::Split { .. } => KindName::Split,
        Kind::Splitter { .. } => KindName::Splitter,
        Kind::Menu => KindName::Menu,
        Kind::MenuBar => KindName::MenuBar,
        Kind::MenuItem { .. } => KindName::MenuItem,
        Kind::Choice { .. } => KindName::Choice,
        Kind::FloatingPanel { .. } => KindName::FloatingPanel,
        Kind::SectionHeader => KindName::SectionHeader,
        Kind::ToggleButton { .. } => KindName::ToggleButton,
        Kind::Segments { .. } => KindName::Segments,
        Kind::Segment { .. } => KindName::Segment,
        Kind::WindowButton { .. } => KindName::WindowButton,
        Kind::Progress { .. } => KindName::Progress,
        Kind::ColorWell { .. } => KindName::ColorWell,
        Kind::ColorPart(_) => KindName::ColorPart,
        Kind::Surface { .. } => KindName::Surface,
    }
}

/// Whether `declaration` sets a text's fonts, all that a person's root takes from a rule.
fn sets_fonts(declaration: &StyleDeclaration) -> bool {
    matches!(
        declaration,
        StyleDeclaration::Text(TextLookDeclaration::Style(TextStyleDeclaration::Fonts(_)))
    )
}

/// A style made, kept for the elements that the same rules select, of a kind of the same base, of
/// the same own style, in the same own states, which share it.
#[derive(Debug)]
struct Made {
    /// The place in `Ui::bases` of the base that it started from.
    base: u8,
    /// The own states that held, of those that the own style writes.
    held: u8,
    /// The elements' own style.
    own: OwnStyle,
    style: Arc<Style>,
    /// What the user's size of text multiplied its text by.
    text_ratio: f32,
}

/// The states of `states` that answer a person, `Hovered`, `Pressed` and `FocusVisible`, by their
/// bits: a transition that one of them starts follows the host's clock
/// (`docs/adr/0227-the-time-that-motion-reads.md`).
fn person_states(states: &ElementState) -> u8 {
    [
        StateName::Hovered,
        StateName::Pressed,
        StateName::FocusVisible,
    ]
    .into_iter()
    .filter(|&state| holds(states, state))
    .fold(0, |bits, state| bits | state_bit(state))
}

/// Whether `state` holds in `states`.
fn holds(states: &ElementState, state: StateName) -> bool {
    match state {
        StateName::Hovered => states.hovered,
        StateName::Pressed => states.pressed,
        StateName::Disabled => states.shows_disabled(),
        StateName::Focused => states.focused,
        StateName::FocusVisible => states.focus_visible,
        StateName::Checked => states.checked,
        StateName::Expanded => states.expanded,
        StateName::Selected => states.selected,
    }
}

/// The styles made that are kept for one set of rules, past which an element's style that the
/// others are not is made again each time: what elements of styles of their own, sized each its
/// way, would otherwise keep.
const STYLES_PER_RULES: usize = 64;
