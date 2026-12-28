//! What an agent lists of the actions that a program declares, and how it runs them.

use std::collections::BTreeMap;

use crate::input::{ButtonState, Key, KeyCode, KeyEvent, NamedKey};
use serde_json::{Value as Json, json};
use uwui_agent::Fault;
use uwui_agent::actions::{ActionSummary, GIVEN, Reply, Request as ActionsRequest};
use uwui_agent::interface::{Action as AgentAction, Request};
use uwui_agent::page::Page;

use super::actions::{Offer, called, list};
use crate::action::{ActionKind, Origin};
use crate::declaration::{Actions, Choice, Declaration, MAX_NAME, Parameter, Value};
use crate::host::{Person as _, TargetId, TargetSize};
use crate::text::Fonts;
use crate::tree::{Element, RootSettings, Ui};

/// The number of the agent's session.
const AGENT: u64 = 7;

/// The number of the process, as a carrier would draw it.
const PROGRAM: u64 = 0x5eed;

/// A program's actions: one of each kind of parameter, the person's, one for the window, the
/// history's two.
fn declared() -> Actions {
    let action = |name: &'static str, label: &'static str, family: &'static str| {
        Declaration::new(name, label, family)
            .described("Does it.")
            .for_agents()
    };
    Actions::new([
        action("file.save", "Save", "file"),
        action("file.open", "Open", "file").takes(Parameter::path("path", "The file.")),
        Declaration::new("file.listen", "Let agents in", "agents"),
        action("edit.undo", "Undo", "history").undoes(),
        action("edit.redo", "Redo", "history").redoes(),
        action("edit.write", "Write", "text")
            .takes(Parameter::text("text", "The text."))
            .takes(Parameter::whole("times", "How often."))
            .takes(Parameter::number("size", "How large."))
            .undoable(),
        action("view.move", "Move", "window")
            .takes(Parameter::one_of("to", "Where.", ["left", "right"]))
            .takes(Parameter::one_of(
                "how",
                "How fast.",
                [
                    Choice::new("slow", "Slowly"),
                    Choice::new("fast", "At once"),
                ],
            ))
            .in_the_window(),
    ])
    .expect("a set")
}

fn offer(actions: &Actions, windowed: bool) -> Offer<'_> {
    Offer {
        actions,
        windowed,
        unavailable: [("edit.undo".to_owned(), "nothing is done".to_owned())].into(),
    }
}

fn page() -> Page {
    Page::new(PROGRAM, usize::MAX)
}

/// What the agent of the session numbered `agent` is told once it runs the action `name` of the
/// program of `ui`.
fn run(
    ui: &mut Ui,
    name: &str,
    arguments: &BTreeMap<String, Json>,
    target: Option<u32>,
    agent: u64,
) -> Result<Reply, Fault> {
    let request = ActionsRequest::Run {
        name: name.to_owned(),
        arguments: arguments.clone(),
        target,
    };
    super::actions::answer(ui, &request, agent, page(), || false)
}

/// The actions listed, and the cursor to the rest.
fn listed(
    offer: &Offer<'_>,
    text: &str,
    cursor: Option<&str>,
    page: Page,
) -> Result<(Vec<ActionSummary>, Option<String>), Fault> {
    match list(offer, text, cursor, page, || false)? {
        Reply::Actions { actions, next, .. } => Ok((actions, next)),
        other => panic!("{other:?}"),
    }
}

fn names(actions: &[ActionSummary]) -> Vec<&str> {
    actions.iter().map(|action| action.name.as_str()).collect()
}

fn refusal(outcome: Result<impl std::fmt::Debug, Fault>) -> String {
    let fault = outcome.expect_err("refused");
    assert_eq!(fault.code, Fault::REFUSED, "{fault:?}");
    fault.message
}

fn arguments(given: Json) -> BTreeMap<String, Json> {
    serde_json::from_value(given).expect("an object")
}

