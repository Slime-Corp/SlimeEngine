//! What a program asks of the person alone, among its own elements ([`Element::guarded`]): no agent
//! answers it, and no press meant for what stood there before does.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::input::{ButtonState, Key, KeyCode, KeyEvent, Modifiers, MouseButton, NamedKey};
use uwui_agent::Fault;
use uwui_agent::interface::{Action as AgentAction, Request};
use uwui_agent::page::Page;

use super::{Element, ElementId, PERSON_ROOT_DELAY, RootSettings, Ui};
use crate::action::{Action, ActionKind, Intent, Origin};
use crate::declaration::{Actions, Declaration};
use crate::host::{Event, Input, Person as _, TargetId, TargetSize};
use crate::style::Dimension;
use crate::text::Fonts;
use crate::time::{EventTime, FrameShown, Instant};

/// When the tests first show the interface: past the clock's zero.
const SHOWN: Instant = Instant::from_nanos(1_000_000_000);

/// The number of the agent's session.
const AGENT: u64 = 7;

/// An interface of a button, `app`, as wide as `beside`, then a box guarded for the answer
/// `answer`, `ask`, of the buttons `refuse` and `keep`; none without an answer.
struct Asked {
    ui: Ui,
    root: ElementId,
    revision: u64,
}

impl Asked {
    fn new() -> Self {
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new([800, 600], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
        let mut asked = Self {
            ui,
            root,
            revision: 0,
        };
        asked.show(100.0, Some(1));
        asked.at(Duration::ZERO);
        asked
    }

    fn show(&mut self, beside: f32, answer: Option<u64>) {
        let sized = |width: f32| {
            move |s: crate::style::StyleBuilder| {
                s.width(Dimension::Pixels(width))
                    .height(Dimension::Pixels(40.0))
                    .shrink(0.0)
            }
        };
        self.revision += 1;
        self.ui.build(self.root, self.revision, |children| {
            children.add("app", Element::button("app").style(sized(beside)), |_| {});
            if let Some(answer) = answer {
                children.add("ask", Element::container().guarded(answer), |children| {
                    for name in ["refuse", "keep"] {
                        children.add(name, Element::button(name).style(sized(100.0)), |_| {});
                    }
                });
            }
        });
    }

    /// Draws a frame `after` the first.
    fn at(&mut self, after: Duration) {
        self.ui
            .set_frame_shown(TargetId::MAIN, FrameShown::simulated(SHOWN + after));
        self.ui.frame(TargetId::MAIN);
    }

    fn button(&self, name: &str) -> ElementId {
        self.ui
            .element_by_path(&format!("main/{name}"))
            .expect("its button")
    }

    /// The person's click in the middle of the button `name`.
    fn click(&mut self, name: &str) {
        let rect = self.ui.rect(self.button(name)).expect("laid out");
        self.ui
            .pointer_moved(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        self.ui
            .pointer_button(MouseButton::Left, ButtonState::Pressed);
        self.ui
            .pointer_button(MouseButton::Left, ButtonState::Released);
    }

    /// The buttons that the program takes as pressed since the last call.
    fn pressed(&mut self) -> Vec<ElementId> {
        self.ui
            .take_actions()
            .into_iter()
            .filter(|action| action.kind == ActionKind::Press)
            .filter_map(|action| action.element)
            .collect()
    }

    /// Whether a click on *Keep* reaches the program now.
    fn keeps(&mut self) -> bool {
        self.click("ask/keep");
        let keep = self.button("ask/keep");
        self.pressed() == [keep]
    }
}

const BEFORE: Duration = PERSON_ROOT_DELAY
    .checked_sub(Duration::from_millis(1))
    .unwrap();

#[test]
fn the_person_s_click_reaches_the_program_once_half_a_second_passed() {
    let mut asked = Asked::new();
    assert!(!asked.keeps(), "as it first shows");
    asked.at(BEFORE);
    assert!(!asked.keeps(), "just before");
    asked.at(PERSON_ROOT_DELAY);
    assert!(asked.keeps());
    assert!(
        asked.ui.take_person_actions().is_empty(),
        "its actions are the program's, not the host's"
    );
    // What is beside it waits for nothing.
    let mut asked = Asked::new();
    asked.click("app");
    assert_eq!(asked.pressed(), [asked.button("app")]);
}

/// A press begun before and let go after acts at no release.
#[test]
fn a_press_begun_too_early_answers_nothing_when_let_go() {
    let mut asked = Asked::new();
    let rect = asked.ui.rect(asked.button("ask/keep")).expect("laid out");
    asked.ui.pointer_moved(rect.x + 1.0, rect.y + 1.0);
    asked
        .ui
        .pointer_button(MouseButton::Left, ButtonState::Pressed);
    asked.at(PERSON_ROOT_DELAY * 2);
    asked
        .ui
        .pointer_button(MouseButton::Left, ButtonState::Released);
    assert_eq!(asked.pressed(), []);
}

#[test]
fn it_waits_again_once_it_asks_another_answer_moves_or_shows_again() {
    let mut asked = Asked::new();
    let mut now = PERSON_ROOT_DELAY;
    asked.at(now);
    assert!(asked.keeps());
    for (what, change) in [
        ("another answer", (100.0, Some(2))),
        ("moved", (150.0, Some(2))),
    ] {
        asked.show(change.0, change.1);
        asked.at(now);
        assert!(!asked.keeps(), "{what}");
        now += PERSON_ROOT_DELAY;
        asked.at(now);
        assert!(asked.keeps(), "{what}, half a second after");
    }
    // Built again as it was, it goes on.
    asked.show(150.0, Some(2));
    asked.at(now);
    assert!(asked.keeps(), "unchanged");
    asked.show(150.0, None);
    asked.at(now);
    asked.show(150.0, Some(2));
    asked.at(now);
    assert!(!asked.keeps(), "gone and back");
}

/// Between a change of what it asks and the frame that shows it, no press counts for either.
#[test]
fn a_press_before_the_frame_that_shows_the_change_answers_nothing() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY);
    asked.show(100.0, Some(2));
    assert!(!asked.keeps());
}

