//! What the editor tells and finds, without a GPU (`docs/adr/0151-rich-widgets.md`): the chords of
//! commands and the shortcuts by scope; the palette of commands, which finds commands by what is
//! typed and gives the chosen one as a shortcut's command, its field's text kept from the program;
//! the sheet of shortcuts; notifications, stacked at the window's bottom end, gone after their
//! kind's time unless the pointer rests on them, their buttons giving commands.

use std::time::Duration;

use uwui::action::ActionKind;
use uwui::declaration::{Actions, Call, Declaration, Parameter, Value};
use uwui::host::TargetSize;
use uwui::host::{Person, TargetId};
use uwui::input::{ButtonState, Key, KeyCode, KeyEvent, MouseButton, NamedKey};
use uwui::shortcuts::{Platform, Shortcuts};
use uwui::text::Fonts;
use uwui::theme::StyleSheet;
use uwui::time::{FrameShown, Instant};
use uwui::tree::{
    Element, ElementId, LayoutDirection, Notification, NotificationKind, Role, RootSettings, Ui,
};

const KEYS: &str = r#"
scope global {
    Primary+S save
    Primary+Shift+P palette
    F1 shortcuts
}

scope viewport {
    G grid
}
"#;

/// An interface of 800 by 600 whose font is the tests' Noto Sans, its shortcuts [`KEYS`].
fn interface() -> (Ui, ElementId) {
    let path = format!("{}/tests/fonts/NotoSans.ttf", env!("CARGO_MANIFEST_DIR"));
    let mut fonts = Fonts::new();
    fonts
        .register(std::fs::read(path).expect("the test font"))
        .expect("a font");
    let mut ui = Ui::new(fonts);
    ui.set_platform(Platform::Linux);
    let declared = ACTIONS.map(|(name, label)| {
        let action = Declaration::new(name, label, "test");
        action.described("A test's.").for_agents()
    });
    ui.set_actions(Actions::new(declared).expect("a set of actions"));
    ui.set_shortcuts(&[Shortcuts::from_text("test.keys", KEYS)])
        .expect("valid shortcuts");
    // Every element in the tests' font, what the interface builds for itself too.
    let sheet = StyleSheet::from_text(
        "test.style",
        "everything {\n    select\n    text { style { fonts \"Noto Sans\"; }; }\n}\n",
    );
    ui.set_style(&[sheet], &[]).expect("a valid sheet");
    ui.set_target_size(
        uwui::host::TargetId::MAIN,
        TargetSize::new([800, 600], 1.0).expect("a size"),
    );
    let settings = RootSettings {
        direction: LayoutDirection::LeftToRight,
        modal: false,
        target: uwui::host::TargetId::MAIN,
        person: false,
    };
    let root = ui.add_root("main", settings, |s| s.fonts(vec!["Noto Sans".to_owned()]));
    ui.frame(TargetId::MAIN);
    (ui, root)
}

/// The names and the labels of the program's actions.
const ACTIONS: [(&str, &str); 8] = [
    ("save", "Save the level"),
    ("statistics", "Show the statistics"),
    ("grid", "Snap to the grid"),
    ("quit", "Quit"),
    ("palette", "Find a command"),
    ("shortcuts", "Show the shortcuts"),
    ("cook", "Cook"),
    ("save-all", "Save every level"),
];

/// The call of the action `name`, one of [`ACTIONS`].
fn call(ui: &Ui, name: &str) -> Call {
    ui.actions().bare_call(name).expect("a declared action")
}

/// The first four of [`ACTIONS`], as the palette takes them.
fn commands(ui: &Ui) -> Vec<(String, Call)> {
    ACTIONS[..4]
        .iter()
        .map(|&(name, label)| (label.to_owned(), call(ui, name)))
        .collect()
}

/// Has `ui`'s program declare sixty actions, in place of its own.
fn declare_sixty(ui: &mut Ui) {
    let sixty = (0..60).map(|number| {
        let label = format!("Command number {number}");
        Declaration::new(format!("command-{number}"), label, "test")
    });
    ui.set_actions(Actions::new(sixty).expect("a set of actions"));
}