#[test]
fn every_action_is_listed_with_whom_it_asks_and_why_it_cannot_run() {
    let actions = declared();
    let reply = list(&offer(&actions, false), "", None, page(), || false).expect("listed");
    let Reply::Actions {
        actions: listed,
        next: None,
        undo,
        redo,
    } = reply
    else {
        panic!("{reply:?}");
    };
    assert_eq!(listed.len(), actions.iter().len());
    assert_eq!(undo.as_deref(), Some("edit.undo"));
    assert_eq!(redo.as_deref(), Some("edit.redo"));
    let of = |name: &str| listed.iter().find(|each| each.name == name).expect("there");
    assert_eq!(of("file.save").asks, "act");
    assert_eq!(of("file.save").parameters, None);
    assert_eq!(of("file.listen").asks, "person");
    assert_eq!(of("file.listen").unavailable, None, "`asks` says it");
    assert!(of("edit.write").undoable && !of("file.save").undoable);
    assert_eq!(
        of("edit.undo").unavailable.as_deref(),
        Some("nothing is done")
    );
    let why = of("view.move").unavailable.as_deref().expect("no window");
    assert!(why.contains("this run has no window"), "{why}");
    let windowed = list(&offer(&actions, true), "view.move", None, page(), || false);
    assert!(matches!(windowed, Ok(Reply::Actions { actions, .. })
        if actions[0].unavailable.is_none()));
}

#[test]
fn a_text_finds_actions_by_their_name_label_description_or_family() {
    let actions = declared();
    let offer = offer(&actions, true);
    for (text, found) in [
        ("FILE.", &["file.save", "file.open", "file.listen"][..]),
        ("agents in", &["file.listen"]),
        ("history", &["edit.undo", "edit.redo"]),
        ("nothing such", &[]),
    ] {
        let (listed, next) = listed(&offer, text, None, page()).expect("listed");
        assert_eq!(names(&listed), found, "{text}");
        assert_eq!(next, None);
    }
}

#[test]
fn pages_give_each_action_once_and_a_cursor_holds_for_its_set_and_its_text() {
    let actions = declared();
    let offer = offer(&actions, true);
    let two = page().within(Some(2), None);
    let mut seen = Vec::new();
    let mut cursor = None;
    loop {
        let (page, next) = listed(&offer, "", cursor.as_deref(), two).expect("a page");
        seen.extend(page.into_iter().map(|action| action.name));
        cursor = next;
        if cursor.is_none() {
            break;
        }
        assert!(seen.len() <= actions.iter().len(), "it goes on without end");
    }
    let all: Vec<&str> = actions.iter().map(Declaration::name).collect();
    assert_eq!(seen, all);

    let (_, next) = listed(&offer, "", None, two).expect("a page");
    let next = next.expect("more");
    let code = |outcome: Result<_, Fault>| outcome.err().map(|fault: Fault| fault.code);
    let more = [Declaration::new("file.more", "More", "file")];
    let other = declared().with(more).expect("a set");
    let of_another_set = Offer {
        actions: &other,
        ..offer.clone()
    };
    assert_eq!(
        code(listed(&of_another_set, "", Some(&next), two)),
        Some(Fault::STALE)
    );
    assert_eq!(
        code(listed(&offer, "file", Some(&next), two)),
        Some(Fault::BAD_PARAMS)
    );
    assert_eq!(
        code(listed(&offer, "", Some("actions"), two)),
        Some(Fault::BAD_PARAMS)
    );
    // Past its end, as one that a tool made up: nothing.
    let past = next.rsplit_once(':').expect("its place").0.to_owned() + ":ffffffffffffffff";
    assert_eq!(listed(&offer, "", Some(&past), two), Ok((Vec::new(), None)));
}

/// Whether `value` fits `schema`, of the kinds that a parameter's makes.
fn fits(schema: &Json, value: &Json) -> bool {
    match schema["type"].as_str().expect("a type") {
        "integer" => value.as_f64().is_some_and(|number| number.fract() == 0.0),
        "number" => value.is_number(),
        "string" => {
            value.is_string()
                && schema["enum"]
                    .as_array()
                    .is_none_or(|values| values.contains(value))
                && schema["oneOf"]
                    .as_array()
                    .is_none_or(|choices| choices.iter().any(|choice| choice["const"] == *value))
        }
        other => panic!("{other}"),
    }
}

