//! The prompt and the mark, and the person's roots, without a window: the person answers by the
//! pointer, no agent does, by an element, the focus, a command, a key's intent or a wait.

use std::time::Duration;

use crate::color::Color;
use crate::input::{ButtonState, Key, KeyCode, KeyEvent, MouseButton, NamedKey};
use uwui_agent::interface::{Action as AgentAction, Reply, Request};
use uwui_agent::page::Page;
use uwui_agent::{Agent, Attached, Decision, Fault, Level, Named};

use super::consent::{
    Consent, Mark, MarkChoice, Person as Shown, Prompt, SHOWN_NAME, shown_name, shown_path,
};
use super::{Answer, Waiting, Waits, answer, wait};
use crate::action::{Action, ActionKind, FieldValue, Intent, Origin};
use crate::declaration::{Actions, Declaration};
use crate::display::{DisplayList, Primitive};
use crate::host::{Event, Input, Person, TargetId, TargetSize, WindowFrame};
use crate::shortcuts::Shortcuts;
use crate::style::Dimension;
use crate::text::Fonts;
use crate::theme::{StyleSheet, Theme};
use crate::time::{EventTime, FrameShown, Instant};
use crate::tree::{Element, ElementId, Layer, PERSON_ROOT_DELAY, Place, Role, RootSettings, Ui};

/// The number of the agent's session that the tests answer, as its carrier would give it.
const AGENT: u64 = 7;

/// When the tests open the prompt or the mark: past the clock's zero.
const OPENED: Instant = Instant::from_nanos(1_000_000_000);

/// Fonts that the tests register.
const GEIST: &[u8] = include_bytes!("../../tests/look/Geist.ttf");
const GEIST_MONO: &[u8] = include_bytes!("../../tests/look/GeistMono.ttf");

/// The themes of colors of the tests' look, and the base that they stack on.
const DARK: &str = include_str!("../../tests/look/dark.theme.kdl");
const LIGHT: &str = include_str!("../../tests/look/light.theme.kdl");
const BASE: &str = include_str!("../../tests/look/base.theme.kdl");

/// The tests' look in `colors`, one of its themes of colors.
fn look_themes(colors: &str) -> [Theme; 2] {
    [
        Theme::from_text("base.theme", BASE),
        Theme::from_text("colors.theme", colors),
    ]
}

/// An interface of one root on the main target, 800 × 600 at scale 1, of a button, `app`, a field,
/// `note`, and a color well, `well`, drawn at time [`OPENED`]; and the button.
fn interface() -> (Ui, ElementId) {
    let mut ui = Ui::new(Fonts::new());
    ui.set_target_size(
        TargetId::MAIN,
        TargetSize::new([800, 600], 1.0).expect("a size"),
    );
    ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(OPENED));
    let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
    let mut app = None;
    ui.build(root, 0, |children| {
        let sized = |s: crate::style::StyleBuilder| {
            s.width(Dimension::Pixels(100.0))
                .height(Dimension::Pixels(40.0))
                .shrink(0.0)
        };
        app = Some(children.add("app", Element::button("app").style(sized), |_| {}));
        children.add("note", Element::text_field("").style(sized), |_| {});
        let well = Element::color_well(Color::linear(0.2, 0.4, 0.6)).style(sized);
        children.add("well", well, |_| {});
    });
    ui.frame(TargetId::MAIN);
    (ui, app.expect("built"))
}

fn agent(name: &str, session: u64) -> Agent {
    Agent {
        agent: Named::new(name, "1.0"),
        client: Named::new("an MCP server", "0.1"),
        executable: Some("/usr/bin/an-mcp-server".to_owned()),
        session,
    }
}

/// Moves the interface's time to `after` past [`OPENED`], and draws a frame.
fn later(ui: &mut Ui, after: Duration) {
    ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(OPENED + after));
    ui.frame(TargetId::MAIN);
}

/// A person's click in the middle of `id`, through the host's input.
fn click(ui: &mut Ui, id: ElementId) {
    let rect = ui.rect(id).expect("laid out");
    ui.pointer_moved(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
}

/// The person's Tab, until `id` holds the focus.
fn tab_to(ui: &mut Ui, id: ElementId) {
    for _ in 0..3 {
        ui.act(Action {
            element: None,
            kind: ActionKind::Intent(Intent::Next),
            origin: Origin::Person,
        });
        if ui.focus() == Some(id) {
            return;
        }
    }
    panic!("no Tab reaches it");
}

fn page() -> Page {
    Page::new(1, usize::MAX)
}

fn reply(ui: &mut Ui, request: Request) -> Result<Reply, Fault> {
    match answer(ui, &request, AGENT, page(), || false)? {
        Answer::Reply(reply) => Ok(reply),
        Answer::Capture(shown) => Err(Fault::new(0, format!("a capture: {shown:?}"))),
    }
}

/// The paths of every element that an agent lists.
fn listed(ui: &mut Ui) -> Vec<String> {
    let request = Request::Elements {
        role: String::new(),
        name: String::new(),
        cursor: None,
        limit: None,
        bytes: None,
    };
    let Ok(Reply::Elements { elements, .. }) = reply(ui, request) else {
        panic!("elements");
    };
    elements.into_iter().map(|element| element.path).collect()
}

fn agent_act(ui: &mut Ui, element: &str, action: AgentAction) -> Result<Reply, Fault> {
    reply(
        ui,
        Request::Act {
            element: element.to_owned(),
            action,
        },
    )
}

fn refused(outcome: Result<Reply, Fault>) -> String {
    let fault = outcome.expect_err("refused");
    assert_eq!(fault.code, Fault::REFUSED, "{fault:?}");
    fault.message
}

/// The answers that the prompt reads from the person's actions, which the host takes.
fn answers(ui: &mut Ui, prompt: &mut Prompt) -> Vec<Consent> {
    ui.take_person_actions()
        .iter()
        .filter_map(|action| prompt.answer(action))
        .collect()
}

fn path(ui: &Ui, id: ElementId) -> String {
    ui.path_text(id).expect("a path")
}

/// A person's click answers the prompt once the half second after its first frame has passed, not before; no
/// button holds the focus as it opens, and what lies below it takes no click.
#[test]
fn a_person_s_pointer_answers_the_prompt_after_its_first_half_second() {
    let (mut ui, app) = interface();
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.focus(), None, "no button focused at first");
    assert!(ui.asks_person(TargetId::MAIN));
    let always = ui
        .element_by_path("agents-prompt/panel/buttons/allow-always")
        .expect("its button");
    later(&mut ui, PERSON_ROOT_DELAY - Duration::from_millis(100));
    click(&mut ui, always);
    assert_eq!(answers(&mut ui, &mut prompt), [], "too soon");
    later(&mut ui, PERSON_ROOT_DELAY);
    click(&mut ui, app);
    assert_eq!(
        ui.take_actions(),
        [],
        "the program's button lies below the prompt"
    );
    click(&mut ui, always);
    assert_eq!(
        ui.take_actions(),
        [],
        "the program never sees the person's answer"
    );
    let actions = ui.take_person_actions();
    assert_eq!(
        actions
            .iter()
            .map(|action| action.origin)
            .collect::<Vec<_>>(),
        [Origin::Person]
    );
    assert_eq!(
        prompt.answer(&actions[0]),
        Some(Consent::Always(Level::Look))
    );
    prompt.close(&mut ui);
    assert!(!ui.asks_person(TargetId::MAIN));
    ui.frame(TargetId::MAIN);
    click(&mut ui, app);
    assert_eq!(ui.take_actions().len(), 1, "the program takes clicks again");
}

/// The prompt names the agent and its client as they name themselves, and the executable as the
/// system does, its texts cleaned.
#[test]
fn the_prompt_names_the_agent_its_client_and_the_executable() {
    let (mut ui, _) = interface();
    let mut asking = agent("claude\u{202E}edoc", AGENT);
    asking.executable = None;
    let _prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &asking);
    let text = |ui: &Ui, key: &str| {
        let id = ui
            .element_by_path(&format!("agents-prompt/panel/texts/{key}"))
            .expect("a line");
        ui.meaning_of(id).expect("read").name
    };
    assert_eq!(text(&ui, "title"), "An agent asks to drive a game");
    assert_eq!(text(&ui, "agent"), "Agent: “claudeedoc 1.0”");
    assert_eq!(text(&ui, "client"), "Through: “an MCP server 0.1”");
    assert_eq!(
        text(&ui, "executable"),
        "Program that connected: unknown to the system"
    );
    // A grant is bound to the executable: without one, *Always* is not offered.
    assert!(
        ui.element_by_path("agents-prompt/panel/buttons/allow-always")
            .is_none()
    );
    assert!(
        ui.element_by_path("agents-prompt/panel/buttons/allow-once")
            .is_some()
    );
}