fn key(ui: &mut Ui, logical: Key, text: Option<&str>) {
    ui.key(&KeyEvent {
        physical: KeyCode::Unidentified,
        logical,
        text: text.map(str::to_owned),
        state: ButtonState::Pressed,
        repeat: false,
    });
    ui.frame(TargetId::MAIN);
}

fn type_text(ui: &mut Ui, text: &str) {
    for character in text.chars() {
        key(
            ui,
            Key::Character(character.to_string()),
            Some(&character.to_string()),
        );
    }
}

/// The names of the palette's rows, as they show.
fn rows(ui: &Ui) -> Vec<String> {
    let Some(list) = ui.element_by_path("palette/palette/commands") else {
        return Vec::new();
    };
    ui.children(list)
        .iter()
        .filter_map(|&row| ui.meaning_of(row))
        .map(|meaning| meaning.name)
        .collect()
}

fn actions(ui: &mut Ui) -> Vec<ActionKind> {
    ui.take_actions()
        .into_iter()
        .map(|action| action.kind)
        .collect()
}

/// The names of the actions that the program is to run, nothing else having been given.
fn runs(ui: &mut Ui) -> Vec<String> {
    actions(ui)
        .into_iter()
        .map(|kind| match kind {
            ActionKind::Run(call) => call.name().to_owned(),
            other => format!("{other:?}"),
        })
        .collect()
}

#[test]
fn a_commands_chord_and_the_shortcuts_by_scope() {
    let (ui, _) = interface();
    assert_eq!(ui.command_chord("save").as_deref(), Some("Ctrl+S"));
    assert_eq!(ui.command_chord("palette").as_deref(), Some("Ctrl+Shift+P"));
    assert_eq!(ui.command_chord("grid").as_deref(), Some("G"));
    assert_eq!(ui.command_chord("quit"), None);
    let scopes = ui.shortcuts();
    assert_eq!(scopes[0].0, "global");
    assert_eq!(scopes[0].1[0], ("Ctrl+S".to_owned(), "save".to_owned()));
    assert_eq!(
        scopes[1],
        (
            "viewport".to_owned(),
            vec![("G".to_owned(), "grid".to_owned())]
        )
    );
}

#[test]
fn the_palette_finds_commands_by_what_is_typed_and_gives_the_chosen_one() {
    let (mut ui, _) = interface();
    let found = commands(&ui);
    ui.open_palette_of("Type a command", found);
    ui.frame(TargetId::MAIN);
    assert!(ui.palette_open());
    let field = ui
        .element_by_path("palette/palette/search")
        .expect("its field");
    assert_eq!(ui.focus(), Some(field));
    assert_eq!(rows(&ui).len(), 4, "every command, with nothing typed");
    // Each row shows its command's chord.
    let first = ui
        .element_by_path("palette/palette/commands/#0")
        .expect("a row");
    assert!(matches!(
        ui.element(first).map(|element| &element.kind),
        Some(uwui::tree::Kind::MenuItem { shortcut, .. }) if shortcut == "Ctrl+S"
    ));
    type_text(&mut ui, "stat");
    assert_eq!(rows(&ui), ["Show the statistics"]);
    // What the field holds is the palette's: the program reads none of it.
    assert!(actions(&mut ui).is_empty());
    key(&mut ui, Key::Named(NamedKey::Enter), None);
    assert_eq!(runs(&mut ui), ["statistics"]);
    assert!(!ui.palette_open());
}

