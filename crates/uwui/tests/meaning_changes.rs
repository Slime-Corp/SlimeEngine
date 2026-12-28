//! What changed in what the tree means, without a GPU (`docs/adr/0146-screen-readers.md`): the
//! first changes whole, then only the elements that changed, which, applied one after the other,
//! give the whole tree at each step; a field's text by runs, as screen readers read it, in text
//! of both directions, of several lines, long or empty, with its selection; and widgets used.

use std::collections::{HashMap, HashSet};

use uwui::action::{Action, ActionKind, Origin};
use uwui::agents::{Answer, Condition, Presence, State, Waited, Waits, answer};
use uwui::host::{Person, TargetId, TargetSize};
use uwui::input::{ButtonState, MouseButton};
use uwui::style::{Dimension, Display, FlexDirection, StyleBuilder};
use uwui::text::Fonts;
use uwui::tree::{
    Element, ElementId, FieldText, MeaningChanges, MeaningNode, MeaningReader, Role, RootSettings,
    Ui,
};
use uwui_agent::interface::{Reply, Request};
use uwui_agent::page::Page;

/// The number of the agent's session that the tests answer, as its carrier would give it.
const AGENT: u64 = 7;

/// An interface and the reader of its main target's meaning, as a screen reader of its window.
struct Reading {
    ui: Ui,
    reader: MeaningReader,
}

impl Reading {
    /// The reader's changes, whole for `whole`.
    fn changes(&mut self, whole: bool) -> MeaningChanges {
        self.ui
            .take_meaning_changes(self.reader, whole)
            .expect("a reader of the interface")
    }
}

impl std::ops::Deref for Reading {
    type Target = Ui;

    fn deref(&self) -> &Ui {
        &self.ui
    }
}

impl std::ops::DerefMut for Reading {
    fn deref_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
}

/// An interface whose fonts are the tests' Noto Sans and Noto Sans Hebrew, read from its start, its
/// main target and [`OTHER`] each 400 by 300 logical pixels at scale 1.
fn ui() -> Reading {
    let mut fonts = Fonts::new();
    for file in ["NotoSans.ttf", "NotoSansHebrew.ttf"] {
        let path = format!("{}/tests/fonts/{file}", env!("CARGO_MANIFEST_DIR"));
        fonts
            .register(std::fs::read(path).expect("the test font"))
            .expect("a font");
    }
    let mut ui = Ui::new(fonts);
    for target in [TargetId::MAIN, OTHER] {
        give_size(&mut ui, target, [400, 300]);
    }
    let reader = ui.add_meaning_reader(TargetId::MAIN).expect("a reader");
    Reading { ui, reader }
}

/// Gives `ui`'s `target` `pixels` at scale 1.
fn give_size(ui: &mut Ui, target: TargetId, pixels: [u32; 2]) {
    ui.set_target_size(target, TargetSize::new(pixels, 1.0).expect("a size"));
}

/// Settings of a root on the main target.
fn settings(modal: bool) -> RootSettings {
    RootSettings {
        modal,
        ..RootSettings::on(TargetId::MAIN)
    }
}

/// Writes `width` by `height` logical pixels, which does not shrink, of the tests' fonts.
fn sized(s: StyleBuilder, width: f32, height: f32) -> StyleBuilder {
    s.width(Dimension::Pixels(width))
        .height(Dimension::Pixels(height))
        .shrink(0.0)
        .fonts(vec!["Noto Sans".to_owned(), "Noto Sans Hebrew".to_owned()])
}

/// What a screen reader's adapter holds of the tree, from the changes it was given.
#[derive(Debug, Default, PartialEq)]
struct Held {
    nodes: HashMap<u64, MeaningNode>,
    top: Vec<u64>,
}

impl Held {
    /// Applies `changes`: the elements given replace those of their numbers, and those that no
    /// element's children nor the top names any more leave, with what they held. It panics where
    /// AccessKit's adapters panic: a node that lists a child twice, a child that neither the tree
    /// nor the changes hold, a new node that no node of the changes lists, a node reached twice, a
    /// focus outside the tree.
    fn apply(&mut self, changes: MeaningChanges) {
        if changes.whole {
            self.nodes.clear();
            self.top.clear();
        }
        let given: HashSet<u64> = changes.nodes.iter().map(|node| node.number).collect();
        let mut listed = HashSet::new();
        let lists = changes
            .top
            .iter()
            .chain(changes.nodes.iter().map(|node| &node.children));
        for list in lists {
            let mut seen = HashSet::new();
            for &child in list {
                assert!(seen.insert(child), "a node lists {child} twice");
                listed.insert(child);
                assert!(
                    self.nodes.contains_key(&child) || given.contains(&child),
                    "the child {child} is neither in the tree nor given"
                );
            }
        }
        for &number in &given {
            assert!(
                self.nodes.contains_key(&number) || listed.contains(&number),
                "the node {number} is neither in the tree nor a child of a node given"
            );
        }
        for node in changes.nodes {
            self.nodes.insert(node.number, node);
        }
        if let Some(top) = changes.top {
            self.top = top;
        }
        let mut reached = HashSet::new();
        let mut stack = self.top.clone();
        while let Some(number) = stack.pop() {
            let node = self
                .nodes
                .get(&number)
                .unwrap_or_else(|| panic!("the element {number} was never given"));
            assert!(reached.insert(number), "{number} is held twice");
            stack.extend(&node.children);
        }
        self.nodes.retain(|number, _| reached.contains(number));
        if let Some(focus) = changes.focus {
            assert!(
                reached.contains(&focus),
                "the focus {focus} is not in the tree"
            );
        }
    }
}

/// The whole tree, as `ui` means it now.
fn whole(ui: &mut Reading) -> Held {
    let mut held = Held::default();
    held.apply(ui.changes(true));
    held
}

/// Takes the changes of `ui`, applies them to `held`, and checks that it holds the whole tree;
/// gives the numbers of the elements that changed, sorted, and whether the top changed.
fn step(ui: &mut Reading, held: &mut Held) -> (Vec<u64>, bool) {
    let changes = ui.changes(false);
    assert!(!changes.whole);
    let mut numbers: Vec<u64> = changes.nodes.iter().map(|node| node.number).collect();
    numbers.sort_unstable();
    let top = changes.top.is_some();
    held.apply(changes);
    assert_eq!(*held, whole(ui), "the changes applied give the whole tree");
    (numbers, top)
}

