//! What the tree means, as agents and screen readers read it: each element that a person reads or
//! uses, its role, its name, its value, its states, the actions it takes, where it shows and its
//! path (`docs/adr/0143-what-agents-see-of-the-interface.md`); and what changed in it since it was
//! last read, which the elements' marks give (`docs/adr/0146-screen-readers.md`).

use std::borrow::Cow;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{ElementId, ElementState, ItemMark, Key, Kind, Node, Ui};
use crate::Rect;
use crate::host::TargetId;
use crate::layout;
use crate::style::Display;

/// The most characters that a [`TextRun`] holds: screen readers count the characters where its
/// words start in a byte, so a longer piece of one line, of one direction, is cut into several
/// runs.
pub const RUN_CHARACTERS: usize = 255;

/// What an element is to whoever reads the interface without seeing it: an agent, or a screen
/// reader. The roles bear the names of AccessKit's, through which screen readers read them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// A box that only lays others out: left out of what the tree means, while its children that
    /// mean something are in it.
    GenericContainer,
    /// A box that holds others under a name: a container named by its builder
    /// ([`Element::named`](super::Element::named)), unless it is given another role.
    Group,
    /// A text.
    Label,
    /// An image.
    Image,
    /// A button.
    Button,
    /// A box whose children scroll inside it.
    ScrollView,
    /// A list of rows.
    List,
    /// A row of a list: a container that a list holds, unless it is given another role.
    ListItem,
    /// A tree: a list whose rows its program flattened from a tree, each at its level
    /// ([`Element::level`](super::Element::level), `docs/adr/0167-the-hierarchy.md`).
    Tree,
    /// An item of a tree, at its level, open or not where it holds others
    /// ([`ElementState::expanded`]), selected or not ([`ElementState::selected`]).
    TreeItem,
    /// A dialog, which a modal root holds.
    Dialog,
    /// A bar of buttons.
    Toolbar,
    /// A field of one line of text.
    TextInput,
    /// A field of search.
    SearchInput,
    /// A field of several lines of text.
    MultilineTextInput,
    /// A field of a number.
    SpinButton,
    /// A check box, checked or not ([`ElementState::checked`]).
    CheckBox,
    /// A slider.
    Slider,
    /// A section that folds, open or not ([`ElementState::expanded`]).
    Details,
    /// A bar of tabs.
    TabList,
    /// A tab of a bar, chosen or not ([`ElementState::selected`]).
    Tab,
    /// The panel of the chosen tab, which a builder names so
    /// ([`Element::role`](super::Element::role)).
    TabPanel,
    /// Two panels and the handle between them, its value the first panel's share.
    Splitter,
    /// A menu.
    Menu,
    /// A bar of menus.
    MenuBar,
    /// An item of a menu, open or not where it opens a submenu ([`ElementState::expanded`]).
    MenuItem,
    /// An item of a menu that turns something on or off, checked or not
    /// ([`ElementState::checked`]).
    MenuItemCheckBox,
    /// A list to choose from, open or not ([`ElementState::expanded`]), its value its chosen
    /// option.
    ComboBox,
    /// The list of options that a list to choose from opens.
    ListBox,
    /// A panel that floats over a window, open or folded ([`ElementState::expanded`]).
    Pane,
    /// A button that stays pressed, on or not ([`ElementState::checked`]): AccessKit's button,
    /// toggled.
    ToggleButton,
    /// A control of segments.
    RadioGroup,
    /// A segment of a control of segments, chosen or not ([`ElementState::selected`]).
    RadioButton,
    /// A bar of progress, its value its share where it has one.
    ProgressIndicator,
    /// A notification that tells what went on or went well, which screen readers read politely.
    Status,
    /// A notification of a warning or an error, which screen readers read at once.
    Alert,
    /// An option of that list, chosen or not ([`ElementState::selected`]).
    ListBoxOption,
    /// A color well, open or not ([`ElementState::expanded`]), its value its hexadecimal code.
    ColorWell,
    /// A field of a secret, as a password: its value its mask, one
    /// [`MASK`](super::MASK) for each character, which screen readers read, and which agents
    /// do not (`docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md`).
    PasswordInput,
}

impl Role {
    /// Every role, in the order of their declaration ([`Role::name`] names each).
    #[cfg(feature = "agents")]
    pub(crate) const ALL: [Self; 39] = [
        Self::GenericContainer,
        Self::Group,
        Self::Label,
        Self::Image,
        Self::Button,
        Self::ScrollView,
        Self::List,
        Self::ListItem,
        Self::Tree,
        Self::TreeItem,
        Self::Dialog,
        Self::Toolbar,
        Self::TextInput,
        Self::SearchInput,
        Self::MultilineTextInput,
        Self::SpinButton,
        Self::CheckBox,
        Self::Slider,
        Self::Details,
        Self::TabList,
        Self::Tab,
        Self::TabPanel,
        Self::Splitter,
        Self::Menu,
        Self::MenuBar,
        Self::MenuItem,
        Self::MenuItemCheckBox,
        Self::ComboBox,
        Self::ListBox,
        Self::Pane,
        Self::ToggleButton,
        Self::RadioGroup,
        Self::RadioButton,
        Self::ProgressIndicator,
        Self::Status,
        Self::Alert,
        Self::ListBoxOption,
        Self::ColorWell,
        Self::PasswordInput,
    ];