#[test]
fn the_arrows_choose_a_press_gives_and_escape_closes_the_palette() {
    let (mut ui, _) = interface();
    let found = commands(&ui);
    ui.open_palette_of("Type a command", found);
    ui.frame(TargetId::MAIN);
    key(&mut ui, Key::Named(NamedKey::ArrowDown), None);
    key(&mut ui, Key::Named(NamedKey::ArrowDown), None);
    let chosen = ui
        .element_by_path("palette/palette/commands/#2")
        .expect("a row");
    assert!(ui.state(chosen).expect("there").selected);
    key(&mut ui, Key::Named(NamedKey::ArrowUp), None);
    key(&mut ui, Key::Named(NamedKey::ArrowUp), None);
    key(&mut ui, Key::Named(NamedKey::ArrowUp), None);
    let last = ui
        .element_by_path("palette/palette/commands/#3")
        .expect("a row");
    assert!(ui.state(last).expect("there").selected, "around");
    // A press on a row gives its command.
    let rect = ui.rect(chosen).expect("laid out");
    ui.pointer_moved(rect.x + 10.0, rect.y + rect.height / 2.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
    ui.frame(TargetId::MAIN);
    assert_eq!(runs(&mut ui), ["grid"]);
    // Escape closes it, giving nothing.
    let found = commands(&ui);
    ui.open_palette_of("Type a command", found);
    ui.frame(TargetId::MAIN);
    key(&mut ui, Key::Named(NamedKey::Escape), None);
    assert!(!ui.palette_open());
    assert!(actions(&mut ui).is_empty());
}

#[test]
fn the_palette_scrolls_past_its_height_and_keeps_the_chosen_command_in_sight() {
    let (mut ui, _) = interface();
    declare_sixty(&mut ui);
    ui.open_palette("Type a command");
    ui.frame(TargetId::MAIN);
    assert_eq!(rows(&ui).len(), 60, "every command found, not twelve");
    let list = ui
        .element_by_path("palette/palette/commands")
        .expect("its rows");
    let view = ui.rect(list).expect("laid out");
    assert!(view.height < 600.0, "within the window: {view:?}");
    let inside = |ui: &Ui, row: ElementId| {
        let rect = ui.rect(row).expect("laid out");
        rect.y >= view.y - 0.5 && rect.y + rect.height <= view.y + view.height + 0.5
    };
    for _ in 0..45 {
        key(&mut ui, Key::Named(NamedKey::ArrowDown), None);
    }
    let chosen = ui
        .element_by_path("palette/palette/commands/#45")
        .expect("a row");
    assert!(ui.state(chosen).expect("there").selected);
    assert!(inside(&ui, chosen), "scrolled to the chosen one");
    let first = ui
        .element_by_path("palette/palette/commands/#0")
        .expect("a row");
    assert!(!inside(&ui, first), "the first scrolled out of sight");
    // Back up to the first, in sight again.
    for _ in 0..45 {
        key(&mut ui, Key::Named(NamedKey::ArrowUp), None);
    }
    assert!(inside(&ui, first), "back to the first");
    // Up past the first goes around to the last, scrolled to.
    key(&mut ui, Key::Named(NamedKey::ArrowUp), None);
    let last = ui
        .element_by_path("palette/palette/commands/#59")
        .expect("a row");
    assert!(ui.state(last).expect("there").selected);
    assert!(inside(&ui, last), "around to the last, in sight");
    // Down from the first, a frame after each key, until the chosen row is the last in sight.
    key(&mut ui, Key::Named(NamedKey::ArrowDown), None);
    let row = |ui: &Ui, place: usize| {
        ui.element_by_path(&format!("palette/palette/commands/#{place}"))
            .expect("a row")
    };
    let mut chosen = 0;
    while inside(&ui, row(&ui, chosen + 1)) {
        key(&mut ui, Key::Named(NamedKey::ArrowDown), None);
        chosen += 1;
    }
    // Two keys before a frame scroll to the second one's row, no further.
    for _ in 0..2 {
        ui.key(&KeyEvent {
            physical: KeyCode::Unidentified,
            logical: Key::Named(NamedKey::ArrowDown),
            text: None,
            state: ButtonState::Pressed,
            repeat: false,
        });
    }
    ui.frame(TargetId::MAIN);
    chosen += 2;
    assert!(ui.state(row(&ui, chosen)).expect("there").selected);
    assert!(inside(&ui, row(&ui, chosen)), "the chosen one in sight");
    let shown = ui.rect(row(&ui, chosen)).expect("laid out");
    assert!(
        (shown.y + shown.height - (view.y + view.height)).abs() < 0.5,
        "the chosen one at the bottom, scrolled no further: {shown:?} in {view:?}"
    );
    key(&mut ui, Key::Named(NamedKey::Enter), None);
    assert_eq!(runs(&mut ui), [format!("command-{chosen}")]);
}

#[test]
fn a_layer_laid_out_from_right_to_left_keeps_its_rows_within_it_as_it_scrolls() {
    let (mut ui, root) = interface();
    let rtl = RootSettings {
        direction: LayoutDirection::RightToLeft,
        ..ui.root_settings(root).expect("a root")
    };
    ui.set_root(root, rtl);
    declare_sixty(&mut ui);
    ui.open_palette("Type a command");
    ui.frame(TargetId::MAIN);
    let palette = ui.element_by_path("palette").expect("the palette's layer");
    let list = ui
        .element_by_path("palette/palette/commands")
        .expect("its rows");
    // Scrolled alone, its rows placed again without the layer laid out again.
    ui.scroll_to(list, [0.0, 200.0]);
    ui.frame(TargetId::MAIN);
    let layer = ui.rect(palette).expect("laid out");
    for &row in ui.children(list) {
        let rect = ui.rect(row).expect("laid out");
        assert!(
            rect.x >= layer.x - 0.5 && rect.x + rect.width <= layer.x + layer.width + 0.5,
            "a row within its layer: {rect:?} in {layer:?}"
        );
    }
}

#[test]
fn the_sheet_lists_the_shortcuts_by_scope_and_escape_closes_it() {
    let (mut ui, _) = interface();
    ui.open_shortcut_sheet("Keyboard shortcuts");
    ui.frame(TargetId::MAIN);
    let sheet = ui.element_by_path("shortcuts/sheet").expect("the sheet");
    let meaning = ui.meaning_of(sheet).expect("drawn");
    assert_eq!(
        (meaning.role, meaning.name.as_str()),
        (Role::Dialog, "Keyboard shortcuts")
    );
    let save = ui
        .element_by_path("shortcuts/sheet/shortcuts/0 Ctrl+S/name")
        .expect("the row of save");
    assert_eq!(ui.meaning_of(save).expect("drawn").name, "Save the level");
    // A command that no name is given for shows as it is.
    assert!(
        ui.element_by_path("shortcuts/sheet/shortcuts/0 F1/name")
            .is_some()
    );
    key(&mut ui, Key::Named(NamedKey::Escape), None);
    assert!(ui.element_by_path("shortcuts/sheet").is_none());
}

#[test]
fn notifications_stack_at_the_bottom_end_and_go_after_their_kinds_time() {
    let mut at = Instant::ZERO;
    let (mut ui, _) = interface();
    let saved = ui.notify(Notification {
        kind: NotificationKind::Success,
        text: "Level saved".to_owned(),
        ..Notification::default()
    });
    let failed = ui.notify(Notification {
        kind: NotificationKind::Error,
        text: "A texture is missing".to_owned(),
        ..Notification::default()
    });
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert!(stats.animating, "a notification waits for its time");
    // The success's five seconds, the error staying until it is closed; no frame needed meanwhile.
    assert_eq!(
        ui.next_frame_due(TargetId::MAIN),
        Some(Instant::ZERO + Duration::from_secs(5))
    );
    assert!(!ui.needs_frame(TargetId::MAIN));
    at += Duration::from_secs(2);
    ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(at));
    assert_eq!(
        ui.next_frame_due(TargetId::MAIN),
        Some(at + Duration::from_secs(3))
    );
    let stack = ui
        .element_by_path("notifications/notifications")
        .expect("the stack");
    let rect = ui.rect(stack).expect("laid out");
    assert_eq!(rect.x + rect.width, 800.0 - 16.0);
    assert_eq!(rect.y + rect.height, 600.0 - 16.0);
    let card = ui
        .element_by_path(&format!("notifications/notifications/#{}", 0))
        .expect("the first");
    let meaning = ui.meaning_of(card).expect("drawn");
    assert_eq!(
        (meaning.role, meaning.name.as_str()),
        (Role::Status, "Level saved")
    );
    // Five seconds on: the success goes, the error stays.
    at += Duration::from_secs(6);
    ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(at));
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.notifications(), [failed]);
    assert!(!ui.close_notification(saved));
    assert!(ui.close_notification(failed));
    ui.frame(TargetId::MAIN);
    assert!(ui.element_by_path("notifications/notifications").is_none());
}

