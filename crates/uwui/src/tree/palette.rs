//! The palette of commands and the sheet of shortcuts (`docs/adr/0151-rich-widgets.md`): layers that
//! the interface opens for the program, the palette finding the actions that the program declares by
//! what is typed, ranked by a match of the engine's own, the sheet listing the shortcuts of the
//! tables by scope.

use std::collections::HashMap;
use std::sync::Arc;

use crate::input::{Key, KeyEvent, NamedKey};

use super::{ElementId, ItemMark, Kind, Layer, Place, Role, Ui};
use crate::action::{ActionKind, Origin};
use crate::declaration::Call;
use crate::host::TargetId;
use crate::style::{Dimension, FlexDirection, StyleBuilder};

/// How wide the palette and the sheet are, in logical pixels, and how far below the window's top
/// they open.
const WIDTH: f32 = 520.0;
const TOP: f32 = 64.0;

/// A command of the palette: what the user reads and finds it by, and the action that it runs.
type Command = (String, Call);

/// The palette of commands, open.
pub(super) struct Palette {
    /// Its layer, its field of search and the box of the commands found.
    pub(super) root: ElementId,
    field: ElementId,
    list: ElementId,
    /// The commands that it finds.
    commands: Vec<Command>,
    /// The commands found, by their places among those, the best first.
    found: Vec<usize>,
    /// The place among those found of the one that Enter gives.
    chosen: usize,
    /// Whether an agent opened it, or wrote in its field: the person's Enter then runs nothing that
    /// asks the person, since it may be meant for what stood there before.
    by_an_agent: bool,
    /// The revision of the rows of the commands found.
    revision: u64,
    /// What the field held as the commands were last found.
    query: String,
}

impl Ui {
    /// Opens the palette of commands on every action that the program declares
    /// ([`Ui::set_actions`]) and that takes no parameter, by their labels, in their order, as
    /// [`Ui::open_palette_of`] opens it.
    pub fn open_palette(&mut self, hint: &str) {
        let actions = Arc::clone(&self.interaction.actions_declared);
        let commands = actions
            .iter()
            .filter_map(|action| {
                let call = actions.bare_call(action.name()).ok()?;
                Some((action.label().to_owned(), call))
            })
            .collect();
        self.open_palette_of(hint, commands);
    }

    /// Opens the palette of commands, which finds the actions to run of `commands`, each under the
    /// name before it, by what the user types
    /// in its field, of which `hint` is the placeholder, the commands given again if it is open: a
    /// layer below the window's top, its field holding the focus, then the commands found, each
    /// with the chord that the tables of shortcuts give it ([`Ui::command_chord`]), found again as
    /// what the field holds changes, which tells the program nothing. The arrows up and down choose
    /// among them, Enter or a press runs the chosen one, which the program reads as
    /// [`ActionKind::Run`], as a shortcut's, and closes the palette; Escape and a press outside
    /// close it. A command is found where the letters typed come in its name in their order,
    /// whatever their case, the names where they start words and follow each other first; with
    /// nothing typed, every command, in their order. They scroll within most of the window's
    /// height, the chosen one kept in sight. Once an agent opened it or wrote in its field, Enter
    /// runs no action that asks the person ([`Asks::Person`](crate::declaration::Asks)). Opened for
    /// an agent ([`Ui::as_origin`]), it replaces no palette that the person opened, nor opens while
    /// they type in a field ([`Ui::typing_in`]): their Enter would run what they did not choose.
    pub fn open_palette_of(&mut self, hint: &str, commands: Vec<(String, Call)>) {
        let t = self.interaction.active();
        let the_persons = self.palette.as_ref().is_some_and(|open| !open.by_an_agent);
        if self.interaction.origin.is_agent() && (the_persons || self.typing_in(t)) {
            return;
        }
        self.close_palette();
        let Some(root) = self.own_layer(t, "palette") else {
            return;
        };
        let (mut field, mut list) = (None, None);
        let hint = hint.to_owned();
        // The content area at the size that the frame that lays the palette out reads.
        let content = self.content_rect_at(t, self.coming_size(t));
        let surface = [content.width, content.height];
        self.build(root, 0, |children| {
            let palette = super::Element::container()
                .style(|s| column(s).width(Dimension::Pixels(WIDTH)))
                .class("palette");
            children.add("palette", palette, |palette| {
                let search = super::Element::search_field("")
                    .placeholder(hint)
                    .named("command");
                field = Some(palette.add("search", search, |_| {}));
                let tallest = (surface[1] - 3.0 * TOP).max(120.0);
                let commands = super::Element::scroll()
                    .style(|s| column(s).max_height(Dimension::Pixels(tallest)))
                    .role(Role::ListBox);
                list = Some(palette.add("commands", commands, |_| {}));
            });
        });
        let (Some(field), Some(list)) = (field, list) else {
            return;
        };
        self.palette = Some(Palette {
            root,
            field,
            list,
            found: (0..commands.len()).collect(),
            commands,
            chosen: 0,
            by_an_agent: self.interaction.origin.is_agent(),
            revision: 0,
            query: String::new(),
        });
        self.show_found();
        self.interaction.of_mut(t).by_pointer = false;
        self.focus_on(t, Some(field));
    }