    /// Its name, as AccessKit writes it: `Button`.
    pub fn name(self) -> &'static str {
        match self {
            Self::GenericContainer => "GenericContainer",
            Self::Group => "Group",
            Self::Label => "Label",
            Self::Image => "Image",
            Self::Button => "Button",
            Self::ScrollView => "ScrollView",
            Self::List => "List",
            Self::ListItem => "ListItem",
            Self::Tree => "Tree",
            Self::TreeItem => "TreeItem",
            Self::Dialog => "Dialog",
            Self::Toolbar => "Toolbar",
            Self::TextInput => "TextInput",
            Self::SearchInput => "SearchInput",
            Self::MultilineTextInput => "MultilineTextInput",
            Self::SpinButton => "SpinButton",
            Self::CheckBox => "CheckBox",
            Self::Slider => "Slider",
            Self::Details => "Details",
            Self::TabList => "TabList",
            Self::Tab => "Tab",
            Self::TabPanel => "TabPanel",
            Self::Splitter => "Splitter",
            Self::Menu => "Menu",
            Self::MenuBar => "MenuBar",
            Self::MenuItem => "MenuItem",
            Self::MenuItemCheckBox => "MenuItemCheckBox",
            Self::ComboBox => "ComboBox",
            Self::ListBox => "ListBox",
            Self::Pane => "Pane",
            Self::ToggleButton => "ToggleButton",
            Self::RadioGroup => "RadioGroup",
            Self::RadioButton => "RadioButton",
            Self::ProgressIndicator => "ProgressIndicator",
            Self::Status => "Status",
            Self::Alert => "Alert",
            Self::ListBoxOption => "ListBoxOption",
            Self::ColorWell => "ColorWell",
            Self::PasswordInput => "PasswordInput",
        }
    }
}

/// The bounds and the step of a slider's value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueRange {
    /// Its least value.
    pub min: f64,
    /// Its most value.
    pub max: f64,
    /// The values it takes are its least and multiples of this from it; 0 for any.
    pub step: f64,
}

/// What an agent can do to an element, as a person would.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ElementAction {
    /// Press it, as [`ActionKind::Press`](crate::action::ActionKind::Press) does: a check box
    /// toggles, a section opens or folds, a tab is chosen.
    Press,
    /// Give it the focus ([`Ui::set_focus`]).
    Focus,
    /// Scroll its content ([`Ui::scroll_to`]).
    Scroll,
    /// Give a field, a slider or two panels a value, as a person who replaced what it holds and
    /// committed ([`Ui::set_value`]).
    SetValue,
    /// Drop it on a target of drops, as a person who dragged it there ([`Ui::drop`]).
    Drop,
}

impl ElementAction {
    /// Its name: `press`, `focus`, `scroll`, `set_value` or `drop`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Press => "press",
            Self::Focus => "focus",
            Self::Scroll => "scroll",
            Self::SetValue => "set_value",
            Self::Drop => "drop",
        }
    }
}

/// What an element means: what an agent reads of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Meaning {
    /// The element.
    pub id: ElementId,
    /// Its path, which names it from one frame to the next ([`Ui::path_text`]).
    pub path: String,
    /// Its role.
    pub role: Role,
    /// Its name: the one its builder gives ([`Element::named`](super::Element::named)), or else a
    /// button's or a check box's label, a section's or a tab's title, or a text's; empty for none.
    pub name: String,
    /// Its value: what a field holds, as the user left it, the text that an input method composes
    /// included, a field of numbers' text whether or not it reads as a number, then the symbol of
    /// its unit where it holds a number, `1.5 m`; a slider's number, two panels' first share and a
    /// bar of progress's share, as Rust writes them; the option that a list to choose from shows;
    /// a color well's hexadecimal code, and the value of a part of its picker; a secret field's
    /// mask, one [`MASK`](super::MASK) for each character; none for another element.
    pub value: Option<String>,
    /// The bounds and the step of a slider's value, and of two panels' share; none for another
    /// element.
    pub range: Option<ValueRange>,
    /// Its states.
    pub state: ElementState,
    /// Its description: its tooltip's title and text
    /// ([`Tooltip::description`](super::Tooltip::description)); none for none.
    pub description: Option<String>,
    /// The text that a field shows while it holds nothing
    /// ([`Element::placeholder`](super::Element::placeholder)); none for none.
    pub placeholder: Option<String>,
    /// Its level in a tree, from 1 for the tree's top items ([`Element::level`](super::Element::level));
    /// none for an element that has none.
    pub level: Option<usize>,
    /// Whether it opens and closes, open or not ([`ElementState::expanded`]), as a section, a
    /// floating panel that folds, or an item of a tree that holds others
    /// ([`Element::expandable`](super::Element::expandable)).
    pub expandable: bool,
    /// Whether a press opens a layer beside it, which screen readers announce, open or not
    /// ([`ElementState::expanded`]): an item of a menu that opens a submenu, a list to choose
    /// from.
    pub popup: bool,
    /// Whether its root is modal, which keeps the elements of the roots below from input while it
    /// is open.
    pub modal: bool,
    /// What can be done to it now: none, for an element that a modal root above its own keeps
    /// from input.
    pub actions: Vec<ElementAction>,
    /// The part of it that shows, in pixels of the surface, as the last [`Ui::frame`] laid it out:
    /// within its clips and its root's edges; none where they hide it whole.
    pub bounds: Option<Rect>,
}