/// The number of `id`, as the whole tree gives it.
fn number(ui: &mut Reading, id: ElementId) -> u64 {
    ui.changes(true)
        .nodes
        .into_iter()
        .find(|node| node.meaning.id == id)
        .expect("an element that means something")
        .number
}

/// A page, a box that only lays others out, holding a named bar of two buttons, a text whose words
/// `revision` changes, a box that only lays out a named panel and, from revision 2, a second, a box
/// that scrolls two buttons, and a field.
fn build(ui: &mut Ui, root: ElementId, revision: u64) {
    ui.build(root, revision, |children| {
        let page =
            Element::container().style(|s| sized(s, 400.0, 300.0).direction(FlexDirection::Column));
        children.add("page", page, |children| {
            let bar = Element::container()
                .style(|s| sized(s, 400.0, 40.0))
                .named("tools");
            children.add("bar", bar, |children| {
                children.add(
                    "open",
                    Element::button("open").style(|s| sized(s, 100.0, 40.0)),
                    |_| {},
                );
                children.add(
                    "save",
                    Element::button("save").style(|s| sized(s, 100.0, 40.0)),
                    |_| {},
                );
            });
            let words = format!("revision {revision}");
            children.add(
                "status",
                Element::label(words).style(|s| sized(s, 400.0, 20.0)),
                |_| {},
            );
            children.add(
                "layout",
                Element::container().style(|s| sized(s, 400.0, 40.0)),
                |children| {
                    let panel = Element::container()
                        .style(|s| sized(s, 100.0, 40.0))
                        .named("panel");
                    children.add("panel", panel, |_| {});
                    if revision >= 2 {
                        let second = Element::container()
                            .style(|s| sized(s, 100.0, 40.0))
                            .named("second");
                        children.add("second", second, |_| {});
                    }
                },
            );
            let scroll =
                Element::scroll().style(|s| sized(s, 150.0, 40.0).direction(FlexDirection::Column));
            children.add("scroll", scroll, |children| {
                for name in ["first", "next"] {
                    children.add(
                        name,
                        Element::button(name).style(|s| sized(s, 150.0, 30.0)),
                        |_| {},
                    );
                }
            });
            children.add(
                "field",
                Element::text_field("").style(|s| sized(s, 200.0, 30.0)),
                |_| {},
            );
        });
    });
}

#[test]
fn the_changes_hold_what_changed_and_applied_give_the_whole_tree() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    build(&mut ui, root, 1);
    ui.frame(TargetId::MAIN);
    let mut held = Held::default();
    let first = ui.changes(false);
    assert!(first.whole, "the first changes are whole");
    assert!(first.top.is_some());
    held.apply(first);
    assert_eq!(held, whole(&mut ui));
    // The top: the elements that mean something below the boxes that only lay others out.
    let roles: Vec<Role> = held
        .top
        .iter()
        .map(|number| held.nodes[number].meaning.role)
        .collect();
    assert_eq!(
        roles,
        [
            Role::Group,
            Role::Label,
            Role::Group,
            Role::ScrollView,
            Role::TextInput
        ]
    );
    // Nothing changed: nothing given, after the first changes and after whole ones asked for.
    assert_eq!(step(&mut ui, &mut held), (Vec::new(), false));
    assert!(ui.changes(true).whole);
    assert_eq!(step(&mut ui, &mut held), (Vec::new(), false));

    // A text's words: that text alone.
    let status = ui.element_by_path("main/page/status").expect("the text");
    let status_number = number(&mut ui, status);
    build(&mut ui, root, 3);
    ui.frame(TargetId::MAIN);
    let (changed, top) = step(&mut ui, &mut held);
    // The second panel is new, below a box that means nothing: the top changed with it.
    assert!(top);
    let second = ui
        .element_by_path("main/page/layout/second")
        .expect("built");
    let second_number = number(&mut ui, second);
    assert_eq!(changed, sorted(vec![status_number, second_number]));

    // The pointer over a button: its state.
    let open = ui
        .element_by_path("main/page/bar/open")
        .expect("the button");
    let open_number = number(&mut ui, open);
    ui.pointer_moved(10.0, 10.0);
    ui.frame(TargetId::MAIN);
    assert_eq!(step(&mut ui, &mut held), (vec![open_number], false));

    // A scroll: what moved below the box that scrolls.
    let scroll = ui.element_by_path("main/page/scroll").expect("the box");
    let moved: Vec<u64> = ["first", "next"]
        .map(|name| {
            let id = ui
                .element_by_path(&format!("main/page/scroll/{name}"))
                .expect("a button");
            number(&mut ui, id)
        })
        .to_vec();
    ui.scroll_to(scroll, [0.0, 10.0]);
    ui.frame(TargetId::MAIN);
    assert_eq!(step(&mut ui, &mut held), (sorted(moved), false));

    // A field typed in: the field, its value and its runs.
    let field = ui.element_by_path("main/page/field").expect("the field");
    let field_number = number(&mut ui, field);
    ui.pointer_moved(10.0, 200.0);
    ui.set_focus(Some(field));
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    let typed = uwui::input::KeyEvent {
        physical: uwui::input::KeyCode::KeyA,
        logical: uwui::input::Key::Character("a".to_owned()),
        text: Some("a".to_owned()),
        state: ButtonState::Pressed,
        repeat: false,
    };
    assert!(ui.key(&typed));
    ui.frame(TargetId::MAIN);
    let (changed, _) = step(&mut ui, &mut held);
    assert!(changed.contains(&field_number), "{changed:?}");
    let node = &held.nodes[&field_number];
    assert_eq!(node.meaning.value.as_deref(), Some("a"));
    let text = node.text.as_ref().expect("a field's text");
    assert_eq!(text.runs[0].text, "a");
    assert_eq!((text.anchor, text.focus), ((0, 1), (0, 1)));
}