    /// Closes the palette of commands, if it is open, telling the program nothing.
    pub fn close_palette(&mut self) {
        let Some(field) = self.palette.as_ref().map(|palette| palette.field) else {
            return;
        };
        // Its field, losing the focus as the layer goes, commits nothing that the program reads.
        self.drop_palette_actions();
        if let Some(palette) = self.palette.take() {
            self.close_layer(palette.root, false);
        }
        self.interaction.actions.retain(|action| {
            action.element != Some(field)
                || !matches!(
                    action.kind,
                    ActionKind::Changed(_) | ActionKind::Committed(_)
                )
        });
    }

    /// Whether the palette of commands is open.
    pub fn palette_open(&self) -> bool {
        self.palette.is_some()
    }

    /// Opens the sheet of shortcuts, titled `title`: a layer below the window's top that lists the
    /// shortcuts of the tables by scope ([`Ui::shortcuts`]), each chord and the label of the action
    /// that it runs, or of the gesture that a button of the mouse makes ([`Ui::set_gestures`]), in a
    /// box that scrolls within the window's height. Escape and a press outside close it.
    pub fn open_shortcut_sheet(&mut self, title: &str) {
        self.close_shortcut_sheet();
        let t = self.interaction.active();
        let Some(root) = self.own_layer(t, "shortcuts") else {
            return;
        };
        let scopes = self.shortcuts();
        let names: HashMap<&str, String> = scopes
            .iter()
            .flat_map(|(_, chords)| chords)
            .map(|(_, command)| {
                let label = self.command_label(command).unwrap_or(command);
                (command.as_str(), label.to_owned())
            })
            .collect();
        let title = title.to_owned();
        // The content area at the size that the frame that lays the palette out reads.
        let content = self.content_rect_at(t, self.coming_size(t));
        let surface = [content.width, content.height];
        self.build(root, 0, |children| {
            let sheet = super::Element::container()
                .style(|s| column(s).width(Dimension::Pixels(WIDTH)))
                .class("sheet")
                .role(Role::Dialog)
                .named(title.as_str());
            children.add("sheet", sheet, |sheet| {
                sheet.add(
                    "title",
                    super::Element::label(title.as_str()).class("sheet-title"),
                    |_| {},
                );
                // Its shortcuts scroll within most of the window's height.
                let tallest = (surface[1] - 2.0 * TOP).max(120.0);
                let rows_box = super::Element::scroll()
                    .style(|s| column(s).max_height(Dimension::Pixels(tallest)));
                sheet.add("shortcuts", rows_box, |rows| {
                    for (number, (scope, chords)) in scopes.iter().enumerate() {
                        // Keys by the scope's place and the chord as it shows, which an agent reaches
                        // a row by; a chord that shows as an earlier one, as Tab and `⇥` on macOS,
                        // takes its place too.
                        let heading = super::Element::label(scope.as_str()).class("sheet-scope");
                        rows.add(format!("scope {number}"), heading, |_| {});
                        let mut keys = std::collections::HashSet::new();
                        for (place, (chord, command)) in chords.iter().enumerate() {
                            let row = super::Element::container()
                                .style(|s| s.column_gap(12.0))
                                .class("sheet-row");
                            let mut key = format!("{number} {chord}");
                            if !keys.insert(key.clone()) {
                                key = format!("{number} {chord} {place}");
                            }
                            rows.add(key, row, |row| {
                                let keys = super::Element::label(chord.as_str())
                                    // At least as wide as most chords, wider for a chord in a larger text.
                                    .style(|s| s.min_width(Dimension::Pixels(140.0)).shrink(0.0))
                                    .class("fixed");
                                row.add("chord", keys, |_| {});
                                let text = super::Element::label(names[command.as_str()].as_str());
                                row.add("name", text, |_| {});
                            });
                        }
                    }
                });
            });
        });
        self.sheet = Some(root);
    }

