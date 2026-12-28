//! What an element looks like and how it is laid out: its style, typed, in logical pixels
//! (`docs/adr/0140-the-tree-of-elements.md`).
//!
//! A style is grouped by what a change makes again: its layout, which flexbox and grid lay out,
//! its paint, which only draws but for its border's width, inside which what scrolls is cut, and
//! its text. Sides and corners are named by the start and the end
//! of a line, not left and right, so that a root laid out from right to left mirrors them.

use crate::color::Color;
use uwui_macros::{Declare, Identifiers};

use crate::text::{TextStyle, TextStyleDeclaration};

mod own;

pub use own::{Base, LaysOut, OwnStyle, PointerState, State, StyleBuilder};
pub(crate) use own::{OWN_STATES, state_bit};

/// How an element is laid out and drawn.
#[derive(Clone, Debug, Default, PartialEq, Declare)]
pub struct Style {
    /// How it and its children are laid out.
    #[declare(nested, lays_out)]
    pub layout: LayoutStyle,
    /// How it is drawn, which lays nothing out again but for its border's width.
    #[declare(nested)]
    pub paint: PaintStyle,
    /// The text of a label or a button: its fonts and size, which lay it out, and its color.
    #[declare(nested)]
    pub text: TextLook,
    /// The parts of a control that are not its box: a check box's mark, a slider's track and
    /// thumb.
    #[declare(nested)]
    pub control: ControlStyle,
    /// How a change of its style shows: at once, or over a time
    /// (`docs/adr/0149-the-looks-foundations.md`).
    #[declare(nested)]
    pub transition: Transition,
    /// The glyphs of a font of icons that its control draws in place of its shapes
    /// (`docs/adr/0150-layers.md`).
    #[declare(nested)]
    pub icons: Icons,
}

/// The glyphs of a font of icons that controls draw, each a text of one character of `font`, empty
/// for the shape that a control draws without it: a check box's square mark, a section's minus and
/// plus, a bar for a chevron, a disc for a magnifier or a cross. They take the size of the control's part and its mark's color.
#[derive(Clone, Debug, Default, PartialEq, Declare)]
pub struct Icons {
    /// The family of the font that holds them; empty for none, the controls drawing their shapes.
    pub font: String,
    /// A tick: a check box checked, an item of a menu checked.
    pub tick: String,
    /// A chevron down: a section or a floating panel open, a list to choose from.
    pub down: String,
    /// A chevron towards the right: a section or a floating panel folded, and an item of a menu
    /// that opens a submenu, in a root laid out from left to right.
    pub right: String,
    /// A chevron towards the left: the same, in a root laid out from right to left.
    pub left: String,
    /// A magnifier: a field of search.
    pub search: String,
    /// A cross: the mark that empties a field of search.
    pub clear: String,
    /// The button of a window's bar that minimizes it.
    pub minimize: String,
    /// The button of a window's bar that maximizes it.
    pub maximize: String,
    /// The button of a window's bar that restores it, maximized.
    pub restore: String,
    /// The button of a window's bar that closes it.
    pub close: String,
}

/// How a change of an element's style shows: its colors and its opacity going from what they showed
/// to what the new style gives over `duration`, along `easing`, as its state changes under the
/// pointer, and a section growing or shrinking to its height as it opens or folds. Its layout, its
/// text's fonts and size, and its border's width change at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Declare)]
pub struct Transition {
    /// How long a change takes, in seconds: 0, the default, for at once.
    #[declare(duration)]
    pub duration: f32,
    /// How it goes over that time.
    pub easing: Easing,
}

/// How a transition goes from its start to its end over its time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Identifiers)]
#[non_exhaustive]
pub enum Easing {
    /// At one speed.
    Linear,
    /// Fast, then slowing to its end: what a change that answers the user does.
    #[default]
    EaseOut,
    /// Slow at both ends: what a change that moves things does.
    EaseInOut,
}