#[test]
fn a_modal_root_makes_the_changes_whole_as_it_opens_and_closes() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    build(&mut ui, root, 1);
    ui.frame(TargetId::MAIN);
    let mut held = Held::default();
    held.apply(ui.changes(false));
    let dialog = ui.add_root("main", settings(true), |s| s);
    ui.build(dialog, 0, |children| {
        let box_of = Element::container()
            .style(|s| sized(s, 200.0, 100.0))
            .role(Role::Dialog);
        children.add("dialog", box_of, |children| {
            children.add(
                "ok",
                Element::button("ok").style(|s| sized(s, 50.0, 30.0)),
                |_| {},
            );
        });
    });
    ui.frame(TargetId::MAIN);
    let changes = ui.changes(false);
    assert!(changes.whole, "what every element takes changed");
    held.apply(changes);
    assert_eq!(held, whole(&mut ui));
    // The buttons below take nothing; the dialog is at the top, last.
    let open = ui
        .element_by_path("main/page/bar/open")
        .expect("the button");
    let open_number = number(&mut ui, open);
    assert!(held.nodes[&open_number].meaning.actions.is_empty());
    let last = *held.top.last().expect("a top");
    assert_eq!(held.nodes[&last].meaning.role, Role::Dialog);
    ui.remove(dialog);
    ui.frame(TargetId::MAIN);
    let changes = ui.changes(false);
    assert!(changes.whole);
    held.apply(changes);
    assert_eq!(held, whole(&mut ui));
    assert!(!held.nodes[&open_number].meaning.actions.is_empty());
}

#[test]
fn a_box_hidden_leaves_the_tree_and_shown_again_comes_back_whole() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    let build = |ui: &mut Ui, revision: u64, display: Display| {
        ui.build(root, revision, |children| {
            let boxed = Element::container().style(|s| sized(s, 300.0, 100.0).display(display));
            children.add("box", boxed, |children| {
                let group = Element::container()
                    .style(|s| sized(s, 200.0, 50.0))
                    .named("group");
                children.add("group", group, |children| {
                    children.add(
                        "yes",
                        Element::button("yes").style(|s| sized(s, 50.0, 30.0)),
                        |_| {},
                    );
                });
            });
        });
    };
    build(&mut ui, 0, Display::Flex);
    ui.frame(TargetId::MAIN);
    let mut held = Held::default();
    held.apply(ui.changes(false));
    assert_eq!(held.nodes.len(), 2);
    build(&mut ui, 1, Display::None);
    ui.frame(TargetId::MAIN);
    let (_, top) = step(&mut ui, &mut held);
    assert!(top);
    assert!(held.nodes.is_empty(), "hidden, with what it holds");
    build(&mut ui, 2, Display::Flex);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    assert_eq!(held.nodes.len(), 2, "shown again, with what it holds");
}

#[test]
fn numbers_name_one_element_or_run_each_and_find_it_again() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    build(&mut ui, root, 1);
    ui.frame(TargetId::MAIN);
    let changes = ui.changes(true);
    let mut numbers = HashSet::new();
    for node in &changes.nodes {
        assert!(node.number > 0);
        assert!(numbers.insert(node.number));
        assert_eq!(
            ui.element_by_number(node.number),
            Some((node.meaning.id, None))
        );
        for (place, run) in node
            .text
            .iter()
            .flat_map(|text| text.runs.iter().enumerate())
        {
            assert!(numbers.insert(run.number), "a run's number is its own");
            assert_eq!(
                ui.element_by_number(run.number),
                Some((node.meaning.id, Some(place)))
            );
        }
    }
    // An element removed and another made in its place: a new number.
    let status = ui.element_by_path("main/page/status").expect("the text");
    let before = number(&mut ui, status);
    ui.remove(status);
    ui.build(root, 9, |children| {
        children.add(
            "again",
            Element::label("again").style(|s| sized(s, 100.0, 20.0)),
            |_| {},
        );
    });
    ui.frame(TargetId::MAIN);
    let again = ui.element_by_path("main/again").expect("built");
    assert_ne!(number(&mut ui, again), before);
    assert_eq!(ui.element_by_number(before), None);
}

#[test]
fn changes_that_no_one_takes_are_kept_within_bounds_and_then_whole() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    build(&mut ui, root, 1);
    ui.frame(TargetId::MAIN);
    ui.changes(false);
    // The pointer over a button and away again, many times, its state changing each time.
    for _ in 0..2_000 {
        ui.pointer_moved(10.0, 10.0);
        ui.pointer_moved(390.0, 290.0);
    }
    ui.frame(TargetId::MAIN);
    let changes = ui.changes(false);
    assert!(
        !changes.whole,
        "the same element marked again is marked once"
    );
    // Many elements made and removed, never taken: the next changes are whole.
    for revision in 0..1_500 {
        ui.build(root, 100 + revision, |children| {
            children.add(
                revision,
                Element::label("row").style(|s| sized(s, 10.0, 10.0)),
                |_| {},
            );
        });
    }
    assert!(ui.changes(false).whole);
}

/// The text of a field holding `text`, in a box of `width` logical pixels, of several lines for
/// `multiline`, its selection from `anchor` to `focus`.
fn runs(text: &str, width: f32, multiline: bool, selection: Option<(usize, usize)>) -> FieldText {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    let mut field = None;
    let element = if multiline {
        Element::text_area(text).style(|s| sized(s, width, 200.0))
    } else {
        Element::text_field(text).style(|s| sized(s, width, 30.0))
    };
    ui.build(root, 0, |children| {
        field = Some(children.add("field", element, |_| {}));
    });
    ui.frame(TargetId::MAIN);
    let field = field.expect("built");
    if let Some((anchor, focus)) = selection {
        ui.set_focus(Some(field));
        assert!(ui.select_text(field, anchor, focus));
    }
    ui.frame(TargetId::MAIN);
    ui.field_runs(field).expect("a field")
}

/// The texts of `runs`, end to end.
fn joined(text: &FieldText) -> String {
    text.runs.iter().map(|run| run.text.as_str()).collect()
}

#[test]
fn a_field_s_runs_hold_its_text_by_characters_and_words() {
    let text = runs("hello world", 300.0, false, Some((1, 3)));
    assert_eq!(text.runs.len(), 1);
    let run = &text.runs[0];
    assert_eq!(run.text, "hello world");
    assert!(!run.right_to_left);
    assert_eq!(run.characters.len(), 11);
    assert_eq!(
        run.characters
            .iter()
            .map(|character| character.length)
            .sum::<usize>(),
        11
    );
    // From the run's left, each after the one before.
    assert_eq!(run.characters[0].position, 0.0);
    for pair in run.characters.windows(2) {
        assert!(
            (pair[1].position - (pair[0].position + pair[0].width)).abs() < 0.01,
            "{pair:?}"
        );
    }
    // A word holds the space after it.
    assert_eq!(run.word_starts, [0, 6]);
    assert_eq!((text.anchor, text.focus), ((0, 1), (0, 3)));
    // A letter and its mark are one character, as the selection moves.
    let text = runs("e\u{301}t\u{e9}", 300.0, false, None);
    assert_eq!(
        text.runs[0]
            .characters
            .iter()
            .map(|character| character.length)
            .collect::<Vec<_>>(),
        [3, 1, 2]
    );
}