/// No agent lists, finds, waits on, captures, styles or acts on the prompt, by an element, an
/// intent or a declared action's name, and none acts on its window while it shows; what an agent asks of the
/// interface itself, its press or `Accept` through the focus, queues nothing there.
#[test]
fn no_agent_answers_the_prompt() {
    let (mut ui, _) = interface();
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    later(&mut ui, PERSON_ROOT_DELAY);
    let once = ui
        .element_by_path("agents-prompt/panel/buttons/allow-once")
        .expect("its button");
    let once_path = path(&ui, once);
    let refuse = prompt_button(&ui, "refuse");
    let paths = listed(&mut ui);
    assert!(paths.contains(&"main/app".to_owned()), "{paths:?}");
    assert!(
        paths.iter().all(|path| !path.starts_with("agents-prompt")),
        "{paths:?}"
    );
    assert!(refused(agent_act(&mut ui, &once_path, AgentAction::Press)).contains("no element"));
    assert!(refused(agent_act(&mut ui, &once_path, AgentAction::Focus)).contains("no element"));
    for action in [AgentAction::Accept, AgentAction::Next, AgentAction::Cancel] {
        assert!(
            refused(agent_act(&mut ui, "", action)).contains("asks the person"),
            "refused while the prompt shows"
        );
    }
    assert!(
        refused(agent_act(&mut ui, "main/app", AgentAction::Press)).contains("asks the person")
    );
    for target in [None, Some(0)] {
        let run = super::actions::barred(&ui, "allow", target);
        assert!(run.is_err_and(|fault| fault.message.contains("asks the person")));
    }
    let rect = ui.rect(once).expect("laid out");
    let Ok(Reply::Elements { elements, .. }) = reply(
        &mut ui,
        Request::ElementAt {
            x: (rect.x + 1.0) as u32,
            y: (rect.y + 1.0) as u32,
            target: None,
        },
    ) else {
        panic!("elements");
    };
    assert_eq!(elements, [], "nothing of the person's at its pixel");
    for request in [
        Request::CaptureElement {
            element: once_path.clone(),
        },
        Request::Style {
            element: once_path.clone(),
        },
    ] {
        assert!(refused(reply(&mut ui, request)).contains("no element"));
    }
    // A wait for the prompt's buttons is held, never met; one for the program's is met.
    let mut waits = Waits::default();
    let waiting = |ui: &mut Ui, waits: &mut Waits, name: &str| {
        let request = Request::Wait {
            target: 0,
            role: "button".to_owned(),
            name: name.to_owned(),
            holding: Vec::new(),
            lacking: Vec::new(),
            absent: false,
            after: None,
            limit: None,
            bytes: None,
        };
        wait(ui, waits, &request, page(), || false).expect("read")
    };
    assert!(matches!(
        waiting(&mut ui, &mut waits, "Allow"),
        Waiting::Held(_)
    ));
    assert!(matches!(
        waiting(&mut ui, &mut waits, "app"),
        Waiting::Reply(_)
    ));
    let check = waits.check(&mut ui, TargetId::MAIN);
    assert!(check.met.is_empty(), "the prompt's buttons are no agent's");
    waits.clear(Some(&mut ui));
    // The interface itself takes nothing of an agent's on the person's root: a press, or an
    // `Accept` through a focus that the person's Tab gave.
    ui.act(Action {
        element: Some(once),
        kind: ActionKind::Press,
        origin: Origin::Agent(AGENT),
    });
    assert_eq!(ui.take_actions(), [], "nothing queued of the agent's");
    ui.act(Action {
        element: None,
        kind: ActionKind::Intent(Intent::Next),
        origin: Origin::Person,
    });
    assert_eq!(
        ui.focus(),
        Some(refuse),
        "the person's Tab reaches the prompt, its Refuse first"
    );
    for intent in [Intent::Accept, Intent::Next] {
        ui.act(Action {
            element: None,
            kind: ActionKind::Intent(intent),
            origin: Origin::Agent(AGENT),
        });
    }
    assert_eq!(ui.take_actions(), [], "nothing queued of the agent's");
    assert_eq!(
        ui.focus(),
        Some(refuse),
        "no agent moves the person's focus"
    );
    ui.act(Action {
        element: None,
        kind: ActionKind::Intent(Intent::Accept),
        origin: Origin::Person,
    });
    assert_eq!(answers(&mut ui, &mut prompt), [Consent::Refused]);
}

/// The program's roots, a modal one among them, opened while the prompt shows, stand below it:
/// the prompt keeps the focus and takes the person's click.
#[test]
fn the_program_s_roots_stand_below_the_person_s() {
    let (mut ui, _) = interface();
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    let dialog = ui.add_root(
        "dialog",
        RootSettings {
            modal: true,
            ..RootSettings::on(TargetId::MAIN)
        },
        |s| s,
    );
    ui.build(dialog, 0, |children| {
        let ok = Element::button("ok").style(|s| {
            s.width(Dimension::Pixels(100.0))
                .height(Dimension::Pixels(40.0))
        });
        children.add("ok", ok, |_| {});
    });
    assert_eq!(ui.roots().last(), Some(&prompt.root()), "the prompt on top");
    later(&mut ui, PERSON_ROOT_DELAY);
    ui.act(Action {
        element: None,
        kind: ActionKind::Intent(Intent::Next),
        origin: Origin::Person,
    });
    let focus = ui.focus().expect("a focus");
    assert!(ui.is_persons(focus), "the person's Tab stays in the prompt");
    let refuse = ui
        .element_by_path("agents-prompt/panel/buttons/refuse")
        .expect("its button");
    click(&mut ui, refuse);
    assert_eq!(answers(&mut ui, &mut prompt), [Consent::Refused]);
    prompt.close(&mut ui);
    ui.frame(TargetId::MAIN);
    let ok = ui.element_by_path("dialog/ok").expect("the dialog");
    click(&mut ui, ok);
    assert_eq!(
        ui.take_actions().len(),
        1,
        "the program's dialog takes the click then"
    );
}

/// The mark names each agent attached, numbered where two give one name, offers to forget the
/// granted alone, answers the person's click alone, stays out of every agent's reach, and leaves
/// the program's elements to agents; it goes with the last agent.
#[test]
fn the_mark_names_each_agent_and_answers_the_person_alone() {
    let (mut ui, app) = interface();
    let mut mark = Mark::new();
    let attached = [
        Attached {
            agent: agent("claude", 3),
            granted: true,
            level: Level::Act,
            asked_to_act: false,
        },
        Attached {
            agent: agent("claude", 4),
            granted: false,
            level: Level::Act,
            asked_to_act: false,
        },
        Attached {
            agent: agent("codex", 5),
            granted: false,
            level: Level::Act,
            asked_to_act: false,
        },
    ];
    mark.show(&mut ui, TargetId::MAIN, &attached);
    ui.frame(TargetId::MAIN);
    let label = |ui: &Ui, session: u64| {
        let id = ui
            .element_by_path(&format!("agents-mark/panel/#{session}/name"))
            .expect("a row");
        ui.meaning_of(id).expect("read").name
    };
    assert_eq!(label(&ui, 3), "Agent attached: claude (1)");
    assert_eq!(label(&ui, 4), "Agent attached: claude (2)");
    assert_eq!(label(&ui, 5), "Agent attached: codex");
    assert!(ui.element_by_path("agents-mark/panel/#3/forget").is_some());
    assert!(ui.element_by_path("agents-mark/panel/#4/forget").is_none());
    assert!(!ui.asks_person(TargetId::MAIN), "the mark is not modal");
    let paths = listed(&mut ui);
    assert!(
        paths.iter().all(|path| !path.starts_with("agents-mark")),
        "{paths:?}"
    );
    let detach = ui
        .element_by_path("agents-mark/panel/#4/detach")
        .expect("its button");
    let detach_path = path(&ui, detach);
    assert!(refused(agent_act(&mut ui, &detach_path, AgentAction::Press)).contains("no element"));
    // An agent still drives the program, and its Tab never reaches the mark.
    later(&mut ui, PERSON_ROOT_DELAY);
    assert_eq!(
        agent_act(&mut ui, "main/app", AgentAction::Press),
        Ok(Reply::Done)
    );
    assert_eq!(
        ui.take_actions(),
        [Action {
            element: Some(app),
            kind: ActionKind::Press,
            origin: Origin::Agent(AGENT),
        }]
    );
    for _ in 0..4 {
        assert_eq!(agent_act(&mut ui, "", AgentAction::Next), Ok(Reply::Done));
        assert!(ui.focus().is_none_or(|focus| !ui.is_persons(focus)));
    }
    // The person's focus on the mark keeps every agent's intent out.
    ui.set_focus(Some(detach));
    assert!(refused(agent_act(&mut ui, "", AgentAction::Accept)).contains("the person's"));
    click(&mut ui, detach);
    let actions = ui.take_person_actions();
    let choices: Vec<_> = actions
        .iter()
        .filter_map(|action| mark.answer(action))
        .collect();
    assert_eq!(choices, [MarkChoice::Detach(4)]);
    let forget = ui
        .element_by_path("agents-mark/panel/#3/forget")
        .expect("its button");
    click(&mut ui, forget);
    let actions = ui.take_person_actions();
    let choices: Vec<_> = actions
        .iter()
        .filter_map(|action| mark.answer(action))
        .collect();
    assert_eq!(choices, [MarkChoice::Forget(3)]);
    // Shown again with fewer agents, then none: its root goes with the last.
    mark.show(&mut ui, TargetId::MAIN, &attached[2..]);
    assert!(ui.element_by_path("agents-mark/panel/#4/name").is_none());
    assert!(ui.element_by_path("agents-mark/panel/#5/name").is_some());
    mark.show(&mut ui, TargetId::MAIN, &[]);
    assert_eq!(mark.root(), None);
    assert!(ui.element_by_path("agents-mark").is_none());
}

/// What an agent does carries its origin, and what follows from it too: a field's change and
/// commit by an agent's value and `Accept`; the person's click, the person's.
#[test]
fn each_action_carries_its_origin() {
    let (mut ui, app) = interface();
    assert_eq!(
        agent_act(
            &mut ui,
            "main/note",
            AgentAction::SetValue {
                value: "typed".to_owned()
            }
        ),
        Ok(Reply::Done)
    );
    assert_eq!(
        agent_act(&mut ui, "main/note", AgentAction::Focus),
        Ok(Reply::Done)
    );
    assert_eq!(agent_act(&mut ui, "", AgentAction::Accept), Ok(Reply::Done));
    let actions = ui.take_actions();
    assert!(
        actions
            .iter()
            .any(|action| matches!(action.kind, ActionKind::Committed(FieldValue::Text(_)))),
        "{actions:?}"
    );
    assert!(
        actions
            .iter()
            .all(|action| action.origin == Origin::Agent(AGENT)),
        "{actions:?}"
    );
    click(&mut ui, app);
    let actions = ui.take_actions();
    assert!(
        !actions.is_empty() && actions.iter().all(|action| action.origin == Origin::Person),
        "{actions:?}"
    );
}

/// A name is shown without what controls lines or the direction of text, cut and marked, or
/// `(no name)` when nothing is left.
#[test]
fn names_are_shown_cut_and_cleaned() {
    assert_eq!(shown_name("claude"), "claude");
    assert_eq!(shown_name("a\nb\u{202E}c\u{200B}d\u{2066}"), "abcd");
    assert_eq!(shown_name("  \u{202E} \n"), "(no name)");
    // Drawn blank: Braille's, the music's empty note, the hieroglyphs' blanks.
    assert_eq!(
        shown_name("\u{2800} \u{1D159}\u{13441}\u{13442}"),
        "(no name)"
    );
    let long = shown_name(&"é".repeat(SHOWN_NAME + 10));
    assert_eq!(long.chars().count(), SHOWN_NAME);
    assert!(long.ends_with('…'));
    assert_eq!(shown_name(&"é".repeat(SHOWN_NAME)), "é".repeat(SHOWN_NAME));
}

/// Moves the interface's time to `after` past [`OPENED`], as an event would, drawing nothing.
fn at(ui: &mut Ui, after: Duration) {
    ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(OPENED + after));
}

/// The prompt's button `key`.
fn prompt_button(ui: &Ui, key: &str) -> ElementId {
    ui.element_by_path(&format!("agents-prompt/panel/buttons/{key}"))
        .expect("its button")
}