#[test]
fn the_pointer_resting_keeps_a_notification_and_its_buttons_give_commands() {
    let mut at = Instant::ZERO;
    let (mut ui, _) = interface();
    let cooking = ui.notify(Notification {
        kind: NotificationKind::Information,
        text: "3 textures to cook".to_owned(),
        buttons: vec![("Cook".to_owned(), call(&ui, "cook"))],
        ..Notification::default()
    });
    ui.frame(TargetId::MAIN);
    let card = ui
        .element_by_path("notifications/notifications/#0")
        .expect("it");
    let rect = ui.rect(card).expect("laid out");
    ui.pointer_moved(rect.x + 5.0, rect.y + 5.0);
    // The one under the pointer waits for nothing, which a frame would end.
    assert_eq!(ui.next_frame_due(TargetId::MAIN), None);
    for _ in 0..4 {
        at += Duration::from_secs(2);
        ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(at));
        ui.frame(TargetId::MAIN);
    }
    assert_eq!(
        ui.notifications(),
        [cooking],
        "kept while the pointer rests on it"
    );
    let button = ui
        .element_by_path("notifications/notifications/#0/buttons/#0")
        .expect("its button");
    let rect = ui.rect(button).expect("laid out");
    ui.pointer_moved(rect.x + 5.0, rect.y + 5.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
    ui.frame(TargetId::MAIN);
    assert_eq!(runs(&mut ui), ["cook"]);
    assert!(ui.notifications().is_empty());
    // One with a bar of progress stays, and more than five keep the newest.
    let bar = ui.notify(Notification {
        text: "Cooking".to_owned(),
        progress: Some(Some(0.3)),
        ..Notification::default()
    });
    at += Duration::from_secs(30);
    ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(at));
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.notifications(), [bar]);
    for number in 0..5 {
        ui.notify(Notification {
            text: format!("note {number}"),
            ..Notification::default()
        });
    }
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.notifications().len(), 5);
    assert!(!ui.notifications().contains(&bar));
}