#[test]
fn a_field_s_runs_follow_the_directions_of_its_text() {
    let hebrew = "שלום עולם";
    let text = runs(hebrew, 300.0, false, None);
    assert_eq!(joined(&text), hebrew);
    assert!(text.runs.iter().all(|run| run.right_to_left));
    // From the run's right, its first character's at 0.
    assert_eq!(text.runs[0].characters[0].position, 0.0);
    // Both directions in one line: runs of each, in the order of the text.
    let mixed = "abc שלום def";
    let text = runs(mixed, 300.0, false, None);
    assert_eq!(joined(&text), mixed);
    assert!(text.runs.iter().any(|run| run.right_to_left));
    assert!(text.runs.iter().any(|run| !run.right_to_left));
    let mut at = 0;
    for run in &text.runs {
        assert_eq!(run.start, at, "the runs follow the text");
        at += run.text.len();
    }
}

#[test]
fn a_field_s_runs_break_with_its_lines_long_runs_and_empty_lines() {
    // A line break ends its line's run; the empty line after the last is an empty run, where the
    // caret at the text's end lies.
    let text = runs("one\ntwo\n", 300.0, true, Some((8, 8)));
    let texts: Vec<&str> = text.runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(texts, ["one\n", "two\n", ""]);
    assert_eq!(text.focus, (2, 0));
    assert!(text.runs[1].bounds.y > text.runs[0].bounds.y);
    // The caret before a line break lies on it.
    let text = runs("one\ntwo", 300.0, true, Some((3, 3)));
    assert_eq!(text.focus, (0, 3));
    // A long line, cut every 255 characters.
    let long = "word ".repeat(120);
    let text = runs(&long, 300.0, false, None);
    let lengths: Vec<usize> = text.runs.iter().map(|run| run.characters.len()).collect();
    assert_eq!(lengths, [255, 255, 90]);
    assert_eq!(joined(&text), long);
    // A letter under 200 marks, one cluster of 401 bytes: characters of at most 255 bytes.
    let heaped = format!("a{}", "\u{301}".repeat(200));
    let text = runs(&heaped, 300.0, false, None);
    let lengths: Vec<usize> = text.runs[0]
        .characters
        .iter()
        .map(|character| character.length)
        .collect();
    assert_eq!(lengths, [255, 146]);
    assert_eq!(text.runs[0].characters[1].width, 0.0);
    // An empty field: one empty run, the caret at its start.
    let text = runs("", 300.0, false, None);
    assert_eq!(text.runs.len(), 1);
    assert!(text.runs[0].text.is_empty());
    assert_eq!((text.anchor, text.focus), ((0, 0), (0, 0)));
}

/// `numbers`, sorted.
fn sorted(mut numbers: Vec<u64>) -> Vec<u64> {
    numbers.sort_unstable();
    numbers
}

#[test]
fn a_press_on_a_button_changes_its_state_alone() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    build(&mut ui, root, 1);
    ui.frame(TargetId::MAIN);
    let mut held = Held::default();
    held.apply(ui.changes(false));
    let open = ui
        .element_by_path("main/page/bar/open")
        .expect("the button");
    let open_number = number(&mut ui, open);
    ui.pointer_moved(10.0, 10.0);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.frame(TargetId::MAIN);
    // Pressed, and given the focus, which every change gives.
    assert_eq!(step(&mut ui, &mut held), (vec![open_number], false));
    assert_eq!(ui.changes(false).focus, Some(open_number));
}

#[test]
fn a_box_named_comes_between_its_children_and_the_element_above_them() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    let build = |ui: &mut Ui, revision: u64, name: Option<&str>| {
        ui.build(root, revision, |children| {
            let mut group = Element::container().style(|s| sized(s, 200.0, 50.0));
            group.name = name.map(str::to_owned);
            children.add("group", group, |children| {
                children.add(
                    "yes",
                    Element::button("yes").style(|s| sized(s, 50.0, 30.0)),
                    |_| {},
                );
                children.add(
                    "no",
                    Element::button("no").style(|s| sized(s, 50.0, 30.0)),
                    |_| {},
                );
            });
        });
    };
    build(&mut ui, 0, None);
    ui.frame(TargetId::MAIN);
    let mut held = Held::default();
    held.apply(ui.changes(false));
    assert_eq!(held.top.len(), 2, "the buttons, below a box of no meaning");
    // Named, the box is a group that holds them.
    build(&mut ui, 1, Some("answers"));
    ui.frame(TargetId::MAIN);
    let (changed, top) = step(&mut ui, &mut held);
    assert!(top);
    assert_eq!(changed.len(), 1, "the group alone");
    assert_eq!(held.top.len(), 1);
    assert_eq!(held.nodes[&held.top[0]].children.len(), 2);
    // Its name changed: the group alone, the top as it was.
    build(&mut ui, 2, Some("choices"));
    ui.frame(TargetId::MAIN);
    assert!(!step(&mut ui, &mut held).1);
    // Its name taken away: the buttons at the top again.
    build(&mut ui, 3, None);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    assert_eq!(held.top.len(), 2);
}