/// The prompt opened while the interface rested, its clock behind, counts its half second from its
/// first frame, whatever time it last had: a click or the person's keys just after it first shows
/// answer nothing.
#[test]
fn the_half_second_counts_from_the_prompt_s_first_frame() {
    let (mut ui, _) = interface();
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    let always = prompt_button(&ui, "allow-always");
    // At rest for ten seconds, then its first frame.
    later(&mut ui, Duration::from_secs(10));
    at(&mut ui, Duration::from_millis(10_050));
    click(&mut ui, always);
    for intent in [Intent::Next, Intent::Accept] {
        ui.act(Action {
            element: None,
            kind: ActionKind::Intent(intent),
            origin: Origin::Person,
        });
    }
    assert_eq!(
        answers(&mut ui, &mut prompt),
        [],
        "too soon after it showed"
    );
    later(&mut ui, Duration::from_secs(10) + PERSON_ROOT_DELAY);
    click(&mut ui, always);
    assert_eq!(
        answers(&mut ui, &mut prompt),
        [Consent::Always(Level::Look)]
    );
}

/// A press begun in the half second acts at no release, even one after it.
#[test]
fn a_press_begun_in_the_half_second_acts_at_no_release() {
    let (mut ui, _) = interface();
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    let once = prompt_button(&ui, "allow-once");
    let rect = ui.rect(once).expect("laid out");
    at(&mut ui, PERSON_ROOT_DELAY - Duration::from_millis(50));
    ui.pointer_moved(rect.x + 1.0, rect.y + 1.0);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    later(&mut ui, PERSON_ROOT_DELAY + Duration::from_millis(50));
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
    assert_eq!(answers(&mut ui, &mut prompt), [], "pressed too soon");
    click(&mut ui, once);
    assert_eq!(answers(&mut ui, &mut prompt), [Consent::Once(Level::Look)]);
}

/// The window taking the focus starts the half second again: the click that brought it forward
/// answers nothing.
#[test]
fn the_window_s_focus_starts_the_half_second_again() {
    let (mut ui, _) = interface();
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    let refuse = prompt_button(&ui, "refuse");
    let focused = OPENED + Duration::from_secs(2);
    let _ = ui.event(Event::new(
        TargetId::MAIN,
        EventTime::simulated(focused),
        Input::Focus(true),
    ));
    click(&mut ui, refuse);
    assert_eq!(
        answers(&mut ui, &mut prompt),
        [],
        "the click that focused the window"
    );
    later(&mut ui, Duration::from_secs(2) + PERSON_ROOT_DELAY);
    click(&mut ui, refuse);
    assert_eq!(answers(&mut ui, &mut prompt), [Consent::Refused]);
}

/// The prompt and the mark read a person's press alone: an agent's, or another action of the
/// person's on their buttons, answers nothing.
#[test]
fn the_prompt_and_the_mark_read_a_person_s_press_alone() {
    let (mut ui, _) = interface();
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    let mut mark = Mark::new();
    mark.show(
        &mut ui,
        TargetId::MAIN,
        &[Attached {
            agent: agent("claude", AGENT),
            granted: true,
            level: Level::Act,
            asked_to_act: false,
        }],
    );
    let once = prompt_button(&ui, "allow-once");
    let detach = ui
        .element_by_path(&format!("agents-mark/panel/#{AGENT}/detach"))
        .expect("its button");
    for element in [once, detach] {
        for (kind, origin) in [
            (ActionKind::Press, Origin::Agent(AGENT)),
            (ActionKind::ContextMenu { at: [0.0, 0.0] }, Origin::Person),
            (ActionKind::Intent(Intent::Accept), Origin::Person),
        ] {
            let action = Action {
                element: Some(element),
                kind,
                origin,
            };
            assert_eq!(prompt.answer(&action), None, "{action:?}");
            assert_eq!(mark.answer(&action), None, "{action:?}");
        }
    }
    let pressed = |element| Action {
        element: Some(element),
        kind: ActionKind::Press,
        origin: Origin::Person,
    };
    assert_eq!(
        prompt.answer(&pressed(once)),
        Some(Consent::Once(Level::Look))
    );
    assert_eq!(
        mark.answer(&pressed(detach)),
        Some(MarkChoice::Detach(AGENT))
    );
    assert_eq!(prompt.answer(&pressed(detach)), None);
    assert_eq!(mark.answer(&pressed(once)), None);
}

/// A wait held before the prompt opens is not met by its buttons as they appear.
#[test]
fn a_wait_held_across_the_prompt_appearing_is_not_met_by_it() {
    let (mut ui, _) = interface();
    let mut waits = Waits::default();
    let request = Request::Wait {
        target: 0,
        role: "button".to_owned(),
        name: "Allow".to_owned(),
        holding: Vec::new(),
        lacking: Vec::new(),
        absent: false,
        after: None,
        limit: None,
        bytes: None,
    };
    let held = wait(&mut ui, &mut waits, &request, page(), || false).expect("read");
    assert!(matches!(held, Waiting::Held(_)));
    let _prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    assert!(waits.check(&mut ui, TargetId::MAIN).met.is_empty());
    waits.clear(Some(&mut ui));
}

/// An agent's Tab reaches the program's elements while the mark shows, never the mark's; an agent
/// takes no focus that the mark holds, nor acts through it.
#[test]
fn an_agent_s_focus_never_reaches_nor_leaves_the_mark() {
    let (mut ui, app) = interface();
    let mut mark = Mark::new();
    mark.show(
        &mut ui,
        TargetId::MAIN,
        &[Attached {
            agent: agent("claude", AGENT),
            granted: false,
            level: Level::Act,
            asked_to_act: false,
        }],
    );
    ui.frame(TargetId::MAIN);
    later(&mut ui, PERSON_ROOT_DELAY);
    assert_eq!(ui.focus(), None);
    assert_eq!(agent_act(&mut ui, "", AgentAction::Next), Ok(Reply::Done));
    assert_eq!(ui.focus(), Some(app), "the agent's Tab reached the program");
    let detach = ui
        .element_by_path(&format!("agents-mark/panel/#{AGENT}/detach"))
        .expect("its button");
    ui.set_focus(Some(detach));
    for (element, action) in [
        ("main/app", AgentAction::Focus),
        ("", AgentAction::Next),
        ("", AgentAction::Accept),
    ] {
        assert!(refused(agent_act(&mut ui, element, action)).contains("the person's focus"));
    }
    ui.as_origin(Origin::Agent(AGENT), |ui| ui.set_focus(Some(app)));
    assert_eq!(ui.focus(), Some(detach), "the person's focus stays");
    ui.act(Action {
        element: None,
        kind: ActionKind::Intent(Intent::Accept),
        origin: Origin::Person,
    });
    let actions = ui.take_person_actions();
    assert_eq!(
        actions
            .iter()
            .filter_map(|action| mark.answer(action))
            .collect::<Vec<_>>(),
        [MarkChoice::Detach(AGENT)]
    );
}

/// The mark follows the target that it is shown on, and its target removed, shows again on
/// another.
#[test]
fn the_mark_follows_its_target() {
    let (mut ui, _) = interface();
    ui.set_target_size(
        TargetId(2),
        TargetSize::new([400, 300], 1.0).expect("a size"),
    );
    let attached = [Attached {
        agent: agent("claude", 3),
        granted: false,
        level: Level::Act,
        asked_to_act: false,
    }];
    let target = |ui: &Ui, mark: &Mark| {
        mark.root()
            .and_then(|root| ui.root_settings(root))
            .map(|settings| settings.target)
    };
    let mut mark = Mark::new();
    mark.show(&mut ui, TargetId(2), &attached);
    assert_eq!(target(&ui, &mark), Some(TargetId(2)));
    mark.show(&mut ui, TargetId::MAIN, &attached);
    assert_eq!(target(&ui, &mark), Some(TargetId::MAIN));
    mark.show(&mut ui, TargetId(2), &attached);
    ui.remove_target(TargetId(2));
    mark.show(&mut ui, TargetId::MAIN, &attached);
    assert_eq!(target(&ui, &mark), Some(TargetId::MAIN));
}

/// A program's root moved onto the prompt's target stands below it.
#[test]
fn a_root_moved_onto_the_prompt_s_target_stands_below_it() {
    let (mut ui, _) = interface();
    ui.set_target_size(
        TargetId(2),
        TargetSize::new([400, 300], 1.0).expect("a size"),
    );
    let side = ui.add_root("side", RootSettings::on(TargetId(2)), |s| s);
    let prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.set_root(side, RootSettings::on(TargetId::MAIN));
    assert_eq!(ui.roots().last(), Some(&prompt.root()));
}

/// What the person typed and did not commit no agent's focus elsewhere commits: the person's does,
/// as theirs.
#[test]
fn what_the_person_typed_is_committed_as_the_person_s() {
    let (mut ui, _) = interface();
    let note = ui.element_by_path("main/note").expect("the field");
    ui.set_focus(Some(note));
    assert!(ui.restore_typed(note, "typed by the person"));
    let _ = ui.take_actions();
    let why = refused(agent_act(&mut ui, "main/app", AgentAction::Focus));
    assert!(why.contains("the person is typing"), "{why}");
    assert_eq!(ui.take_actions(), []);
    ui.set_focus(None);
    let commits: Vec<Origin> = ui
        .take_actions()
        .into_iter()
        .filter(|action| matches!(action.kind, ActionKind::Committed(FieldValue::Text(_))))
        .map(|action| action.origin)
        .collect();
    assert_eq!(commits, [Origin::Person]);
}

/// A color that an agent sets through a well's picker reaches the program as the agent's.
#[test]
fn a_color_set_by_an_agent_through_the_picker_is_the_agent_s() {
    let (mut ui, _) = interface();
    let well = ui.element_by_path("main/well").expect("the well");
    assert_eq!(
        agent_act(&mut ui, "main/well", AgentAction::Press),
        Ok(Reply::Done)
    );
    ui.frame(TargetId::MAIN);
    let Ok(Reply::Elements { elements, .. }) = reply(
        &mut ui,
        Request::Elements {
            role: String::new(),
            name: "red".to_owned(),
            cursor: None,
            limit: None,
            bytes: None,
        },
    ) else {
        panic!("elements");
    };
    let red = elements
        .first()
        .expect("the picker's red channel")
        .path
        .clone();
    let value = AgentAction::SetValue {
        value: "0.5".to_owned(),
    };
    assert_eq!(agent_act(&mut ui, &red, value), Ok(Reply::Done));
    let of_well: Vec<Origin> = ui
        .take_actions()
        .into_iter()
        .filter(|action| action.element == Some(well))
        .map(|action| action.origin)
        .collect();
    assert!(!of_well.is_empty());
    assert!(
        of_well.iter().all(|&origin| origin == Origin::Agent(AGENT)),
        "{of_well:?}"
    );
}