#[test]
fn a_notification_takes_the_focus_from_no_one_and_an_update_shows_at_once() {
    let mut at = Instant::ZERO;
    let (mut ui, root) = interface();
    let mut field = None;
    ui.build(root, 0, |children| {
        let element = uwui::tree::Element::text_field("");
        field = Some(children.add("name", element, |_| {}));
    });
    ui.frame(TargetId::MAIN);
    let field = field.expect("built");
    ui.set_focus(Some(field));
    let cooking = ui.notify(Notification {
        text: "Cooking".to_owned(),
        progress: Some(Some(0.1)),
        ..Notification::default()
    });
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.focus(), Some(field), "the field keeps the focus");
    at += Duration::from_secs(30);
    ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(at));
    ui.update_notification(
        cooking,
        Notification {
            kind: NotificationKind::Success,
            text: "Cooked".to_owned(),
            ..Notification::default()
        },
    );
    ui.frame(TargetId::MAIN);
    // Its text shows at once, and its time starts again: it is not gone for the time before.
    let card = ui
        .element_by_path("notifications/notifications/#0")
        .expect("it");
    assert_eq!(ui.meaning_of(card).expect("drawn").name, "Cooked");
    assert_eq!(ui.notifications(), [cooking]);
    // Its mark closes it.
    let close = ui
        .element_by_path("notifications/notifications/#0/line/close")
        .expect("its mark");
    let rect = ui.rect(close).expect("laid out");
    ui.pointer_moved(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
    ui.frame(TargetId::MAIN);
    assert!(ui.notifications().is_empty());
    assert!(actions(&mut ui).is_empty());
}

#[test]
fn a_shortcut_works_while_the_palette_is_open_and_enter_finds_what_was_just_typed() {
    let (mut ui, _) = interface();
    let found = commands(&ui);
    ui.open_palette_of("Type a command", found);
    ui.frame(TargetId::MAIN);
    let mut control = uwui::input::Modifiers::default();
    control.control = true;
    ui.modifiers(control);
    key(&mut ui, Key::Character("s".to_owned()), Some("s"));
    ui.modifiers(uwui::input::Modifiers::default());
    assert_eq!(runs(&mut ui), ["save"]);
    // Typed and Enter in one batch, before a frame finds the commands again.
    for character in "quit".chars() {
        ui.key(&KeyEvent {
            physical: KeyCode::Unidentified,
            logical: Key::Character(character.to_string()),
            text: Some(character.to_string()),
            state: ButtonState::Pressed,
            repeat: false,
        });
    }
    ui.key(&KeyEvent {
        physical: KeyCode::Unidentified,
        logical: Key::Named(NamedKey::Enter),
        text: None,
        state: ButtonState::Pressed,
        repeat: false,
    });
    assert_eq!(runs(&mut ui), ["quit"]);
}