#[test]
fn rows_built_by_a_scroll_another_kind_under_a_key_and_a_disabled_button_keep_the_tree_whole() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    let build = |ui: &mut Ui, revision: u64, kind_of_second: bool| {
        ui.build(root, revision, |children| {
            children.add(
                "list",
                Element::list(1_000, 20.0).style(|s| sized(s, 200.0, 60.0)),
                |rows| {
                    for row in rows.rows() {
                        rows.add(
                            row,
                            Element::label(format!("row {row}")).style(|s| sized(s, 200.0, 20.0)),
                            |_| {},
                        );
                    }
                },
            );
            let second = if kind_of_second {
                Element::button("second").style(|s| sized(s, 80.0, 30.0))
            } else {
                Element::label("second").style(|s| sized(s, 80.0, 30.0))
            };
            children.add("second", second, |_| {});
        });
    };
    build(&mut ui, 0, true);
    ui.frame(TargetId::MAIN);
    build(&mut ui, 0, true);
    ui.frame(TargetId::MAIN);
    let mut held = Held::default();
    held.apply(ui.changes(false));
    // Other rows shown by a scroll: the list's builder runs again, rows come and go.
    let list = ui.element_by_path("main/list").expect("the list");
    ui.scroll_to(list, [0.0, 400.0]);
    build(&mut ui, 0, true);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    let list_number = number(&mut ui, list);
    let rows: Vec<String> = held.nodes[&list_number]
        .children
        .iter()
        .map(|row| held.nodes[row].meaning.name.clone())
        .collect();
    assert_eq!(rows.first().map(String::as_str), Some("row 20"));
    // Another kind under the same key: another element, of another number.
    let button = ui.element_by_path("main/second").expect("the button");
    let before = number(&mut ui, button);
    build(&mut ui, 1, false);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    assert!(!held.nodes.contains_key(&before));
    let label = ui.element_by_path("main/second").expect("the text");
    assert_eq!(
        held.nodes[&number(&mut ui, label)].meaning.role,
        Role::Label
    );
    // A button disabled takes nothing.
    build(&mut ui, 2, true);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    let button = ui.element_by_path("main/second").expect("the button");
    let mut state = ui.state(button).expect("a button");
    state.disabled = true;
    ui.set_state(button, state);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    assert!(
        held.nodes[&number(&mut ui, button)]
            .meaning
            .actions
            .is_empty()
    );
}

#[test]
fn a_target_narrowed_or_a_root_removed_below_others_changes_what_it_shows_but_not_their_paths() {
    let mut ui = ui();
    let first = ui.add_root("first", settings(false), |s| s);
    let second = ui.add_root("second", settings(false), |s| s);
    for root in [first, second] {
        ui.build(root, 0, |children| {
            children.add(
                "wide",
                Element::button("wide").style(|s| sized(s, 350.0, 30.0)),
                |_| {},
            );
        });
    }
    ui.frame(TargetId::MAIN);
    let mut held = Held::default();
    held.apply(ui.changes(false));
    // The target narrowed: what shows of the first root's button.
    give_size(&mut ui, TargetId::MAIN, [200, 300]);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    let wide = ui.element_by_path("first/wide").expect("the button");
    let bounds = held.nodes[&number(&mut ui, wide)].meaning.bounds;
    assert_eq!(bounds.map(|bounds| bounds.width), Some(200.0));
    // The first root removed: the second's elements keep their paths, named by its key.
    ui.remove(first);
    ui.frame(TargetId::MAIN);
    step(&mut ui, &mut held);
    let paths: Vec<&str> = held
        .nodes
        .values()
        .map(|node| node.meaning.path.as_str())
        .collect();
    assert_eq!(paths, ["second/wide"]);
}

#[test]
fn a_root_is_named_by_its_key_and_a_key_already_held_by_a_variant_of_it() {
    let mut ui = ui();
    let roots = [
        ui.add_root("main", settings(false), |s| s),
        ui.add_root("main", settings(false), |s| s),
        ui.add_root(3_u64, settings(false), |s| s),
        ui.add_root(3_u64, settings(false), |s| s),
    ];
    for root in roots {
        ui.build(root, 0, |children| {
            children.add(
                "wide",
                Element::button("wide").style(|s| sized(s, 350.0, 30.0)),
                |_| {},
            );
        });
    }
    ui.frame(TargetId::MAIN);
    let paths: Vec<String> = roots
        .iter()
        .map(|&root| {
            let wide = ui.children(root)[0];
            ui.path_text(wide).expect("a path")
        })
        .collect();
    assert_eq!(paths, ["main/wide", "main-2/wide", "#3/wide", "#4/wide"]);
    for (path, root) in paths.iter().zip(roots) {
        assert_eq!(ui.element_by_path(path), Some(ui.children(root)[0]));
    }
    // A key let go is free again.
    ui.remove(roots[0]);
    let again = ui.add_root("main", settings(false), |s| s);
    ui.build(again, 0, |children| {
        children.add(
            "wide",
            Element::button("wide").style(|s| sized(s, 350.0, 30.0)),
            |_| {},
        );
    });
    ui.frame(TargetId::MAIN);
    assert_eq!(
        ui.path_text(ui.children(again)[0]).as_deref(),
        Some("main/wide")
    );
}

#[test]
fn widgets_used_change_what_they_mean_and_keep_the_tree_whole() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    let build = |ui: &mut Ui| {
        ui.build(root, 0, |children| {
            let page = Element::container()
                .style(|s| sized(s, 400.0, 300.0).direction(FlexDirection::Column));
            children.add("page", page, |children| {
                let check = Element::check_box("shadows", false).style(|s| sized(s, 200.0, 24.0));
                children.add("check", check, |_| {});
                let slider = Element::slider(0.5, 0.0, 1.0, 0.1).style(|s| sized(s, 200.0, 24.0));
                children.add("slider", slider, |_| {});
                let section = Element::section("physics", false).style(|s| sized(s, 200.0, 60.0));
                children.add("section", section, |children| {
                    children.add(
                        "mass",
                        Element::label("mass").style(|s| sized(s, 100.0, 20.0)),
                        |_| {},
                    );
                });
                let bar = children.add(
                    "tabs",
                    Element::tab_bar(0).style(|s| sized(s, 200.0, 24.0)),
                    |tabs| {
                        for title in ["scene", "light"] {
                            tabs.add(
                                title,
                                Element::tab(title).style(|s| sized(s, 80.0, 24.0)),
                                |_| {},
                            );
                        }
                    },
                );
                let shown = ["scene", "light"][children.chosen(bar)];
                let panel = Element::container()
                    .style(|s| sized(s, 200.0, 40.0))
                    .role(Role::TabPanel)
                    .named(shown);
                children.add(shown, panel, |_| {});
            });
        });
        ui.frame(TargetId::MAIN);
    };
    build(&mut ui);
    let mut held = whole(&mut ui);
    let path = |ui: &Ui, path: &str| ui.element_by_path(path).expect("built");
    let (check, slider) = (path(&ui, "main/page/check"), path(&ui, "main/page/slider"));
    let (section, light) = (
        path(&ui, "main/page/section"),
        path(&ui, "main/page/tabs/light"),
    );
    let numbers = [check, slider, section].map(|id| number(&mut ui, id));

    // Each widget used gives its element changed: checked, moved, opened.
    for (id, element_number) in [check, slider, section].into_iter().zip(numbers) {
        if id == slider {
            assert!(ui.set_value(slider, "0.8"));
        } else {
            ui.act(Action {
                element: Some(id),
                kind: ActionKind::Press,
                origin: Origin::Person,
            });
        }
        ui.frame(TargetId::MAIN);
        let (changed, _) = step(&mut ui, &mut held);
        assert!(changed.contains(&element_number), "{changed:?}");
    }
    let given = |held: &Held, number: u64| held.nodes[&number].meaning.clone();
    assert!(given(&held, numbers[0]).state.checked);
    assert_eq!(given(&held, numbers[1]).value.as_deref(), Some("0.8"));
    // Opened, the section gives what it holds, which meant nothing folded.
    let section_node = &held.nodes[&numbers[2]];
    assert!(section_node.meaning.state.expanded);
    assert_eq!(section_node.children.len(), 1);

    // A tab chosen runs the builder again: the tabs' states and the new panel change.
    ui.act(Action {
        element: Some(light),
        kind: ActionKind::Press,
        origin: Origin::Person,
    });
    build(&mut ui);
    step(&mut ui, &mut held);
    let panels: Vec<String> = held
        .nodes
        .values()
        .filter(|node| node.meaning.role == Role::TabPanel)
        .map(|node| node.meaning.name.clone())
        .collect();
    assert_eq!(panels, ["light"]);
    let light_number = number(&mut ui, light);
    assert!(held.nodes[&light_number].meaning.state.selected);
}