impl Easing {
    /// How far a transition has gone, from 0 to 1, when `time`, from 0 to 1, of it has passed.
    #[must_use]
    pub fn at(self, time: f32) -> f32 {
        let time = time.clamp(0.0, 1.0);
        match self {
            Self::Linear => time,
            // A cubic that leaves at three times the linear speed and stops at its end.
            Self::EaseOut => 1.0 - (1.0 - time).powi(3),
            Self::EaseInOut => {
                if time < 0.5 {
                    4.0 * time * time * time
                } else {
                    1.0 - (-2.0 * time + 2.0).powi(3) / 2.0
                }
            }
        }
    }
}

/// How an element and its children are laid out, by CSS's flexbox or grid, in logical pixels.
#[derive(Clone, Debug, PartialEq, Declare)]
pub struct LayoutStyle {
    /// How its children are laid out, or whether it is laid out at all.
    pub display: Display,
    /// The axis along which a flexbox lays its children out, and their order.
    pub direction: FlexDirection,
    /// Whether a flexbox's children wrap onto more lines when they do not fit.
    pub wrap: bool,
    /// How children share the space along the main axis.
    pub justify: Justify,
    /// How children are placed across the main axis, unless they say otherwise.
    pub align_items: Align,
    /// How this element is placed across its parent's main axis; its parent's `align_items` when
    /// none.
    pub align_self: Option<Align>,
    /// The space between rows and between columns.
    #[declare(length)]
    pub gap: [f32; 2],
    /// The space inside its edges, around its children.
    #[declare(nested)]
    pub padding: Sides,
    /// The space outside its edges.
    #[declare(nested)]
    pub margin: Sides,
    /// Its width and height.
    pub size: [Dimension; 2],
    /// Its smallest width and height.
    pub min_size: [Dimension; 2],
    /// Its largest width and height.
    pub max_size: [Dimension; 2],
    /// How much of the space left along its parent's main axis it takes, against its siblings.
    #[declare(number)]
    pub grow: f32,
    /// How much it gives up when its siblings lack space.
    #[declare(number)]
    pub shrink: f32,
    /// Its size along its parent's main axis before it grows or shrinks.
    pub basis: Dimension,
    /// A grid's columns, from the start.
    pub columns: Vec<Track>,
    /// A grid's rows, from the top.
    pub rows: Vec<Track>,
    /// Where it lies among its grid parent's columns.
    #[declare(nested)]
    pub column: GridPlace,
    /// Where it lies among its grid parent's rows.
    #[declare(nested)]
    pub row: GridPlace,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            display: Display::Flex,
            direction: FlexDirection::Row,
            wrap: false,
            justify: Justify::Start,
            align_items: Align::Stretch,
            align_self: None,
            gap: [0.0; 2],
            padding: Sides::default(),
            margin: Sides::default(),
            size: [Dimension::Auto; 2],
            min_size: [Dimension::Auto; 2],
            max_size: [Dimension::Auto; 2],
            grow: 0.0,
            shrink: 1.0,
            basis: Dimension::Auto,
            columns: Vec::new(),
            rows: Vec::new(),
            column: GridPlace::default(),
            row: GridPlace::default(),
        }
    }
}

/// How an element's children are laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Identifiers)]
#[non_exhaustive]
pub enum Display {
    /// In a line along one axis, CSS's flexbox.
    #[default]
    Flex,
    /// In the cells of a grid, CSS's grid.
    Grid,
    /// Not at all: the element and its children take no space and are not drawn.
    None,
}

/// The axis along which a flexbox lays its children out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Identifiers)]
#[non_exhaustive]
pub enum FlexDirection {
    /// Along a line, from its start.
    #[default]
    Row,
    /// Down, from the top.
    Column,
    /// Along a line, from its end.
    RowReverse,
    /// Up, from the bottom.
    ColumnReverse,
}

/// How children share the space along the main axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Identifiers)]
#[non_exhaustive]
pub enum Justify {
    /// Packed at the start.
    #[default]
    Start,
    /// Packed at the end.
    End,
    /// Packed in the middle.
    Center,
    /// The first at the start, the last at the end, the space shared between them.
    SpaceBetween,
    /// The space shared around each.
    SpaceAround,
    /// The space shared evenly between them and the edges.
    SpaceEvenly,
}

