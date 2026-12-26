//! Fields of text and of numbers, without a GPU, with an input method and a host's clipboard
//! simulated (`docs/adr/0145-text-edited.md`): text typed, moved through by clusters and words, in
//! text of both directions, selected by the keys and the pointer, undone, copied and pasted,
//! composed;
//! what the program reads of it, changed and committed; a field of numbers typed and dragged, which
//! writes nothing that the user did not change, and one of single precision; the program's text,
//! which replaces the user's only when it changes; the keys and presses that a field takes; the
//! pointer's shapes.

mod declared;

use slime_input::{
    ButtonState, CursorShape, Ime, Key, KeyCode, KeyEvent, Modifiers, MouseButton, NamedKey,
};
use uwui::action::{ActionKind, FieldValue};
use uwui::display::Primitive;
use uwui::host::TargetSize;
use uwui::host::{InputMethod, Person, TargetId, TextInput};
use uwui::shortcuts::{Platform, Shortcuts};
use uwui::style::{Dimension, StyleBuilder};
use uwui::text::Fonts;
use uwui::tree::{Element, ElementId, LayoutDirection, RootSettings, Ui};

/// An interface whose fonts are the tests' Noto Sans and Noto Sans Hebrew, following Linux's ways
/// with keys, Ctrl the modifier of shortcuts, whatever the platform the tests run on.
fn ui() -> Ui {
    let mut fonts = Fonts::new();
    for file in ["NotoSans.ttf", "NotoSansHebrew.ttf"] {
        let path = format!("{}/tests/fonts/{file}", env!("CARGO_MANIFEST_DIR"));
        fonts
            .register(std::fs::read(path).expect("the test font"))
            .expect("a font");
    }
    let mut ui = Ui::new(fonts);
    ui.set_platform(Platform::Linux);
    ui
}

/// The input method's state, as the host is told it: when it changed since the host last read.
fn input_method(ui: &mut Ui) -> Option<InputMethod> {
    ui.outputs(TargetId::MAIN).input_method
}

/// The caret's box that the input method is told, which changed since the host last read it.
fn told_caret(ui: &mut Ui) -> uwui::Rect {
    ui.outputs(TargetId::MAIN)
        .input_area
        .expect("the input method told a new caret")
}

/// Writes 200 by 30 logical pixels, of the tests' fonts.
fn style(s: StyleBuilder) -> StyleBuilder {
    s.width(Dimension::Pixels(200.0))
        .height(Dimension::Pixels(30.0))
        .fonts(vec!["Noto Sans".to_owned(), "Noto Sans Hebrew".to_owned()])
}

/// An interface whose root, of 400 by 300 logical pixels at scale 1, holds `element` then a
/// button: the interface, its root, the element and the button.
fn interface(element: Element) -> (Ui, ElementId, ElementId, ElementId) {
    let mut ui = ui();
    ui.set_target_size(
        TargetId::MAIN,
        TargetSize::new([400, 300], 1.0).expect("a size"),
    );
    let settings = RootSettings {
        direction: LayoutDirection::LeftToRight,
        modal: false,
        target: TargetId::MAIN,
        person: false,
    };
    let root = ui.add_root("main", settings, |s| s);
    let (mut field, mut button) = (None, None);
    ui.build(root, 0, |children| {
        field = Some(children.add("field", element, |_| {}));
        button = Some(children.add("button", Element::button("").style(style), |_| {}));
    });
    ui.frame(TargetId::MAIN);
    (ui, root, field.expect("built"), button.expect("built"))
}

/// A press of a key that types `text`.
fn typed(text: &str) -> KeyEvent {
    KeyEvent {
        physical: KeyCode::Unidentified,
        logical: Key::Character(text.to_owned()),
        text: Some(text.to_owned()),
        state: ButtonState::Pressed,
        repeat: false,
    }
}

/// A press of a named key.
fn named(key: NamedKey) -> KeyEvent {
    KeyEvent {
        physical: KeyCode::Unidentified,
        logical: Key::Named(key),
        text: None,
        state: ButtonState::Pressed,
        repeat: false,
    }
}

/// Types `text`, a key for each character.
fn type_text(ui: &mut Ui, text: &str) {
    for character in text.chars() {
        assert!(ui.key(&typed(&character.to_string())), "{character}");
    }
}

/// Presses `key` with `modifiers` held, then lets them go.
fn chord(ui: &mut Ui, modifiers: Modifiers, key: &KeyEvent) -> bool {
    ui.modifiers(modifiers);
    let taken = ui.key(key);
    ui.modifiers(Modifiers::default());
    taken
}

fn control() -> Modifiers {
    let mut modifiers = Modifiers::default();
    modifiers.control = true;
    modifiers
}

fn shift() -> Modifiers {
    let mut modifiers = Modifiers::default();
    modifiers.shift = true;
    modifiers
}

/// The values that the queued actions changed and committed, as text.
fn values(ui: &mut Ui) -> Vec<String> {
    ui.take_actions()
        .into_iter()
        .filter_map(|action| match action.kind {
            ActionKind::Changed(value) => Some(format!("changed {}", shown(&value))),
            ActionKind::Committed(value) => Some(format!("committed {}", shown(&value))),
            _ => None,
        })
        .collect()
}

fn shown(value: &FieldValue) -> String {
    match value {
        FieldValue::Text(text) => format!("{text:?}"),
        FieldValue::Number(number) => format!("{number}"),
        FieldValue::Checked(checked) => format!("{checked}"),
        FieldValue::Chosen(place) => format!("option {place}"),
        FieldValue::Color(color) => format!("{color:?}"),
        _ => unreachable!("a case that this test does not know"),
    }
}