/// What an agent reads of an argument and what the program takes agree, on each kind of parameter
/// and each kind of value; but a whole number too large for its kind, which JSON Schema has no word
/// for.
#[test]
fn an_argument_is_taken_where_its_schema_says_so() {
    let actions = declared();
    let offer = offer(&actions, true);
    let values = [
        json!("left"),
        json!("slow"),
        json!("Slowly"),
        json!(""),
        json!(3),
        json!(-3),
        json!(2.0),
        json!(2.5),
        json!(true),
        json!(null),
        json!(["left"]),
        json!({ "to": "left" }),
    ];
    let good = [
        ("file.open", json!({ "path": "a" })),
        ("edit.write", json!({ "text": "a", "times": 1, "size": 1 })),
        ("view.move", json!({ "to": "left", "how": "slow" })),
    ];
    for (name, good) in good {
        let (listed, _) = listed(&offer, name, None, page()).expect("listed");
        let schema = listed[0].parameters.as_ref().expect("it takes some");
        assert_eq!(schema["additionalProperties"], json!(false));
        called(&offer, name, &arguments(good.clone())).expect("taken");
        for (parameter, property) in schema["properties"].as_object().expect("properties") {
            assert!(
                schema["required"]
                    .as_array()
                    .expect("a list")
                    .contains(&json!(parameter))
            );
            for value in &values {
                let mut given = arguments(good.clone());
                given.insert(parameter.clone(), value.clone());
                let taken = called(&offer, name, &given);
                assert_eq!(
                    taken.is_ok(),
                    fits(property, value),
                    "{name}, {parameter}: {value}: {taken:?}"
                );
            }
        }
    }
    let whole = json!({ "text": "a", "times": 1e300, "size": 1 });
    let why = refusal(called(&offer, "edit.write", &arguments(whole)));
    assert!(why.contains("`times` of `edit.write` is a whole number"));
    let given = json!({ "text": "a", "times": 2.0, "size": 3 });
    let call = called(&offer, "edit.write", &arguments(given)).expect("taken");
    assert_eq!((call.whole("times"), call.number("size")), (2, 3.0));
}

/// The refusals, each of its words, which hold no argument's value: a log, or a tool's answer, would
/// keep it.
#[test]
fn a_call_is_refused_saying_why_and_never_what_it_was_given() {
    let actions = declared();
    let (offer_without, offer) = (offer(&actions, false), offer(&actions, true));
    let secret = "hunter2";
    let write = |given: Json| arguments(given);
    for (offer, name, given, says) in [
        (&offer, "file.erase", json!({}), "declares no action"),
        (&offer, "file.listen", json!({}), "the person's alone"),
        (
            &offer_without,
            "view.move",
            json!({ "to": secret }),
            "has no window",
        ),
        (
            &offer,
            "edit.undo",
            json!({}),
            "cannot run now: nothing is done",
        ),
        (&offer, "file.open", json!({}), "needs `path`"),
        (
            &offer,
            "file.open",
            json!({ "path": [secret] }),
            "`path` of `file.open` is a path",
        ),
        (
            &offer,
            "file.save",
            json!({ "quietly": secret }),
            "takes no argument, not `quietly`",
        ),
        (
            &offer,
            "file.save",
            json!({ "quietly": [secret] }),
            "takes no argument, not `quietly`",
        ),
        (
            &offer,
            "view.move",
            json!({ "to": secret, "how": "slow" }),
            "one of `left`, `right`",
        ),
    ] {
        let why = refusal(called(offer, name, &write(given)));
        assert!(why.contains(says), "{name}: {why}");
        assert!(!why.contains(secret), "{name}: {why}");
    }
    // Nothing that a tool makes up fills the answer.
    let long = "é".repeat(100_000);
    let why = refusal(called(&offer, &long, &BTreeMap::new()));
    assert!(why.len() < 400, "{} bytes", why.len());
    let argument = arguments(json!({ long: 1 }));
    let why = refusal(called(&offer, "file.save", &argument));
    assert!(why.len() < 400, "{} bytes", why.len());
}

/// A name longer than the longest is told cut, and never taken for the one that it starts with.
#[test]
fn a_name_that_only_starts_as_a_declared_one_is_none() {
    let longest = "a".repeat(MAX_NAME);
    let actions = Actions::new([Declaration::new(longest.clone(), "A", "a")
        .described("Does it.")
        .takes(Parameter::whole(longest.clone(), "How often."))
        .for_agents()])
    .expect("a set");
    let offer = offer(&actions, true);
    let (longer, given) = (format!("{longest}.more"), arguments(json!({ &longest: 1 })));
    called(&offer, &longest, &given).expect("its own names");
    let why = refusal(called(&offer, &longer, &given));
    assert!(why.contains("declares no action"), "{why}");
    let why = refusal(called(&offer, &longest, &arguments(json!({ &longer: 1 }))));
    assert!(why.contains(", not `"), "{why}");
}