/// How a child is placed across the main axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Identifiers)]
#[non_exhaustive]
pub enum Align {
    /// At the start.
    Start,
    /// At the end.
    End,
    /// In the middle.
    Center,
    /// Stretched to fill the line.
    #[default]
    Stretch,
}

/// A size: as its content or its parent makes it, in logical pixels, or a share of its parent's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum Dimension {
    /// As the layout makes it.
    #[default]
    Auto,
    /// Logical pixels.
    Pixels(f32),
    /// A share of the parent's size, from 0 to 1.
    Share(f32),
}

/// The four sides of a box, by the start and the end of a line, in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Declare)]
pub struct Sides {
    /// The side where a line starts: left from left to right, right from right to left.
    #[declare(length)]
    pub start: f32,
    /// The side where a line ends.
    #[declare(length)]
    pub end: f32,
    /// The top.
    #[declare(length)]
    pub top: f32,
    /// The bottom.
    #[declare(length)]
    pub bottom: f32,
}

impl Sides {
    /// The same space on every side.
    pub const fn all(space: f32) -> Self {
        Self {
            start: space,
            end: space,
            top: space,
            bottom: space,
        }
    }

    /// `across` at the start and the end, `along` at the top and the bottom.
    pub const fn symmetric(across: f32, along: f32) -> Self {
        Self {
            start: across,
            end: across,
            top: along,
            bottom: along,
        }
    }
}

/// The same space on every side, as [`Sides::all`] gives it.
impl From<f32> for Sides {
    fn from(space: f32) -> Self {
        Self::all(space)
    }
}

/// A track of a grid: a column or a row.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Track {
    /// Logical pixels.
    Pixels(f32),
    /// A share of the space that the other tracks leave, against the other shares.
    Fraction(f32),
    /// As its content makes it.
    Auto,
}

/// Where a grid's child lies among its columns or rows: from a line, numbered from 1 at the start,
/// or after the children before it when none; across a number of tracks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Declare)]
pub struct GridPlace {
    /// The line it starts at.
    pub start: Option<u16>,
    /// How many tracks it spans, at least 1.
    pub span: u16,
}

impl Default for GridPlace {
    fn default() -> Self {
        Self {
            start: None,
            span: 1,
        }
    }
}

/// How an element is drawn: a box behind its children, which lays nothing out.
#[derive(Clone, Copy, Debug, PartialEq, Declare)]
pub struct PaintStyle {
    /// The box's fill; nothing is drawn where it is transparent and there is no border.
    #[declare(color)]
    pub background: Color,
    /// The border's width, in logical pixels, inside the box's edges.
    #[declare(lays_out, length)]
    pub border_width: f32,
    /// The border's color.
    #[declare(color)]
    pub border: Color,
    /// The radii of its corners, in logical pixels: top start, top end, bottom end, bottom start.
    #[declare(length)]
    pub radii: [f32; 4],
    /// The shadow it casts, if any.
    #[declare(color)]
    pub shadow: Option<Shadow>,
    /// How opaque it and what it holds are drawn, from 0, unseen, to 1, the default: the alpha of
    /// each of their primitives is multiplied by it, and by their ancestors', so that parts of a
    /// translucent element that overlap show through each other.
    #[declare(number)]
    pub opacity: f32,
    /// The fill that a layer's root lays over the whole window below it, behind its own box: a
    /// modal layer's scrim, which dims what takes no input while it is open
    /// ([`Layer::modal`](crate::tree::Layer::modal)). Only the root of a layer or a person's root
    /// ([`RootSettings::person`](crate::tree::RootSettings::person)), as the prompt, draws it, under
    /// its opacity; transparent, the default, for none.
    #[declare(color)]
    pub backdrop: Color,
}

impl Default for PaintStyle {
    fn default() -> Self {
        Self {
            background: Color::TRANSPARENT,
            border_width: 0.0,
            border: Color::TRANSPARENT,
            radii: [0.0; 4],
            shadow: None,
            opacity: 1.0,
            backdrop: Color::TRANSPARENT,
        }
    }
}