/// Screen readers read the prompt as a dialog and the mark as a status.
#[test]
fn screen_readers_read_the_prompt_and_the_mark() {
    let (mut ui, _) = interface();
    let _prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    let mut mark = Mark::new();
    mark.show(
        &mut ui,
        TargetId::MAIN,
        &[Attached {
            agent: agent("claude", AGENT),
            granted: false,
            level: Level::Act,
            asked_to_act: false,
        }],
    );
    ui.frame(TargetId::MAIN);
    let role = |ui: &Ui, path: &str| {
        let id = ui.element_by_path(path).expect("a panel");
        ui.meaning_of(id).expect("read").role
    };
    assert_eq!(role(&ui, "agents-prompt/panel"), Role::Dialog);
    // The question alone is said as it comes, without the name that the agent gives itself.
    assert_eq!(role(&ui, "agents-prompt/panel/texts/title"), Role::Alert);
    assert_eq!(role(&ui, "agents-prompt/panel/texts/agent"), Role::Label);
    assert_eq!(role(&ui, "agents-mark/panel"), Role::Status);
}

/// An executable's path is cut in its middle, its file's name kept; a name drops the separators of
/// lines and paragraphs and the soft hyphen.
#[test]
fn a_path_keeps_its_file_s_name() {
    let path = format!("/nix/store/{}-claude-code-2.1.3/bin/claude", "a".repeat(32));
    let shown = shown_path(&path);
    assert_eq!(shown.chars().count(), SHOWN_NAME);
    assert!(shown.starts_with("/nix/store/"), "{shown}");
    assert!(shown.ends_with("claude-code-2.1.3/bin/claude"), "{shown}");
    assert_eq!(shown_path("/usr/bin/claude"), "/usr/bin/claude");
    assert_eq!(shown_name("cla\u{00AD}ude\u{2028}x\u{2029}"), "claudex");
}

/// The mark, the top root, comes after the program in the person's Tab order; with the person's
/// focus on it, an agent still presses the program's buttons, but neither moves that focus nor
/// gives it to the mark.
#[test]
fn the_person_s_focus_on_the_mark_leaves_agents_the_program() {
    let (mut ui, app) = interface();
    let mut mark = Mark::new();
    mark.show(
        &mut ui,
        TargetId::MAIN,
        &[Attached {
            agent: agent("claude", AGENT),
            granted: false,
            level: Level::Act,
            asked_to_act: false,
        }],
    );
    ui.frame(TargetId::MAIN);
    ui.act(Action {
        element: None,
        kind: ActionKind::Intent(Intent::Next),
        origin: Origin::Person,
    });
    assert_eq!(
        ui.focus(),
        Some(app),
        "the person's Tab enters the program first"
    );
    let detach = ui
        .element_by_path(&format!("agents-mark/panel/#{AGENT}/detach"))
        .expect("its button");
    ui.as_origin(Origin::Agent(AGENT), |ui| ui.set_focus(Some(detach)));
    assert_eq!(ui.focus(), Some(app), "no agent gives the mark the focus");
    ui.set_focus(Some(detach));
    assert_eq!(
        agent_act(&mut ui, "main/app", AgentAction::Press),
        Ok(Reply::Done)
    );
    assert_eq!(
        ui.take_actions(),
        [Action {
            element: Some(app),
            kind: ActionKind::Press,
            origin: Origin::Agent(AGENT),
        }]
    );
    assert_eq!(ui.focus(), Some(detach));
}

/// The mark, once pressed, holds the focus: the program's shortcuts still reach the program, which
/// reads no element of the mark.
#[test]
fn a_shortcut_reaches_the_program_while_the_mark_holds_the_focus() {
    let (mut ui, _) = interface();
    let save = Declaration::new("save", "Save", "file");
    ui.set_actions(Actions::new([save]).expect("a set of actions"));
    let table = "version 1\nscope global {\n    \"F5\" \"save\"\n}\n";
    ui.set_shortcuts(&[Shortcuts::from_text("save.keys.kdl", table)])
        .expect("a table");
    let mut mark = Mark::new();
    let attached = Attached {
        agent: agent("claude", AGENT),
        granted: false,
        level: Level::Act,
        asked_to_act: false,
    };
    mark.show(&mut ui, TargetId::MAIN, &[attached]);
    ui.frame(TargetId::MAIN);
    later(&mut ui, PERSON_ROOT_DELAY);
    let detach = ui
        .element_by_path(&format!("agents-mark/panel/#{AGENT}/detach"))
        .expect("its button");
    ui.set_focus(Some(detach));
    assert_eq!(ui.focus(), Some(detach));
    ui.key(&KeyEvent {
        physical: KeyCode::Unidentified,
        logical: Key::Named(NamedKey::F5),
        text: None,
        state: ButtonState::Pressed,
        repeat: false,
    });
    let given = ui.take_actions();
    assert_eq!(given.len(), 1, "{given:?}");
    assert!(matches!(&given[0].kind, ActionKind::Run(call) if call.name() == "save"));
    assert_eq!(given[0].element, None);
    assert_eq!(ui.take_person_actions(), []);
}

/// A floating layer of the program's, raised by the person's press while the mark shows, stays
/// below the mark.
#[test]
fn a_layer_raised_stays_below_the_mark() {
    let (mut ui, app) = interface();
    let layer = Layer {
        place: Place::Floating {
            over: app,
            origin: [300.0, 300.0],
            size: [200.0, 100.0],
        },
        modal: false,
        dismiss: false,
    };
    let floating = ui.open_layer("floating", layer, |s| s);
    ui.build(floating, 0, |children| {
        let sized = Element::button("inside").style(|s| {
            s.width(Dimension::Pixels(100.0))
                .height(Dimension::Pixels(40.0))
        });
        children.add("inside", sized, |_| {});
    });
    let mut mark = Mark::new();
    mark.show(
        &mut ui,
        TargetId::MAIN,
        &[Attached {
            agent: agent("claude", AGENT),
            granted: false,
            level: Level::Act,
            asked_to_act: false,
        }],
    );
    ui.frame(TargetId::MAIN);
    let inside = ui.element_by_path("floating/inside").expect("its button");
    click(&mut ui, inside);
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.roots().last().copied(), mark.root(), "the mark on top");
}

/// The prompt moved to another target counts its half second again from its first frame there.
#[test]
fn a_prompt_moved_counts_its_half_second_again() {
    let (mut ui, _) = interface();
    ui.set_target_size(
        TargetId(2),
        TargetSize::new([800, 600], 1.0).expect("a size"),
    );
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    later(&mut ui, PERSON_ROOT_DELAY * 2);
    let once = prompt_button(&ui, "allow-once");
    ui.set_root(
        prompt.root(),
        RootSettings {
            modal: true,
            ..RootSettings::on(TargetId(2))
        },
    );
    ui.set_frame_shown(
        TargetId(2),
        FrameShown::simulated(OPENED + PERSON_ROOT_DELAY * 2),
    );
    ui.frame(TargetId(2));
    ui.act(Action {
        element: Some(once),
        kind: ActionKind::Press,
        origin: Origin::Person,
    });
    assert_eq!(
        answers(&mut ui, &mut prompt),
        [],
        "too soon on its new target"
    );
    ui.set_frame_shown(
        TargetId(2),
        FrameShown::simulated(OPENED + PERSON_ROOT_DELAY * 3),
    );
    ui.frame(TargetId(2));
    ui.act(Action {
        element: Some(once),
        kind: ActionKind::Press,
        origin: Origin::Person,
    });
    assert_eq!(answers(&mut ui, &mut prompt), [Consent::Once(Level::Look)]);
}

/// The time that a host or an event gives may pass the prompt's half second between two frames: a
/// frame is due at once, or its buttons would stay disabled until something else changed.
#[test]
fn a_prompt_whose_half_second_passed_without_a_frame_asks_for_one() {
    let (mut ui, _) = interface();
    let _prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    let once = prompt_button(&ui, "allow-once");
    let passed = OPENED + PERSON_ROOT_DELAY + Duration::from_millis(20);
    ui.set_now(passed);
    assert!(ui.state(once).expect("a state").disabled, "drawn so");
    assert_eq!(ui.next_frame_due(TargetId::MAIN), Some(passed));
    later(&mut ui, passed - OPENED);
    assert!(!ui.state(once).expect("a state").disabled);
    assert_eq!(ui.next_frame_due(TargetId::MAIN), None);
}

/// The prompt shows its half second without actions: its buttons are disabled until it passes,
/// the interface asks for the frame at which it does, and a Tab finds them in the order
/// *Refuse*, *Allow this time*, *Always allow this agent*, then the choice, read before them.
#[test]
fn the_prompt_s_buttons_are_disabled_for_its_half_second_refuse_first() {
    let (mut ui, _) = interface();
    let _prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    let buttons = [
        "buttons/refuse",
        "buttons/allow-once",
        "buttons/allow-always",
        "texts/may/level/look",
        "texts/may/level/act",
    ]
    .map(|key| {
        ui.element_by_path(&format!("agents-prompt/panel/{key}"))
            .expect("its control")
    });
    let disabled = |ui: &Ui| buttons.map(|id| ui.state(id).expect("a state").disabled);
    assert_eq!(disabled(&ui), [true; 5], "disabled as it shows");
    assert_eq!(
        ui.next_frame_due(TargetId::MAIN),
        Some(OPENED + PERSON_ROOT_DELAY),
        "a frame asked for as they take actions"
    );
    later(&mut ui, PERSON_ROOT_DELAY - Duration::from_millis(1));
    assert_eq!(disabled(&ui), [true; 5]);
    later(&mut ui, PERSON_ROOT_DELAY);
    assert_eq!(disabled(&ui), [false; 5], "enabled once it passed");
    assert_eq!(ui.next_frame_due(TargetId::MAIN), None);
    let mut reached = Vec::new();
    for _ in 0..5 {
        ui.act(Action {
            element: None,
            kind: ActionKind::Intent(Intent::Next),
            origin: Origin::Person,
        });
        reached.push(ui.focus().expect("a focus"));
    }
    assert_eq!(reached, buttons, "Tab's order");
    // Its window taking the focus again disables them for another half second.
    let focused = Event::new(
        TargetId::MAIN,
        EventTime::simulated(OPENED + PERSON_ROOT_DELAY),
        Input::Focus(true),
    );
    let _ = ui.event(focused);
    later(&mut ui, PERSON_ROOT_DELAY + Duration::from_millis(1));
    assert_eq!(
        disabled(&ui),
        [true; 5],
        "disabled after the window's focus"
    );
}

/// What `list` draws, in text, to compare: a list holds shaped texts, which compare by what they
/// draw.
fn drawn(list: &DisplayList) -> String {
    format!("{list:?}")
}