/// The click that brings the window forward answers nothing.
#[test]
fn it_waits_once_its_window_takes_the_focus() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY * 4);
    let focused = Event::new(
        TargetId::MAIN,
        EventTime::simulated(SHOWN + PERSON_ROOT_DELAY * 4),
        Input::Focus(true),
    );
    let _ = asked.ui.event(focused);
    assert!(!asked.keeps());
    asked.at(PERSON_ROOT_DELAY * 5);
    assert!(asked.keeps());
}

/// No agent presses it, gives it the focus, moves the focus into it, nor accepts what the person's
/// focus holds there; it still reads it.
#[test]
fn no_agent_answers_it() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY);
    let keep = asked.button("ask/keep");
    let agent = Origin::Agent(AGENT);
    asked.ui.act(Action {
        element: Some(keep),
        kind: ActionKind::Press,
        origin: agent,
    });
    assert_eq!(asked.pressed(), []);
    // Tab goes round the button beside alone.
    for _ in 0..4 {
        asked.ui.act(Action {
            element: None,
            kind: ActionKind::Intent(Intent::Next),
            origin: agent,
        });
        assert_eq!(asked.ui.focus(), Some(asked.button("app")));
    }
    let ask = |ui: &mut Ui, element: &str, action: AgentAction| {
        let element = element.to_owned();
        let request = Request::Act { element, action };
        crate::agents::answer(ui, &request, AGENT, Page::new(100, 1 << 20), || false)
            .expect_err("refused")
    };
    for action in [AgentAction::Press, AgentAction::Focus] {
        let fault = ask(&mut asked.ui, "main/ask/keep", action);
        assert_eq!(fault.code, Fault::REFUSED);
        assert!(fault.message.contains("the person alone"), "{fault:?}");
    }
    // The person's focus there is the person's: an agent neither accepts it nor takes it away.
    asked.ui.set_focus(Some(keep));
    for action in [AgentAction::Accept, AgentAction::Next] {
        let fault = ask(&mut asked.ui, "", action);
        assert!(fault.message.contains("the person's alone"), "{fault:?}");
    }
    assert_eq!(asked.ui.focus(), Some(keep));
    assert_eq!(asked.pressed(), []);
    let elements = Request::Elements {
        role: "button".to_owned(),
        name: "keep".to_owned(),
        cursor: None,
        limit: None,
        bytes: None,
    };
    let read = crate::agents::answer(
        &mut asked.ui,
        &elements,
        AGENT,
        Page::new(100, 1 << 20),
        || false,
    );
    assert!(format!("{read:?}").contains("main/ask/keep"), "{read:?}");
}

/// The person answers it by the keys too.
#[test]
fn the_person_s_keys_answer_it() {
    let mut asked = Asked::new();
    let keep = asked.button("ask/keep");
    let accept = Action {
        element: None,
        kind: ActionKind::Intent(Intent::Accept),
        origin: Origin::Person,
    };
    asked.ui.set_focus(Some(keep));
    asked.ui.act(accept.clone());
    assert_eq!(asked.pressed(), [], "a key already on its way");
    asked.at(PERSON_ROOT_DELAY);
    asked.ui.act(accept);
    assert_eq!(asked.pressed(), [keep]);
}

/// The buttons pressed by a click where the pointer is.
fn clicked(asked: &mut Asked) -> Vec<ElementId> {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        asked.ui.pointer_button(MouseButton::Left, state);
    }
    asked.pressed()
}

/// The Enter key, `state`, a repeat of the one held if `repeat`.
fn enter(asked: &mut Asked, state: ButtonState, repeat: bool) {
    asked.ui.key(&KeyEvent {
        state,
        repeat,
        ..pressed(Key::Named(NamedKey::Enter))
    });
}

/// The press of the key `logical`.
fn pressed(logical: Key) -> KeyEvent {
    KeyEvent {
        physical: KeyCode::Unidentified,
        logical,
        text: None,
        state: ButtonState::Pressed,
        repeat: false,
    }
}

/// A press begun for one answer, let go long after the bar asked for another.
#[test]
fn a_press_begun_for_another_answer_answers_nothing() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY);
    let rect = asked.ui.rect(asked.button("ask/keep")).expect("laid out");
    asked.ui.pointer_moved(rect.x + 1.0, rect.y + 1.0);
    asked
        .ui
        .pointer_button(MouseButton::Left, ButtonState::Pressed);
    // What a press answers changed under the button held.
    asked.show(100.0, Some(2));
    asked.at(PERSON_ROOT_DELAY + Duration::from_millis(16));
    asked.at(PERSON_ROOT_DELAY * 3);
    asked
        .ui
        .pointer_button(MouseButton::Left, ButtonState::Released);
    assert_eq!(
        asked.pressed(),
        [],
        "pressed for the answer 1, let go on the answer 2"
    );
}