    /// Closes the sheet of shortcuts, if it is open.
    pub fn close_shortcut_sheet(&mut self) {
        if let Some(root) = self.sheet.take() {
            self.close_layer(root, false);
        }
    }

    /// Adds a layer that the interface opens for itself, below the window's top, in its middle,
    /// that closes as the user leaves it and tells no one as it closes; none without a window's
    /// root to open it over.
    fn own_layer(&mut self, t: TargetId, key: &str) -> Option<ElementId> {
        let place = self.own_place(t)?;
        let layer = Layer {
            place,
            modal: false,
            dismiss: true,
        };
        Some(self.add_quiet_layer(key, layer, |s| s))
    }

    /// Where the palette and the sheet stand on `t`: their top start corner below the top of the
    /// window's content area, below its frame's bar, so that they lie in its middle; none without a window's root.
    fn own_place(&self, t: TargetId) -> Option<Place> {
        let over = self.window_root(t)?;
        // The content area at the size that the frame that lays the palette out reads.
        let content = self.content_rect_at(t, self.coming_size(t));
        // Its top start corner, its left or, from right to left, its right.
        let rtl = self.root_settings(over).map(|root| root.direction)
            == Some(super::LayoutDirection::RightToLeft);
        let x = if rtl {
            ((content.width + WIDTH) / 2.0).min(content.width - 8.0)
        } else {
            ((content.width - WIDTH) / 2.0).max(8.0)
        };
        Some(Place::At {
            over,
            point: [content.x + x, content.y + TOP],
        })
    }

    /// The first root of `t` that is no layer, nor its window's frame: the window's.
    pub(super) fn window_root(&self, t: TargetId) -> Option<ElementId> {
        self.roots.iter().copied().find(|&root| {
            !self.window_frames.holds(root)
                && self.node(root).is_some_and(|node| {
                    node.layer.is_none() && node.root.is_some_and(|r| r.target == t)
                })
        })
    }

    /// Forgets the layer `root` that the interface opened for itself and that closed.
    pub(super) fn forget_own_layer(&mut self, root: ElementId) {
        for (_, input) in self.interaction.each_mut() {
            if input.tooltip == Some(root) {
                input.tooltip = None;
            }
        }
        if self
            .palette
            .as_ref()
            .is_some_and(|palette| palette.root == root)
        {
            // What its field gave in the batch that closed it reaches the program no more.
            self.drop_palette_actions();
            self.palette = None;
        }
        if self.sheet == Some(root) {
            self.sheet = None;
        }
        self.forget_notices(root);
    }