/// The program's frame leaves the prompt and the mark out, and the person's frame holds them
/// alone, kept within the window that the program's draws; none where nothing shows.
#[test]
fn the_person_s_roots_are_drawn_apart() {
    let (mut ui, _) = interface();
    let (alone, _) = ui.frame(TargetId::MAIN);
    assert!(ui.person_frame(TargetId::MAIN).is_none(), "nothing shows");
    let _prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    let mut mark = Mark::new();
    let attached = [Attached {
        agent: agent("other", 3),
        granted: true,
        level: Level::Act,
        asked_to_act: false,
    }];
    mark.show(&mut ui, TargetId::MAIN, &attached);
    let (program, _) = ui.frame(TargetId::MAIN);
    assert_eq!(drawn(&program), drawn(&alone), "the program's is the same");
    let person = ui.person_frame(TargetId::MAIN).expect("the person's");
    let text = drawn(&person);
    assert!(!person.items().is_empty());
    assert!(person.window().is_none(), "it draws no window");
    assert_eq!(
        person.within(),
        None,
        "no frame of the window is told: {text}"
    );
    ui.set_window_frame(TargetId::MAIN, Some(WindowFrame::new("a window")));
    let (program, _) = ui.frame(TargetId::MAIN);
    let person = ui.person_frame(TargetId::MAIN).expect("the person's");
    let window = program.window().expect("uwui draws the window");
    assert_eq!(
        person.within(),
        Some((window.rect, window.radii)),
        "kept within the window's corners"
    );
    ui.remove_target(TargetId::MAIN);
    assert!(ui.person_frame(TargetId::MAIN).is_none(), "no target");
}