/// A press begun before the element moved under the pointer held.
#[test]
fn a_press_begun_before_it_showed_there() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY);
    let rect = asked.ui.rect(asked.button("ask/keep")).expect("laid out");
    asked.ui.pointer_moved(rect.x + 60.0, rect.y + 1.0);
    asked
        .ui
        .pointer_button(MouseButton::Left, ButtonState::Pressed);
    // It moved by half a button, the pointer still over it.
    asked.show(130.0, Some(1));
    asked.at(PERSON_ROOT_DELAY + Duration::from_millis(16));
    asked.at(PERSON_ROOT_DELAY * 3);
    asked
        .ui
        .pointer_button(MouseButton::Left, ButtonState::Released);
    assert_eq!(asked.pressed(), [], "pressed before it moved");
}

/// A key pressed in the half second, and held: its repeats answer nothing.
#[test]
fn a_key_held_from_the_half_second_answers_nothing() {
    let mut asked = Asked::new();
    let keep = asked.button("ask/keep");
    asked.ui.set_focus(Some(keep));
    asked.at(Duration::from_millis(100));
    enter(&mut asked, ButtonState::Pressed, false);
    assert_eq!(asked.pressed(), [], "in the half second");
    for at in (130..800).step_by(30) {
        asked.at(Duration::from_millis(at));
        enter(&mut asked, ButtonState::Pressed, true);
        assert_eq!(
            asked.pressed(),
            [],
            "the key still held, {at} ms after it showed"
        );
    }
}

/// A key held presses a button once.
#[test]
fn a_key_held_presses_once() {
    let mut asked = Asked::new();
    let keep = asked.button("ask/keep");
    asked.ui.set_focus(Some(keep));
    asked.at(PERSON_ROOT_DELAY);
    enter(&mut asked, ButtonState::Pressed, false);
    assert_eq!(asked.pressed(), [keep]);
    // The answer changes as the key is held.
    asked.show(100.0, Some(2));
    asked.at(PERSON_ROOT_DELAY);
    for at in (530..1300).step_by(30) {
        asked.at(Duration::from_millis(at));
        enter(&mut asked, ButtonState::Pressed, true);
        assert_eq!(asked.pressed(), [], "the key still held, at {at} ms");
    }
}

/// What lay over it goes: the second click of a double click meant for that answers nothing.
#[test]
fn it_waits_once_what_covered_it_goes() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY * 4);
    let keep = asked.ui.rect(asked.button("ask/keep")).expect("laid out");
    let over = asked.ui.add_root(
        "dialog",
        RootSettings {
            modal: true,
            ..RootSettings::on(TargetId::MAIN)
        },
        |s| s,
    );
    asked.ui.build(over, 1, |children| {
        children.add(
            "ok",
            Element::button("ok").style(|s| {
                s.width(Dimension::Pixels(800.0))
                    .height(Dimension::Pixels(600.0))
            }),
            |_| {},
        );
    });
    asked.at(PERSON_ROOT_DELAY * 4);
    let ok = asked.ui.children(over)[0];
    asked.ui.pointer_moved(keep.x + 5.0, keep.y + 5.0);
    assert_eq!(clicked(&mut asked), [ok]);
    asked.ui.remove(over);
    asked.at(PERSON_ROOT_DELAY * 4 + Duration::from_millis(16));
    assert_eq!(
        clicked(&mut asked),
        [],
        "the second click of a double click"
    );
    // Nor does the key that closed it, pressed again.
    asked.ui.set_focus(Some(asked.button("ask/keep")));
    asked.at(PERSON_ROOT_DELAY * 4 + Duration::from_millis(100));
    enter(&mut asked, ButtonState::Pressed, false);
    assert_eq!(asked.pressed(), []);
}

/// A menu that covers it closes at the click that chooses: the second click of a double click
/// answers nothing, though no modal root stood over it.
#[test]
fn it_waits_after_a_press_on_what_covers_it() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY * 4);
    let keep = asked.ui.rect(asked.button("ask/keep")).expect("laid out");
    let over = asked
        .ui
        .add_root("menu", RootSettings::on(TargetId::MAIN), |s| s);
    asked.ui.build(over, 1, |children| {
        let all = |s: crate::style::StyleBuilder| {
            s.width(Dimension::Pixels(800.0))
                .height(Dimension::Pixels(600.0))
        };
        children.add("choose", Element::button("choose").style(all), |_| {});
    });
    asked.at(PERSON_ROOT_DELAY * 4);
    let choose = asked.ui.children(over)[0];
    asked.ui.pointer_moved(keep.x + 5.0, keep.y + 5.0);
    assert_eq!(clicked(&mut asked), [choose]);
    asked.ui.remove(over);
    asked.at(PERSON_ROOT_DELAY * 4 + Duration::from_millis(16));
    assert_eq!(clicked(&mut asked), []);
    asked.at(PERSON_ROOT_DELAY * 6);
    assert_eq!(clicked(&mut asked), [asked.button("ask/keep")]);
}

/// A button as large as the window, on a root of its own that is not modal.
fn covered_by(asked: &mut Asked, key: &'static str) -> ElementId {
    let over = asked
        .ui
        .add_root(key, RootSettings::on(TargetId::MAIN), |s| s);
    asked.ui.build(over, 1, |children| {
        let all = |s: crate::style::StyleBuilder| {
            s.width(Dimension::Pixels(800.0))
                .height(Dimension::Pixels(600.0))
        };
        children.add("over", Element::button("over").style(all), |_| {});
    });
    over
}