    /// A key reached `t`, whose focus the palette's field holds: the arrows up and down choose
    /// among the commands found, around, and Enter gives the chosen one. Gives whether it took the
    /// key; another key edits the field, as any field's, and a key of another target is not the
    /// palette's.
    pub(super) fn palette_key(&mut self, t: TargetId, event: &KeyEvent) -> bool {
        let Some(field) = self.palette.as_ref().map(|palette| palette.field) else {
            return false;
        };
        // An input method that composes in the field takes every key, Enter and the arrows too.
        let composing = self
            .node(field)
            .and_then(|node| node.field.as_ref())
            .is_some_and(|field| field.compose.is_some());
        if self.interaction.of(t).focus != Some(field) || composing {
            return false;
        }
        // What was typed since the last frame finds its commands before Enter gives one.
        self.settle_palette(t);
        let Some(palette) = self.palette.as_ref() else {
            return false;
        };
        let count = palette.found.len();
        match event.logical {
            Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp) if count > 0 => {
                let down = event.logical == Key::Named(NamedKey::ArrowDown);
                if let Some(palette) = self.palette.as_mut() {
                    palette.chosen = if down {
                        (palette.chosen + 1) % count
                    } else {
                        (palette.chosen + count - 1) % count
                    };
                }
                self.mark_chosen_command();
                true
            }
            Key::Named(NamedKey::Enter) => {
                self.accept_chosen();
                true
            }
            _ => false,
        }
    }

    /// Enter gives the chosen command, but one that asks the person in a palette that an agent had a
    /// hand in: the person opens it again, or presses its row.
    fn accept_chosen(&mut self) {
        let Some(palette) = self.palette.as_ref() else {
            return;
        };
        let Some(&chosen) = palette.found.get(palette.chosen) else {
            return;
        };
        let (_, call) = &palette.commands[chosen];
        if palette.by_an_agent && !self.agents_run(call) {
            tracing::warn!(
                action = call.name(),
                "Enter left out: an agent had a hand in the palette, and the action asks the person"
            );
            return;
        }
        self.give_command(chosen);
    }

    /// Whether `id` is a row of the palette in which an agent had a hand.
    pub(super) fn palette_row_by_an_agent(&self, id: ElementId) -> bool {
        let palette = self.palette.as_ref().filter(|palette| palette.by_an_agent);
        palette.is_some_and(|palette| self.children(palette.list).contains(&id))
    }

    /// `origin` changed what `field` holds, the palette's or another.
    pub(super) fn palette_searched_by(&mut self, field: Option<ElementId>, origin: Origin) {
        if let Some(palette) = self.palette.as_mut()
            && field == Some(palette.field)
        {
            palette.by_an_agent |= origin.is_agent();
        }
    }

    /// Keeps the palette and the sheet of shortcuts in the middle of the window, which may have
    /// changed its size, and finds the commands again where the palette's field changed, however
    /// it changed: typed in, composed, pasted or given by an agent. Run before a frame of `t` lays
    /// out, for those on `t`.
    pub(crate) fn settle_palette(&mut self, t: TargetId) {
        // The palette and the sheet stay in the middle of a window that changes its size, each
        // on the target that it opened on.
        let roots = [
            self.palette.as_ref().map(|palette| palette.root),
            self.sheet,
        ]
        .map(|root| root.filter(|&root| self.root_target(root) == t));
        for root in roots.into_iter().flatten() {
            if let Some(place) = self.own_place(self.root_target(root))
                && self.layer_place(root) != Some(place)
            {
                self.set_layer_place(root, place);
            }
        }
        let Some(palette) = self
            .palette
            .as_ref()
            .filter(|palette| self.root_target(palette.root) == t)
        else {
            return;
        };
        let query = self.field_text(palette.field).unwrap_or_default();
        if query != palette.query {
            let query = query.to_owned();
            if let Some(palette) = self.palette.as_mut() {
                palette.query = query;
            }
            self.find_commands();
        }
    }

    /// Takes out of the queue the changes and the commits of the palette's field: its text is the
    /// palette's alone; a shortcut's command given while it holds the focus stays.
    pub(super) fn drop_palette_actions(&mut self) {
        if let Some(field) = self.palette.as_ref().map(|palette| palette.field) {
            self.interaction.actions.retain(|action| {
                action.element != Some(field)
                    || !matches!(
                        action.kind,
                        ActionKind::Changed(_) | ActionKind::Committed(_)
                    )
            });
        }
    }

    /// A press of the row of the palette `row`: its command is given; none for another element.
    pub(super) fn press_palette_row(&mut self, row: ElementId) -> bool {
        let Some(palette) = self.palette.as_ref() else {
            return false;
        };
        let Some(place) = self
            .children(palette.list)
            .iter()
            .position(|&each| each == row)
        else {
            return false;
        };
        if let Some(&chosen) = palette.found.get(place) {
            self.give_command(chosen);
        }
        true
    }

    /// The pointer came over the row of the palette `row`: it is the chosen one, the focus left in
    /// the field. Gives whether it is such a row.
    pub(super) fn hover_palette_row(&mut self, row: ElementId) -> bool {
        let Some(palette) = self.palette.as_ref() else {
            return false;
        };
        let Some(place) = self
            .children(palette.list)
            .iter()
            .position(|&each| each == row)
        else {
            return false;
        };
        if let Some(palette) = self.palette.as_mut() {
            palette.chosen = place;
        }
        self.mark_chosen_command();
        true
    }

    /// Has the program run the command at `place`, and closes the palette.
    fn give_command(&mut self, place: usize) {
        let Some((_, call)) = self
            .palette
            .as_ref()
            .and_then(|palette| palette.commands.get(place))
            .cloned()
        else {
            return;
        };
        self.close_palette();
        self.queue(None, ActionKind::Run(call));
    }

    /// Finds the commands again for what the palette's field holds, the best chosen.
    fn find_commands(&mut self) {
        let Some(palette) = self.palette.as_ref() else {
            return;
        };
        let query = palette.query.clone();
        let names: Vec<&str> = palette
            .commands
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        let found = rank(&query, &names);
        if let Some(palette) = self.palette.as_mut() {
            palette.found = found;
            palette.chosen = 0;
        }
        self.show_found();
    }

    /// Builds the rows of the commands found, each its name and its chord.
    fn show_found(&mut self) {
        let Some(palette) = self.palette.as_ref() else {
            return;
        };
        let list = palette.list;
        let rows: Vec<(String, String, Call)> = palette
            .found
            .iter()
            .map(|&place| {
                let (name, call) = &palette.commands[place];
                let chord = self.command_chord(call.name()).unwrap_or_default();
                (name.clone(), chord, call.clone())
            })
            .collect();
        let revision = palette.revision + 1;
        if let Some(palette) = self.palette.as_mut() {
            palette.revision = revision;
        }
        self.build(list, revision, |children| {
            for (place, (name, chord, call)) in rows.into_iter().enumerate() {
                let row = super::Element::menu_item(name, chord, ItemMark::None)
                    .role(Role::ListBoxOption)
                    .runs(call);
                children.add(place, row, |_| {});
            }
        });
        self.mark_chosen_command();
    }

    /// Shows which row of the palette is the chosen one, by the state `Selected`, and scrolls the
    /// rows so that it shows, as they were last laid out.
    fn mark_chosen_command(&mut self) {
        let Some(palette) = self.palette.as_ref() else {
            return;
        };
        let (list, chosen) = (palette.list, palette.chosen);
        let rows = self.children(list).to_vec();
        for (place, &row) in rows.iter().enumerate() {
            self.change_state(row, |state| state.selected = place == chosen);
        }
        let (Some(view), Some(first), Some(row), Some([across, down])) = (
            self.rect(list),
            rows.first().and_then(|&row| self.rect(row)),
            rows.get(chosen).and_then(|&row| self.rect(row)),
            self.scroll(list),
        ) else {
            return;
        };
        // The row's place among the rows, which scrolling does not move, so that several keys
        // before a layout scroll to the last one's row, not by each one's distance.
        let scale = self.scale_of(list);
        let top = (row.y - first.y) / scale;
        let bottom = top + row.height / scale;
        let height = view.height / scale;
        let down = if top < down {
            top
        } else if bottom > down + height {
            bottom - height
        } else {
            return;
        };
        self.scroll_to(list, [across, down]);
    }

    /// Whether `id` is a row of the palette.
    pub(super) fn palette_row(&self, id: ElementId) -> bool {
        self.palette.as_ref().is_some_and(|palette| {
            self.node(id)
                .is_some_and(|node| node.parent == Some(palette.list))
                && matches!(
                    self.node(id).map(|node| &node.element.kind),
                    Some(Kind::MenuItem { .. })
                )
        })
    }
}