/// A rule of the program's for each part of a style that it could draw, move or hide the prompt and
/// the mark by, on each kind that they are made of, with the states that a button takes.
fn rules_of_the_program() -> Vec<String> {
    let paints = [
        r##"paint background="#FF0000""##,
        r##"paint border_width=4 border="#FF0000""##,
        r##"paint { radii 30 30 30 30 }"##,
        r##"paint { shadow color="#FF0000" blur=0 spread=300 { offset 0 0 } }"##,
        "paint opacity=0",
        "layout display=None",
        "layout wrap=#true grow=3 { size 7 7 }",
        "layout { padding start=90 end=90 top=90 bottom=90 }",
        "transition duration=(s)5",
    ];
    let selected = [
        "",
        " kind=Container",
        " kind=Label",
        " kind=Scroll",
        " kind=Button",
        " kind=Button { states Hovered }",
        " kind=Button { states Pressed }",
        " kind=Button { states Disabled }",
        " kind=Button { states FocusVisible }",
        " kind=Segments",
        " kind=Segment",
        " kind=Segment { states Hovered }",
        " kind=Segment { states Selected }",
        " kind=Segment { states Disabled }",
        " { classes agents-prompt }",
    ];
    let mut rules: Vec<String> = selected
        .iter()
        .flat_map(|selected| {
            paints
                .iter()
                .map(move |paint| format!("rule {{ select{selected}; {paint} }}"))
        })
        .collect();
    rules.push(
        r##"rule { select kind=Button { states Hovered }; text { style { fonts "Geist Mono" } } }"##
            .to_owned(),
    );
    rules.push(r##"rule { select kind=Container; paint backdrop="#FF0000" }"##.to_owned());
    rules.push(r##"rule { select kind=Scroll; control size=40 track="#FF0000" }"##.to_owned());
    for kind in ["Label", "Button", "Segment"] {
        rules.push(format!(
            r##"rule {{ select kind={kind}; text color="#FF0000" {{ style size=40 weight=900 }} }}"##
        ));
    }
    rules
}

/// A program's rule draws, moves and hides nothing of the prompt nor of the mark, whatever it
/// sets, on whichever kind, in whichever state, and leaves the program its clicks beside the mark.
#[test]
fn no_rule_of_the_program_s_draws_the_prompt_nor_the_mark() {
    let shown = |rule: &str| {
        let (mut ui, app) = interface();
        ui.fonts_mut().register(GEIST).expect("a font");
        ui.fonts_mut().register(GEIST_MONO).expect("a font");
        ui.set_style(&[StyleSheet::from_text("a program's.style", rule)], &[])
            .unwrap_or_else(|errors| panic!("{rule}: {errors}"));
        let mut mark = Mark::new();
        let attached = [Attached {
            agent: agent("other", 3),
            granted: true,
            level: Level::Act,
            asked_to_act: false,
        }];
        mark.show(&mut ui, TargetId::MAIN, &attached);
        ui.frame(TargetId::MAIN);
        later(&mut ui, PERSON_ROOT_DELAY);
        let marked = drawn(&ui.person_frame(TargetId::MAIN).expect("the mark"));
        // At its start, beside the mark, which stands at the window's end.
        let clicked = ui.rect(app).filter(|rect| rect.width > 0.0).map(|rect| {
            ui.pointer_moved(rect.x + 4.0, rect.y + 4.0);
            ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
            ui.pointer_button(MouseButton::Left, ButtonState::Released);
            ui.take_actions().len()
        });
        let prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
        ui.frame(TargetId::MAIN);
        let disabled = drawn(&ui.person_frame(TargetId::MAIN).expect("the prompt"));
        later(&mut ui, PERSON_ROOT_DELAY * 3);
        let once = prompt_button(&ui, "allow-once");
        tab_to(&mut ui, once);
        let rect = ui.rect(once).expect("laid out");
        ui.pointer_moved(rect.x + 4.0, rect.y + 4.0);
        ui.frame(TargetId::MAIN);
        let hovered = drawn(&ui.person_frame(TargetId::MAIN).expect("the prompt"));
        ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
        ui.frame(TargetId::MAIN);
        let pressed = drawn(&ui.person_frame(TargetId::MAIN).expect("the prompt"));
        prompt.close(&mut ui);
        ([marked, disabled, hovered, pressed], clicked)
    };
    let (bare, clicked) = shown("");
    assert_eq!(clicked, Some(1), "the program's button takes a click");
    assert!(
        (0..bare.len()).all(|at| bare[..at].iter().all(|other| *other != bare[at])),
        "each state is drawn its own way"
    );
    for rule in rules_of_the_program() {
        let (with, clicked) = shown(&rule);
        for (with, bare) in with.iter().zip(&bare) {
            assert!(with == bare, "changed by {rule}");
        }
        assert!(clicked.is_none_or(|clicks| clicks == 1), "taken by {rule}");
    }
}

/// A rule gives the prompt's texts their fonts; what it forgets is drawn in a font registered.
#[test]
fn the_prompt_s_fonts_are_the_program_s() {
    let stacks = |sheet: &str| {
        let (mut ui, _) = interface();
        ui.fonts_mut().register(GEIST).expect("a font");
        ui.fonts_mut().register(GEIST_MONO).expect("a font");
        ui.set_style(&[StyleSheet::from_text("fonts.style", sheet)], &[])
            .expect("a sheet");
        let _prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
        ui.frame(TargetId::MAIN);
        ["texts/title", "buttons/refuse"].map(|path| {
            let id = ui
                .element_by_path(&format!("agents-prompt/panel/{path}"))
                .expect("an element");
            ui.style(id).expect("a style").text.style.fonts.clone()
        })
    };
    let geist_first = ["Geist", "Geist Mono"].map(str::to_owned).to_vec();
    let mono_first = ["Geist Mono", "Geist"].map(str::to_owned).to_vec();
    assert_eq!(stacks(""), [geist_first.clone(), geist_first.clone()]);
    let mono = r##"mono { select kind=Label; text { style { fonts "Geist Mono" } } }"##;
    assert_eq!(stacks(mono), [mono_first, geist_first]);
}

/// The relative luminance of `color`, as WCAG 2 defines it.
fn luminance(color: Color) -> f32 {
    let [r, g, b, _] = color.to_linear();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The contrast of two opaque colors, from 1 to 21, as WCAG 2 defines it.
fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The words of the prompt and of its buttons stand out, 4.5 to 1 at least and 3 to 1 while they
/// take no press, in each state of a button, in every look and in the fallbacks, which themes that
/// give a color and not all take whole.
#[test]
fn the_words_of_the_prompt_stand_out_in_every_theme() {
    let one = Theme::from_text(
        "partial.theme",
        "color {\n agents_panel \"#FFFFFF\"\n agents_text \"#EEEEEE\"\n}",
    );
    let mut themes = vec![("none", Vec::new()), ("some colors", vec![one])];
    themes.push(("a dark look's", look_themes(DARK).to_vec()));
    themes.push(("a light look's", look_themes(LIGHT).to_vec()));
    for (name, themes) in themes {
        let (mut ui, _) = interface();
        ui.set_style(&[], &themes).expect("themes");
        let _prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
        ui.frame(TargetId::MAIN);
        let once = prompt_button(&ui, "allow-once");
        let element = |ui: &Ui, path: &str| ui.element_by_path(path).expect("an element");
        let panel = element(&ui, "agents-prompt/panel");
        let title = element(&ui, "agents-prompt/panel/texts/title");
        let paint = |ui: &Ui, id| {
            let style = ui.style(id).expect("a style");
            (style.paint.background, style.text.color)
        };
        let ground = paint(&ui, panel).0;
        assert!(
            (ground.alpha() - 1.0).abs() < 1e-6,
            "{name}: an opaque panel"
        );
        let words = contrast(ground, paint(&ui, title).1);
        assert!(words >= 4.5, "{name}: the texts, {words}");
        let button = |ui: &Ui, state: &str, least: f32| {
            let (ground, text) = paint(ui, once);
            let words = contrast(ground, text);
            assert!(words >= least, "{name}: a button {state}, {words}");
        };
        button(&ui, "disabled", 3.0);
        // The chosen segment, faded over the panel while it takes no action.
        let chosen = level_segment(&ui, "look");
        let faded = ui.style(chosen).expect("a style").paint.opacity;
        let over = |above: Color, below: Color| {
            let mix = |a: f32, b: f32| a * faded + b * (1.0 - faded);
            let ([r, g, b, _], [r_below, g_below, b_below, _]) =
                (above.to_linear(), below.to_linear());
            Color::linear(mix(r, r_below), mix(g, g_below), mix(b, b_below))
        };
        let (fill, text) = paint(&ui, chosen);
        let fill = over(fill, paint(&ui, panel).0);
        let words = contrast(fill, over(text, fill));
        assert!(faded < 1.0 && words >= 3.0, "{name}: disabled, {words}");
        later(&mut ui, PERSON_ROOT_DELAY);
        button(&ui, "at rest", 4.5);
        tab_to(&mut ui, once);
        ui.frame(TargetId::MAIN);
        button(&ui, "focused", 4.5);
        let ring = ui.style(once).expect("a style").paint.border;
        let seen = contrast(ground, ring);
        assert!(seen >= 3.0, "{name}: the focus's border, {seen}");
        let rect = ui.rect(once).expect("laid out");
        ui.pointer_moved(rect.x + 4.0, rect.y + 4.0);
        ui.frame(TargetId::MAIN);
        button(&ui, "hovered", 4.5);
        ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
        ui.frame(TargetId::MAIN);
        button(&ui, "pressed", 4.5);
        ui.pointer_button(MouseButton::Left, ButtonState::Released);
        let muted = element(&ui, "agents-prompt/panel/texts/look");
        let words = contrast(paint(&ui, panel).0, paint(&ui, muted).1);
        assert!(words >= 4.5, "{name}: what it explains, {words}");
        // The chosen segment stands out from the other by its fill, whatever its hue.
        let [chosen, other] = ["look", "act"].map(|key| level_segment(&ui, key));
        for (segment, state) in [(chosen, "chosen"), (other, "not chosen")] {
            let (ground, text) = paint(&ui, segment);
            let words = contrast(ground, text);
            assert!(words >= 4.5, "{name}: a segment {state}, {words}");
        }
        let apart = contrast(paint(&ui, chosen).0, paint(&ui, other).0);
        assert!(apart >= 3.0, "{name}: the chosen one, {apart}");
        // What the mark says of an agent that asked to act calls the eye, and reads as the rest.
        let waits = Attached {
            agent: agent("claude", AGENT),
            granted: false,
            level: Level::Look,
            asked_to_act: true,
        };
        Mark::new().show(&mut ui, TargetId::MAIN, &[waits]);
        ui.frame(TargetId::MAIN);
        let [says, named] = ["asked", "name"].map(|key| {
            let shown = element(&ui, &format!("agents-mark/panel/#{AGENT}/{key}"));
            paint(&ui, shown).1
        });
        let words = contrast(ground, says);
        assert!(words >= 4.5, "{name}: asked to act, {words}");
        assert_ne!(says, named, "{name}: told by its color");
    }
}

/// In a window too small for the prompt, *Refuse* shows whole, whatever else does not, and the
/// person's click on it answers; the panel stays within the window.
#[test]
fn a_small_window_shows_refuse_whole() {
    for size in [[640, 400], [300, 200], [200, 140], [130, 90]] {
        let (mut ui, _) = interface();
        ui.fonts_mut().register(GEIST).expect("a font");
        ui.set_target_size(TargetId::MAIN, TargetSize::new(size, 1.0).expect("a size"));
        let mut prompt = Prompt::open(
            &mut ui,
            TargetId::MAIN,
            "a program",
            &Agent {
                executable: Some(format!("/nix/store/{}/bin/server", "x".repeat(80))),
                ..agent("claude", AGENT)
            },
        );
        ui.frame(TargetId::MAIN);
        later(&mut ui, PERSON_ROOT_DELAY);
        let window = size.map(|pixels| pixels as f32);
        let within = |id| {
            let rect = ui.rect(id).expect("laid out");
            rect.x >= 0.0
                && rect.y >= 0.0
                && rect.x + rect.width <= window[0]
                && rect.y + rect.height <= window[1]
        };
        let panel = ui.element_by_path("agents-prompt/panel").expect("a panel");
        let refuse = prompt_button(&ui, "refuse");
        assert!(within(panel), "{size:?}: the panel, {:?}", ui.rect(panel));
        assert!(within(refuse), "{size:?}: Refuse, {:?}", ui.rect(refuse));
        let texts = ui
            .element_by_path("agents-prompt/panel/texts")
            .and_then(|texts| ui.rect(texts))
            .expect("laid out");
        assert!(texts.height >= 20.0, "{size:?}: the question, {texts:?}");
        click(&mut ui, refuse);
        assert_eq!(
            answers(&mut ui, &mut prompt),
            [Consent::Refused],
            "{size:?}"
        );
    }
}

/// A mark that shows while a prompt asks, an agent let in by its grant, stands below it: it hides
/// nothing of the question.
#[test]
fn the_prompt_stands_above_a_mark_that_comes_after_it() {
    let (mut ui, _) = interface();
    let prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    let mut mark = Mark::new();
    let attached = [Attached {
        agent: agent("other", 3),
        granted: true,
        level: Level::Act,
        asked_to_act: false,
    }];
    mark.show(&mut ui, TargetId::MAIN, &attached);
    let roots = ui.roots();
    let marked = mark.root().expect("shown");
    assert_eq!(roots[roots.len() - 2..], [marked, prompt.root()]);
}

/// In a small window, the longest name of an agent attached starts within the mark, and its
/// *Detach* shows whole.
#[test]
fn a_small_window_shows_the_mark_from_its_start() {
    for size in [[800, 600], [300, 200]] {
        let (mut ui, _) = interface();
        ui.fonts_mut().register(GEIST).expect("a font");
        ui.set_target_size(TargetId::MAIN, TargetSize::new(size, 1.0).expect("a size"));
        let attached = [Attached {
            agent: agent(&"W".repeat(SHOWN_NAME), 3),
            granted: false,
            level: Level::Act,
            asked_to_act: false,
        }];
        let mut mark = Mark::new();
        mark.show(&mut ui, TargetId::MAIN, &attached);
        ui.frame(TargetId::MAIN);
        let rect = |path: &str| {
            let id = ui.element_by_path(&format!("agents-mark/{path}"));
            id.and_then(|id| ui.rect(id)).expect("laid out")
        };
        let (panel, name, detach) = (
            rect("panel"),
            rect("panel/#3/name"),
            rect("panel/#3/detach"),
        );
        assert!(panel.x >= 0.0 && name.x >= panel.x, "{size:?}: {name:?}");
        assert!(
            detach.x >= panel.x && detach.x + detach.width <= panel.x + panel.width,
            "{size:?}: {detach:?} in {panel:?}"
        );
    }
}

/// What lies below the prompt is dimmed over the whole target, as below a modal layer, in the
/// look's color or its fallback; the mark dims nothing.
#[test]
fn the_prompt_dims_what_lies_below_it() {
    let (mut ui, _) = interface();
    let first = |ui: &Ui| {
        let list = ui.person_frame(TargetId::MAIN).expect("the person's");
        match &list.items()[0].primitive {
            Primitive::Box(first) => (first.rect.width, first.rect.height, first.fill.alpha()),
            other => panic!("a box first, not {other:?}"),
        }
    };
    let prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    let (width, height, alpha) = first(&ui);
    assert_eq!((width, height), (800.0, 600.0));
    assert!((alpha - 0.6).abs() < 0.01, "{alpha}");
    ui.set_style(&[], &look_themes(LIGHT)).expect("a look");
    ui.frame(TargetId::MAIN);
    let (.., alpha) = first(&ui);
    assert!((alpha - 0.4).abs() < 0.01, "the look's scrim, {alpha}");
    prompt.close(&mut ui);
    let attached = [Attached {
        agent: agent("other", 3),
        granted: false,
        level: Level::Act,
        asked_to_act: false,
    }];
    Mark::new().show(&mut ui, TargetId::MAIN, &attached);
    ui.frame(TargetId::MAIN);
    let (width, _, alpha) = first(&ui);
    assert!(
        width < 800.0 && (alpha - 1.0).abs() < 0.01,
        "its panel first"
    );
}

/// What a host holds of the prompt and the marks: the prompt on the first window that it gives, one
/// at a time, the marks on each; each decision given once, an answered prompt gone; the prompt of a
/// window that goes opens again on another.
#[test]
fn a_host_shows_the_person_and_reads_its_decisions() {
    let (mut ui, _) = interface();
    let side = TargetId(2);
    ui.set_target_size(side, TargetSize::new([800, 600], 1.0).expect("a size"));
    let both = [TargetId::MAIN, side];
    let mut person = Shown::new("a program");
    let (first, second) = (agent("claude", 3), agent("other", 4));
    assert_eq!(person.show(&mut ui, &[], Some(&first), &[]), None);
    assert!(!person.asks(), "no window, no prompt");

    // On the first window, once; it stays there though the other comes first later.
    assert_eq!(
        person.show(&mut ui, &both, Some(&first), &[]),
        Some(both[0])
    );
    assert!(person.asks());
    let turned = [side, TargetId::MAIN];
    assert_eq!(person.show(&mut ui, &turned, Some(&first), &[]), None);
    assert!(ui.asks_person(TargetId::MAIN) && !ui.asks_person(side));
    // Its window gone, it asks on the other.
    assert_eq!(person.show(&mut ui, &[side], Some(&first), &[]), Some(side));
    assert!(!ui.asks_person(TargetId::MAIN) && ui.asks_person(side));
    // The agent left: the next one's prompt, on the window that comes first.
    assert_eq!(
        person.show(&mut ui, &both, Some(&second), &[]),
        Some(TargetId::MAIN)
    );
    later(&mut ui, Duration::ZERO);
    later(&mut ui, PERSON_ROOT_DELAY);
    let once = prompt_button(&ui, "allow-once");
    click(&mut ui, once);
    assert_eq!(
        person.decisions(&mut ui),
        [Decision::AllowOnce(4, Level::Look)]
    );
    assert!(!person.asks(), "answered");
    assert_eq!(person.decisions(&mut ui), [], "once");

    // A mark on each window; its *Forget* decides, then its *Detach*.
    let attached = [Attached {
        agent: second,
        granted: true,
        level: Level::Act,
        asked_to_act: false,
    }];
    assert_eq!(person.show(&mut ui, &both, None, &attached), None);
    let marks = ui.roots().iter().filter(|&&root| ui.is_persons(root));
    assert_eq!(marks.count(), 2);
    later(&mut ui, PERSON_ROOT_DELAY);
    later(&mut ui, PERSON_ROOT_DELAY * 2);
    for (button, decision) in [
        ("forget", Decision::Forget(4)),
        ("detach", Decision::Detach(4)),
    ] {
        let id = ui
            .element_by_path(&format!("agents-mark/panel/#4/{button}"))
            .expect("its button");
        click(&mut ui, id);
        assert_eq!(person.decisions(&mut ui), [decision]);
    }
    person.show(&mut ui, &both, None, &[]);
    assert!(
        ui.roots().iter().all(|&root| !ui.is_persons(root)),
        "the marks go with the last agent"
    );
}

/// The prompt's segment `key`, `look` or `act`.
fn level_segment(ui: &Ui, key: &str) -> ElementId {
    ui.element_by_path(&format!("agents-prompt/panel/texts/may/level/{key}"))
        .expect("its segment")
}

/// The place of the segment that shows chosen in the control at `path`.
fn chosen_at(ui: &Ui, path: &str) -> usize {
    let bar = ui.element_by_path(path).expect("a choice of level");
    let place = ui.chosen(bar).expect("a choice");
    let shown: Vec<bool> = ui
        .children(bar)
        .iter()
        .map(|&id| ui.state(id).expect("a state").selected)
        .collect();
    assert_eq!(shown, [place == 0, place == 1], "drawn as it is chosen");
    place
}

/// The person's key `named`, through the host's input.
fn key(ui: &mut Ui, named: NamedKey) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        let _ = ui.key(&KeyEvent {
            physical: KeyCode::Unidentified,
            logical: Key::Named(named),
            text: None,
            state,
            repeat: false,
        });
    }
}

/// The prompt lets an agent look alone unless the person chooses *Act*: each answer carries what
/// they chose before it, a double click on *Look* leaving *Look*, and the choice made after the
/// answer, in the same turn, changes nothing of it.
#[test]
fn the_prompt_s_answer_carries_the_level_that_the_person_chose() {
    let level = "agents-prompt/panel/texts/may/level";
    for (chosen, expected) in [
        (vec![], Level::Look),
        (vec!["act"], Level::Act),
        (vec!["act", "act"], Level::Act),
        (vec!["look", "look"], Level::Look),
        (vec!["act", "look"], Level::Look),
    ] {
        for (button, consent) in [
            ("allow-once", Consent::Once(expected)),
            ("allow-always", Consent::Always(expected)),
            ("refuse", Consent::Refused),
        ] {
            let (mut ui, _) = interface();
            let mut prompt =
                Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
            ui.frame(TargetId::MAIN);
            assert_eq!(chosen_at(&ui, level), 0, "Look, beforehand");
            later(&mut ui, PERSON_ROOT_DELAY);
            for key in &chosen {
                let segment = level_segment(&ui, key);
                click(&mut ui, segment);
            }
            let button = prompt_button(&ui, button);
            click(&mut ui, button);
            let late = level_segment(&ui, "act");
            click(&mut ui, late);
            assert_eq!(answers(&mut ui, &mut prompt), [consent], "{chosen:?}");
            assert_eq!(ui.take_actions(), [], "the program sees nothing of it");
        }
    }
}

/// The choice takes no click nor key in the half second after the prompt's first frame, and shows
/// none then; past it, the arrows change it.
#[test]
fn the_choice_of_level_changes_after_the_half_second_alone() {
    let level = "agents-prompt/panel/texts/may/level";
    let (mut ui, _) = interface();
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("claude", AGENT));
    ui.frame(TargetId::MAIN);
    let (look, act) = (level_segment(&ui, "look"), level_segment(&ui, "act"));
    click(&mut ui, act);
    ui.set_focus(Some(look));
    key(&mut ui, NamedKey::ArrowRight);
    assert_eq!(chosen_at(&ui, level), 0, "too soon");
    later(&mut ui, PERSON_ROOT_DELAY);
    ui.set_focus(Some(look));
    key(&mut ui, NamedKey::ArrowRight);
    assert_eq!(chosen_at(&ui, level), 1);
    assert_eq!(ui.focus(), Some(act));
    // Its window takes the focus again: a key on its way changes nothing, held by the focus still.
    let _ = ui.event(Event::new(
        TargetId::MAIN,
        EventTime::simulated(OPENED + PERSON_ROOT_DELAY),
        Input::Focus(true),
    ));
    key(&mut ui, NamedKey::ArrowLeft);
    assert_eq!(chosen_at(&ui, level), 1);
    later(&mut ui, PERSON_ROOT_DELAY * 2);
    let once = prompt_button(&ui, "allow-once");
    click(&mut ui, once);
    assert_eq!(answers(&mut ui, &mut prompt), [Consent::Once(Level::Act)]);
}