/// What changed in what one target's part of the tree means since its reader last took its changes
/// ([`Ui::take_meaning_changes`]): the elements of that target whose meaning changed, as a screen
/// reader's adapter sends them.
///
/// The elements form a tree of their own, which leaves out those that mean nothing: an element's
/// children are the elements that mean something nearest below it. An element that the changes do
/// not hold is as it was; one that was in the tree and that no element's children, nor the top,
/// names any more has left it, with what it held.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeaningChanges {
    /// Whether they hold the target's whole tree: every element of the target that is drawn and
    /// means something, and the top. A reader's first changes are whole, and so are those after a
    /// modal root opened or closed on its target, which changes what every element there takes,
    /// and those after the reader left more marks than its bound.
    pub whole: bool,
    /// The elements that changed, or that are new, in no order.
    pub nodes: Vec<MeaningNode>,
    /// The numbers of the target's elements that mean something below none that does, in the
    /// order of the tree and of the target's roots, when they changed; always given in whole
    /// changes.
    pub top: Option<Vec<u64>>,
    /// The number of the element that holds the target's focus ([`Ui::focus_in`]), drawn; none
    /// where none holds it.
    pub focus: Option<u64>,
}

/// An element that means something, as [`MeaningChanges`] gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct MeaningNode {
    /// The number that names it, from 1, given to no other element of the interface, nor to a run
    /// of a field's text, ever.
    pub number: u64,
    /// What it means.
    pub meaning: Meaning,
    /// The numbers of the elements that mean something nearest below it, in the order of the tree:
    /// those below the boxes that only lay others out are its own.
    pub children: Vec<u64>,
    /// A field's text, by runs, and its selection; none for an element that is no field.
    pub text: Option<FieldText>,
}

/// The most readers of meaning that an interface holds at once ([`Ui::add_meaning_reader`]): one
/// bit of each element for each.
pub const MEANING_READERS: usize = 64;

/// A reader of what a target's part of the tree means, which follows its own changes
/// ([`Ui::add_meaning_reader`], [`Ui::take_meaning_changes`]). It names one reader of one
/// interface: once let go, or given to another interface, it reads nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeaningReader {
    /// The interface that made it.
    identity: u64,
    /// Its slot among that interface's readers.
    slot: u8,
    /// The slot's generation when it was made: a reader let go leaves its slot to another.
    generation: u32,
}

/// A slot of a reader of meaning, and its generation, which a reader let go moves on.
#[derive(Debug, Default)]
pub(crate) struct ReaderSlot {
    pub(crate) reader: Option<Reader>,
    pub(crate) generation: u32,
}

/// What changed for one reader of meaning since it last took its changes.
#[derive(Debug)]
pub(crate) struct Reader {
    /// The target whose part of the tree it reads.
    target: TargetId,
    /// The elements of its target whose meaning changed, each once.
    marked: Vec<ElementId>,
    /// Whether its next changes are whole: it took none yet, a modal root changed what every
    /// element of its target takes, or more changed than the tree holds.
    whole: bool,
    /// Whether the elements that mean something at its target's top changed.
    top_changed: bool,
    /// Whether it reads for waits on elements (`crate::agents::Waits`): it takes every element
    /// marked for its meaning, but none whose bounds or path alone changed ([`Mark::Place`]), and
    /// no modal root's whole changes, since no wait reads bounds, paths or actions; and every
    /// element removed or moved to another target ([`Mark::Left`]), which no other mark tells.
    for_waits: bool,
}

/// Why an element is marked for the readers of meaning.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    /// What it means changed, or it is new.
    Meaning,
    /// Only where it shows, its bounds, or its path: the readers for waits pass over it.
    Place,
    /// It leaves the target for another: only the readers for waits take it, which keep the
    /// elements that they matched; another reader learns it from its target's top.
    Left,
}

/// The marks that a reader took ([`Ui::take_meaning_marks`]), beside the elements that it marked.
pub(crate) struct Taken {
    /// Whether its changes must be whole ([`MeaningChanges::whole`]).
    pub(crate) whole: bool,
    /// Whether the elements that mean something at its target's top changed.
    pub(crate) top_changed: bool,
}

/// What a wait on elements reads of one: its role, its name, its states, and whether a press opens
/// a layer beside it ([`Meaning::popup`]).
#[cfg(feature = "agents")]
pub(crate) struct WaitView<'a> {
    pub(crate) role: Role,
    pub(crate) name: Cow<'a, str>,
    pub(crate) state: ElementState,
    pub(crate) popup: bool,
}

/// A number for a new interface, given to no other in the program's run: its readers of meaning
/// carry it, so that one interface's reader reads nothing of another's.
pub(crate) fn next_identity() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A field's text as a screen reader reads it ([`Ui::field_runs`]): by runs, each a piece of a
/// line of one direction, which a screen reader moves through by characters, words and lines, and
/// the selection within them.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldText {
    /// The runs, in the order of the text, line by line: their texts, end to end, are what the
    /// field holds. An empty line, the field's when its text is empty, or the last after a line
    /// break, is one empty run.
    pub runs: Vec<TextRun>,
    /// Where the selection starts, the side that stays as it grows; collapsed, the caret, with
    /// [`focus`](Self::focus) at the same place: a run's place in [`runs`](Self::runs) and a
    /// character's place in that run, or the run's count of characters at its end. A place at the
    /// end of a line that a line break ends lies on the line break; one where a line breaks within
    /// the text, at the start of the next line.
    pub anchor: (usize, usize),
    /// Where the selection ends, the side that moves as it grows, as [`anchor`](Self::anchor).
    pub focus: (usize, usize),
}