/// An interface of a field, `field`, and a button, `beside`, on the main target, and of a button on
/// target 2.
fn interface() -> Ui {
    let mut ui = Ui::new(Fonts::new());
    for target in [TargetId::MAIN, TargetId(2)] {
        ui.set_target_size(target, TargetSize::new([400, 300], 1.0).expect("a size"));
    }
    let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
    ui.build(root, 0, |children| {
        children.add("field", Element::text_field("12"), |_| {});
        children.add("beside", Element::button("beside"), |_| {});
    });
    let side = ui.add_root("side", RootSettings::on(TargetId(2)), |s| s);
    ui.build(side, 0, |children| {
        children.add("help", Element::button("help"), |_| {});
    });
    ui.set_actions(declared());
    ui.frame(TargetId::MAIN);
    ui.frame(TargetId(2));
    ui
}

#[test]
fn a_run_reaches_the_program_as_the_agent_s_with_its_arguments_and_its_window() {
    let mut ui = interface();
    let given = arguments(json!({ "path": "a.txt" }));
    let ran = run(&mut ui, "file.open", &given, None, AGENT);
    assert_eq!(ran, Ok(Reply::ran(GIVEN)));
    run(&mut ui, "file.save", &BTreeMap::new(), Some(2), AGENT).expect("a window");
    let actions = ui.take_actions();
    assert_eq!(actions.len(), 2);
    let ActionKind::Run(call) = &actions[0].kind else {
        panic!("{actions:?}");
    };
    assert_eq!((call.name(), call.text("path")), ("file.open", "a.txt"));
    assert_eq!(actions[0].element, None, "of the active window");
    for action in &actions {
        assert_eq!(action.origin, Origin::Agent(AGENT));
    }
    let on = actions[1].element.expect("it says its window");
    assert_eq!(ui.target_of(on), Some(TargetId(2)));

    let why = refusal(run(&mut ui, "file.save", &BTreeMap::new(), Some(9), AGENT));
    assert!(why.contains("no window numbered 9"), "{why}");
    ui.set_unavailable("file.save", Some("nothing changed"));
    let why = refusal(run(&mut ui, "file.save", &BTreeMap::new(), None, AGENT));
    assert!(why.contains("nothing changed"), "{why}");
    assert_eq!(ui.take_actions(), []);
}

/// What a guarded element asks of the person, no agent runs by its name while it shows, though the
/// program declares it for agents.
#[test]
fn an_action_that_a_guarded_element_runs_is_not_run_by_its_name() {
    let mut ui = interface();
    let root = ui.element_by_path("main").expect("the root");
    let save = ui.actions().bare_call("file.save").expect("declared");
    let show = |ui: &mut Ui, revision: u64, guarded: bool| {
        let save = save.clone();
        ui.build(root, revision, |children| {
            if guarded {
                children.add("ask", Element::container().guarded(1), |children| {
                    children.add("keep", Element::button("keep").runs(save), |_| {});
                });
            }
        });
        ui.frame(TargetId::MAIN);
    };
    show(&mut ui, 1, true);
    let why = refusal(run(&mut ui, "file.save", &BTreeMap::new(), None, AGENT));
    assert!(why.contains("asks of the person now"), "{why}");
    assert_eq!(ui.take_actions(), []);
    show(&mut ui, 2, false);
    run(&mut ui, "file.save", &BTreeMap::new(), None, AGENT).expect("no more asked");
}

fn typed(ui: &mut Ui, text: &str) {
    ui.key(&KeyEvent {
        physical: KeyCode::Unidentified,
        logical: Key::Character(text.into()),
        text: Some(text.into()),
        state: ButtonState::Pressed,
        repeat: false,
    });
}