/// No agent changes the level that the prompt or the mark shows, by an element, a key or the
/// focus that the person left there.
#[test]
fn no_agent_changes_a_level() {
    let (mut ui, _) = interface();
    let mut mark = Mark::new();
    let attached = [Attached {
        agent: agent("claude", AGENT),
        granted: true,
        level: Level::Look,
        asked_to_act: true,
    }];
    mark.show(&mut ui, TargetId::MAIN, &attached);
    let mut prompt = Prompt::open(&mut ui, TargetId::MAIN, "a game", &agent("other", 8));
    ui.frame(TargetId::MAIN);
    later(&mut ui, PERSON_ROOT_DELAY);
    let marked = format!("agents-mark/panel/#{AGENT}/level");
    for bar in ["agents-prompt/panel/texts/may/level", &marked] {
        let act = format!("{bar}/act");
        assert!(refused(agent_act(&mut ui, &act, AgentAction::Press)).contains("no element"));
        let [look, act] = ["look", "act"].map(|key| {
            ui.element_by_path(&format!("{bar}/{key}"))
                .expect("a segment")
        });
        ui.set_focus(Some(look));
        ui.as_origin(Origin::Agent(AGENT), |ui| {
            ui.act(Action {
                element: Some(act),
                kind: ActionKind::Press,
                origin: Origin::Agent(AGENT),
            });
            key(ui, NamedKey::ArrowRight);
        });
        assert_eq!(chosen_at(&ui, bar), 0, "{bar}");
        // Nor is an action given as an agent's read as the person's.
        let forged = Action {
            element: ui.element_by_path(bar),
            kind: ActionKind::Committed(FieldValue::Chosen(1)),
            origin: Origin::Agent(AGENT),
        };
        assert_eq!(prompt.answer(&forged), None);
        assert_eq!(mark.answer(&forged), None);
    }
    assert_eq!(ui.take_person_actions(), []);
    let once = prompt_button(&ui, "allow-once");
    click(&mut ui, once);
    assert_eq!(answers(&mut ui, &mut prompt), [Consent::Once(Level::Look)]);
}

/// The mark shows each agent's level, one wider than the person lends as *Act*, and the person's
/// choice there decides at once; it says which agent asked to act, and opens nothing for it.
#[test]
fn the_mark_shows_each_level_and_the_person_changes_it_there() {
    let (mut ui, _) = interface();
    let mut person = Shown::new("a program");
    let row = |session, level, asked_to_act| Attached {
        agent: agent(&format!("agent {session}"), session),
        granted: false,
        level,
        asked_to_act,
    };
    let mut attached = [
        row(1, Level::Look, true),
        row(2, Level::Act, false),
        row(3, Level::Everything, false),
    ];
    let targets = [TargetId::MAIN];
    let bar = |session: u64| format!("agents-mark/panel/#{session}/level");
    assert_eq!(person.show(&mut ui, &targets, None, &attached), None);
    assert!(!person.asks(), "no dialog opens");
    ui.frame(TargetId::MAIN);
    later(&mut ui, PERSON_ROOT_DELAY);
    assert_eq!([1, 2, 3].map(|each| chosen_at(&ui, &bar(each))), [0, 1, 1]);
    let asked = |ui: &Ui, session: u64| {
        let id = ui.element_by_path(&format!("agents-mark/panel/#{session}/asked"))?;
        Some(ui.meaning_of(id)?.name)
    };
    assert_eq!(asked(&ui, 1).as_deref(), Some("asked to act"));
    assert_eq!([asked(&ui, 2), asked(&ui, 3)], [None, None]);
    let named = |ui: &Ui, session: u64| {
        let id = ui.element_by_path(&bar(session)).expect("a choice");
        ui.meaning_of(id).expect("read").name
    };
    assert_eq!(named(&ui, 1), "What agent 1 may do");
    let press = |ui: &mut Ui, session: u64, key: &str| {
        let segment = ui
            .element_by_path(&format!("{}/{key}", bar(session)))
            .expect("a segment");
        click(ui, segment);
    };
    press(&mut ui, 1, "act");
    press(&mut ui, 2, "look");
    press(&mut ui, 2, "look");
    press(&mut ui, 3, "act");
    assert_eq!(
        person.decisions(&mut ui),
        [
            Decision::LetAct(1),
            Decision::LookOnly(2),
            Decision::LookOnly(2)
        ],
        "*Act* chosen already decides nothing, *Look* the same again"
    );
    // The host did what the first decided, and could not do the second: the mark shows what is.
    attached[0] = row(1, Level::Act, false);
    person.show(&mut ui, &targets, None, &attached);
    ui.frame(TargetId::MAIN);
    assert_eq!([1, 2, 3].map(|each| chosen_at(&ui, &bar(each))), [1, 1, 1]);
    assert_eq!(asked(&ui, 1), None, "said no more once it may");
    // One that changes nothing of what the host holds is shown back too.
    press(&mut ui, 2, "look");
    assert_eq!(person.decisions(&mut ui), [Decision::LookOnly(2)]);
    person.show(&mut ui, &targets, None, &attached);
    assert_eq!(chosen_at(&ui, &bar(2)), 1);
    assert_eq!(
        person.decisions(&mut ui),
        [],
        "nothing chosen by the person"
    );
}

/// In a window that has not the focus, the click that brings it forward takes a right away at once,
/// *Look*, *Detach* and *Forget this agent*, and gives none: *Act* waits for the half second, by
/// the pointer and by the arrows from *Look* alike.
#[test]
fn the_click_that_brings_the_window_forward_takes_a_right_away_and_gives_none() {
    let (mut ui, _) = interface();
    let mut mark = Mark::new();
    let row = |session, level| Attached {
        agent: agent(&format!("agent {session}"), session),
        granted: true,
        level,
        asked_to_act: false,
    };
    mark.show(
        &mut ui,
        TargetId::MAIN,
        &[row(1, Level::Act), row(2, Level::Look)],
    );
    ui.frame(TargetId::MAIN);
    let part = |ui: &Ui, path: &str| {
        ui.element_by_path(&format!("agents-mark/panel/{path}"))
            .expect("a part of the mark")
    };
    let choices = |ui: &mut Ui| -> Vec<MarkChoice> {
        let actions = ui.take_person_actions();
        actions
            .iter()
            .filter_map(|action| mark.answer(action))
            .collect()
    };
    let detach = part(&ui, "#1/detach");
    click(&mut ui, detach);
    assert_eq!(choices(&mut ui), [], "in the half second after it shows");
    for (at, path, expected) in [
        (2, "#1/level/look", Some(MarkChoice::LookOnly(1))),
        (3, "#1/detach", Some(MarkChoice::Detach(1))),
        (4, "#1/forget", Some(MarkChoice::Forget(1))),
        (5, "#2/level/act", None),
    ] {
        let _ = ui.event(Event::new(
            TargetId::MAIN,
            EventTime::simulated(OPENED + Duration::from_secs(at)),
            Input::Focus(true),
        ));
        let pressed = part(&ui, path);
        click(&mut ui, pressed);
        assert_eq!(choices(&mut ui), Vec::from_iter(expected), "{path}");
    }
    let look = part(&ui, "#2/level/look");
    ui.set_focus(Some(look));
    key(&mut ui, NamedKey::ArrowRight);
    assert_eq!(choices(&mut ui), [], "by the arrow");
    assert_eq!(chosen_at(&ui, "agents-mark/panel/#2/level"), 0);
    later(&mut ui, Duration::from_secs(5) + PERSON_ROOT_DELAY);
    let act = part(&ui, "#2/level/act");
    click(&mut ui, act);
    assert_eq!(choices(&mut ui), [MarkChoice::LetAct(2)]);
}