/// A run of a field's text: a piece of one line, of one direction, of up to [`RUN_CHARACTERS`]
/// characters.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    /// The number that names it, as [`MeaningNode::number`]: the field's runs keep theirs while its
    /// text changes, the first run's for the first run.
    pub number: u64,
    /// Its text, in the order it is read; a line break, when it ends a line, at its end.
    pub text: String,
    /// Where its text starts in what the field holds, in bytes.
    pub start: usize,
    /// Whether it is written from right to left.
    pub right_to_left: bool,
    /// Its box, in pixels of the surface: its line's height, from the left of its first character
    /// to the right of its last, as they lie; where the field scrolls its text, out of the field's
    /// box too.
    pub bounds: Rect,
    /// Its characters, in the order they are read: the clusters that the field's selection moves
    /// by, a letter and its marks, an emoji sequence; a cluster of more than 255 bytes, which only
    /// marks heaped on one letter make, is cut into several, the first advancing, as screen readers
    /// count a character's length in a byte.
    pub characters: Vec<RunCharacter>,
    /// The places in [`characters`](Self::characters) where its words start, as the field moves by
    /// words: a word holds the spaces after it.
    pub word_starts: Vec<usize>,
}

/// A character of a [`TextRun`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunCharacter {
    /// Its length, in bytes.
    pub length: usize,
    /// Where it starts, in pixels from the run's start, its left for a run written from left to
    /// right and its right otherwise, towards its end.
    pub position: f32,
    /// How far it advances, in pixels.
    pub width: f32,
}

impl Ui {
    /// What the tree means, element by element, in the order of the tree and of the roots: each
    /// element that is drawn and means something, a role other than
    /// [`Role::GenericContainer`]. It is made when asked, from the last [`Ui::frame`], at the cost
    /// of a walk of the tree.
    pub fn meaning(&self) -> Vec<Meaning> {
        self.meaning_in(None)
    }

    /// What the roots of `target` mean, as [`Ui::meaning`] gives it; every root's for none.
    fn meaning_in(&self, target: Option<TargetId>) -> Vec<Meaning> {
        let mut found = Vec::new();
        for &root in &self.roots {
            if target.is_some_and(|target| self.target_of(root) != Some(target)) {
                continue;
            }
            let Some(key) = self.node(root).map(|node| node.key.to_string()) else {
                continue;
            };
            let mut stack = vec![(root, key)];
            while let Some((id, path)) = stack.pop() {
                let Some(node) = self.node(id) else {
                    continue;
                };
                if node.style.layout.display == Display::None {
                    continue;
                }
                if let Some(meaning) = self.meaning_with(id, path.clone()) {
                    found.push(meaning);
                }
                stack.extend(node.children.iter().rev().filter_map(|&child| {
                    Some((child, format!("{path}/{}", self.node(child)?.key)))
                }));
            }
        }
        found
    }

    /// What `id` means; none for an element that is not drawn, or means nothing.
    pub fn meaning_of(&self, id: ElementId) -> Option<Meaning> {
        let path = self.path_text(id)?;
        if !self.drawn(id) {
            return None;
        }
        self.meaning_with(id, path)
    }