#[test]
fn text_typed_is_moved_through_by_clusters_and_words_and_committed_once_changed() {
    let (mut ui, _, field, _) = interface(Element::text_field("").style(style));
    ui.set_focus(Some(field));
    type_text(&mut ui, "hello world");
    assert_eq!(ui.field_text(field), Some("hello world"));
    assert_eq!(values(&mut ui).len(), 11, "a change for each character");
    // The line's start, a word back from its end, the cluster before the caret, the word before.
    ui.key(&named(NamedKey::Home));
    type_text(&mut ui, "X");
    ui.key(&named(NamedKey::End));
    chord(&mut ui, control(), &named(NamedKey::ArrowLeft));
    type_text(&mut ui, "big ");
    assert_eq!(ui.field_text(field), Some("Xhello big world"));
    ui.key(&named(NamedKey::End));
    ui.key(&named(NamedKey::Backspace));
    assert_eq!(ui.field_text(field), Some("Xhello big worl"));
    chord(&mut ui, control(), &named(NamedKey::Backspace));
    assert_eq!(ui.field_text(field), Some("Xhello big "));
    // Shift extends the selection, which typing replaces.
    ui.key(&named(NamedKey::Home));
    for _ in 0..6 {
        chord(&mut ui, shift(), &named(NamedKey::ArrowRight));
    }
    type_text(&mut ui, "Y");
    assert_eq!(ui.field_text(field), Some("Y big "));
    // Ctrl+A, then the text typed in place of all of it.
    chord(&mut ui, control(), &typed("a"));
    type_text(&mut ui, "new");
    ui.take_actions();
    assert!(ui.key(&named(NamedKey::Enter)));
    assert_eq!(values(&mut ui), [r#"committed "new""#]);
    ui.key(&named(NamedKey::Enter));
    assert!(values(&mut ui).is_empty(), "unchanged since its commit");
}

#[test]
fn typing_is_undone_whole_and_done_again() {
    let (mut ui, _, field, _) = interface(Element::text_field("").style(style));
    ui.set_focus(Some(field));
    type_text(&mut ui, "abc");
    ui.key(&named(NamedKey::Backspace));
    assert_eq!(ui.field_text(field), Some("ab"));
    chord(&mut ui, control(), &typed("z"));
    assert_eq!(ui.field_text(field), Some("abc"), "the deletion undone");
    chord(&mut ui, control(), &typed("z"));
    assert_eq!(ui.field_text(field), Some(""), "the typing undone whole");
    let mut redo = control();
    redo.shift = true;
    chord(&mut ui, redo, &typed("Z"));
    assert_eq!(ui.field_text(field), Some("abc"));
    chord(&mut ui, control(), &typed("y"));
    assert_eq!(ui.field_text(field), Some("ab"));
}

#[test]
fn text_is_copied_cut_and_pasted_through_the_hosts_clipboard() {
    let (mut ui, _, field, _) = interface(Element::text_field("copy me").style(style));
    // The host's clipboard, which it serves after each key, as a host serves it after each event
    // that the interface takes.
    let mut board = None;
    ui.set_focus(Some(field));
    let key = |ui: &mut Ui, board: &mut Option<String>, letter: &str| {
        chord(ui, control(), &typed(letter));
        let _ = ui.serve_clipboard(board);
    };
    key(&mut ui, &mut board, "a");
    key(&mut ui, &mut board, "c");
    assert_eq!(board.as_deref(), Some("copy me"));
    key(&mut ui, &mut board, "x");
    assert_eq!(ui.field_text(field), Some(""));
    key(&mut ui, &mut board, "v");
    key(&mut ui, &mut board, "v");
    assert_eq!(ui.field_text(field), Some("copy mecopy me"));
    // A field of one line takes a line break as a space.
    board = Some("one\ntwo".to_owned());
    key(&mut ui, &mut board, "a");
    key(&mut ui, &mut board, "v");
    assert_eq!(ui.field_text(field), Some("one two"));
    // The program writes it, and reads it through an action.
    ui.write_clipboard("from the program");
    let asked = ui.read_clipboard();
    ui.take_actions();
    let _ = ui.serve_clipboard(&mut board);
    assert_eq!(board.as_deref(), Some("from the program"));
    let read: Vec<_> = ui
        .take_actions()
        .into_iter()
        .map(|action| (action.element, action.kind))
        .collect();
    assert_eq!(
        read,
        [(
            None,
            ActionKind::ClipboardText {
                read: asked,
                text: Some("from the program".to_owned())
            }
        )]
    );
}

#[test]
fn an_input_method_composes_text_which_one_undo_takes_back() {
    let (mut ui, _, field, _) = interface(Element::text_field("").style(style));
    let preedit = |text: &str| Ime::Preedit {
        text: text.to_owned(),
        cursor: Some((text.len(), text.len())),
    };
    assert!(!ui.ime(&preedit("に")), "no field holds the focus");
    ui.set_focus(Some(field));
    assert!(
        input_method(&mut ui) == Some(InputMethod::On(TextInput::default())),
        "the input method on for the field"
    );
    ui.ime(&Ime::Enabled);
    ui.ime(&preedit("に"));
    ui.ime(&preedit("にほ"));
    assert_eq!(ui.field_text(field), Some("にほ"));
    assert!(
        values(&mut ui).is_empty(),
        "a composition is not changed text"
    );
    ui.ime(&Ime::Commit("日本".to_owned()));
    assert_eq!(ui.field_text(field), Some("日本"));
    assert_eq!(values(&mut ui), [r#"changed "日本""#]);
    // One given up leaves nothing; one that its method leaves is kept, as typed.
    ui.ime(&preedit("ご"));
    ui.ime(&preedit(""));
    assert_eq!(ui.field_text(field), Some("日本"));
    ui.ime(&preedit("ご"));
    ui.ime(&Ime::Disabled);
    assert_eq!(ui.field_text(field), Some("日本ご"));
    assert_eq!(values(&mut ui), [r#"changed "日本ご""#]);
    chord(&mut ui, control(), &typed("z"));
    assert_eq!(
        ui.field_text(field),
        Some(""),
        "the text before the composition"
    );
    ui.set_focus(None);
    assert_eq!(input_method(&mut ui), Some(InputMethod::Off));
}

#[test]
fn the_pointer_places_the_caret_and_selects() {
    let (mut ui, _, field, button) = interface(Element::text_field("pointer").style(style));
    let press = |ui: &mut Ui, x: f32| {
        ui.pointer_moved(x, 15.0);
        assert!(ui.pointer_button(MouseButton::Left, ButtonState::Pressed));
    };
    let release = |ui: &mut Ui| {
        assert!(ui.pointer_button(MouseButton::Left, ButtonState::Released));
    };
    // Pressed after the text's end: the focus, the caret at the end.
    press(&mut ui, 190.0);
    release(&mut ui);
    assert_eq!(ui.focus(), Some(field));
    type_text(&mut ui, "!");
    assert_eq!(ui.field_text(field), Some("pointer!"));
    // Dragged from the start to past the end: all of it selected, which typing replaces.
    press(&mut ui, 0.5);
    ui.pointer_moved(195.0, 15.0);
    release(&mut ui);
    type_text(&mut ui, "Z");
    assert_eq!(ui.field_text(field), Some("Z"));
    // Shift and a press extend the selection from the caret.
    ui.modifiers(shift());
    press(&mut ui, 0.5);
    release(&mut ui);
    ui.modifiers(Modifiers::default());
    type_text(&mut ui, "W");
    assert_eq!(ui.field_text(field), Some("W"));
    // The pointer's shape: the I-beam over the field, the arrow over the button.
    ui.pointer_moved(100.0, 15.0);
    assert_eq!(ui.outputs(TargetId::MAIN).cursor, Some(CursorShape::Text));
    assert_eq!(ui.rect(button).map(|rect| rect.x), Some(200.0));
    ui.pointer_moved(300.0, 15.0);
    assert_eq!(
        ui.outputs(TargetId::MAIN).cursor,
        Some(CursorShape::Default)
    );
    assert_eq!(ui.outputs(TargetId::MAIN).cursor, None, "told once");
}

#[test]
fn a_field_of_numbers_writes_only_what_the_user_changed() {
    let (mut ui, _, field, button) = interface(Element::number_field(1.5, 0.1).style(style));
    assert_eq!(ui.field_text(field), Some("1.5"));
    // Focused and left unchanged: nothing.
    ui.set_focus(Some(field));
    ui.set_focus(Some(button));
    assert!(values(&mut ui).is_empty());
    // Typed: a change for each text that reads as a number, then its commit.
    ui.set_focus(Some(field));
    chord(&mut ui, control(), &typed("a"));
    type_text(&mut ui, "2.25");
    ui.key(&named(NamedKey::Enter));
    assert_eq!(
        values(&mut ui),
        [
            "changed 2",
            "changed 2",
            "changed 2.2",
            "changed 2.25",
            "committed 2.25"
        ]
    );
    // Text that reads as no number: none, and the number last committed shown again.
    chord(&mut ui, control(), &typed("a"));
    type_text(&mut ui, "abc");
    ui.key(&named(NamedKey::Enter));
    assert!(values(&mut ui).is_empty());
    assert_eq!(ui.field_text(field), Some("2.25"));
    chord(&mut ui, control(), &typed("a"));
    type_text(&mut ui, "1.5");
    ui.key(&named(NamedKey::Enter));
    ui.take_actions();
    // Dragged while it does not hold the focus: a step for each logical pixel, its value rounded
    // to the step's decimals, committed when let go.
    ui.set_focus(None);
    ui.pointer_moved(100.0, 15.0);
    assert_eq!(
        ui.outputs(TargetId::MAIN).cursor,
        Some(CursorShape::ResizeHorizontal)
    );
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_moved(102.0, 15.0);
    assert_eq!(
        ui.field_text(field),
        Some("1.5"),
        "not yet past the threshold"
    );
    ui.pointer_moved(130.0, 15.0);
    assert_eq!(
        ui.outputs(TargetId::MAIN).cursor,
        None,
        "still the arrows of a drag"
    );
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
    assert_eq!(ui.field_text(field), Some("4.5"));
    assert_eq!(values(&mut ui), ["changed 4.5", "committed 4.5"]);
    assert_eq!(ui.focus(), None, "a drag gives no focus");
}

#[test]
fn the_program_s_text_replaces_the_user_s_only_when_it_changes() {
    let (mut ui, root, field, _) = interface(Element::text_field("given").style(style));
    let build = |ui: &mut Ui, revision: u64, text: &str| {
        ui.build(root, revision, |children| {
            children.add("field", Element::text_field(text).style(style), |_| {});
            children.add("button", Element::button("").style(style), |_| {});
        });
        ui.frame(TargetId::MAIN);
    };
    ui.set_focus(Some(field));
    type_text(&mut ui, " typed");
    build(&mut ui, 1, "given");
    assert_eq!(ui.field_text(field), Some("given typed"));
    build(&mut ui, 2, "from the program");
    assert_eq!(ui.field_text(field), Some("from the program"));
}

#[test]
fn words_are_moved_through_as_they_show_in_text_from_right_to_left() {
    let (mut ui, _, field, _) = interface(Element::text_field("שלום עולם").style(style));
    ui.set_focus(Some(field));
    // The caret at the text's logical end, which shows on the left: the word on its right is the
    // last one's start.
    chord(&mut ui, control(), &named(NamedKey::End));
    chord(&mut ui, control(), &named(NamedKey::ArrowRight));
    type_text(&mut ui, "X");
    assert_eq!(ui.field_text(field), Some("שלום Xעולם"));
}

#[test]
fn a_field_takes_what_it_types_before_the_shortcuts_and_leaves_tab_to_the_focus() {
    let (mut ui, _, field, button) = interface(Element::text_field("").style(style));
    let table = Shortcuts::from_text("keys", "scope global { T theme; }\n");
    ui.set_actions(declared::actions(&["theme"]));
    ui.set_shortcuts(&[table]).expect("a table");
    ui.set_focus(Some(field));
    assert!(ui.key(&typed("t")));
    assert_eq!(ui.field_text(field), Some("t"));
    assert!(
        !ui.take_actions()
            .iter()
            .any(|action| matches!(action.kind, ActionKind::Run(_))),
        "no shortcut while a field types"
    );
    // Tab moves the focus, which commits the field.
    assert!(ui.key(&named(NamedKey::Tab)));
    assert_eq!(ui.focus(), Some(button));
    assert_eq!(values(&mut ui), [r#"committed "t""#]);
    // Without a field, the shortcut; a letter with no focus is the game's.
    ui.set_focus(None);
    assert!(ui.key(&typed("t")), "a shortcut's key");
    assert!(!ui.key(&typed("w")), "the game's key");
}

/// A composition of `text`, its caret at its end.
fn preedit(text: &str) -> Ime {
    Ime::Preedit {
        text: text.to_owned(),
        cursor: Some((text.len(), text.len())),
    }
}

#[test]
fn a_composition_leaves_the_text_whole_however_it_starts_and_ends() {
    let (mut ui, _, field, button) = interface(Element::text_field("keep it").style(style));
    ui.set_focus(Some(field));
    chord(&mut ui, control(), &typed("a"));
    // The empty composition that input methods send before each commit deletes nothing.
    ui.ime(&preedit(""));
    assert_eq!(ui.field_text(field), Some("keep it"));
    assert!(values(&mut ui).is_empty());
    // A composition over a selection deletes it, a change, and one undo takes the word back.
    ui.ime(&preedit("に"));
    assert_eq!(ui.field_text(field), Some("に"));
    assert_eq!(values(&mut ui), [r#"changed """#]);
    // The keys that reach the field while it composes are the input method's.
    assert!(ui.key(&named(NamedKey::Backspace)));
    assert!(ui.key(&typed("x")));
    assert_eq!(ui.field_text(field), Some("に"));
    ui.ime(&preedit(""));
    ui.ime(&Ime::Commit("日".to_owned()));
    assert_eq!(ui.field_text(field), Some("日"));
    assert_eq!(values(&mut ui), [r#"changed "日""#]);
    chord(&mut ui, control(), &typed("z"));
    assert_eq!(ui.field_text(field), Some("keep it"));
    // The focus leaving while it composes keeps the composition, as typed, then committed.
    ui.set_focus(Some(button));
    ui.take_actions();
    ui.set_focus(Some(field));
    ui.key(&named(NamedKey::End));
    ui.ime(&preedit("ご"));
    assert_eq!(ui.field_text(field), Some("keep itご"));
    ui.set_focus(Some(button));
    assert_eq!(ui.field_text(field), Some("keep itご"));
    assert_eq!(
        values(&mut ui),
        [r#"changed "keep itご""#, r#"committed "keep itご""#]
    );
}

#[test]
fn an_edit_that_changes_nothing_tells_nothing() {
    let (mut ui, _, field, _) = interface(Element::text_field("text").style(style));
    ui.set_focus(Some(field));
    ui.key(&named(NamedKey::Delete));
    ui.key(&named(NamedKey::Home));
    ui.key(&named(NamedKey::Backspace));
    chord(&mut ui, control(), &typed("z"));
    chord(&mut ui, control(), &typed("y"));
    // A cut of nothing selected deletes nothing.
    chord(&mut ui, control(), &typed("x"));
    assert_eq!(ui.field_text(field), Some("text"));
    assert!(values(&mut ui).is_empty());
    ui.key(&named(NamedKey::Enter));
    assert!(values(&mut ui).is_empty(), "nothing to commit");
}

#[test]
fn the_program_clears_a_field_or_gives_back_a_text_once_another_is_committed() {
    let (mut ui, root, field, button) = interface(Element::text_field("").style(style));
    let build = |ui: &mut Ui, revision: u64, text: &str| {
        ui.build(root, revision, |children| {
            children.add("field", Element::text_field(text).style(style), |_| {});
            children.add("button", Element::button("").style(style), |_| {});
        });
        ui.frame(TargetId::MAIN);
    };
    // A message sent: the same empty text, given again, clears the field.
    ui.set_focus(Some(field));
    type_text(&mut ui, "hello");
    ui.key(&named(NamedKey::Enter));
    assert_eq!(
        values(&mut ui).last().map(String::as_str),
        Some(r#"committed "hello""#)
    );
    build(&mut ui, 1, "");
    assert_eq!(ui.field_text(field), Some(""));
    // A text refused: the one the program had, given again, takes its place.
    build(&mut ui, 2, "good");
    type_text(&mut ui, " bad");
    ui.key(&named(NamedKey::Enter));
    build(&mut ui, 3, "good");
    assert_eq!(ui.field_text(field), Some("good"));
    // A text kept: given back, it changes nothing.
    type_text(&mut ui, "!");
    ui.key(&named(NamedKey::Enter));
    build(&mut ui, 4, "good!");
    assert_eq!(ui.field_text(field), Some("good!"));
    // The program's text, replacing what the user changed, leaves nothing to commit.
    ui.take_actions();
    type_text(&mut ui, "?");
    build(&mut ui, 5, "other");
    assert_eq!(ui.field_text(field), Some("other"));
    ui.take_actions();
    ui.set_focus(Some(button));
    assert!(values(&mut ui).is_empty());
}

#[test]
fn a_field_of_several_lines_breaks_lines_moves_between_them_and_commits_with_ctrl_enter() {
    let area = Element::text_area("").style(|s| style(s).height(Dimension::Pixels(80.0)));
    let (mut ui, _, field, _) = interface(area);
    ui.set_focus(Some(field));
    type_text(&mut ui, "ab");
    assert!(ui.key(&named(NamedKey::Enter)));
    type_text(&mut ui, "cd");
    assert!(ui.key(&named(NamedKey::ArrowUp)));
    type_text(&mut ui, "X");
    assert_eq!(ui.field_text(field), Some("abX\ncd"));
    assert!(ui.key(&named(NamedKey::ArrowDown)));
    type_text(&mut ui, "Y");
    assert_eq!(ui.field_text(field), Some("abX\ncdY"));
    ui.take_actions();
    assert!(chord(&mut ui, control(), &named(NamedKey::Enter)));
    assert_eq!(values(&mut ui), [r#"committed "abX\ncdY""#]);
}

#[test]
fn a_field_of_one_line_leaves_up_down_and_escape_to_the_focus() {
    let (mut ui, _, field, _) = interface(Element::text_field("one").style(style));
    ui.set_focus(Some(field));
    // Taken by the interface, which holds the focus, not typed.
    assert!(ui.key(&named(NamedKey::ArrowUp)));
    assert!(ui.key(&named(NamedKey::Escape)));
    assert_eq!(ui.field_text(field), Some("one"));
    let kinds: Vec<ActionKind> = ui
        .take_actions()
        .into_iter()
        .map(|action| action.kind)
        .collect();
    assert_eq!(kinds, [ActionKind::Intent(uwui::action::Intent::Cancel)]);
}

/// The modifiers `held`, by their names in [`Modifiers`]: `command` for ⌘, the key with the
/// system's logo, as macOS gives it.
fn held(shift: bool, control: bool, alt: bool, command: bool) -> Modifiers {
    let mut modifiers = Modifiers::default();
    modifiers.shift = shift;
    modifiers.control = control;
    modifiers.alt = alt;
    modifiers.super_key = command;
    modifiers
}

#[test]
fn on_macos_a_field_copies_and_undoes_with_command_moves_by_words_with_option_and_option_types() {
    let (mut ui, _, field, _) = interface(Element::text_field("hello big world").style(style));
    ui.set_platform(Platform::Mac);
    let mut board = None;
    ui.set_focus(Some(field));
    let command = held(false, false, false, true);
    let option = held(false, false, true, false);
    // ⌘A and ⌘C, as Apple lists them (https://support.apple.com/en-us/102650); Control and A
    // selects nothing, and types nothing.
    chord(&mut ui, control(), &typed("a"));
    chord(&mut ui, control(), &typed("c"));
    let _ = ui.serve_clipboard(&mut board);
    assert_eq!(board, None);
    assert_eq!(ui.field_text(field), Some("hello big world"));
    chord(&mut ui, command, &typed("a"));
    chord(&mut ui, command, &typed("c"));
    let _ = ui.serve_clipboard(&mut board);
    assert_eq!(board.as_deref(), Some("hello big world"));
    // ⌘ and the left arrow, the line's start; ⌘ and the right arrow, its end; Option and the left
    // arrow, a word back.
    chord(&mut ui, command, &named(NamedKey::ArrowLeft));
    type_text(&mut ui, "X");
    chord(&mut ui, command, &named(NamedKey::ArrowRight));
    chord(&mut ui, option, &named(NamedKey::ArrowLeft));
    type_text(&mut ui, "Y");
    assert_eq!(ui.field_text(field), Some("Xhello big Yworld"));
    // ⌘ and the up arrow, the text's start; Shift, ⌘ and the down arrow, selected to its end.
    chord(&mut ui, command, &named(NamedKey::ArrowUp));
    chord(
        &mut ui,
        held(true, false, false, true),
        &named(NamedKey::ArrowDown),
    );
    chord(&mut ui, command, &typed("x"));
    let _ = ui.serve_clipboard(&mut board);
    assert_eq!(ui.field_text(field), Some(""));
    assert_eq!(board.as_deref(), Some("Xhello big Yworld"));
    // Option and Delete, the word before the caret deleted.
    type_text(&mut ui, "one two");
    chord(&mut ui, option, &named(NamedKey::Backspace));
    assert_eq!(ui.field_text(field), Some("one "));
    // Option types a character of its own; ⌘Z undoes, ⇧⌘Z and ⌘Y redo, the field's own, which no
    // shortcut of the program's reaches while it holds the focus.
    let table = "scope global {\n    Primary+Y redo-level\n}\n";
    ui.set_actions(declared::actions(&["redo-level"]));
    ui.set_shortcuts(&[Shortcuts::from_text("keys", table)])
        .expect("a table");
    assert!(chord(&mut ui, option, &typed("π")));
    assert_eq!(ui.field_text(field), Some("one π"));
    chord(&mut ui, command, &typed("z"));
    assert_eq!(ui.field_text(field), Some("one "));
    chord(&mut ui, held(true, false, false, true), &typed("Z"));
    assert_eq!(ui.field_text(field), Some("one π"));
    chord(&mut ui, command, &typed("z"));
    ui.take_actions();
    assert!(chord(&mut ui, command, &typed("y")));
    assert_eq!(ui.field_text(field), Some("one π"));
    assert!(
        !ui.take_actions().iter().any(
            |action| matches!(&action.kind, ActionKind::Run(call) if call.name() == "redo-level")
        ),
        "the field's redo, not the program's"
    );
}

#[test]
fn ctrl_reads_a_letter_of_another_script_by_its_place_and_altgr_types() {
    let (mut ui, _, field, _) = interface(Element::text_field("").style(style));
    ui.set_focus(Some(field));
    type_text(&mut ui, "ab");
    // Ctrl and the key in Z's place on a Cyrillic layout: an undo.
    let mut cyrillic = typed("я");
    cyrillic.physical = KeyCode::KeyZ;
    chord(&mut ui, control(), &cyrillic);
    assert_eq!(ui.field_text(field), Some(""));
    // Ctrl and Alt held together, which type as AltGr does on Windows, AltGr itself holding
    // neither: the character typed, on Windows and on Linux alike.
    let mut altgr = control();
    altgr.alt = true;
    assert!(chord(&mut ui, altgr, &typed("@")));
    assert_eq!(ui.field_text(field), Some("@"));
    ui.set_platform(Platform::Windows);
    assert!(chord(&mut ui, altgr, &typed("€")));
    assert_eq!(ui.field_text(field), Some("@€"));
}

#[test]
fn a_drag_gives_multiples_of_its_step_whatever_its_sign_and_one_undo() {
    let (mut ui, _, field, _) = interface(Element::number_field(1.0, 0.25).style(style));
    let drag = |ui: &mut Ui, to: f32| {
        ui.pointer_moved(100.0, 15.0);
        ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
        for x in 101..=(to as i32) {
            ui.pointer_moved(x as f32, 15.0);
        }
        ui.pointer_button(MouseButton::Left, ButtonState::Released);
    };
    drag(&mut ui, 107.0);
    assert_eq!(ui.field_text(field), Some("2.75"));
    ui.set_focus(Some(field));
    chord(&mut ui, control(), &typed("z"));
    assert_eq!(ui.field_text(field), Some("1"), "the whole drag undone");
    let (mut ui, _, field, _) = interface(Element::number_field(1.0, -0.5).style(style));
    drag(&mut ui, 104.0);
    assert_eq!(ui.field_text(field), Some("-1"));
    // A number of more decimals than its step keeps them: 1.25, four tenths up, is 1.65.
    let (mut ui, _, field, _) = interface(Element::number_field(1.25, 0.1).style(style));
    drag(&mut ui, 104.0);
    assert_eq!(ui.field_text(field), Some("1.65"));
    // A release away from a field pressed without a drag gives it no focus.
    ui.pointer_moved(100.0, 15.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_moved(100.0, 250.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
    assert_eq!(ui.focus(), None);
}

#[test]
fn a_field_keeps_its_caret_in_view_and_places_a_line_written_from_right_to_left_at_its_end() {
    let (mut ui, _, field, _) = interface(Element::text_field("").style(style));
    let rect = ui.rect(field).expect("drawn");
    assert!(rect.height > 0.0);
    ui.set_focus(Some(field));
    type_text(&mut ui, &"wide ".repeat(20));
    let caret = told_caret(&mut ui);
    assert!(caret.x <= rect.x + rect.width && caret.x > rect.x + rect.width / 2.0);
    ui.key(&named(NamedKey::Home));
    let caret = told_caret(&mut ui);
    assert!(caret.x < rect.x + 5.0, "{caret:?}");
    // Its caret at its end again, the field shows the start of its text once the focus leaves it,
    // and its caret as the focus comes back.
    ui.key(&named(NamedKey::End));
    ui.set_focus(None);
    let (list, _) = ui.frame(TargetId::MAIN);
    let start = list
        .items()
        .iter()
        .find_map(|item| match &item.primitive {
            Primitive::Text(text) => Some(text.origin[0]),
            _ => None,
        })
        .expect("its text");
    assert!(start >= rect.x, "{start} from {rect:?}");
    assert_eq!(input_method(&mut ui), Some(InputMethod::Off));
    ui.set_focus(Some(field));
    ui.frame(TargetId::MAIN);
    let caret = told_caret(&mut ui);
    assert!(caret.x > rect.x + rect.width / 2.0, "{caret:?}");
    // Hebrew, its start on the right, in a field wider than it.
    let (mut ui, _, field, _) = interface(Element::text_field("שלום").style(style));
    ui.set_focus(Some(field));
    ui.key(&named(NamedKey::Home));
    let caret = told_caret(&mut ui);
    assert!(caret.x > rect.x + rect.width - 5.0, "{caret:?}");
}

#[test]
fn fields_mean_inputs_that_take_the_focus() {
    let (ui, _, field, _) = interface(Element::number_field(1.0, 1.0).style(style));
    let meaning = ui.meaning_of(field).expect("a field means something");
    assert_eq!(meaning.role, uwui::tree::Role::SpinButton);
    assert_eq!(
        meaning.actions,
        [
            uwui::tree::ElementAction::Focus,
            uwui::tree::ElementAction::SetValue
        ]
    );
    // Its value, the text that it shows.
    assert_eq!(meaning.value.as_deref(), Some("1"));
    let (ui, _, field, button) = interface(Element::text_area("two\nlines").style(style));
    let meaning = ui.meaning_of(field).expect("a field means something");
    assert_eq!(meaning.role, uwui::tree::Role::MultilineTextInput);
    assert_eq!(meaning.value.as_deref(), Some("two\nlines"));
    assert_eq!(ui.meaning_of(button).expect("a button").value, None);
}

#[test]
fn a_program_that_gives_back_each_change_keeps_what_the_user_is_typing() {
    // A program that mirrors what it reads into the field it builds, as an inspector does.
    let (mut ui, root, field, _) = interface(Element::number_field(1.05, 0.1).style(style));
    let mut mirrored = 1.05;
    let build = |ui: &mut Ui, revision: u64, value: f64| {
        ui.build(root, revision, |children| {
            children.add(
                "field",
                Element::number_field(value, 0.1).style(style),
                |_| {},
            );
            children.add("button", Element::button("").style(style), |_| {});
        });
        ui.frame(TargetId::MAIN);
    };
    ui.set_focus(Some(field));
    ui.key(&named(NamedKey::End));
    ui.key(&named(NamedKey::Backspace));
    assert_eq!(ui.field_text(field), Some("1.0"));
    for action in ui.take_actions() {
        if let ActionKind::Changed(FieldValue::Number(number)) = action.kind {
            mirrored = number;
        }
    }
    assert_eq!(mirrored, 1.0);
    build(&mut ui, 1, mirrored);
    assert_eq!(ui.field_text(field), Some("1.0"), "the user's own spelling");
    type_text(&mut ui, "7");
    assert_eq!(ui.field_text(field), Some("1.07"));
    // The same while an input method composes: the text given back is the text without it.
    let (mut ui, root, field, _) = interface(Element::text_field("hello").style(style));
    let build = |ui: &mut Ui, revision: u64, text: &str| {
        ui.build(root, revision, |children| {
            children.add("field", Element::text_field(text).style(style), |_| {});
            children.add("button", Element::button("").style(style), |_| {});
        });
        ui.frame(TargetId::MAIN);
    };
    ui.set_focus(Some(field));
    chord(&mut ui, control(), &typed("a"));
    ui.ime(&preedit("に"));
    assert_eq!(ui.field_text(field), Some("に"));
    build(&mut ui, 1, "");
    assert_eq!(ui.field_text(field), Some("に"), "the composition kept");
    ui.ime(&Ime::Commit("日".to_owned()));
    assert_eq!(ui.field_text(field), Some("日"));
}

#[test]
fn a_field_of_single_precision_shows_an_f32_shortest_and_keeps_what_was_committed() {
    // A program that holds the number in an `f32`, as most components do.
    let held = f64::from(0.3f32);
    let (mut ui, root, field, _) = interface(
        Element::number_field(held, 0.1)
            .style(style)
            .single_precision(),
    );
    assert_eq!(ui.field_text(field), Some("0.3"));
    let build = |ui: &mut Ui, revision: u64, value: f64| {
        ui.build(root, revision, |children| {
            let element = Element::number_field(value, 0.1)
                .style(style)
                .single_precision();
            children.add("field", element, |_| {});
            children.add("button", Element::button("").style(style), |_| {});
        });
        ui.frame(TargetId::MAIN);
    };
    ui.set_focus(Some(field));
    chord(&mut ui, control(), &typed("a"));
    type_text(&mut ui, "0.1");
    ui.key(&named(NamedKey::Enter));
    assert_eq!(
        values(&mut ui).last().map(String::as_str),
        Some("committed 0.1")
    );
    // Given back as the `f32` that holds it, it keeps the text committed.
    build(&mut ui, 1, f64::from(0.1f32));
    assert_eq!(ui.field_text(field), Some("0.1"));
    // A number that the `f32` cannot hold whole shows what the program kept of it.
    chord(&mut ui, control(), &typed("a"));
    type_text(&mut ui, "0.123456789");
    ui.key(&named(NamedKey::Enter));
    build(
        &mut ui,
        2,
        f64::from("0.123456789".parse::<f32>().expect("a number")),
    );
    assert_eq!(ui.field_text(field), Some("0.12345679"));
    // A field of double precision shows the `f64` whole.
    let (ui, _, field, _) = interface(Element::number_field(held, 0.1).style(style));
    assert_eq!(ui.field_text(field), Some("0.30000001192092896"));
}

#[test]
fn a_press_that_reaches_no_element_takes_the_focus_away_and_commits() {
    let (mut ui, _, field, _) = interface(Element::text_field("").style(style));
    ui.set_focus(Some(field));
    type_text(&mut ui, "typed");
    ui.take_actions();
    // Over nothing: the press is the game's, and the field commits.
    ui.pointer_moved(300.0, 250.0);
    assert!(!ui.pointer_button(MouseButton::Left, ButtonState::Pressed));
    assert_eq!(ui.focus(), None);
    assert_eq!(values(&mut ui), [r#"committed "typed""#]);
    assert!(!ui.key(&typed("w")), "the keys are the game's again");
    assert_eq!(ui.field_text(field), Some("typed"));
}

#[test]
fn the_caret_stays_within_a_field_whose_text_is_pushed_to_its_end() {
    let aligned =
        Element::text_field("").style(|s| style(s).text_align(uwui::text::Alignment::End));
    let (mut ui, _, field, _) = interface(aligned);
    let rect = ui.rect(field).expect("drawn");
    ui.set_focus(Some(field));
    // The caret's box as the input method was last told it: none told, it stayed where it was.
    let within = |ui: &mut Ui, told: &mut Option<uwui::Rect>| {
        if let Some(caret) = ui.outputs(TargetId::MAIN).input_area {
            *told = Some(caret);
        }
        let caret = told.expect("a caret told as the field took the focus");
        assert!(
            caret.x >= rect.x && caret.x + caret.width <= rect.x + rect.width,
            "{caret:?} within {rect:?}"
        );
    };
    let mut told = None;
    within(&mut ui, &mut told);
    type_text(&mut ui, "end");
    within(&mut ui, &mut told);
    type_text(&mut ui, &"wide ".repeat(20));
    within(&mut ui, &mut told);
    // Hebrew, which starts on the right, with its caret at its start.
    let (mut ui, _, field, _) = interface(Element::text_field("שלום").style(style));
    ui.set_focus(Some(field));
    ui.key(&named(NamedKey::Home));
    let mut told = None;
    within(&mut ui, &mut told);
    assert!(ui.field_text(field).is_some());
}

#[test]
fn a_field_takes_the_keys_that_type_through_an_input_method_without_text_of_their_own() {
    let (mut ui, _, field, _) = interface(Element::text_field("").style(style));
    ui.set_focus(Some(field));
    // The key with which an input method begins to compose on Windows, before it says so, and a
    // dead key, which the key after it combines with: taken, and typing nothing of their own.
    let mut unnamed = named(NamedKey::F13);
    unnamed.logical = Key::Unidentified;
    assert!(ui.key(&unnamed));
    let mut dead = named(NamedKey::F13);
    dead.logical = Key::Dead(Some('^'));
    assert!(ui.key(&dead));
    assert_eq!(ui.field_text(field), Some(""));
    assert!(values(&mut ui).is_empty());
    // Without a field, they are the game's.
    ui.set_focus(None);
    assert!(!ui.key(&unnamed));
    assert!(!ui.key(&dead));
}

#[test]
fn a_drag_cut_short_by_another_press_commits_what_it_gave() {
    let (mut ui, _, field, _) = interface(Element::number_field(1.0, 0.5).style(style));
    ui.pointer_moved(100.0, 15.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_moved(110.0, 15.0);
    assert_eq!(ui.field_text(field), Some("6"));
    ui.take_actions();
    // A press without the release of the one before: the drag commits what it gave.
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    assert_eq!(values(&mut ui), ["committed 6"]);
}

#[test]
fn a_value_set_replaces_what_the_field_holds_as_one_edit_then_commits() {
    let (mut ui, _, field, button) = interface(Element::text_field("old").style(style));
    ui.set_focus(Some(button));
    assert!(ui.set_value(field, "new\ntext"));
    // A line break, in a field of one line, as a space; the focus where it was.
    assert_eq!(ui.field_text(field), Some("new text"));
    assert_eq!(
        values(&mut ui),
        ["changed \"new text\"", "committed \"new text\""]
    );
    assert_eq!(ui.focus(), Some(button));
    // One edit, which the field's undo takes back.
    ui.set_focus(Some(field));
    assert!(chord(&mut ui, control(), &typed("z")));
    assert_eq!(ui.field_text(field), Some("old"));
    // What an input method composes goes first.
    ui.ime(&Ime::Preedit {
        text: "かな".to_owned(),
        cursor: None,
    });
    ui.take_actions();
    assert!(ui.set_value(field, "set"));
    assert_eq!(ui.field_text(field), Some("set"));
    assert_eq!(values(&mut ui), ["changed \"set\"", "committed \"set\""]);
    // A field of several lines keeps its line breaks.
    let (mut ui, _, area, _) = interface(Element::text_area("").style(style));
    assert!(ui.set_value(area, "a\nb"));
    assert_eq!(ui.field_text(area), Some("a\nb"));
}

#[test]
fn a_value_set_is_refused_where_a_person_could_not_type_it() {
    let (mut ui, _, field, button) = interface(Element::number_field(1.0, 1.0).style(style));
    // A text that reads as no number, or as none finite: the field keeps its number.
    assert!(!ui.set_value(field, "two"));
    assert!(!ui.set_value(field, "inf"));
    assert_eq!(ui.field_text(field), Some("1"));
    assert!(ui.take_actions().is_empty());
    assert!(ui.set_value(field, " 2.50 "));
    assert_eq!(values(&mut ui), ["changed 2.5", "committed 2.5"]);
    // An element that is no field, and a disabled field.
    assert!(!ui.set_value(button, "text"));
    let mut state = ui.state(field).expect("a field");
    state.disabled = true;
    ui.set_state(field, state);
    assert!(!ui.set_value(field, "3"));
    assert_eq!(
        ui.meaning_of(field).expect("a field").actions,
        [],
        "a disabled field takes nothing"
    );
}

#[test]
fn a_selection_set_by_bytes_moves_the_caret_and_selects() {
    let (mut ui, _, field, button) = interface(Element::text_field("héllo world").style(style));
    assert!(!ui.select_text(button, 0, 0), "a button holds no text");
    ui.set_focus(Some(field));
    // Inside `é`, moved back to its start; past the end, kept at the end.
    assert!(ui.select_text(field, 2, 100));
    ui.key(&named(NamedKey::Backspace));
    assert_eq!(ui.field_text(field), Some("h"));
    assert!(ui.select_text(field, 1, 1));
    type_text(&mut ui, "i");
    assert_eq!(ui.field_text(field), Some("hi"));
}

#[test]
fn an_empty_field_shows_its_placeholder_in_its_quieter_color_until_it_holds_text() {
    let field = Element::text_field("")
        .style(|s| style(s).track_color(slime_color::LinearColor::rgba(0.5, 0.5, 0.5, 1.0)))
        .placeholder("Search entities");
    let (mut ui, _, field, _) = interface(field);
    let placeholder_drawn = |ui: &mut Ui| {
        let (list, _) = ui.frame(TargetId::MAIN);
        list.items().iter().any(|item| {
            matches!(
                &item.primitive,
                uwui::display::Primitive::Text(text)
                    if text.layout.shown() == "Search entities"
                        && text.color == slime_color::LinearColor::rgba(0.5, 0.5, 0.5, 1.0)
            )
        })
    };
    assert!(placeholder_drawn(&mut ui));
    let meaning = ui.meaning_of(field).expect("drawn");
    assert_eq!(meaning.placeholder.as_deref(), Some("Search entities"));
    assert_eq!(meaning.value.as_deref(), Some(""));
    // Focused, it still shows; once it holds a character, no more.
    ui.set_focus(Some(field));
    assert!(placeholder_drawn(&mut ui));
    type_text(&mut ui, "t");
    assert!(!placeholder_drawn(&mut ui));
}

/// The texts that the frame of `ui` draws.
fn drawn_texts(ui: &mut Ui) -> Vec<String> {
    let (list, _) = ui.frame(TargetId::MAIN);
    list.items()
        .iter()
        .filter_map(|item| match &item.primitive {
            Primitive::Text(text) => Some(text.layout.shown().to_owned()),
            _ => None,
        })
        .collect()
}

/// The mask of `count` characters.
fn mask(count: usize) -> String {
    std::iter::repeat_n(uwui::tree::MASK, count).collect()
}

#[test]
fn a_secret_field_draws_its_mask_and_edits_the_text_under_it() {
    let (mut ui, _, field, _) = interface(Element::secret_field("").style(style));
    ui.set_focus(Some(field));
    // Characters of two bytes, which the mask's three-byte characters do not line up with.
    type_text(&mut ui, "pässwörd");
    assert_eq!(ui.field_text(field), Some("pässwörd"));
    let texts = drawn_texts(&mut ui);
    assert!(texts.contains(&mask(8)), "{texts:?}");
    assert!(!texts.iter().any(|text| text.contains('p')), "{texts:?}");
    // The selection, on the mask, takes the characters under it.
    ui.key(&named(NamedKey::Home));
    for _ in 0..2 {
        chord(&mut ui, shift(), &named(NamedKey::ArrowRight));
    }
    type_text(&mut ui, "X");
    assert_eq!(ui.field_text(field), Some("Xsswörd"));
    ui.key(&named(NamedKey::End));
    ui.key(&named(NamedKey::ArrowLeft));
    ui.key(&named(NamedKey::Backspace));
    assert_eq!(
        ui.field_text(field),
        Some("Xsswöd"),
        "the character before the caret"
    );
    ui.key(&named(NamedKey::Delete));
    assert_eq!(ui.field_text(field), Some("Xsswö"));
    // A word is the whole secret: its words would tell what it holds.
    chord(&mut ui, control(), &named(NamedKey::ArrowLeft));
    type_text(&mut ui, "Y");
    assert_eq!(ui.field_text(field), Some("YXsswö"));
    chord(&mut ui, control(), &named(NamedKey::Delete));
    assert_eq!(ui.field_text(field), Some("Y"));
    // The pointer places the caret on the mask, past its end here.
    type_text(&mut ui, "ü");
    ui.pointer_moved(190.0, 15.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
    type_text(&mut ui, "z");
    assert_eq!(ui.field_text(field), Some("Yüz"));
    chord(&mut ui, control(), &named(NamedKey::Backspace));
    assert_eq!(ui.field_text(field), Some(""));
    // The program reads it as any field's.
    type_text(&mut ui, "ok");
    ui.take_actions();
    ui.key(&named(NamedKey::Enter));
    assert_eq!(values(&mut ui), [r#"committed "ok""#]);
}

#[test]
fn a_secret_field_keeps_no_undo_and_copies_nothing() {
    let (mut ui, root, field, _) = interface(Element::secret_field("secret").style(style));
    let mut board = None;
    ui.set_focus(Some(field));
    let key = |ui: &mut Ui, board: &mut Option<String>, letter: &str| {
        chord(ui, control(), &typed(letter));
        let _ = ui.serve_clipboard(board);
    };
    key(&mut ui, &mut board, "a");
    key(&mut ui, &mut board, "c");
    assert_eq!(board, None, "nothing copied");
    key(&mut ui, &mut board, "x");
    assert_eq!(board, None, "nothing cut");
    assert_eq!(ui.field_text(field), Some("secret"), "nothing deleted");
    // It takes a paste, which no undo gives back.
    board = Some("pasted".to_owned());
    key(&mut ui, &mut board, "v");
    assert_eq!(ui.field_text(field), Some("pasted"));
    key(&mut ui, &mut board, "z");
    assert_eq!(ui.field_text(field), Some("pasted"));
    // A field of text made secret under its key forgets its undo.
    let build = |ui: &mut Ui, revision: u64, field: Element| {
        ui.build(root, revision, |children| {
            children.add("field", field.style(style), |_| {});
            children.add("button", Element::button("").style(style), |_| {});
        });
        ui.frame(TargetId::MAIN);
    };
    build(&mut ui, 1, Element::text_field(""));
    key(&mut ui, &mut board, "a");
    type_text(&mut ui, "abc");
    build(&mut ui, 2, Element::secret_field(""));
    assert_eq!(ui.field_text(field), Some("abc"), "the same field");
    key(&mut ui, &mut board, "z");
    assert_eq!(ui.field_text(field), Some("abc"), "no undo kept");
    assert!(drawn_texts(&mut ui).contains(&mask(3)));
}

#[test]
fn a_secret_field_is_read_as_its_mask_and_asked_nothing() {
    let field = Element::secret_field("hunter")
        .style(style)
        .role(uwui::tree::Role::TextInput)
        .named("password");
    let (mut ui, _, field, _) = interface(field);
    ui.set_focus(Some(field));
    let meaning = ui.meaning_of(field).expect("a field means something");
    assert_eq!(
        meaning.role,
        uwui::tree::Role::PasswordInput,
        "whatever role its builder gives it"
    );
    assert_eq!(meaning.value, Some(mask(6)));
    assert!(ui.field_runs(field).is_none(), "no runs of its text");
    let query = uwui::host::TextQuery {
        before: 10,
        after: 10,
        unit: uwui::host::TextUnit::Utf8,
        composition: true,
    };
    assert!(ui.text_around(TargetId::MAIN, query).is_none());
    assert!(
        ui.range_box(TargetId::MAIN, 0..1, uwui::host::TextUnit::Utf8)
            .is_none()
    );
    let rect = ui.rect(field).expect("drawn");
    assert!(
        ui.character_at(
            TargetId::MAIN,
            rect.x + 5.0,
            rect.y + rect.height / 2.0,
            uwui::host::TextUnit::Utf8
        )
        .is_none()
    );
}

#[test]
fn a_field_removed_while_it_holds_what_the_person_typed_commits_it() {
    let (mut ui, root, field, _) = interface(Element::text_field("").style(style));
    let build = |ui: &mut Ui, revision: u64, field: Option<Element>| {
        ui.build(root, revision, |children| {
            if let Some(field) = field {
                children.add("field", field.style(style), |_| {});
            }
            children.add("button", Element::button("").style(style), |_| {});
        });
        ui.frame(TargetId::MAIN);
    };
    ui.set_focus(Some(field));
    type_text(&mut ui, "typed");
    ui.take_actions();
    build(&mut ui, 1, None);
    let actions = ui.take_actions();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].element, Some(field), "the field that went");
    assert_eq!(
        actions[0].kind,
        ActionKind::Committed(FieldValue::Text("typed".to_owned()))
    );
    assert_eq!(ui.focus(), None);
    // Unchanged since its last commit: nothing.
    build(&mut ui, 2, Some(Element::text_field("")));
    build(&mut ui, 3, None);
    assert!(values(&mut ui).is_empty());
    // Made another kind under its key.
    build(&mut ui, 4, Some(Element::text_field("")));
    let field = ui.element_by_path("main/field").expect("built");
    ui.set_focus(Some(field));
    type_text(&mut ui, "more");
    ui.take_actions();
    build(&mut ui, 5, Some(Element::button("")));
    assert_eq!(values(&mut ui), [r#"committed "more""#]);
    // A field of numbers whose text reads as no number gives none.
    build(&mut ui, 6, Some(Element::number_field(1.0, 1.0)));
    let field = ui.element_by_path("main/field").expect("built");
    ui.set_focus(Some(field));
    chord(&mut ui, control(), &typed("a"));
    type_text(&mut ui, "x");
    ui.take_actions();
    build(&mut ui, 7, None);
    assert!(values(&mut ui).is_empty());
    // Inside a box that goes.
    ui.build(root, 8, |children| {
        children.add("box", Element::container(), |children| {
            children.add("field", Element::text_field("").style(style), |_| {});
        });
    });
    ui.frame(TargetId::MAIN);
    let field = ui.element_by_path("main/box/field").expect("built");
    ui.set_focus(Some(field));
    type_text(&mut ui, "deep");
    ui.take_actions();
    build(&mut ui, 9, None);
    assert_eq!(values(&mut ui), [r#"committed "deep""#]);
}

#[test]
fn a_field_takes_back_what_the_person_typed_in_another_as_their_own() {
    let (mut ui, _, field, button) = interface(Element::text_field("given").style(style));
    ui.set_focus(Some(field));
    assert!(ui.restore_typed(field, "typed before"));
    assert_eq!(ui.field_text(field), Some("typed before"));
    assert_eq!(values(&mut ui), [r#"changed "typed before""#]);
    type_text(&mut ui, "!");
    ui.take_actions();
    ui.key(&named(NamedKey::Enter));
    assert_eq!(values(&mut ui), [r#"committed "typed before!""#]);
    // The same text as it holds is still the person's, which Enter commits.
    assert!(ui.restore_typed(field, "typed before!"));
    ui.take_actions();
    ui.key(&named(NamedKey::Enter));
    assert_eq!(values(&mut ui), [r#"committed "typed before!""#]);
    assert!(!ui.restore_typed(button, "text"), "no field");
}

#[test]
fn a_secret_field_takes_a_composition_whose_cursor_falls_inside_a_character() {
    let (mut ui, _, field, _) = interface(Element::secret_field("").style(style));
    ui.set_focus(Some(field));
    let preedit = |text: &str, cursor| Ime::Preedit {
        text: text.to_owned(),
        cursor: Some((cursor, cursor)),
    };
    // Byte 1 falls inside `é`: the caret goes to its start, and nothing panics.
    assert!(ui.ime(&preedit("é", 1)));
    assert_eq!(ui.field_text(field), Some("é"));
    assert!(drawn_texts(&mut ui).contains(&mask(1)));
    assert!(ui.ime(&Ime::Commit("éa".to_owned())));
    assert_eq!(ui.field_text(field), Some("éa"));
    // A plain field takes the same cursor the same way.
    let (mut ui, _, field, _) = interface(Element::text_field("").style(style));
    ui.set_focus(Some(field));
    assert!(ui.ime(&preedit("é", 1)));
    assert_eq!(ui.field_text(field), Some("é"));
    let query = uwui::host::TextQuery {
        before: 10,
        after: 10,
        unit: uwui::host::TextUnit::Utf8,
        composition: true,
    };
    let around = ui.text_around(TargetId::MAIN, query).expect("a field");
    assert_eq!(around.focus, 0, "the caret at the start of `é`");
}

#[test]
fn a_secret_field_made_plain_shows_its_text_and_undoes_what_follows() {
    let (mut ui, root, field, _) = interface(Element::secret_field("").style(style));
    let build = |ui: &mut Ui, revision: u64, field: Element| {
        ui.build(root, revision, |children| {
            children.add("field", field.style(style), |_| {});
            children.add("button", Element::button("").style(style), |_| {});
        });
        ui.frame(TargetId::MAIN);
    };
    ui.set_focus(Some(field));
    type_text(&mut ui, "abc");
    build(&mut ui, 1, Element::text_field(""));
    assert_eq!(ui.field_text(field), Some("abc"), "the same field");
    assert!(drawn_texts(&mut ui).contains(&"abc".to_owned()));
    // The caret stays at its end, and the typing that follows is undone whole, apart from the
    // secret's, which kept no undo.
    type_text(&mut ui, "d");
    assert_eq!(ui.field_text(field), Some("abcd"));
    chord(&mut ui, control(), &typed("z"));
    assert_eq!(ui.field_text(field), Some("abc"));
}
