//! What an input method composes in a field, and what the host is told of it to serve the method
//! (`docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md`):
//! the composition kept as typed however its field or its method leaves it, its input ended by a
//! text that the method did not compose, the kind of input, who changed the text around the
//! caret, and the clause being converted, marked and followed.

use slime_input::{ButtonState, Ime, Key, KeyCode, KeyEvent, Modifiers, MouseButton, NamedKey};
use uwui::Rect;
use uwui::action::ActionKind;
use uwui::display::Primitive;
use uwui::host::{
    Event, Input, InputMethod, Outputs, Person, TargetId, TargetSize, TextCause, TextInput,
    TextQuery, TextUnit,
};
use uwui::shortcuts::Platform;
use uwui::style::{Dimension, StyleBuilder};
use uwui::text::Fonts;
use uwui::time::{EventTime, Instant};
use uwui::tree::{Element, ElementId, LayoutDirection, RootSettings, Ui};

const MAIN: TargetId = TargetId::MAIN;

fn style(s: StyleBuilder) -> StyleBuilder {
    s.width(Dimension::Pixels(200.0))
        .height(Dimension::Pixels(30.0))
        .fonts(vec!["Noto Sans".to_owned()])
}

/// An interface at scale 1 of the fields given, the first in focus, its outputs read.
struct Fields {
    ui: Ui,
    root: ElementId,
    ids: Vec<ElementId>,
    revision: u64,
}

impl Fields {
    fn of(fields: &[Element]) -> Self {
        let mut fonts = Fonts::new();
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/NotoSans.ttf");
        fonts
            .register(std::fs::read(path).expect("the test font"))
            .expect("a font");
        let mut ui = Ui::new(fonts);
        ui.set_platform(Platform::Linux);
        ui.set_target_size(MAIN, TargetSize::new([400, 300], 1.0).expect("a size"));
        let settings = RootSettings {
            direction: LayoutDirection::LeftToRight,
            modal: false,
            target: MAIN,
            person: false,
        };
        let root = ui.add_root("main", settings, |s| s);
        let mut made = Self {
            ui,
            root,
            ids: Vec::new(),
            revision: 0,
        };
        made.build(fields);
        made.ui.set_focus(Some(made.ids[0]));
        let _ = made.outputs();
        made
    }

    /// Builds the interface again, of `fields`.
    fn build(&mut self, fields: &[Element]) {
        let mut ids = Vec::new();
        self.ui.build(self.root, self.revision, |children| {
            for (at, field) in fields.iter().enumerate() {
                ids.push(children.add(at, field.clone().style(style), |_| {}));
            }
        });
        self.ids = ids;
        self.revision += 1;
        self.ui.frame(MAIN);
    }

    /// The outputs, a frame drawn before, as a host reads them.
    fn outputs(&mut self) -> Outputs {
        self.ui.frame(MAIN);
        self.ui.outputs(MAIN)
    }

    fn compose(&mut self, text: &str, cursor: Option<(usize, usize)>) {
        let text = text.to_owned();
        assert!(self.ui.ime(&Ime::Preedit { text, cursor }));
    }

    fn text(&self, at: usize) -> &str {
        self.ui.field_text(self.ids[at]).expect("a field")
    }

    /// What the program read since the last call: what changed and what was committed.
    fn told(&mut self) -> Vec<String> {
        let told = |action: uwui::action::Action| match action.kind {
            ActionKind::Changed(value) => Some(format!("changed {value:?}")),
            ActionKind::Committed(value) => Some(format!("committed {value:?}")),
            _ => None,
        };
        self.ui
            .take_actions()
            .into_iter()
            .filter_map(told)
            .collect()
    }

    /// Whether an input method composes, as it asks.
    fn composing(&mut self) -> bool {
        let query = TextQuery {
            before: 100,
            after: 100,
            unit: TextUnit::Utf8,
            composition: true,
        };
        self.ui
            .text_around(MAIN, query)
            .is_some_and(|around| around.composition.is_some())
    }

    /// The boxes drawn, whose height and place tell the lines and the caret apart.
    fn boxes(&mut self) -> Vec<Rect> {
        let (list, _) = self.ui.frame(MAIN);
        list.items()
            .iter()
            .filter_map(|item| match &item.primitive {
                Primitive::Box(shape) => Some(shape.rect),
                _ => None,
            })
            .collect()
    }
}

fn key(named: NamedKey) -> KeyEvent {
    KeyEvent {
        physical: KeyCode::Unidentified,
        logical: Key::Named(named),
        text: None,
        state: ButtonState::Pressed,
        repeat: false,
    }
}