    /// What a wait on elements reads of `id`, whether drawn or not: none for an element that is
    /// gone, means nothing, or is the person's alone ([`Ui::is_persons`]). It allocates only a
    /// tab's name with its count.
    #[cfg(feature = "agents")]
    pub(crate) fn wait_view(&self, id: ElementId) -> Option<WaitView<'_>> {
        if self.is_persons(id) {
            return None;
        }
        let node = self.node(id)?;
        let role = self.role_of(node);
        (role != Role::GenericContainer).then(|| WaitView {
            role,
            name: name_of(node),
            state: node.state,
            popup: opens_popup(&node.element.kind),
        })
    }

    /// Whether `id` is in the tree and drawn: neither it nor an element above it of no display.
    pub(crate) fn drawn(&self, id: ElementId) -> bool {
        let mut at = Some(id);
        while let Some(id) = at {
            let Some(node) = self.node(id) else {
                return false;
            };
            if node.style.layout.display == Display::None {
                return false;
            }
            at = node.parent;
        }
        true
    }

    /// What the element that the pointer would reach at `x` and `y` of `target`, in pixels of the
    /// target, means: that element, or the nearest above it that means something
    /// ([`Ui::element_at`]).
    pub fn meaning_at(&self, target: TargetId, x: f32, y: f32) -> Option<Meaning> {
        let mut at = self.element_at(target, x, y);
        while let Some(id) = at {
            if let Some(meaning) = self.meaning_of(id) {
                return Some(meaning);
            }
            at = self.node(id)?.parent;
        }
        None
    }

    /// The path of `id` as text: the key of its root ([`Ui::add_root`]), then its keys
    /// ([`Ui::path`]), joined by `/`, a name written as it is and a number after `#`:
    /// `window/bar/open`, `window/content/list/#57`, `palette/palette/search` for the palette of
    /// commands. A key's name that holds `/`, or that `#` and digits make, cannot be read back
    /// ([`Ui::element_by_path`]).
    pub fn path_text(&self, id: ElementId) -> Option<String> {
        let root = self.root_of(id)?;
        let mut text = self.node(root)?.key.to_string();
        for key in self.path(id)? {
            text.push('/');
            text.push_str(&key.to_string());
        }
        Some(text)
    }

    /// The element that `path` names, written as [`Ui::path_text`] writes it.
    pub fn element_by_path(&self, path: &str) -> Option<ElementId> {
        // A number after `#`, all of it digits.
        let number = |part: &str| {
            part.strip_prefix('#')
                .filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|digits| digits.parse::<u64>().ok())
        };
        let key = |part: &str| number(part).map_or_else(|| Key::from(part), Key::Index);
        let mut parts = path.split('/');
        let first = key(parts.next()?);
        let root = *self
            .roots
            .iter()
            .find(|&&root| self.node(root).is_some_and(|node| node.key == first))?;
        let keys: Vec<Key> = parts.map(key).collect();
        self.find(root, &keys)
    }

    /// What `id`, drawn, at `path`, means; none for an element of no meaning.
    pub(crate) fn meaning_with(&self, id: ElementId, path: String) -> Option<Meaning> {
        let node = self.node(id)?;
        let element = &node.element;
        let role = self.role_of(node);
        if role == Role::GenericContainer {
            return None;
        }
        let name = name_of(node).into_owned();
        let mut actions = Vec::new();
        if self.in_scope(id) {
            if self.pressable(id) {
                actions.push(ElementAction::Press);
            }
            // The window's frame takes no focus.
            if self.focusable(id) && !self.in_frame(id) {
                actions.push(ElementAction::Focus);
                if node.field.is_some()
                    || matches!(
                        element.kind,
                        Kind::Slider { .. }
                            | Kind::Split { .. }
                            | Kind::Splitter { .. }
                            | Kind::Choice { .. }
                            | Kind::ColorWell { .. }
                    )
                {
                    actions.push(ElementAction::SetValue);
                }
            }
            if matches!(element.kind, Kind::Scroll | Kind::List { .. }) {
                actions.push(ElementAction::Scroll);
            }
            if element.draggable {
                actions.push(ElementAction::Drop);
            }
        }
        let surface = self
            .root_of(id)
            .and_then(|root| self.node(root))
            .map(|root| root.rect);
        let bounds = Some(layout::intersect(
            surface,
            layout::intersect(node.clip, node.rect),
        ))
        .filter(|rect| rect.width > 0.0 && rect.height > 0.0);
        Some(Meaning {
            id,
            path,
            role,
            name,
            value: match node.field.as_ref() {
                // A secret, its mask alone.
                Some(field) if field.secret => Some(field.shown().into_owned()),
                // A number with the symbol of its unit, `1.5 m`, which a value given back reads;
                // what the user types meanwhile, `10cm`, as it is.
                Some(field) => Some(match (&element.kind, field.text.trim().parse::<f64>()) {
                    (Kind::NumberField { units, .. }, Ok(_)) => {
                        match super::expression::symbol(*units) {
                            Some(symbol) => format!("{} {symbol}", field.text.trim()),
                            None => field.text.clone(),
                        }
                    }
                    _ => field.text.clone(),
                }),
                // A share as its own type writes it, which a widening would lengthen.
                None => match &element.kind {
                    Kind::Progress { share } => {
                        share.map(|share| share.clamp(0.0, 1.0).to_string())
                    }
                    Kind::Choice { options, .. } => self
                        .chosen(id)
                        .and_then(|chosen| options.get(chosen))
                        .map(|option| option.label.clone()),
                    Kind::ColorWell { .. } => self.color(id).map(super::color::hex),
                    Kind::ColorPart(_) => self.part_value(id),
                    Kind::Splitter { share, .. } => Some(share.to_string()),
                    _ => self
                        .slider_value(id)
                        .map(super::field::number_text)
                        .or_else(|| self.split_share(id).map(|share| share.to_string())),
                },
            },
            range: match element.kind {
                Kind::Slider { min, max, step, .. } => Some(ValueRange {
                    min,
                    max: max.max(min),
                    step,
                }),
                Kind::Split { .. }
                | Kind::Splitter { .. }
                | Kind::Progress { share: Some(_), .. } => Some(ValueRange {
                    min: 0.0,
                    max: 1.0,
                    step: 0.0,
                }),
                _ => None,
            },
            state: node.state,
            description: element.tooltip.as_ref().map(super::Tooltip::description),
            placeholder: element.placeholder.clone().filter(|_| node.field.is_some()),
            level: element.level,
            expandable: element.expandable
                || matches!(
                    element.kind,
                    Kind::Section { .. } | Kind::FloatingPanel { .. }
                ),
            popup: opens_popup(&element.kind),
            modal: self
                .root_settings(id)
                .is_some_and(|settings| settings.modal),
            actions,
            bounds,
        })
    }

    /// The role of `node`: a secret field's, which no builder changes, so that agents read no mask
    /// of it; or its builder's, or what its kind makes it, a container in a list a row.
    fn role_of(&self, node: &Node) -> Role {
        let element = &node.element;
        if super::field::is_secret(&element.kind) {
            return Role::PasswordInput;
        }
        let in_list = node
            .parent
            .and_then(|parent| self.node(parent))
            .is_some_and(|parent| matches!(parent.element.kind, Kind::List { .. }));
        element.role.unwrap_or(match &element.kind {
            Kind::Container if in_list => Role::ListItem,
            Kind::Container if element.name.is_some() => Role::Group,
            Kind::Container | Kind::SectionHeader => Role::GenericContainer,
            Kind::Label(_) => Role::Label,
            // What a surface shows is the program's image, which its name says.
            Kind::Image { .. } | Kind::Surface { .. } => Role::Image,
            Kind::Button { .. } => Role::Button,
            Kind::Scroll => Role::ScrollView,
            Kind::List { .. } => Role::List,
            Kind::TextField {
                search: true,
                multiline: false,
                ..
            } => Role::SearchInput,
            Kind::TextField {
                multiline: false, ..
            } => Role::TextInput,
            Kind::TextField { .. } => Role::MultilineTextInput,
            Kind::NumberField { .. } => Role::SpinButton,
            Kind::CheckBox { .. } => Role::CheckBox,
            Kind::Slider { .. } => Role::Slider,
            Kind::Section { .. } => Role::Details,
            Kind::TabBar { .. } => Role::TabList,
            Kind::Tab { .. } => Role::Tab,
            Kind::Split { .. } | Kind::Splitter { .. } => Role::Splitter,
            Kind::Menu => Role::Menu,
            Kind::MenuBar => Role::MenuBar,
            Kind::MenuItem {
                mark: ItemMark::Check(_),
                ..
            } => Role::MenuItemCheckBox,
            Kind::MenuItem { .. } => Role::MenuItem,
            Kind::Choice { .. } => Role::ComboBox,
            Kind::FloatingPanel { .. } => Role::Pane,
            Kind::ToggleButton { .. } => Role::ToggleButton,
            Kind::Segments { .. } => Role::RadioGroup,
            Kind::Segment { .. } => Role::RadioButton,
            Kind::WindowButton { .. } => Role::Button,
            Kind::Progress { .. } => Role::ProgressIndicator,
            Kind::ColorWell { .. } => Role::ColorWell,
            // The square and the strips are read as sliders, their values in words.
            Kind::ColorPart(_) => Role::Slider,
        })
    }

    /// Whether `id` means something: a role other than [`Role::GenericContainer`].
    pub(crate) fn means(&self, id: ElementId) -> bool {
        self.node(id)
            .is_some_and(|node| self.role_of(node) != Role::GenericContainer)
    }

    /// A reader of what `target`'s part of the tree means, which follows its own changes
    /// ([`Ui::take_meaning_changes`]): a screen reader's window. The waits on elements read
    /// through readers of their own (`agents::Waits`). Its first changes are whole. A mark costs a
    /// look at the readers' slots where no reader reads, and one push for each reader of the
    /// element's target. None past [`MEANING_READERS`] readers at once.
    pub fn add_meaning_reader(&mut self, target: TargetId) -> Option<MeaningReader> {
        self.add_reader(Reader {
            target,
            marked: Vec::new(),
            whole: true,
            top_changed: false,
            for_waits: false,
        })
    }

    /// A reader of `target` for waits on elements ([`Reader::for_waits`]), whose first marks are
    /// what changes after it is made: the wait that makes it has just walked the target. None past
    /// [`MEANING_READERS`] readers at once.
    #[cfg(feature = "agents")]
    pub(crate) fn add_wait_reader(&mut self, target: TargetId) -> Option<MeaningReader> {
        self.add_reader(Reader {
            target,
            marked: Vec::new(),
            whole: false,
            top_changed: false,
            for_waits: true,
        })
    }

    /// Gives `reader` a slot, the first free one.
    fn add_reader(&mut self, reader: Reader) -> Option<MeaningReader> {
        let slot = match self.readers.iter().position(|slot| slot.reader.is_none()) {
            Some(slot) => slot,
            None if self.readers.len() < MEANING_READERS => {
                self.readers.push(ReaderSlot::default());
                self.readers.len() - 1
            }
            None => return None,
        };
        self.readers[slot].reader = Some(reader);
        Some(MeaningReader {
            identity: self.identity,
            slot: slot as u8,
            generation: self.readers[slot].generation,
        })
    }

    /// Lets `reader` go, with its marks: nothing happens for one that was let go already, or that
    /// another interface made.
    pub fn remove_meaning_reader(&mut self, reader: MeaningReader) {
        let Some(slot) = self.slot_of(reader) else {
            return;
        };
        if let Some(gone) = self.readers[slot].reader.take() {
            self.unmark(slot, &gone.marked);
        }
        self.readers[slot].generation = self.readers[slot].generation.wrapping_add(1);
    }

    /// What changed in what `reader`'s target means since `reader` last took its changes, or the
    /// whole of it for `whole` or when it must be whole ([`MeaningChanges::whole`]), from that
    /// target's last [`Ui::frame`]; `reader`'s marks are cleared, and no other reader's. They hold
    /// the elements that the target's roots draw, its top and its focus ([`Ui::focus_in`]). It
    /// costs what changed: each element that changed, the boxes that only lay others out below it,
    /// and a field's text laid out, as it draws it. Where a reader does not take them, its marks
    /// are kept up to twice as many as the elements of the tree, and up to 1 024 for a smaller
    /// tree, past which its next changes are whole. None for a reader that was let go, or that
    /// another interface made.
    pub fn take_meaning_changes(
        &mut self,
        reader: MeaningReader,
        whole: bool,
    ) -> Option<MeaningChanges> {
        let target = self.readers[self.slot_of(reader)?].reader.as_ref()?.target;
        let mut marked = Vec::new();
        let taken = self.take_meaning_marks(reader, &mut marked)?;
        let whole = taken.whole || whole;
        let top_changed = taken.top_changed;
        let meanings = if whole {
            self.meaning_in(Some(target))
        } else {
            marked
                .into_iter()
                .filter(|&id| self.target_of(id) == Some(target))
                .filter_map(|id| self.meaning_of(id))
                .collect()
        };
        let mut nodes = Vec::with_capacity(meanings.len());
        for meaning in meanings {
            let id = meaning.id;
            let Some(number) = self.node(id).map(|node| node.number) else {
                continue;
            };
            let children = self
                .meaning_children(id)
                .into_iter()
                .filter_map(|child| self.node(child).map(|node| node.number))
                .collect();
            let text = self.field_runs(id);
            nodes.push(MeaningNode {
                number,
                meaning,
                children,
                text,
            });
        }
        let top = (whole || top_changed).then(|| {
            self.roots
                .iter()
                .copied()
                .filter(|&root| {
                    self.node(root).is_some_and(|node| {
                        node.drawn_on == target && node.style.layout.display != Display::None
                    })
                })
                .flat_map(|root| {
                    if self.means(root) {
                        vec![root]
                    } else {
                        self.meaning_children(root)
                    }
                })
                .filter_map(|id| self.node(id).map(|node| node.number))
                .collect()
        });
        let focus = self
            .focus_in(target)
            .filter(|&focus| self.meaning_of(focus).is_some())
            .and_then(|focus| self.node(focus).map(|node| node.number));
        Some(MeaningChanges {
            whole,
            nodes,
            top,
            focus,
        })
    }

    /// Gives `marked`, emptied first, the elements that `reader` marked since it last took its
    /// marks, each once, the elements removed or moved away included for a reader for waits; and
    /// says whether its changes must be whole and whether its target's top changed. Its marks are
    /// cleared, and no other reader's. None for a reader that was let go, or that another
    /// interface made.
    pub(crate) fn take_meaning_marks(
        &mut self,
        reader: MeaningReader,
        marked: &mut Vec<ElementId>,
    ) -> Option<Taken> {
        let slot = self.slot_of(reader)?;
        let taken = self.readers[slot].reader.as_mut()?;
        let whole = std::mem::take(&mut taken.whole);
        let top_changed = std::mem::take(&mut taken.top_changed);
        // Traded, not copied: the reader keeps the room of `marked` for its next marks.
        marked.clear();
        std::mem::swap(marked, &mut taken.marked);
        self.unmark(slot, marked);
        Some(Taken { whole, top_changed })
    }

    /// The readers of meaning that the interface holds now.
    #[cfg(test)]
    pub(crate) fn readers_held(&self) -> usize {
        self.readers
            .iter()
            .filter(|slot| slot.reader.is_some())
            .count()
    }

    /// The slot of `reader`, while it reads this interface.
    fn slot_of(&self, reader: MeaningReader) -> Option<usize> {
        let slot = usize::from(reader.slot);
        let held = self.readers.get(slot)?;
        (reader.identity == self.identity
            && held.generation == reader.generation
            && held.reader.is_some())
        .then_some(slot)
    }

    /// Clears the bit of the reader in `slot` on `marked`, the elements it marked.
    fn unmark(&mut self, slot: usize, marked: &[ElementId]) {
        for &id in marked {
            if let Some(node) = self.node_mut(id) {
                node.changed.meaning &= !(1 << slot);
            }
        }
    }

    /// The element of the number `number` ([`MeaningNode::number`]), or the field whose text held
    /// the run of that number, with the run's place among the field's runs: a field keeps the
    /// numbers of its runs as its text shrinks, so the place may be past the runs that it gives now
    /// ([`Ui::field_runs`]). It walks the tree.
    pub fn element_by_number(&self, number: u64) -> Option<(ElementId, Option<usize>)> {
        self.slots.iter().enumerate().find_map(|(index, slot)| {
            let node = slot.node.as_ref()?;
            let id = ElementId {
                index: index as u32,
                generation: slot.generation,
            };
            if node.number == number {
                return Some((id, None));
            }
            let run = node
                .field
                .as_ref()?
                .runs
                .iter()
                .position(|&run| run == number)?;
            Some((id, Some(run)))
        })
    }

    /// The elements that mean something nearest below `id`, drawn, in the order of the tree.
    fn meaning_children(&self, id: ElementId) -> Vec<ElementId> {
        let mut found = Vec::new();
        let mut stack: Vec<ElementId> = self.children(id).iter().rev().copied().collect();
        while let Some(child) = stack.pop() {
            let Some(node) = self.node(child) else {
                continue;
            };
            if node.style.layout.display == Display::None {
                continue;
            }
            if self.role_of(node) == Role::GenericContainer {
                stack.extend(node.children.iter().rev());
            } else {
                found.push(child);
            }
        }
        found
    }

    /// Marks what `id` means changed for each reader of its target: its changes are given when
    /// that reader next takes them.
    pub(crate) fn mark_meaning(&mut self, id: ElementId) {
        // Slots outlive their readers, so that a reader let go never names the next one.
        if self.readers.iter().all(|slot| slot.reader.is_none()) {
            return;
        }
        if let Some(target) = self.target_of(id) {
            self.mark_on(id, target, Mark::Meaning);
        }
    }

    /// Marks where `id` shows, or its path, changed, for each reader of its target but those for
    /// waits, which read neither.
    pub(crate) fn mark_place(&mut self, id: ElementId) {
        // Slots outlive their readers, so that a reader let go never names the next one.
        if self.readers.iter().all(|slot| slot.reader.is_none()) {
            return;
        }
        if let Some(target) = self.target_of(id) {
            self.mark_on(id, target, Mark::Place);
        }
    }

    /// Marks `id` for each reader of `target`, for `why`: a reader lists it once until it takes its
    /// marks.
    /// Its callers return first where no reader reads.
    fn mark_on(&mut self, id: ElementId, target: TargetId, why: Mark) {
        let bound = 2 * self.len().max(512);
        for slot in 0..self.readers.len() {
            let bit = 1 << slot;
            let Some(reader) = self.readers[slot].reader.as_mut() else {
                continue;
            };
            let passed = if reader.for_waits {
                why == Mark::Place
            } else {
                why == Mark::Left
            };
            if reader.target != target || reader.whole || passed {
                continue;
            }
            // The node, borrowed beside the reader: `target_of` found it.
            let Some(node) = self
                .slots
                .get_mut(id.index as usize)
                .filter(|held| held.generation == id.generation)
                .and_then(|held| held.node.as_mut())
            else {
                return;
            };
            if node.changed.meaning & bit != 0 {
                continue;
            }
            node.changed.meaning |= bit;
            reader.marked.push(id);
            // Changes that a reader does not take are kept within twice the tree; past that, its
            // next are whole.
            if reader.marked.len() > bound {
                self.meaning_whole_for(slot);
            }
        }
    }

    /// Makes the next changes of the reader in `slot` whole, its marks dropped.
    fn meaning_whole_for(&mut self, slot: usize) {
        let Some(reader) = self.readers[slot].reader.as_mut() else {
            return;
        };
        reader.whole = true;
        let marked = std::mem::take(&mut reader.marked);
        self.unmark(slot, &marked);
    }

    /// Makes the next changes of `target`'s readers whole: what every element there takes changed.
    /// Readers for waits pass over it: no wait reads what an element takes.
    pub(crate) fn meaning_whole_on(&mut self, target: TargetId) {
        for slot in 0..self.readers.len() {
            if self.readers[slot]
                .reader
                .as_ref()
                .is_some_and(|reader| reader.target == target && !reader.for_waits)
            {
                self.meaning_whole_for(slot);
            }
        }
    }

    /// Tells `target`'s readers that the elements that mean something at its top changed.
    pub(crate) fn top_changed_on(&mut self, target: TargetId) {
        for slot in &mut self.readers {
            if let Some(reader) = slot
                .reader
                .as_mut()
                .filter(|reader| reader.target == target)
            {
                reader.top_changed = true;
            }
        }
    }

    /// Marks what `id` means changed, and the elements above it up to the first that means
    /// something, whose children are those that mean something nearest below it; the top of its
    /// target, when none above it does.
    pub(crate) fn mark_meaning_up(&mut self, id: ElementId) {
        let Some(target) = self.target_of(id) else {
            return;
        };
        let mut at = Some(id);
        while let Some(id) = at {
            self.mark_meaning(id);
            if self.means(id) {
                return;
            }
            at = self.node(id).and_then(|node| node.parent);
        }
        self.top_changed_on(target);
    }

    /// Marks the elements above `id` changed, up to the first that means something, as
    /// [`Ui::mark_meaning_up`] does from `id`'s parent: `id` became or ceased to be one of its
    /// children, or what it holds did.
    pub(crate) fn mark_meaning_above(&mut self, id: ElementId) {
        match self.node(id).map(|node| (node.parent, node.drawn_on)) {
            Some((Some(parent), _)) => self.mark_meaning_up(parent),
            Some((None, target)) => self.top_changed_on(target),
            None => {}
        }
    }

    /// Marks what `id` and every element below it mean changed: they are shown again, or hidden,
    /// or they joined their target.
    pub(crate) fn mark_meaning_below(&mut self, id: ElementId) {
        let Some(target) = self.target_of(id) else {
            return;
        };
        self.mark_below_on(id, target, Mark::Meaning);
    }

    /// Marks where `id` and every element below it show, or their paths, changed, for the readers
    /// of their target but those for waits: their root's box changed what shows of them, or their
    /// root took another number.
    pub(crate) fn mark_place_below(&mut self, id: ElementId) {
        let Some(target) = self.target_of(id) else {
            return;
        };
        self.mark_below_on(id, target, Mark::Place);
    }

    /// Marks `id` and every element below it for `target`'s readers, for `why`: `target` is theirs,
    /// or the one that they leave.
    pub(crate) fn mark_below_on(&mut self, id: ElementId, target: TargetId, why: Mark) {
        if self.readers.iter().all(|slot| slot.reader.is_none()) {
            return;
        }
        let mut stack = vec![id];
        while let Some(id) = stack.pop() {
            self.mark_on(id, target, why);
            stack.extend(self.children(id).iter().copied());
        }
    }

    /// Tells the readers for waits of `node`'s target that the element `id`, which `node` was, is
    /// removed: no other mark names it, since only the element above it, or its target's top, is
    /// marked. Called as it is freed, with its node already out of the tree.
    pub(crate) fn removed_for_waits(&mut self, id: ElementId, node: &Node) {
        let bound = 2 * self.len().max(512);
        for slot in 0..self.readers.len() {
            let Some(reader) = self.readers[slot].reader.as_mut() else {
                continue;
            };
            // One already listed by this reader is not listed again.
            if !reader.for_waits
                || reader.target != node.drawn_on
                || reader.whole
                || node.changed.meaning & (1 << slot) != 0
            {
                continue;
            }
            reader.marked.push(id);
            if reader.marked.len() > bound {
                self.meaning_whole_for(slot);
            }
        }
    }
}