/// The person is half-way through a field: what an agent has the program open or focus takes
/// neither the focus nor what the field holds, by whatever way it comes.
#[test]
fn an_agent_takes_no_focus_from_a_field_that_the_person_is_typing_in() {
    let mut ui = interface();
    let field = ui.element_by_path("main/field").expect("the field");
    let beside = ui.element_by_path("main/beside").expect("the button");
    let agent = Origin::Agent(AGENT);
    // Before the person types, the focus moves as ever.
    ui.set_focus(Some(field));
    ui.as_origin(agent, |ui| ui.set_focus(Some(beside)));
    assert_eq!(ui.focus(), Some(beside));
    ui.set_focus(Some(field));
    typed(&mut ui, "5");
    ui.take_actions();

    ui.as_origin(agent, |ui| ui.set_focus(Some(beside)));
    ui.as_origin(agent, |ui| ui.set_focus(None));
    ui.as_origin(agent, |ui| ui.open_palette("Find"));
    ui.frame(TargetId::MAIN);
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.focus(), Some(field), "the person still types there");
    for (element, action) in [
        ("main/beside", AgentAction::Focus),
        ("main/beside", AgentAction::Press),
        (
            "main/field",
            AgentAction::SetValue {
                value: "999".to_owned(),
            },
        ),
        ("", AgentAction::Next),
        ("", AgentAction::Accept),
        ("", AgentAction::Cancel),
    ] {
        let request = Request::Act {
            element: element.to_owned(),
            action: action.clone(),
        };
        let why = refusal(super::answer(&mut ui, &request, AGENT, page(), || false));
        assert!(why.contains("the person is typing"), "{action:?}: {why}");
    }
    assert_eq!(ui.take_actions(), [], "nothing committed");
    // Nor, by its name, an action that works on what the window shows; the others run.
    let moving = arguments(json!({ "to": "left", "how": "fast" }));
    for target in [None, Some(0), Some(2)] {
        let why = refusal(run(&mut ui, "view.move", &moving, target, AGENT));
        assert!(why.contains("the person is typing"), "on {target:?}: {why}");
    }
    run(&mut ui, "file.save", &BTreeMap::new(), None, AGENT).expect("it moves no field");
    ui.take_actions();
    typed(&mut ui, "6");
    ui.set_focus(None);
    let committed: Vec<_> = ui
        .take_actions()
        .into_iter()
        .filter_map(|action| match action.kind {
            ActionKind::Committed(value) => Some((action.origin, format!("{value:?}"))),
            _ => None,
        })
        .collect();
    assert_eq!(committed.len(), 1, "{committed:?}");
    assert_eq!(committed[0].0, Origin::Person);
    assert!(committed[0].1.contains("56"), "{committed:?}");
    ui.as_origin(agent, |ui| ui.set_focus(Some(beside)));
    assert_eq!(ui.focus(), Some(beside), "done with the field");
    run(&mut ui, "view.move", &moving, None, AGENT).expect("done with the field");
}

/// The palette that the person opened runs what they chose there: no agent writes in its field
/// while they type, nor has the program put its own in its place.
#[test]
fn an_agent_leaves_the_palette_that_the_person_opened() {
    let mut ui = interface();
    let agent = Origin::Agent(AGENT);
    ui.open_palette("Find");
    ui.frame(TargetId::MAIN);
    let field = ui.focus().expect("the palette's field");
    let path = ui.meaning_of(field).expect("it means something").path;
    ui.as_origin(agent, |ui| ui.open_palette("Another"));
    assert_eq!(ui.focus(), Some(field), "nothing typed yet, and the same");
    for letter in ["r", "e", "d", "o"] {
        typed(&mut ui, letter);
    }
    ui.frame(TargetId::MAIN);
    ui.take_actions();

    let request = Request::Act {
        element: path,
        action: AgentAction::SetValue {
            value: "save".to_owned(),
        },
    };
    let why = refusal(super::answer(&mut ui, &request, AGENT, page(), || false));
    assert!(why.contains("the person is typing"), "{why}");
    ui.as_origin(agent, |ui| ui.open_palette("Another"));
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.focus(), Some(field), "the person's own");
    ui.key(&KeyEvent {
        physical: KeyCode::Unidentified,
        logical: Key::Named(NamedKey::Enter),
        text: None,
        state: ButtonState::Pressed,
        repeat: false,
    });
    let ran: Vec<_> = ui
        .take_actions()
        .into_iter()
        .filter_map(|action| match action.kind {
            ActionKind::Run(call) => Some((call.name().to_owned(), action.origin)),
            _ => None,
        })
        .collect();
    assert_eq!(ran, [("edit.redo".to_owned(), Origin::Person)]);
}

/// An `f64` that no JSON holds reaches no parameter, and the largest whole ones come whole.
#[test]
fn whole_numbers_come_whole_to_the_last_that_a_number_holds() {
    let actions = declared();
    let offer = offer(&actions, true);
    for (given, whole) in [
        (json!(i64::MAX), i64::MAX),
        (json!(-9_007_199_254_740_992.0_f64), -9_007_199_254_740_992),
    ] {
        let given = arguments(json!({ "text": "", "times": given, "size": 0.5 }));
        let call = called(&offer, "edit.write", &given).expect("taken");
        let times = call.arguments().find(|(name, _)| *name == "times");
        assert_eq!(times, Some(("times", &Value::Whole(whole))));
    }
}