/// The places of the names of `names` that `query` finds, the best first: those where the
/// characters of `query`, whatever their case and its spaces left out, come in their order, ranked
/// by a score that rewards a character at a word's start and one that follows the one before,
/// a name of the same score keeping its place. Every name, in its order, for an empty query.
pub(crate) fn rank(query: &str, names: &[&str]) -> Vec<usize> {
    let wanted: Vec<char> = query
        .chars()
        .filter(|character| !character.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    if wanted.is_empty() {
        return (0..names.len()).collect();
    }
    let mut scored: Vec<(usize, i64)> = names
        .iter()
        .enumerate()
        .filter_map(|(place, name)| score(&wanted, name).map(|score| (place, score)))
        .collect();
    // The best first, a name of the same score in its place.
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    scored.into_iter().map(|(place, _)| place).collect()
}

/// The score of `name` for the characters `wanted`, in lower case, or none where they do not come
/// in it in their order: each character found scores 1, 8 more at a word's start, 4 more right
/// after the one found before; a name loses a point for every 8 characters, so that of two names
/// that match alike the shorter is first. Each character is found at the next word's start that
/// holds it where the rest still comes after it, and else at its next place.
fn score(wanted: &[char], name: &str) -> Option<i64> {
    // The name in lower case, a character whose lower case is several giving them all, each
    // marked where a word starts: after what is no letter nor digit, or a capital after a small
    // letter.
    let original: Vec<char> = name.chars().collect();
    let mut characters = Vec::new();
    for (place, &character) in original.iter().enumerate() {
        let start = place == 0
            || !original[place - 1].is_alphanumeric()
            || (character.is_uppercase() && original[place - 1].is_lowercase());
        for (index, lower) in character.to_lowercase().enumerate() {
            characters.push((lower, start && index == 0));
        }
    }
    let comes = |from: usize, rest: &[char]| {
        let mut at = from;
        rest.iter().all(|&want| {
            match (at..characters.len()).find(|&place| characters[place].0 == want) {
                Some(found) => {
                    at = found + 1;
                    true
                }
                None => false,
            }
        })
    };
    let mut total = 0;
    let mut at = 0;
    let mut previous: Option<usize> = None;
    for (index, &want) in wanted.iter().enumerate() {
        let rest = &wanted[index + 1..];
        let at_start = (at..characters.len())
            .find(|&place| characters[place] == (want, true) && comes(place + 1, rest));
        let found = at_start
            .or_else(|| (at..characters.len()).find(|&place| characters[place].0 == want))?;
        total += 1;
        if characters[found].1 {
            total += 8;
        }
        if previous.is_some_and(|previous| previous + 1 == found) {
            total += 4;
        }
        previous = Some(found);
        at = found + 1;
    }
    Some(total - original.len() as i64 / 8)
}

/// A box that lays its children out in a column.
fn column(s: StyleBuilder) -> StyleBuilder {
    s.direction(FlexDirection::Column)
}

#[cfg(test)]
mod tests {
    use super::{rank, score};

    const NAMES: [&str; 6] = [
        "Save the level",
        "Open a level",
        "Show the statistics",
        "Snap to the grid",
        "Select all",
        "Quit",
    ];

    #[test]
    fn letters_in_order_find_names_the_starts_of_words_first() {
        assert_eq!(rank("", &NAMES), [0, 1, 2, 3, 4, 5]);
        // Both letters at the starts of words, `Select all`, before `Save`'s two that follow each
        // other; the names that hold them further off after.
        assert_eq!(rank("sa", &NAMES), [4, 0, 2, 3]);
        assert_eq!(rank("stat", &NAMES)[0], 2);
        // The starts of words: Snap To Grid.
        assert_eq!(rank("stg", &NAMES)[0], 3);
        assert_eq!(rank("QUIT", &NAMES), [5]);
        assert_eq!(rank("q t", &NAMES), [5]);
        assert!(rank("xyz", &NAMES).is_empty());
    }

    #[test]
    fn a_letter_is_taken_at_a_words_start_and_a_long_lower_case_is_found() {
        // `grid` found at the start of its word, each letter after the one before, not from the
        // `g` of `Toggle`: 9, then 5 three times, less a point for its 11 characters.
        assert_eq!(score(&['g', 'r', 'i', 'd'], "Toggle grid"), Some(23));
        // Each letter at a word's start, as an acronym, before them.
        let names = ["Toggle grid", "Gizmo rotation in degrees"];
        assert_eq!(rank("grid", &names), [1, 0]);
        // `İ` is `i̇` in lower case: its first character finds it.
        assert_eq!(rank("i", &["İstanbul", "Quit"])[0], 0);
    }
}