/// The shadow that an element's box casts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    /// Its color, its alpha its darkness where it is whole.
    pub color: Color,
    /// How far it lies from the box, in logical pixels, towards the end and down.
    pub offset: [f32; 2],
    /// How far its edge fades, in logical pixels, as CSS's `box-shadow` measures it.
    pub blur: f32,
    /// How much larger than the box it is on each side, in logical pixels.
    pub spread: f32,
}

impl Default for Shadow {
    /// No shadow to see: transparent, under the box, sharp.
    fn default() -> Self {
        Self {
            color: Color::TRANSPARENT,
            offset: [0.0; 2],
            blur: 0.0,
            spread: 0.0,
        }
    }
}

/// The parts of a control drawn apart from its box: a check box's box and its mark, a slider's
/// track, the part of the track up to its value and its thumb.
#[derive(Clone, Copy, Debug, PartialEq, Declare)]
pub struct ControlStyle {
    /// The size of the part that the pointer takes, in logical pixels: the side of a check box's
    /// box, the width of a slider's thumb, the side of an item of a menu's mark and chevron, of a
    /// field of search's marks and of a list to choose from's, twice the thickness of a bar of
    /// progress, the gap after a field's prefix and a tab's title, which lay them out.
    #[declare(lays_out, length)]
    pub size: f32,
    /// The radius of its corners, in logical pixels.
    #[declare(length)]
    pub radius: f32,
    /// A check box's box unchecked, a slider's track and a bar of progress's, an item of a menu's
    /// shortcut, a field's placeholder, the box of a tab's count.
    #[declare(color)]
    pub track: Color,
    /// A check box's box checked, the part of a slider's track up to its value, of a bar of
    /// progress's up to its share.
    #[declare(color)]
    pub fill: Color,
    /// A check box's mark, a slider's thumb, an item of a menu's mark and chevron, a list to choose
    /// from's chevron, a field's prefix and a field of search's marks, the digits of a tab's count.
    #[declare(color)]
    pub mark: Color,
}

impl Default for ControlStyle {
    /// Its colors transparent: each kind takes them from its look's roles
    /// (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`).
    fn default() -> Self {
        Self {
            size: 16.0,
            radius: 3.0,
            track: Color::TRANSPARENT,
            fill: Color::TRANSPARENT,
            mark: Color::TRANSPARENT,
        }
    }
}

/// The text of a label, a button, a field, a check box's label, a section's title or a tab's.
#[derive(Clone, Debug, PartialEq, Declare)]
pub struct TextLook {
    /// Its fonts, size, weight and alignment, in logical pixels.
    #[declare(nested, lays_out)]
    pub style: TextStyle,
    /// Its color, which a field's caret and the line under what an input method composes take
    /// too.
    #[declare(color)]
    pub color: Color,
    /// The fill behind the text that a field holds selected.
    #[declare(color)]
    pub selection: Color,
}

impl Default for TextLook {
    /// Its colors transparent: each kind that draws a text takes them from its look's roles
    /// (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`).
    fn default() -> Self {
        Self {
            style: TextStyle::default(),
            color: Color::TRANSPARENT,
            selection: Color::TRANSPARENT,
        }
    }
}

/// The colors that a part of a style holds, in a fixed order and number, whatever its values: the
/// one list of colors that transitions move, which `uwui-macros`'s derive generates for the structs
/// of a style from their fields marked `#[declare(color)]`.
pub(crate) trait Colors {
    /// How many colors it holds.
    const COUNT: usize;

    /// Gives `out` each of its colors, in order.
    fn read(&self, out: &mut dyn FnMut(Color));

    /// Sets each of its colors, in order, to what `next` gives.
    fn write(&mut self, next: &mut dyn FnMut() -> Color);

    /// Gives `out` the path of each of its colors, in order, as a declaration names its leaf,
    /// `paint.background`, the part's own path being `path`: uwui's tests find every color of a
    /// style so, a color added to a style included. Only the tests of the editor's look read it.
    #[cfg(all(test, feature = "editor-look"))]
    fn paths(path: &str, out: &mut dyn FnMut(String));
}