/// The whole of `target`'s tree, through a reader of its own, let go then.
fn whole_of(ui: &mut Ui, target: TargetId) -> Held {
    let reader = ui.add_meaning_reader(target).expect("a reader");
    let mut held = Held::default();
    held.apply(ui.take_meaning_changes(reader, true).expect("its changes"));
    ui.remove_meaning_reader(reader);
    held
}

/// Applies `reader`'s changes to `held`, and checks that it then holds `target`'s whole tree;
/// gives the changes' numbers, sorted, and whether they were whole.
fn follow(
    ui: &mut Ui,
    reader: MeaningReader,
    target: TargetId,
    held: &mut Held,
) -> (Vec<u64>, bool) {
    let changes = ui.take_meaning_changes(reader, false).expect("its changes");
    let whole = changes.whole;
    let mut numbers: Vec<u64> = changes.nodes.iter().map(|node| node.number).collect();
    numbers.sort_unstable();
    held.apply(changes);
    assert_eq!(
        *held,
        whole_of(ui, target),
        "the changes applied give the target's tree"
    );
    (numbers, whole)
}

/// Settings of a root on `target`.
fn on(target: TargetId, modal: bool) -> RootSettings {
    RootSettings {
        target,
        ..settings(modal)
    }
}

/// The target of another window.
const OTHER: TargetId = TargetId(1);

#[test]
fn two_readers_of_one_target_follow_their_changes_apart() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    build(&mut ui, root, 1);
    ui.frame(TargetId::MAIN);
    let first = ui.reader;
    let second = ui.add_meaning_reader(TargetId::MAIN).expect("a reader");
    let (mut held_first, mut held_second) = (Held::default(), Held::default());
    assert!(
        follow(&mut ui, first, TargetId::MAIN, &mut held_first).1,
        "whole at first"
    );
    assert!(follow(&mut ui, second, TargetId::MAIN, &mut held_second).1);
    build(&mut ui, root, 2);
    ui.frame(TargetId::MAIN);
    let (taken, whole) = follow(&mut ui, first, TargetId::MAIN, &mut held_first);
    assert!(!whole && !taken.is_empty());
    assert!(
        follow(&mut ui, first, TargetId::MAIN, &mut held_first)
            .0
            .is_empty()
    );
    // The first reader's changes, taken, are still the second's.
    assert_eq!(
        follow(&mut ui, second, TargetId::MAIN, &mut held_second),
        (taken, false)
    );
    // A reader let go reads nothing, and its slot serves another reader, whose first changes
    // are whole.
    ui.remove_meaning_reader(second);
    assert_eq!(ui.take_meaning_changes(second, false), None);
    let third = ui.add_meaning_reader(TargetId::MAIN).expect("a reader");
    assert_ne!(third, second);
    assert!(
        ui.take_meaning_changes(third, false)
            .expect("its changes")
            .whole
    );
    // Another interface's reader reads nothing of this one.
    let mut other = Ui::new(Fonts::new());
    let stranger = other.add_meaning_reader(TargetId::MAIN).expect("a reader");
    assert_eq!(ui.take_meaning_changes(stranger, false), None);
    ui.remove_meaning_reader(stranger);
    assert!(other.take_meaning_changes(stranger, false).is_some());
}

#[test]
fn an_interface_holds_as_many_readers_as_an_element_has_bits() {
    let mut ui = Ui::new(Fonts::new());
    let readers: Vec<MeaningReader> = (0..uwui::tree::MEANING_READERS)
        .map(|_| ui.add_meaning_reader(TargetId::MAIN).expect("a reader"))
        .collect();
    assert_eq!(ui.add_meaning_reader(TargetId::MAIN), None);
    ui.remove_meaning_reader(readers[7]);
    assert!(ui.add_meaning_reader(OTHER).is_some());
}