/// A row of the mark: `name`'s, attached under `session`.
fn attached_as(
    name: &str,
    session: u64,
    level: Level,
    granted: bool,
    asked_to_act: bool,
) -> Attached {
    Attached {
        agent: agent(name, session),
        granted,
        level,
        asked_to_act,
    }
}

/// A mark in a window of `size`, its texts measured in a real font, that shows `attached` and takes
/// every action.
fn marked(size: [u32; 2], attached: &[Attached]) -> (Ui, Shown) {
    let (mut ui, _) = interface();
    ui.fonts_mut().register(GEIST).expect("a font");
    ui.set_target_size(TargetId::MAIN, TargetSize::new(size, 1.0).expect("a size"));
    let mut person = Shown::new("a program");
    person.show(&mut ui, &[TargetId::MAIN], None, attached);
    ui.frame(TargetId::MAIN);
    later(&mut ui, READY);
    (ui, person)
}

/// When the marks of [`marked`] take every action.
const READY: Duration = Duration::from_secs(2);

/// The middle of the control at `path` of the mark.
fn middle(ui: &Ui, path: &str) -> [f32; 2] {
    let id = ui
        .element_by_path(&format!("agents-mark/panel/{path}"))
        .unwrap_or_else(|| panic!("no {path}"));
    let rect = ui.rect(id).expect("laid out");
    [rect.x + rect.width / 2.0, rect.y + rect.height / 2.0]
}

fn click_at(ui: &mut Ui, at: [f32; 2]) {
    ui.pointer_moved(at[0], at[1]);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
}

/// The second click of a double click on *Detach* or *Forget this agent*, once the next agent's row
/// took the place of the first's, decides nothing of that agent, at the top or at the end of a mark
/// that scrolls.
#[test]
fn a_double_click_on_a_row_that_goes_decides_nothing_of_the_next() {
    for size in [[420, 900], [800, 600], [3840, 2160]] {
        for (button, first, second) in [
            ("detach", true, false),
            ("forget", true, false),
            ("detach", false, false),
            ("detach", false, true),
        ] {
            let next = attached_as("claude-code", 2, Level::Look, second, false);
            let both = [
                attached_as("codex", 1, Level::Look, first, false),
                next.clone(),
            ];
            let (mut ui, mut person) = marked(size, &both);
            let at = middle(&ui, &format!("#1/{button}"));
            click_at(&mut ui, at);
            let decided = person.decisions(&mut ui);
            assert_eq!(decided.len(), 1, "{size:?} {button}: {decided:?}");
            person.show(&mut ui, &[TargetId::MAIN], None, &[next]);
            later(&mut ui, READY + Duration::from_millis(100));
            click_at(&mut ui, at);
            assert_eq!(person.decisions(&mut ui), [], "{size:?} {button}");
            later(
                &mut ui,
                READY + Duration::from_millis(100) + PERSON_ROOT_DELAY,
            );
            let at = middle(&ui, "#2/detach");
            click_at(&mut ui, at);
            assert_eq!(person.decisions(&mut ui), [Decision::Detach(2)], "{size:?}");
        }
    }
    // Scrolled to its end, the mark whose last row goes moves the others down under the pointer.
    let mut all: Vec<_> = (1..=6)
        .map(|session| attached_as("codex", session, Level::Look, false, false))
        .collect();
    let (mut ui, mut person) = marked([800, 240], &all);
    let last = ui
        .element_by_path("agents-mark/panel/#6/detach")
        .expect("its button");
    ui.scroll_into_view(last);
    later(&mut ui, READY + Duration::from_millis(16));
    let at = middle(&ui, "#6/detach");
    click_at(&mut ui, at);
    assert_eq!(
        person.decisions(&mut ui),
        [Decision::Detach(6)],
        "scrolled, it waits for nothing"
    );
    all.pop();
    person.show(&mut ui, &[TargetId::MAIN], None, &all);
    later(&mut ui, READY + Duration::from_millis(100));
    let [_, moved] = middle(&ui, "#5/detach");
    assert!((moved - at[1]).abs() < 16.0, "the row above came there");
    click_at(&mut ui, at);
    assert_eq!(person.decisions(&mut ui), []);
}

/// What takes a right away in a row that did not move acts at once, whatever agents come and go
/// below it: none keeps the person from detaching another so.
#[test]
fn an_agent_that_comes_and_goes_keeps_no_other_from_being_detached() {
    let first = attached_as("codex", 1, Level::Act, true, false);
    let (mut ui, mut person) = marked([800, 600], std::slice::from_ref(&first));
    for (session, button, decision) in [
        (2, "level/look", Decision::LookOnly(1)),
        (3, "detach", Decision::Detach(1)),
        (4, "forget", Decision::Forget(1)),
    ] {
        let other = attached_as("claude-code", session, Level::Look, false, false);
        person.show(&mut ui, &[TargetId::MAIN], None, &[first.clone(), other]);
        later(&mut ui, READY + Duration::from_millis(16 * session));
        let at = middle(&ui, &format!("#1/{button}"));
        click_at(&mut ui, at);
        assert_eq!(person.decisions(&mut ui), [decision], "{button}");
    }
}

/// A click aimed at what takes a right away never gives one, nor takes from another agent, though
/// the rows change just before it: the agent asks to act, whose words may wrap its row, or the one
/// above leaves, in windows of every width.
#[test]
fn a_click_aimed_at_what_takes_away_gives_nothing_as_the_rows_change() {
    for name in [
        "codex",
        "claude-code",
        "an agent of a longer name, for a project",
    ] {
        for (granted, width) in [false, true]
            .into_iter()
            .flat_map(|granted| (300..=700).step_by(20).map(move |width| (granted, width)))
        {
            let one = |asked| attached_as(name, 1, Level::Look, granted, asked);
            let above = attached_as("codex", 2, Level::Look, !granted, false);
            for (before, after) in [
                (vec![one(false)], one(true)),
                (vec![above.clone(), one(false)], one(false)),
                (vec![above, one(true)], one(true)),
            ] {
                for aimed in before.iter().map(|each| each.agent.session) {
                    for button in ["level/look", "detach"] {
                        let (mut ui, mut person) = marked([width, 900], &before);
                        let at = middle(&ui, &format!("#{aimed}/{button}"));
                        let after = std::slice::from_ref(&after);
                        person.show(&mut ui, &[TargetId::MAIN], None, after);
                        later(&mut ui, READY + Duration::from_millis(16));
                        click_at(&mut ui, at);
                        let decided = person.decisions(&mut ui);
                        // A row that stayed where it was takes the click.
                        let meant = match button {
                            "detach" => Decision::Detach(1),
                            _ => Decision::LookOnly(1),
                        };
                        assert!(
                            decided.is_empty() || (aimed == 1 && decided == [meant]),
                            "{name:?}, granted {granted}, {width} wide, `{button}` of {aimed}: \
                             {decided:?}"
                        );
                    }
                }
            }
        }
    }
}

/// *Look*, chosen already, says no to an agent that asked to act: the person's choice again, by the
/// pointer or a key.
#[test]
fn look_chosen_again_answers_an_agent_that_asked_to_act() {
    let row = attached_as("claude-code", 1, Level::Look, false, true);
    let (mut ui, mut person) = marked([800, 600], &[row]);
    let at = middle(&ui, "#1/level/look");
    click_at(&mut ui, at);
    assert_eq!(person.decisions(&mut ui), [Decision::LookOnly(1)]);
    let look = ui
        .element_by_path("agents-mark/panel/#1/level/look")
        .expect("its segment");
    ui.set_focus(Some(look));
    key(&mut ui, NamedKey::Enter);
    assert_eq!(person.decisions(&mut ui), [Decision::LookOnly(1)]);
    assert_eq!(chosen_at(&ui, "agents-mark/panel/#1/level"), 0);
}

/// Each level is titled as it is, in the prompt and the mark, and explained under its own name.
#[test]
fn each_level_is_titled_and_explained_as_what_it_lets_do() {
    let (mut ui, _) = interface();
    let mut person = Shown::new("a program");
    let row = attached_as("codex", 1, Level::Look, false, false);
    let asks = agent("claude", 2);
    person.show(&mut ui, &[TargetId::MAIN], Some(&asks), &[row]);
    ui.frame(TargetId::MAIN);
    let name = |path: &str| {
        let id = ui
            .element_by_path(path)
            .unwrap_or_else(|| panic!("no {path}"));
        ui.meaning_of(id).expect("read").name
    };
    for bar in [
        "agents-prompt/panel/texts/may/level",
        "agents-mark/panel/#1/level",
    ] {
        assert_eq!(name(&format!("{bar}/look")), "Look", "{bar}");
        assert_eq!(name(&format!("{bar}/act")), "Act", "{bar}");
    }
    let explained = |key: &str| name(&format!("agents-prompt/panel/texts/{key}"));
    assert_eq!(
        explained("look"),
        "Look: it reads all that the program shows, and changes nothing."
    );
    assert_eq!(
        explained("act"),
        "Act: it does what you could do in this window."
    );
}

/// As an agent leaves, the row below takes its place under the pointer: a click then gives that
/// agent nothing for half a second, and takes nothing from it.
#[test]
fn a_row_that_moves_under_the_pointer_is_given_nothing_at_once() {
    let (mut ui, _) = interface();
    let mut mark = Mark::new();
    let row = |session| Attached {
        agent: agent(&format!("agent {session}"), session),
        granted: false,
        level: Level::Look,
        asked_to_act: false,
    };
    mark.show(&mut ui, TargetId::MAIN, &[row(1), row(2)]);
    ui.frame(TargetId::MAIN);
    later(&mut ui, Duration::from_secs(2));
    mark.show(&mut ui, TargetId::MAIN, &[row(2)]);
    for shown in [false, true] {
        if shown {
            ui.frame(TargetId::MAIN);
        }
        let act = ui
            .element_by_path("agents-mark/panel/#2/level/act")
            .expect("its segment");
        click(&mut ui, act);
        assert_eq!(ui.take_person_actions(), [], "shown: {shown}");
    }
    let detach = ui
        .element_by_path("agents-mark/panel/#2/detach")
        .expect("its button");
    click(&mut ui, detach);
    assert_eq!(ui.take_person_actions(), [], "moved");
    later(&mut ui, Duration::from_secs(3));
    let act = ui
        .element_by_path("agents-mark/panel/#2/level/act")
        .expect("its segment");
    click(&mut ui, act);
    let actions = ui.take_person_actions();
    assert_eq!(
        actions.iter().find_map(|action| mark.answer(action)),
        Some(MarkChoice::LetAct(2))
    );
}