impl Colors for Color {
    const COUNT: usize = 1;

    fn read(&self, out: &mut dyn FnMut(Color)) {
        out(*self);
    }

    fn write(&mut self, next: &mut dyn FnMut() -> Color) {
        *self = next();
    }

    #[cfg(all(test, feature = "editor-look"))]
    fn paths(path: &str, out: &mut dyn FnMut(String)) {
        out(path.to_owned());
    }
}

/// A shadow's color, transparent where it casts none, so that a shadow that comes fades in; a color
/// written where it casts none is dropped, as the shadow is the style's to give: a shadow that a
/// change takes away goes at once.
impl Colors for Option<Shadow> {
    const COUNT: usize = 1;

    fn read(&self, out: &mut dyn FnMut(Color)) {
        out(self.map_or(Color::TRANSPARENT, |shadow| shadow.color));
    }

    fn write(&mut self, next: &mut dyn FnMut() -> Color) {
        let color = next();
        if let Some(shadow) = self {
            shadow.color = color;
        }
    }

    #[cfg(all(test, feature = "editor-look"))]
    fn paths(path: &str, out: &mut dyn FnMut(String)) {
        out(path.to_owned());
    }
}

/// Whether two values are the same bit for bit: their floats compared by their bits, so that
/// `-0.0` differs from `0.0` and a NaN is itself. Elements share a style made for own styles whose
/// declarations hold the same bits (`docs/adr/0229-styles-typed-as-declarations.md`,
/// `docs/adr/0231-an-elements-own-style-written-in-code.md`).
pub(crate) trait Same {
    /// Whether `self` and `other` are the same bit for bit.
    fn same(&self, other: &Self) -> bool;
}

impl Same for f32 {
    fn same(&self, other: &Self) -> bool {
        self.to_bits() == other.to_bits()
    }
}

impl Same for Color {
    fn same(&self, other: &Self) -> bool {
        let channels = self.to_linear().into_iter().zip(other.to_linear());
        channels.into_iter().all(|(a, b)| a.same(&b))
    }
}

impl<T: Same> Same for Option<T> {
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Some(a), Some(b)) => a.same(b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl<T: Same> Same for [T] {
    fn same(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().zip(other).all(|(a, b)| a.same(b))
    }
}

impl<T: Same, const N: usize> Same for [T; N] {
    fn same(&self, other: &Self) -> bool {
        self.as_slice().same(other.as_slice())
    }
}

impl<T: Same> Same for Vec<T> {
    fn same(&self, other: &Self) -> bool {
        self.as_slice().same(other.as_slice())
    }
}

/// `Same` for types that hold no float, whose equality is already their bits'.
macro_rules! same_by_equality {
    ($($ty:ty),* $(,)?) => {
        $(impl Same for $ty {
            fn same(&self, other: &Self) -> bool {
                self == other
            }
        })*
    };
}

same_by_equality!(
    bool,
    u16,
    String,
    Display,
    FlexDirection,
    Justify,
    Align,
    Easing,
    crate::text::Alignment,
    crate::text::Direction,
);

impl Same for Dimension {
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Auto, Self::Auto) => true,
            (Self::Pixels(a), Self::Pixels(b)) | (Self::Share(a), Self::Share(b)) => a.same(b),
            _ => false,
        }
    }
}

impl Same for Track {
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Auto, Self::Auto) => true,
            (Self::Pixels(a), Self::Pixels(b)) | (Self::Fraction(a), Self::Fraction(b)) => {
                a.same(b)
            }
            _ => false,
        }
    }
}

impl Same for Shadow {
    fn same(&self, other: &Self) -> bool {
        // Taken apart whole, so that a field added to a shadow is compared too.
        let Self {
            color,
            offset,
            blur,
            spread,
        } = self;
        color.same(&other.color)
            && offset.same(&other.offset)
            && blur.same(&other.blur)
            && spread.same(&other.spread)
    }
}