#[test]
fn each_target_s_reader_holds_its_target_s_tree_alone() {
    let mut ui = ui();
    let main = ui.add_root("main", settings(false), |s| s);
    build(&mut ui, main, 1);
    let other = ui.add_root("other", on(OTHER, false), |s| s);
    build(&mut ui, other, 1);
    ui.frame(TargetId::MAIN);
    ui.frame(OTHER);
    let main_reader = ui.reader;
    let other_reader = ui.add_meaning_reader(OTHER).expect("a reader");
    let (mut held_main, mut held_other) = (Held::default(), Held::default());
    follow(&mut ui, main_reader, TargetId::MAIN, &mut held_main);
    follow(&mut ui, other_reader, OTHER, &mut held_other);
    let top = held_main.top.len();
    assert!(top > 0 && held_other.top.len() == top);
    assert!(
        held_main
            .nodes
            .keys()
            .all(|number| !held_other.nodes.contains_key(number)),
        "no element is in both trees"
    );
    // The other target's new elements, built before its frame, wait for its own reader.
    build(&mut ui, other, 2);
    ui.frame(TargetId::MAIN);
    assert_eq!(
        follow(&mut ui, main_reader, TargetId::MAIN, &mut held_main),
        (vec![], false)
    );
    ui.frame(OTHER);
    assert!(
        !follow(&mut ui, other_reader, OTHER, &mut held_other)
            .0
            .is_empty()
    );
    // A modal root makes its own target's changes whole, and the other's not.
    let dialog = ui.add_root("dialog", on(OTHER, true), |s| s);
    ui.frame(OTHER);
    ui.frame(TargetId::MAIN);
    assert!(follow(&mut ui, other_reader, OTHER, &mut held_other).1);
    assert!(!follow(&mut ui, main_reader, TargetId::MAIN, &mut held_main).1);
    ui.remove(dialog);
    ui.frame(OTHER);
    assert!(follow(&mut ui, other_reader, OTHER, &mut held_other).1);
    // A root moved to the main target leaves the other's tree and joins the main one's.
    let moved = held_other.top.len();
    // Its changes, marked for the other target's reader before it moved, are not that reader's.
    build(&mut ui, other, 3);
    ui.frame(OTHER);
    ui.set_root(other, on(TargetId::MAIN, false));
    ui.frame(TargetId::MAIN);
    ui.frame(OTHER);
    follow(&mut ui, main_reader, TargetId::MAIN, &mut held_main);
    assert!(
        follow(&mut ui, other_reader, OTHER, &mut held_other)
            .0
            .is_empty()
    );
    assert_eq!(
        (held_main.top.len(), held_other.top.len()),
        (top + moved, 0)
    );
}

#[test]
fn readers_at_different_rates_over_two_targets_keep_their_trees_whole() {
    for seed in [1_u64, 7, 42, 1_234] {
        readers_follow_random_changes(seed);
    }
}

/// Builds `root` as [`build`] does, but for `revision`: of no display, the box `layout`, for a
/// revision of 3 past a multiple of 4; a button rather than a label, `status`, for a multiple of 5;
/// named, the box `panel`, for an even one; and a label of a Greek name in `layout`.
fn build_varied(ui: &mut Ui, root: ElementId, revision: u64) {
    ui.build(root, revision, |children| {
        let page =
            Element::container().style(|s| sized(s, 400.0, 300.0).direction(FlexDirection::Column));
        children.add("page", page, |children| {
            let bar = Element::container()
                .style(|s| sized(s, 400.0, 40.0))
                .named("tools");
            children.add("bar", bar, |children| {
                for name in ["open", "save"] {
                    children.add(
                        name,
                        Element::button(name).style(|s| sized(s, 100.0, 40.0)),
                        |_| {},
                    );
                }
            });
            let words = format!("revision {revision}");
            let status = if revision.is_multiple_of(5) {
                Element::button(words)
            } else {
                Element::label(words)
            };
            children.add("status", status.style(|s| sized(s, 400.0, 20.0)), |_| {});
            let display = if revision % 4 == 3 {
                Display::None
            } else {
                Display::Flex
            };
            let layout = Element::container().style(|s| sized(s, 400.0, 40.0).display(display));
            children.add("layout", layout, |children| {
                let mut panel = Element::container().style(|s| sized(s, 100.0, 40.0));
                if revision.is_multiple_of(2) {
                    panel = panel.named("panel");
                }
                children.add("panel", panel, |_| {});
                if revision >= 2 {
                    let second = Element::container()
                        .style(|s| sized(s, 100.0, 40.0))
                        .named("second");
                    children.add("second", second, |_| {});
                }
                // A final sigma, which a name in small letters writes `ς`.
                let road = Element::label(format!("ΟΔΟΣ {revision}"));
                children.add("road", road.style(|s| sized(s, 100.0, 20.0)), |_| {});
            });
            children.add(
                "field",
                Element::text_field("").style(|s| sized(s, 200.0, 30.0)),
                |_| {},
            );
        });
    });
}

/// A condition on elements, held on one target, and the wait that holds it.
struct Watch {
    target: usize,
    condition: Condition,
    held: Option<uwui::agents::WaitId>,
}

/// What `interface/elements` answers for `condition` on `target` now, through `agents::answer`
/// and the states of its summaries: the elements that it matched, none while it does not hold.
fn whole_answer(ui: &mut Ui, target: TargetId, condition: &Condition) -> Option<Vec<ElementId>> {
    let mut found = Vec::new();
    let mut cursor = None;
    loop {
        let request = Request::Elements {
            role: condition
                .role
                .map_or_else(String::new, |role| role.name().to_owned()),
            name: condition.name.clone(),
            cursor,
            limit: None,
            bytes: None,
        };
        let Ok(Answer::Reply(Reply::Elements { elements, next })) =
            answer(ui, &request, AGENT, Page::new(1, usize::MAX), || false)
        else {
            panic!("no page of elements");
        };
        for element in elements {
            let has = |state: &State| element.states.iter().any(|held| held == state.name());
            if element.target == target.0
                && condition.holding.iter().all(has)
                && !condition.lacking.iter().any(has)
            {
                found.push(
                    ui.element_by_path(&element.path)
                        .expect("an element listed"),
                );
            }
        }
        cursor = next;
        if cursor.is_none() {
            break;
        }
    }
    match condition.presence {
        Presence::Present => (!found.is_empty()).then_some(found),
        _ => found.is_empty().then_some(found),
    }
}

/// Checks `target`'s waits after its frame against a walk of the target whole: each wait met
/// answers what the walk answers, and each one held does not hold; a wait met is held again. Gives
/// how many were met.
fn check_waits(
    ui: &mut Ui,
    waits: &mut Waits,
    watches: &mut [Watch],
    t: usize,
    target: TargetId,
) -> usize {
    let check = waits.check(ui, target);
    let met = check.met.len();
    for watch in watches.iter_mut().filter(|watch| watch.target == t) {
        if let Some(wait) = watch.held {
            let expected = whole_answer(ui, target, &watch.condition);
            match check.met.iter().find(|met| met.wait == wait) {
                Some(met) => {
                    assert_eq!(
                        Some(met.elements.clone()),
                        expected,
                        "{:?}",
                        watch.condition
                    );
                    watch.held = None;
                }
                None => assert_eq!(expected, None, "{:?} held", watch.condition),
            }
        }
        if watch.held.is_none() {
            match waits.wait(ui, target, watch.condition.clone(), None) {
                Ok(Waited::Held(wait)) => watch.held = Some(wait),
                Ok(Waited::Met { elements, .. }) => assert_eq!(
                    Some(elements),
                    whole_answer(ui, target, &watch.condition),
                    "{:?} met at once",
                    watch.condition
                ),
                other => panic!("{other:?}"),
            }
        }
    }
    met
}