/// The name of `node`'s element ([`Meaning::name`]): its builder's, or else a button's or a check
/// box's label, a section's or a tab's title, or a text's; empty for none.
fn name_of(node: &Node) -> Cow<'_, str> {
    let element = &node.element;
    match (&element.name, &element.kind) {
        (Some(name), _) => Cow::Borrowed(name),
        (
            None,
            Kind::Button { label }
            | Kind::CheckBox { label, .. }
            | Kind::Section { title: label, .. }
            | Kind::FloatingPanel { title: label, .. }
            | Kind::Tab {
                title: label,
                count: None,
            }
            | Kind::MenuItem { label, .. }
            | Kind::ToggleButton { label, .. }
            | Kind::Segment { title: label },
        ) => Cow::Borrowed(label),
        (None, Kind::Label(text)) => Cow::Borrowed(text),
        // A tab's count is part of its name: `Console (3)`.
        (
            None,
            Kind::Tab {
                title,
                count: Some(count),
            },
        ) => Cow::Owned(format!("{title} ({count})")),
        (None, _) => Cow::Borrowed(""),
    }
}

/// Whether a press on an element of `kind` opens a layer beside it ([`Meaning::popup`]).
fn opens_popup(kind: &Kind) -> bool {
    matches!(
        kind,
        Kind::MenuItem {
            mark: ItemMark::Submenu,
            ..
        } | Kind::Choice { .. }
            | Kind::ColorWell { .. }
    )
}