/// What covers it goes by itself, without a press: the click meant for that lands on it.
#[test]
fn it_waits_once_what_is_not_modal_goes_by_itself() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY * 4);
    let keep = asked.ui.rect(asked.button("ask/keep")).expect("laid out");
    let over = covered_by(&mut asked, "notice");
    asked.at(PERSON_ROOT_DELAY * 8);
    asked.ui.pointer_moved(keep.x + 5.0, keep.y + 5.0);
    // It goes, its time ended, as the person presses it.
    asked.ui.remove(over);
    asked.at(PERSON_ROOT_DELAY * 8 + Duration::from_millis(4));
    assert_eq!(
        clicked(&mut asked),
        [],
        "4 ms after what covered it went, a click meant for that"
    );
}

/// The palette, opened from the keyboard with the focus on *Keep*, gives the focus back to it as
/// Enter chooses; the second Enter of a double press.
#[test]
fn it_waits_once_the_focus_comes_back_to_it() {
    let mut asked = Asked::new();
    let keep = asked.button("ask/keep");
    asked.at(PERSON_ROOT_DELAY * 4);
    asked.ui.set_focus(Some(keep));
    let save = Declaration::new("file.save", "Save the level", "file");
    asked
        .ui
        .set_actions(Actions::new([save]).expect("a set of actions"));
    asked.ui.open_palette("Find an operation");
    asked.at(PERSON_ROOT_DELAY * 8);
    assert!(asked.ui.palette_open());
    enter(&mut asked, ButtonState::Pressed, false);
    enter(&mut asked, ButtonState::Released, false);
    let first = asked.ui.take_actions();
    assert!(!asked.ui.palette_open(), "{first:?}");
    asked.at(PERSON_ROOT_DELAY * 8 + Duration::from_millis(16));
    assert_eq!(asked.ui.focus(), Some(keep), "the focus came back");
    enter(&mut asked, ButtonState::Pressed, false);
    assert_eq!(asked.pressed(), [], "a second Enter, 16 ms later");
}

/// Another answer alone asks for the frame that starts its half second.
#[test]
fn another_answer_alone_asks_for_a_frame() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY);
    assert!(!asked.ui.needs_frame(TargetId::MAIN));
    asked.show(100.0, Some(2));
    assert!(
        asked.ui.needs_frame(TargetId::MAIN),
        "a host that draws on demand never lets it take a press again"
    );
}

/// A press let go as it moved shows no more, or asks for the frame that shows it.
#[test]
fn a_press_let_go_shows_no_more() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY);
    let keep = asked.button("ask/keep");
    let rect = asked.ui.rect(keep).expect("laid out");
    asked.ui.pointer_moved(rect.x + 60.0, rect.y + 1.0);
    asked
        .ui
        .pointer_button(MouseButton::Left, ButtonState::Pressed);
    asked.at(PERSON_ROOT_DELAY + Duration::from_millis(8));
    asked.show(130.0, Some(1));
    asked.at(PERSON_ROOT_DELAY + Duration::from_millis(16));
    let pressed = asked.ui.state(keep).expect("there").pressed;
    let marked = asked.ui.node(keep).expect("there").changed;
    assert!(!pressed);
    assert!(
        asked.ui.needs_frame(TargetId::MAIN) || !(marked.paint || marked.style),
        "drawn as pressed until something else changes: {marked:?}"
    );
}

/// A click beside a menu that closes it, on the button.
#[test]
fn a_click_that_closes_a_menu_answers_nothing() {
    let mut asked = Asked::new();
    asked.at(PERSON_ROOT_DELAY * 4);
    let app = asked.button("app");
    let menu = asked.ui.open_layer(
        "menu",
        super::Layer {
            place: super::Place::Beside {
                element: app,
                side: super::Side::Below,
                along: super::Along::Start,
            },
            modal: false,
            dismiss: true,
        },
        |s| s,
    );
    asked.ui.build(menu, 1, |children| {
        children.add("choose", Element::button("choose"), |_| {});
    });
    asked.at(PERSON_ROOT_DELAY * 8);
    asked.click("ask/keep");
    let keep = asked.button("ask/keep");
    assert!(
        asked.ui.element(menu).is_none(),
        "the click closed the menu"
    );
    let pressed = asked.pressed();
    assert!(!pressed.contains(&keep), "and it pressed Keep");
}

/// An interface whose program declares `save`, for agents, and `listen`, the person's alone, each
/// run by a button of its name.
struct Declared {
    ui: Ui,
}