/// Random changes on two targets, a root moving between them and a modal root on each, read by
/// a reader of each target after each of its frames and a rare reader of the other target: each
/// reader's changes, applied, give its target's whole tree. Waits on each target, checked after
/// each of its frames, answer as a walk of the target whole would.
fn readers_follow_random_changes(seed: u64) {
    let mut state = seed;
    let mut next = |below: u64| {
        // A linear congruential generator: Knuth's MMIX constants.
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % below
    };
    let targets = [TargetId::MAIN, OTHER];
    let mut ui = ui();
    let roots = [
        ui.add_root("a", on(TargetId::MAIN, false), |s| s),
        ui.add_root("b", on(OTHER, false), |s| s),
        ui.add_root("moving", on(TargetId::MAIN, false), |s| s),
    ];
    for &root in &roots {
        build(&mut ui, root, 1);
    }
    let readers = [ui.reader, ui.add_meaning_reader(OTHER).expect("a reader")];
    let rare = ui.add_meaning_reader(OTHER).expect("a reader");
    let mut held = [Held::default(), Held::default()];
    let mut held_rare = Held::default();
    let mut modals: [Option<ElementId>; 2] = [None, None];
    let mut moving_on = 0;
    let mut waits = Waits::default();
    let wanted = |role, name: &str, holding: Vec<State>, lacking: Vec<State>, presence| Condition {
        role,
        name: name.to_owned(),
        holding,
        lacking,
        presence,
    };
    let mut watches = Vec::new();
    let mut met = 0;
    for t in 0..2 {
        for condition in [
            wanted(
                Some(Role::Button),
                "save",
                vec![],
                vec![State::Disabled],
                Presence::Present,
            ),
            wanted(Some(Role::Button), "save", vec![], vec![], Presence::Absent),
            wanted(
                Some(Role::Label),
                "revision",
                vec![],
                vec![],
                Presence::Present,
            ),
            wanted(
                Some(Role::Button),
                "revision",
                vec![],
                vec![],
                Presence::Present,
            ),
            wanted(
                Some(Role::Group),
                "second",
                vec![],
                vec![],
                Presence::Absent,
            ),
            wanted(
                Some(Role::Group),
                "panel",
                vec![],
                vec![],
                Presence::Present,
            ),
            wanted(None, "", vec![State::Hovered], vec![], Presence::Present),
            wanted(None, "", vec![State::Focused], vec![], Presence::Absent),
            wanted(None, "", vec![], vec![], Presence::Absent),
            wanted(Some(Role::Label), "οδος", vec![], vec![], Presence::Present),
            wanted(Some(Role::Label), "οδος", vec![], vec![], Presence::Absent),
        ] {
            watches.push(Watch {
                target: t,
                condition,
                held: None,
            });
        }
    }
    for step in 0..600 {
        match next(8) {
            0 => {
                let root = roots[next(3) as usize];
                build_varied(&mut ui, root, 1 + next(3) + step * 3);
            }
            5 => {
                let save = ui.element_by_path(
                    ["a/page/bar/save", "b/page/bar/save", "moving/page/bar/save"]
                        [next(3) as usize],
                );
                if let Some(save) = save {
                    let state = uwui::tree::ElementState {
                        disabled: next(2) == 0,
                        ..Default::default()
                    };
                    ui.set_state(save, state);
                }
            }
            6 => {
                ui.pointer_moved(next(400) as f32, next(300) as f32);
            }
            7 => {
                let field = ui.element_by_path(
                    ["a/page/field", "b/page/field", "moving/page/field"][next(3) as usize],
                );
                ui.set_focus(field.filter(|_| next(3) != 0));
            }
            1 => {
                moving_on = 1 - moving_on;
                ui.set_root(roots[2], on(targets[moving_on], false));
            }
            2 => {
                let t = next(2) as usize;
                match modals[t].take() {
                    Some(dialog) => ui.remove(dialog),
                    None => {
                        let dialog = ui.add_root("dialog", on(targets[t], true), |s| s);
                        build(&mut ui, dialog, 1);
                        modals[t] = Some(dialog);
                    }
                }
            }
            _ => {
                let t = next(2) as usize;
                ui.frame(targets[t]);
                follow(&mut ui, readers[t], targets[t], &mut held[t]);
                met += check_waits(&mut ui, &mut waits, &mut watches, t, targets[t]);
                if t == 1 && next(8) == 0 {
                    follow(&mut ui, rare, OTHER, &mut held_rare);
                }
            }
        }
    }
    assert!(met >= 40, "the waits were met {met} times only");
}

#[test]
fn a_rare_reader_past_its_bound_turns_whole_beside_a_frequent_one_and_another_target_s() {
    let mut ui = ui();
    let root = ui.add_root("main", settings(false), |s| s);
    build(&mut ui, root, 1);
    ui.frame(TargetId::MAIN);
    let frequent = ui.reader;
    let rare = ui.add_meaning_reader(TargetId::MAIN).expect("a reader");
    let elsewhere = ui.add_meaning_reader(OTHER).expect("a reader");
    let mut held = Held::default();
    follow(&mut ui, frequent, TargetId::MAIN, &mut held);
    assert!(
        ui.take_meaning_changes(rare, false)
            .expect("its changes")
            .whole
    );
    assert!(
        ui.take_meaning_changes(elsewhere, false)
            .expect("its changes")
            .whole
    );
    // Each build adds a row, which marks it and its root: past 1 024 marks, the rare reader's
    // bound for a tree this small.
    for revision in 0..1_500_u64 {
        ui.build(root, 100 + revision, |children| {
            children.add(
                revision,
                Element::label("row").style(|s| sized(s, 10.0, 10.0)),
                |_| {},
            );
        });
        ui.frame(TargetId::MAIN);
        let changes = ui
            .take_meaning_changes(frequent, false)
            .expect("its changes");
        assert!(
            !changes.whole,
            "the frequent reader stays incremental, at {revision}"
        );
        held.apply(changes);
    }
    assert!(
        ui.take_meaning_changes(rare, false)
            .expect("its changes")
            .whole
    );
    // A mark reaches the readers of its element's target alone.
    let elsewhere = ui
        .take_meaning_changes(elsewhere, false)
        .expect("its changes");
    assert!(!elsewhere.whole && elsewhere.nodes.is_empty());
}