#[test]
fn enter_in_a_composition_is_the_input_methods_and_a_chord_given_again_is_the_later() {
    let (mut ui, _) = interface();
    let found = commands(&ui);
    ui.open_palette_of("Type a command", found);
    ui.frame(TargetId::MAIN);
    ui.ime(&uwui::input::Ime::Enabled);
    ui.ime(&uwui::input::Ime::Preedit {
        text: "sa".to_owned(),
        cursor: None,
    });
    key(&mut ui, Key::Named(NamedKey::Enter), None);
    assert!(ui.palette_open(), "Enter was the input method's");
    assert!(actions(&mut ui).is_empty());
    // A later table that gives Ctrl+S another command: save has its chord no more.
    let later = Shortcuts::from_text("later.keys", "scope global { Primary+S save-all; }\n");
    ui.set_shortcuts(&[Shortcuts::from_text("test.keys", KEYS), later])
        .expect("valid shortcuts");
    assert_eq!(ui.command_chord("save"), None);
    assert_eq!(ui.command_chord("save-all").as_deref(), Some("Ctrl+S"));
}

#[test]
fn a_palette_opened_before_the_frame_of_a_new_size_takes_its_height_from_it() {
    let (mut ui, _) = interface();
    declare_sixty(&mut ui);
    let list_height = |ui: &Ui| {
        let list = ui
            .element_by_path("palette/palette/commands")
            .expect("its rows");
        ui.rect(list).expect("laid out").height
    };
    ui.open_palette("Type a command");
    ui.frame(TargetId::MAIN);
    let at_600 = list_height(&ui);
    key(&mut ui, Key::Named(NamedKey::Escape), None);
    ui.frame(TargetId::MAIN);
    // The window grows by 300 pixels; the palette opens before the frame that lays it out.
    let taller = TargetSize::new([800, 900], 1.0).expect("a size");
    ui.set_target_size(TargetId::MAIN, taller);
    ui.open_palette("Type a command");
    ui.frame(TargetId::MAIN);
    assert_eq!(list_height(&ui), at_600 + 300.0);
}

#[test]
fn a_press_runs_the_action_that_an_element_names_and_the_palette_lists_those_without_parameters() {
    let (mut ui, root) = interface();
    let declared = [
        Declaration::new("save", "Save the level", "file"),
        Declaration::new("open", "Open a level", "file")
            .takes(Parameter::path("path", "The level's file"))
            .described("Opens a level.")
            .for_agents(),
    ];
    let actions = Actions::new(declared).expect("a set of actions");
    let open = actions
        .call("open", [("path", Value::Text("a.level".to_owned()))])
        .expect("its argument");
    // A call of a set that the program does not give its interface.
    let foreign = Actions::new([Declaration::new("erase", "Erase", "file")])
        .expect("a set of actions")
        .bare_call("erase")
        .expect("no argument");
    ui.set_actions(actions);
    let mut buttons = Vec::new();
    ui.build(root, 0, |children| {
        for (key, call) in [("open", &open), ("erase", &foreign)] {
            let button = Element::button(key).runs(call.clone());
            buttons.push(children.add(key, button, |_| {}));
        }
    });
    ui.frame(TargetId::MAIN);
    let press = |ui: &mut Ui, id: ElementId| {
        let rect = ui.rect(id).expect("laid out");
        ui.pointer_moved(rect.x + 1.0, rect.y + 1.0);
        ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
        ui.pointer_button(MouseButton::Left, ButtonState::Released);
        ui.take_actions()
    };
    let given = press(&mut ui, buttons[0]);
    assert_eq!(given.len(), 1);
    assert_eq!(given[0].element, Some(buttons[0]));
    assert_eq!(given[0].kind, ActionKind::Run(open));
    assert!(press(&mut ui, buttons[1]).is_empty(), "no such action");
    ui.open_palette("Type a command");
    ui.frame(TargetId::MAIN);
    assert_eq!(rows(&ui), ["Save the level"]);
}