impl Declared {
    fn new() -> Self {
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new([800, 600], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        ui.set_actions(Self::actions(false));
        let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
        let calls = ["save", "listen"].map(|name| ui.actions().bare_call(name).expect("declared"));
        ui.build(root, 1, |children| {
            for call in calls {
                let name = call.name().to_owned();
                children.add(name.clone(), Element::button(name).runs(call), |_| {});
            }
        });
        let mut declared = Self { ui };
        declared.at(Duration::ZERO);
        declared
    }

    fn actions(listen_for_agents: bool) -> Actions {
        let listen = Declaration::new("listen", "Listen for agents", "file").described("Listens.");
        Actions::new([
            Declaration::new("save", "Save", "file")
                .described("Saves.")
                .for_agents(),
            if listen_for_agents {
                listen.for_agents()
            } else {
                listen
            },
        ])
        .expect("a set of actions")
    }

    fn at(&mut self, after: Duration) {
        self.ui
            .set_frame_shown(TargetId::MAIN, FrameShown::simulated(SHOWN + after));
        self.ui.frame(TargetId::MAIN);
    }

    fn button(&self, name: &str) -> ElementId {
        let path = format!("main/{name}");
        self.ui.element_by_path(&path).expect("its button")
    }

    /// The person's press of Enter, and the names of the actions that the program then reads.
    fn enter(&mut self) -> Vec<String> {
        self.ui.key(&pressed(Key::Named(NamedKey::Enter)));
        self.ran()
    }

    fn ran(&mut self) -> Vec<String> {
        let actions = self.ui.take_actions().into_iter();
        actions
            .filter_map(|action| match action.kind {
                ActionKind::Run(call) => Some(call.name().to_owned()),
                _ => None,
            })
            .collect()
    }

    fn by_an_agent(&mut self, act: impl FnOnce(&mut Ui)) {
        self.ui.as_origin(Origin::Agent(1), act);
    }
}

#[test]
fn an_agent_puts_no_action_of_the_person_s_under_the_person_s_next_key() {
    let mut declared = Declared::new();
    declared.at(PERSON_ROOT_DELAY);
    let [save, listen] = ["save", "listen"].map(|name| declared.button(name));
    declared.by_an_agent(|ui| ui.set_focus(Some(listen)));
    assert_eq!(declared.enter(), [""; 0], "the focus did not move there");
    declared.by_an_agent(|ui| ui.set_focus(Some(save)));
    assert_eq!(declared.enter(), ["save"]);
    declared.ui.set_focus(Some(listen));
    assert_eq!(declared.enter(), ["listen"], "the person's own focus");
}

#[test]
fn what_an_agent_searched_in_the_palette_the_person_s_enter_runs_only_if_the_agent_may() {
    let mut declared = Declared::new();
    let search = |ui: &mut Ui, text: &str| {
        let field = ui.focus().expect("the palette's field");
        assert!(ui.set_value(field, text));
    };
    let mut opened = |by_an_agent: bool, text: &str| {
        declared.ui.open_palette("Find");
        if by_an_agent {
            declared.by_an_agent(|ui| search(ui, text));
        } else {
            search(&mut declared.ui, text);
        }
        declared.at(PERSON_ROOT_DELAY * 2);
        declared.at(PERSON_ROOT_DELAY * 4);
        let ran = declared.enter();
        declared.ui.close_palette();
        ran
    };
    assert_eq!(opened(true, "listen"), [""; 0]);
    assert_eq!(opened(true, "save"), ["save"]);
    assert_eq!(opened(false, "listen"), ["listen"]);
    // Opened by an agent on a set whose first is the person's, whatever the field holds.
    let listen = declared.ui.actions().bare_call("listen").expect("declared");
    declared.by_an_agent(|ui| ui.open_palette_of("Find", vec![("Listen".to_owned(), listen)]));
    declared.at(PERSON_ROOT_DELAY * 6);
    declared.at(PERSON_ROOT_DELAY * 8);
    assert_eq!(declared.enter(), [""; 0]);
    // The person's own, opened over it, answers at once.
    declared.ui.open_palette("Find");
    declared.ui.key(&pressed(Key::Named(NamedKey::ArrowDown)));
    assert_eq!(declared.enter(), ["listen"]);
}

#[test]
fn a_notification_s_button_waits_and_refuses_as_any_that_runs_an_action_of_the_person_s() {
    let mut declared = Declared::new();
    let call = declared.ui.actions().bare_call("listen").expect("declared");
    declared.ui.notify(super::Notification {
        kind: super::NotificationKind::Information,
        text: "An agent asks.".to_owned(),
        progress: None,
        buttons: vec![("Let it in".to_owned(), call)],
    });
    declared.at(Duration::ZERO);
    let button = declared
        .ui
        .slots
        .iter()
        .enumerate()
        .filter_map(|(index, slot)| Some((index, slot.generation, slot.node.as_ref()?)))
        .filter(|(.., node)| node.element.runs.is_some())
        .map(|(index, generation, _)| ElementId {
            index: index as u32,
            generation,
        })
        .next_back()
        .expect("its button");
    let press = |ui: &mut Ui, origin: Origin| {
        ui.act(Action {
            element: Some(button),
            kind: ActionKind::Press,
            origin,
        });
    };
    press(&mut declared.ui, Origin::Person);
    assert_eq!(declared.ran(), [""; 0], "as it first shows");
    declared.at(PERSON_ROOT_DELAY * 2);
    press(&mut declared.ui, Origin::Agent(1));
    assert_eq!(declared.ran(), [""; 0]);
    press(&mut declared.ui, Origin::Person);
    assert_eq!(declared.ran(), ["listen"]);
}

#[test]
fn a_set_given_later_guards_and_frees_the_elements_there() {
    let mut declared = Declared::new();
    let listen = declared.button("listen");
    assert!(declared.ui.is_guarded(listen));
    assert!(!declared.ui.is_guarded(declared.button("save")));
    declared.ui.set_actions(Declared::actions(true));
    assert!(!declared.ui.is_guarded(listen));
    declared.ui.set_actions(Declared::actions(false));
    assert!(declared.ui.is_guarded(listen));
}

#[test]
fn an_action_that_cannot_run_greys_what_runs_it_and_refuses_no_key() {
    let mut declared = Declared::new();
    let save = declared.button("save");
    let table = "version 1\nscope global {\n    \"Ctrl+S\" \"save\"\n}\n";
    let table = crate::shortcuts::Shortcuts::from_text("save.keys.kdl", table);
    declared.ui.set_shortcuts(&[table]).expect("a table");
    declared.ui.set_unavailable("save", Some("nothing changed"));
    assert_eq!(declared.ui.unavailable("save"), Some("nothing changed"));
    let disabled = |ui: &Ui, id| ui.node(id).expect("there").state.shows_disabled();
    assert!(disabled(&declared.ui, save));
    declared.ui.act(Action {
        element: Some(save),
        kind: ActionKind::Press,
        origin: Origin::Person,
    });
    assert_eq!(declared.ran(), [""; 0]);
    let mut held = Modifiers::default();
    held.control = true;
    declared.ui.modifiers(held);
    declared.ui.key(&pressed(Key::Character("s".into())));
    assert_eq!(declared.ran(), ["save"]);
    declared.ui.set_unavailable("save", None);
    assert!(!disabled(&declared.ui, save));
}

/// An agent's request, answered as the family `interface` answers it.
fn asks(ui: &mut Ui, element: &str, action: AgentAction) -> Result<(), String> {
    let request = Request::Act {
        element: element.to_owned(),
        action,
    };
    crate::agents::answer(ui, &request, AGENT, Page::new(100, 1 << 20), || false)
        .map(drop)
        .map_err(|fault| fault.message)
}

fn listen_of(ui: &Ui) -> crate::declaration::Call {
    ui.actions().bare_call("listen").expect("declared")
}

/// An agent gives the focus to a row of the palette that it may run, then its search makes the
/// same row run the person's action.
#[test]
fn a_row_of_the_palette_that_an_agent_focused_then_searched_under_runs_nothing_of_the_person_s() {
    let mut declared = Declared::new();
    declared.ui.open_palette("Find");
    declared.at(PERSON_ROOT_DELAY);
    asks(
        &mut declared.ui,
        "palette/palette/commands/#0",
        AgentAction::Focus,
    )
    .expect("row 0 runs `save`, which agents run");
    let value = "listen".to_owned();
    asks(
        &mut declared.ui,
        "palette/palette/search",
        AgentAction::SetValue { value },
    )
    .expect("the palette's field");
    declared.at(PERSON_ROOT_DELAY * 2);
    declared.at(PERSON_ROOT_DELAY * 4);
    assert_eq!(declared.enter(), [""; 0], "the person's next Enter");
}

/// An agent gives the focus to a button that it may press, which the program builds again to run
/// the person's action.
#[test]
fn a_button_that_an_agent_focused_built_again_with_the_person_s_action_takes_no_key() {
    let mut declared = Declared::new();
    declared.at(PERSON_ROOT_DELAY);
    asks(&mut declared.ui, "main/save", AgentAction::Focus).expect("an agent's too");
    let root = declared.ui.element_by_path("main").expect("the root");
    let listen = listen_of(&declared.ui);
    declared.ui.build(root, 2, |children| {
        children.add("save", Element::button("save").runs(listen), |_| {});
    });
    declared.at(PERSON_ROOT_DELAY * 2);
    declared.at(PERSON_ROOT_DELAY * 4);
    assert_eq!(declared.enter(), [""; 0], "the person's next Enter");
}

/// An agent gives the focus to a button whose action a set given again makes the person's.
#[test]
fn a_button_that_an_agent_focused_whose_action_becomes_the_person_s_takes_no_key() {
    let mut declared = Declared::new();
    declared.ui.set_actions(Declared::actions(true));
    declared.at(PERSON_ROOT_DELAY);
    asks(&mut declared.ui, "main/listen", AgentAction::Focus).expect("an agent's too");
    declared.ui.set_actions(Declared::actions(false));
    declared.at(PERSON_ROOT_DELAY * 2);
    declared.at(PERSON_ROOT_DELAY * 4);
    assert_eq!(declared.enter(), [""; 0], "the person's next Enter");
}

/// A menu that the program opens for an agent, within `as_origin`, whose first item runs the
/// person's action.
#[test]
fn a_menu_opened_for_an_agent_puts_nothing_of_the_person_s_under_the_next_key() {
    let mut declared = Declared::new();
    let beside = declared.button("save");
    let listen = listen_of(&declared.ui);
    declared.by_an_agent(|ui| {
        let place = super::Place::Beside {
            element: beside,
            side: super::Side::Below,
            along: super::Along::Start,
        };
        let layer = super::Layer {
            place,
            modal: false,
            dismiss: true,
        };
        let menu = ui.open_layer("menu", layer, |s| s);
        ui.build(menu, 1, |children| {
            let item = Element::menu_item("Listen", "", super::ItemMark::None).runs(listen);
            children.add("listen", item, |_| {});
        });
    });
    declared.at(PERSON_ROOT_DELAY);
    declared.at(PERSON_ROOT_DELAY * 3);
    assert_eq!(declared.enter(), [""; 0], "the person's next Enter");
}

/// A dialog that the program opens for an agent, whose first button runs the person's action.
#[test]
fn a_dialog_opened_for_an_agent_puts_nothing_of_the_person_s_under_the_next_key() {
    let mut declared = Declared::new();
    let listen = listen_of(&declared.ui);
    declared.by_an_agent(|ui| {
        let settings = RootSettings {
            modal: true,
            ..RootSettings::on(TargetId::MAIN)
        };
        let dialog = ui.add_root("dialog", settings, |s| s);
        ui.build(dialog, 1, |children| {
            children.add("listen", Element::button("Listen").runs(listen), |_| {});
        });
    });
    declared.at(PERSON_ROOT_DELAY);
    declared.at(PERSON_ROOT_DELAY * 3);
    assert_eq!(declared.enter(), [""; 0], "the person's next Enter");
}

/// The same dialog takes the focus from what is the person's alone.
#[test]
fn a_menu_opened_for_an_agent_leaves_the_focus_on_what_is_the_person_s() {
    let mut declared = Declared::new();
    declared.at(PERSON_ROOT_DELAY);
    let [save, listen] = ["save", "listen"].map(|name| declared.button(name));
    declared.ui.set_focus(Some(listen));
    declared.by_an_agent(|ui| {
        let place = super::Place::Beside {
            element: save,
            side: super::Side::Below,
            along: super::Along::Start,
        };
        let layer = super::Layer {
            place,
            modal: false,
            dismiss: true,
        };
        let menu = ui.open_layer("menu", layer, |s| s);
        ui.build(menu, 1, |children| {
            let item = Element::menu_item("Other", "", super::ItemMark::None);
            children.add("other", item, |_| {});
        });
    });
    declared.at(PERSON_ROOT_DELAY * 2);
    assert_eq!(declared.ui.focus(), Some(listen), "the person's focus");
}

/// Within a guarded zone, a button that runs the person's action: another answer asked of the
/// zone makes its buttons wait again.
#[test]
fn a_button_that_runs_the_person_s_action_waits_for_its_zone_s_answer_too() {
    for runs in [false, true] {
        let mut declared = Declared::new();
        let root = declared.ui.element_by_path("main").expect("the root");
        let show = |declared: &mut Declared, revision: u64, answer: u64| {
            let listen = listen_of(&declared.ui);
            declared.ui.build(root, revision, |children| {
                children.add("ask", Element::container().guarded(answer), |children| {
                    let button = Element::button("yes");
                    let button = if runs { button.runs(listen) } else { button };
                    children.add("yes", button, |_| {});
                });
            });
        };
        show(&mut declared, 2, 1);
        declared.at(PERSON_ROOT_DELAY);
        declared.at(PERSON_ROOT_DELAY * 3);
        let yes = declared.button("ask/yes");
        show(&mut declared, 3, 2);
        declared.at(PERSON_ROOT_DELAY * 3);
        declared.ui.act(Action {
            element: Some(yes),
            kind: ActionKind::Press,
            origin: Origin::Person,
        });
        let given = declared.ui.take_actions();
        assert!(
            given.is_empty(),
            "runs: {runs}: pressed as the answer changed: {given:?}"
        );
    }
}

/// An element that comes to ask the person: something draws the frame that starts its half
/// second.
#[test]
fn an_element_that_comes_to_ask_the_person_asks_for_the_frame_that_starts_its_wait() {
    let mut declared = Declared::new();
    declared.ui.set_actions(Declared::actions(true));
    declared.at(PERSON_ROOT_DELAY);
    declared.at(PERSON_ROOT_DELAY * 2);
    assert!(!declared.ui.needs_frame(TargetId::MAIN), "nothing to draw");
    declared.ui.set_actions(Declared::actions(false));
    assert!(declared.ui.is_guarded(declared.button("listen")));
    assert!(
        declared.ui.needs_frame(TargetId::MAIN),
        "no frame asked: the person's presses do nothing until something else draws"
    );
}

/// A chord of a scope: an agent moves the focus into the scope, where the person's next chord runs
/// the person's action.
#[test]
fn a_chord_of_a_scope_that_an_agent_focused_runs_nothing_of_the_person_s() {
    let mut declared = Declared::new();
    let root = declared.ui.element_by_path("main").expect("the root");
    declared.ui.build(root, 2, |children| {
        children.add("panel", Element::container().class("panel"), |children| {
            children.add("inside", Element::button("inside"), |_| {});
        });
    });
    let table = "version 1\nscope panel {\n    \"F5\" \"listen\"\n}\nscope global {\n    \"F5\" \
                 \"save\"\n}\n";
    let table = crate::shortcuts::Shortcuts::from_text("keys.kdl", table);
    declared.ui.set_shortcuts(&[table]).expect("a table");
    declared.at(PERSON_ROOT_DELAY);
    asks(&mut declared.ui, "main/panel/inside", AgentAction::Focus).expect("a plain button");
    declared.ui.key(&pressed(Key::Named(NamedKey::F5)));
    let ran = declared.ran();
    assert_ne!(
        ran,
        ["listen"],
        "the person's F5, `save` before the agent's focus"
    );
}

/// A shortcut that the person presses while the focus is on a guarded element that still waits.
#[test]
fn a_shortcut_runs_while_the_focus_is_on_what_waits_for_the_person() {
    let mut declared = Declared::new();
    let table = "version 1\nscope global {\n    \"F5\" \"save\"\n}\n";
    let table = crate::shortcuts::Shortcuts::from_text("keys.kdl", table);
    declared.ui.set_shortcuts(&[table]).expect("a table");
    let listen = declared.button("listen");
    declared.ui.set_focus(Some(listen));
    declared.ui.key(&pressed(Key::Named(NamedKey::F5)));
    assert_eq!(declared.ran(), ["save"], "in its half second");
}

/// The program disables a button itself; its action comes to be available again.
#[test]
fn an_action_available_again_enables_nothing_that_the_program_disabled() {
    let mut declared = Declared::new();
    let save = declared.button("save");
    let disabled = |ui: &Ui, id| ui.node(id).expect("there").state.shows_disabled();
    let state = declared.ui.node(save).expect("there").state;
    declared.ui.set_state(
        save,
        super::ElementState {
            disabled: true,
            ..state
        },
    );
    declared.ui.set_unavailable("save", Some("nothing changed"));
    declared.ui.set_unavailable("save", None);
    assert!(disabled(&declared.ui, save), "the program disabled it");
}

/// The program gives a button a state while its action cannot run.
#[test]
fn a_state_given_leaves_greyed_what_runs_an_action_that_cannot_run() {
    let mut declared = Declared::new();
    let save = declared.button("save");
    declared.ui.set_unavailable("save", Some("nothing changed"));
    declared.ui.set_state(save, super::ElementState::default());
    let state = declared.ui.node(save).expect("there").state;
    assert!(
        state.shows_disabled(),
        "`runs`: disabled while it cannot run"
    );
}

/// An action queued for an agent, then a set given that keeps it from agents, before the program
/// takes its actions.
#[test]
fn a_run_queued_for_an_agent_goes_once_its_action_is_the_person_s() {
    let mut declared = Declared::new();
    declared.ui.set_actions(Declared::actions(true));
    let listen = uwui_agent::actions::Request::Run {
        name: "listen".to_owned(),
        arguments: BTreeMap::new(),
        target: None,
    };
    let page = uwui_agent::page::Page::new(1, usize::MAX);
    crate::agents::actions::answer(&mut declared.ui, &listen, AGENT, page, || false)
        .expect("an agent's too");
    declared.ui.set_actions(Declared::actions(false));
    assert_eq!(
        declared.ran(),
        [""; 0],
        "the set in force says the person's"
    );
}

/// A layer closed gives the focus back to what an agent had given it to, the person's since.
#[test]
fn a_focus_given_back_as_a_layer_closes_stays_an_agent_s() {
    let mut declared = Declared::new();
    declared.ui.set_actions(Declared::actions(true));
    declared.at(PERSON_ROOT_DELAY);
    asks(&mut declared.ui, "main/listen", AgentAction::Focus).expect("an agent's too");
    declared.ui.open_palette("Find");
    declared.at(PERSON_ROOT_DELAY * 2);
    declared.ui.set_actions(Declared::actions(false));
    declared.ui.key(&pressed(Key::Named(NamedKey::Escape)));
    declared.at(PERSON_ROOT_DELAY * 4);
    declared.at(PERSON_ROOT_DELAY * 6);
    assert_eq!(declared.enter(), [""; 0], "the person's next Enter");
}

/// The person's Tab gives the focus to a row of the palette, then an agent searches: the same row
/// runs the person's action.
#[test]
fn a_row_of_the_palette_that_the_person_focused_then_an_agent_searched_under_takes_no_key() {
    let mut declared = Declared::new();
    declared.ui.open_palette("Find");
    declared.at(PERSON_ROOT_DELAY);
    declared.ui.key(&pressed(Key::Named(NamedKey::Tab)));
    let row = declared.ui.element_by_path("palette/palette/commands/#0");
    assert!(
        row.is_some() && declared.ui.focus() == row,
        "on row 0, `save`"
    );
    let value = "listen".to_owned();
    asks(
        &mut declared.ui,
        "palette/palette/search",
        AgentAction::SetValue { value },
    )
    .expect("the palette's field");
    declared.at(PERSON_ROOT_DELAY * 2);
    declared.at(PERSON_ROOT_DELAY * 4);
    assert_eq!(declared.enter(), [""; 0], "the person's next Enter");
}

/// The person's own keys still run the person's action: Tab to its button, then Enter, and Enter
/// again once a layer over it closed.
#[test]
fn the_person_s_own_keys_run_their_action_after_a_layer_closed_too() {
    let mut declared = Declared::new();
    declared.at(PERSON_ROOT_DELAY);
    let listen = declared.button("listen");
    while declared.ui.focus() != Some(listen) {
        declared.ui.key(&pressed(Key::Named(NamedKey::Tab)));
    }
    declared.at(PERSON_ROOT_DELAY * 3);
    assert_eq!(declared.enter(), ["listen"]);
    declared.ui.open_palette("Find");
    declared.at(PERSON_ROOT_DELAY * 4);
    declared.ui.key(&pressed(Key::Named(NamedKey::Escape)));
    declared.at(PERSON_ROOT_DELAY * 5);
    declared.at(PERSON_ROOT_DELAY * 7);
    assert_eq!(declared.ui.focus(), Some(listen), "given back");
    assert_eq!(declared.enter(), ["listen"]);
}

/// One element that asks its own answer and runs the person's action waits again where either
/// changes.
#[test]
fn an_element_guarded_that_runs_the_person_s_action_waits_again_for_either() {
    let mut declared = Declared::new();
    let root = declared.ui.element_by_path("main").expect("the root");
    let show = |declared: &mut Declared, revision: u64, answer: u64| {
        let listen = listen_of(&declared.ui);
        declared.ui.build(root, revision, |children| {
            let yes = Element::button("yes").runs(listen).guarded(answer);
            children.add("yes", yes, |_| {});
        });
    };
    show(&mut declared, 2, 1);
    declared.at(PERSON_ROOT_DELAY);
    declared.at(PERSON_ROOT_DELAY * 3);
    let yes = declared.button("yes");
    let press = Action {
        element: Some(yes),
        kind: ActionKind::Press,
        origin: Origin::Person,
    };
    declared.ui.act(press.clone());
    assert_eq!(declared.ran(), ["listen"], "once its half second passed");
    show(&mut declared, 3, 2);
    declared.at(PERSON_ROOT_DELAY * 3);
    declared.ui.act(press);
    assert_eq!(declared.ran(), [""; 0], "another answer asked");
}