#[test]
fn a_composition_left_by_the_focus_by_its_method_or_with_its_field_is_kept_as_typed() {
    let fields = [Element::text_field("ab"), Element::text_field("")];
    let mut made = Fields::of(&fields);
    // To another field: kept, told changed, then committed, and the other field starts empty.
    made.compose("ha", Some((2, 2)));
    made.ui.set_focus(Some(made.ids[1]));
    assert_eq!((made.text(0), made.text(1)), ("abha", ""));
    assert_eq!(
        made.told(),
        [r#"changed Text("abha")"#, r#"committed Text("abha")"#]
    );
    assert!(matches!(
        made.outputs().input_method,
        Some(InputMethod::On(_))
    ));
    // By its method, which goes: kept, not committed yet.
    made.compose("ha", Some((2, 2)));
    assert!(made.ui.ime(&Ime::Disabled));
    assert_eq!(made.text(1), "ha");
    assert_eq!(made.told(), [r#"changed Text("ha")"#]);
    assert!(!made.composing());
    // Told off again without a composition, it changes nothing.
    assert!(made.ui.ime(&Ime::Disabled));
    assert!(made.told().is_empty());
    // With its field, which the program takes away.
    made.compose("x", Some((1, 1)));
    made.build(&fields[..1]);
    assert_eq!(made.told(), [r#"committed Text("hax")"#]);
}

#[test]
fn a_text_that_the_method_did_not_compose_ends_its_input() {
    let mut made = Fields::of(&[Element::text_field("ab")]);
    let starts = |outputs: Outputs| matches!(outputs.input_method, Some(InputMethod::On(_)));
    // The program's text, in place of the field's: the composition goes with it.
    made.compose("ha", Some((2, 2)));
    made.build(&[Element::text_field("new")]);
    assert_eq!(made.text(0), "new");
    assert!(!made.composing());
    assert!(starts(made.outputs()), "a new input");
    // An agent's or a screen reader's.
    made.compose("ha", Some((2, 2)));
    assert!(made.ui.set_value(made.ids[0], "set"));
    assert_eq!(made.text(0), "set");
    assert!(starts(made.outputs()), "a new input");
    // The program's text while nothing is composed: the same input, told of the new text.
    made.build(&[Element::text_field("again")]);
    let outputs = made.outputs();
    assert_eq!(outputs.input_method, None);
    assert_eq!(outputs.text_changed, Some(TextCause::Other));
}

#[test]
fn the_kind_of_input_is_told_as_it_starts_and_starts_anew_as_it_changes() {
    let kind = |made: &mut Fields| match made.outputs().input_method {
        Some(InputMethod::On(TextInput {
            secret, multiline, ..
        })) => Some((secret, multiline)),
        _ => None,
    };
    let mut made = Fields::of(&[
        Element::text_field(""),
        Element::secret_field(""),
        Element::text_area(""),
        Element::number_field(1.0, 0.1),
    ]);
    for (at, told) in [(1, (true, false)), (2, (false, true)), (3, (false, false))] {
        made.ui.set_focus(Some(made.ids[at]));
        assert_eq!(kind(&mut made), Some(told));
        assert_eq!(kind(&mut made), None, "told once");
    }
    // A secret shown by the program, while its method composes: what was composed kept as typed,
    // still told as a secret, and none of it given to the host, for as long as the field lives.
    let mut made = Fields::of(&[Element::secret_field("")]);
    made.compose("ha", Some((2, 2)));
    made.build(&[Element::text_field("")]);
    assert_eq!(kind(&mut made), Some((true, false)));
    assert_eq!(made.text(0), "ha");
    assert!(!made.composing());
    let around = TextQuery {
        before: 9,
        after: 9,
        unit: TextUnit::Utf8,
        composition: true,
    };
    assert_eq!(made.ui.text_around(MAIN, around), None);
    for _ in 0..2 {
        assert_eq!(kind(&mut made), None);
        assert!(made.ui.key(&key(NamedKey::Backspace)));
    }
    assert_eq!(kind(&mut made), None, "emptied");
    assert!(made.ui.ime(&Ime::Commit("a".to_owned())));
    assert_eq!(made.ui.text_around(MAIN, around), None);
}

#[test]
fn a_password_shown_is_told_to_no_method_however_it_comes_back() {
    let around = TextQuery {
        before: 100,
        after: 100,
        unit: TextUnit::Utf8,
        composition: true,
    };
    // Shown, emptied, then taken back by an undo.
    let mut made = Fields::of(&[Element::secret_field("")]);
    assert!(made.ui.ime(&Ime::Commit("hunter".to_owned())));
    made.build(&[Element::text_field("hunter")]);
    let mut control = Modifiers::default();
    control.control = true;
    for (letter, text) in [("a", ""), ("z", "hunter")] {
        made.ui.modifiers(control);
        let mut chord = key(NamedKey::Enter);
        chord.logical = Key::Character(letter.to_owned());
        assert!(made.ui.key(&chord));
        made.ui.modifiers(Modifiers::default());
        if letter == "a" {
            assert!(made.ui.key(&key(NamedKey::Backspace)));
        }
        assert_eq!(made.text(0), text);
        assert!(made.outputs().text_changed.is_some());
        assert_eq!(made.ui.text_around(MAIN, around), None);
    }
    // Shown before it is typed.
    let mut made = Fields::of(&[Element::secret_field("")]);
    made.build(&[Element::text_field("")]);
    assert!(made.ui.ime(&Ime::Commit("hunter".to_owned())));
    assert_eq!(made.ui.text_around(MAIN, around), None);
}

#[test]
fn a_number_dragged_by_its_prefix_ends_what_a_method_began_to_compose() {
    let mut made = Fields::of(&[Element::number_field(1.0, 1.0).prefix("X")]);
    let rect = made.ui.rect(made.ids[0]).expect("laid out");
    let (x, y) = (rect.x + 2.0, rect.y + rect.height / 2.0);
    made.ui.pointer_moved(x, y);
    made.ui
        .pointer_button(MouseButton::Left, ButtonState::Pressed);
    made.compose("にほん", Some((9, 9)));
    made.ui.pointer_moved(x + 5.0, y);
    assert!(!made.composing());
    assert!(!made.text(0).contains('に'), "{}", made.text(0));
    assert!(matches!(
        made.outputs().input_method,
        Some(InputMethod::On(_))
    ));
}

#[test]
fn a_deletion_around_a_composition_that_joins_the_character_before_leaves_it() {
    // An acute accent composed after `e`, its caret before it.
    let mut made = Fields::of(&[Element::text_field("ae")]);
    made.compose("\u{301}", Some((0, 0)));
    let _ = made.outputs();
    let time = EventTime::simulated(Instant::default());
    let input = Input::EditAround {
        before: 1,
        after: 0,
        selection: false,
        write_after: "",
        unit: TextUnit::Utf8,
    };
    assert!(made.ui.event(Event::new(MAIN, time, input)).taken());
    assert_eq!(made.text(0), "a\u{301}");
}

#[test]
fn an_edit_on_its_way_to_a_field_removed_reaches_no_other() {
    let mut made = Fields::of(&[Element::text_field("a"), Element::text_field("b")]);
    let (first, second) = (made.ids[0], made.ids[1]);
    made.ui.remove(first);
    made.ui.set_focus(Some(second));
    assert!(!made.ui.ime(&Ime::Commit("late".to_owned())));
    assert_eq!(made.text(1), "b");
}

#[test]
fn an_edit_on_its_way_as_its_input_ends_is_left() {
    // A text pasted while the method composes ends its input. The host learns it as it reads the
    // outputs: what the method composes meanwhile goes on from what was kept.
    let mut made = Fields::of(&[Element::text_field("ab")]);
    made.compose("に", Some((3, 3)));
    let give = |made: &mut Fields, input: Input<'_>| {
        let time = uwui::time::EventTime::simulated(uwui::time::Instant::default());
        let event = uwui::host::Event::new(MAIN, time, input);
        made.ui.event(event).taken()
    };
    assert!(give(&mut made, Input::Paste("PASTE")));
    assert!(!made.ui.ime(&Ime::Commit("にほ".to_owned())));
    let before = Input::EditAround {
        before: 1,
        after: 0,
        selection: false,
        write_after: "",
        unit: TextUnit::Utf8,
    };
    assert!(!give(&mut made, before));
    assert_eq!(made.text(0), "abにPASTE");
    let outputs = made.outputs();
    assert!(matches!(outputs.input_method, Some(InputMethod::On(_))));
    made.compose("ほ", Some((3, 3)));
    assert_eq!(made.text(0), "abにPASTEほ");
}

#[test]
fn a_field_of_one_line_takes_a_methods_line_break_as_a_space() {
    let mut made = Fields::of(&[Element::text_field(""), Element::text_area("")]);
    made.compose("a\nb", Some((2, 2)));
    assert_eq!(made.text(0), "a b");
    assert!(made.ui.ime(&Ime::Commit("a\r\nb".to_owned())));
    assert_eq!(made.text(0), "a  b");
    made.ui.set_focus(Some(made.ids[1]));
    let _ = made.outputs();
    assert!(made.ui.ime(&Ime::Commit("a\nb".to_owned())));
    assert_eq!(made.text(1), "a\nb");
}

#[test]
fn who_changed_the_text_around_the_caret_is_told_once_and_what_is_composed_never() {
    let mut made = Fields::of(&[Element::text_field("ab cd")]);
    let changed = |made: &mut Fields| made.outputs().text_changed;
    made.compose("h", Some((1, 1)));
    made.compose("ha", Some((2, 2)));
    assert_eq!(changed(&mut made), None, "composed, not in the text yet");
    assert!(made.ui.ime(&Ime::Commit("ha".to_owned())));
    assert_eq!(changed(&mut made), Some(TextCause::InputMethod));
    assert_eq!(changed(&mut made), None, "told once");
    let delete = |made: &mut Fields, before| {
        let time = uwui::time::EventTime::simulated(uwui::time::Instant::default());
        let input = Input::EditAround {
            before,
            after: 0,
            selection: false,
            write_after: "",
            unit: TextUnit::Utf8,
        };
        let _ = made.ui.event(uwui::host::Event::new(MAIN, time, input));
    };
    delete(&mut made, 0);
    assert_eq!(changed(&mut made), None, "nothing deleted");
    delete(&mut made, 1);
    assert_eq!(changed(&mut made), Some(TextCause::InputMethod));
    // The caret moved, a paste, and both by the method and by another since the host read.
    assert!(made.ui.key(&key(NamedKey::ArrowLeft)));
    assert_eq!(changed(&mut made), Some(TextCause::Other));
    assert!(made.ui.key(&key(NamedKey::Backspace)));
    assert!(made.ui.ime(&Ime::Commit("x".to_owned())));
    assert_eq!(changed(&mut made), Some(TextCause::Other));
    // A composition that starts over a selection deletes it.
    assert!(made.ui.select_text(made.ids[0], 0, 2));
    let _ = changed(&mut made);
    made.compose("h", Some((1, 1)));
    assert_eq!(changed(&mut made), Some(TextCause::InputMethod));
    // The first of an input that starts is given whole.
    made.ui.set_focus(None);
    made.ui.set_focus(Some(made.ids[0]));
    assert!(made.ui.key(&key(NamedKey::End)));
    let outputs = made.outputs();
    assert!(matches!(outputs.input_method, Some(InputMethod::On(_))));
    assert_eq!(outputs.text_changed, None);
}

#[test]
fn the_clause_being_converted_is_underlined_twice_and_followed_and_the_caret_hidden_when_asked() {
    let mut made = Fields::of(&[Element::text_field("ab")]);
    made.compose("mmmm iiii", Some((9, 9)));
    let caret = made.outputs().input_area.expect("the caret moved");
    let lines = |boxes: &[Rect], height: f32| -> Vec<Rect> {
        let line = |rect: &&Rect| rect.height == height && rect.width > 1.0;
        boxes.iter().filter(line).copied().collect()
    };
    let carets = |boxes: &[Rect]| {
        let caret = |rect: &&Rect| rect.width == 1.0 && rect.height == caret.height;
        boxes.iter().filter(caret).count()
    };
    let boxes = made.boxes();
    let whole = lines(&boxes, 1.0);
    assert_eq!((whole.len(), lines(&boxes, 2.0).len()), (1, 0));
    assert_eq!(carets(&boxes), 1);
    // The first word converted: a thicker line under it alone, and the method's window beside it,
    // not beside the caret.
    made.compose("mmmm iiii", Some((0, 4)));
    let area = made.outputs().input_area.expect("the clause marked");
    let boxes = made.boxes();
    let clause = lines(&boxes, 2.0);
    assert_eq!(clause.len(), 1);
    assert_eq!(clause[0].x, whole[0].x);
    assert!(clause[0].width < whole[0].width);
    // The line is drawn on whole pixels.
    let near = |a: f32, b: f32| (a - b).abs() <= 1.0;
    assert!(near(area.x, clause[0].x) && near(area.width, clause[0].width));
    assert_eq!(carets(&boxes), 1);
    // The next one: followed.
    made.compose("mmmm iiii", Some((5, 9)));
    assert!(made.outputs().input_area.expect("the clause moved").x > area.x);
    // No cursor: no caret, until the composition ends.
    made.compose("mmmm iiii", None);
    assert_eq!(carets(&made.boxes()), 0);
    made.compose("", None);
    assert_eq!(carets(&made.boxes()), 1);
    made.compose("m", None);
    assert!(made.ui.ime(&Ime::Commit("m".to_owned())));
    assert_eq!(carets(&made.boxes()), 1);
    // A cursor given backwards, or past the text, marks nothing and breaks nothing.
    for cursor in [(4, 0), (90, 99), (usize::MAX, 0)] {
        made.compose("mmmm iiii", Some(cursor));
        assert!(lines(&made.boxes(), 2.0).is_empty(), "{cursor:?}");
    }
}
