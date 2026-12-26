//! The engine's families, each held to its version by its description
//! (`docs/adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md`).
//! A change of their messages fails here until their description is written again, and their
//! version raised where `uwui_agent::description` says. The replies, which the three families
//! share, are described whole in each one's file.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use schemars::{JsonSchema, schema_for};
use uwui_agent::description::{Description, Kind, WRITE_VARIABLE, check};
use uwui_agent::{Fault, Value};

use crate::{
    Client, Door, EDITING, Edit, Event, FAMILIES, Grants, Level, Listener, Named, PLAY, Reply,
    Request, Token, WORLD,
};

fn schema<T: JsonSchema>() -> Value {
    schema_for!(T).to_value()
}

/// The family `family`'s description: its requests, which its methods name, its events, and the
/// replies.
fn described(family: &str) -> Description {
    let ours = |method: &str| {
        method
            .split_once('/')
            .is_some_and(|(name, _)| name == family)
    };
    let mut description = Description::new();
    for requests in [schema::<Request>(), schema::<Edit>()] {
        description
            .tagged(Kind::Request, &requests, "method", Some("params"), ours)
            .expect("described");
    }
    description
        .tagged(
            Kind::Event,
            &schema::<Event>(),
            "method",
            Some("params"),
            ours,
        )
        .expect("described");
    description
        .tagged(Kind::Reply, &schema::<Reply>(), "reply", None, |_| true)
        .expect("described");
    description
}

fn held(family: &str) {
    let version = FAMILIES
        .iter()
        .find(|(name, ..)| *name == family)
        .map(|&(_, version, _)| version)
        .expect("a family of the channel's");
    let directory = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/families"));
    let write = std::env::var(WRITE_VARIABLE).is_ok_and(|value| value == "write");
    check(directory, family, version, &described(family), write)
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn the_family_of_play_is_described() {
    held(PLAY);
}

#[test]
fn the_family_of_the_world_is_described() {
    held(WORLD);
}

#[test]
fn the_family_of_editing_is_described() {
    held(EDITING);
}

/// Every request of the engine's families, with parameters that read, and the level that it asks.
const ASKED: [(&str, &str, Level); 38] = [
    ("play/state", "null", Level::Look),
    ("play/capture", r#"{"view": ""}"#, Level::Look),
    ("play/pick", r#"{"view": "", "x": 1, "y": 1}"#, Level::Look),
    ("play/report", r#"{"name": "frame"}"#, Level::Look),
    ("play/logs", r#"{"after": 0}"#, Level::Look),
    ("play/pause", "null", Level::Act),
    ("play/resume", "null", Level::Act),
    ("play/step", r#"{"steps": 1}"#, Level::Act),
    ("play/speed", r#"{"speed": 1.0}"#, Level::Act),
    ("play/stop", "null", Level::Act),
    ("play/press", r#"{"key": "KeyW"}"#, Level::Act),
    ("play/release", r#"{"key": "KeyW"}"#, Level::Act),
    (
        "play/set_view_settings",
        r#"{"view": "", "path": "exposure", "value": "1.0"}"#,
        Level::Act,
    ),
    ("play/minimize", "null", Level::Everything),
    (
        "play/limit_agent",
        r#"{"agent": "an agent", "client": "a client", "to": "look_only"}"#,
        Level::Everything,
    ),
    ("play/save", r#"{"file": "a save"}"#, Level::Everything),
    ("play/load", r#"{"file": "a save"}"#, Level::Everything),
    ("world/entities", r#"{"filter": ""}"#, Level::Look),
    ("world/entity", r#"{"entity": "hero"}"#, Level::Look),
    (
        "world/set_property",
        r#"{"entity": "hero", "component": "Light", "path": "range", "value": "1.0"}"#,
        Level::Act,
    ),
    ("world/apply", r#"{"commands": []}"#, Level::Act),
    ("editing/history", "null", Level::Look),
    ("editing/journal", "{}", Level::Look),
    ("editing/played", "null", Level::Look),
    (
        "editing/propose",
        r#"{"title": "a step", "words": "", "commands": []}"#,
        Level::Look,
    ),
    ("editing/proposal", r#"{"proposal": 1}"#, Level::Look),
    (
        "editing/step",
        r#"{"label": "a step", "commands": []}"#,
        Level::Act,
    ),
    ("editing/undo", "null", Level::Act),
    ("editing/redo", "null", Level::Act),
    ("editing/select", r#"{"selection": []}"#, Level::Act),
    ("editing/write", "null", Level::Act),
    (
        "interface/elements",
        r#"{"role": "", "name": ""}"#,
        Level::Look,
    ),
    ("interface/element_at", r#"{"x": 1, "y": 1}"#, Level::Look),
    (
        "interface/capture_element",
        r#"{"element": "a"}"#,
        Level::Look,
    ),
    ("interface/style", r#"{"element": "a"}"#, Level::Look),
    (
        "interface/act",
        r#"{"element": "a", "action": {"kind": "press"}}"#,
        Level::Act,
    ),
    ("actions/list", r#"{"text": ""}"#, Level::Look),
    ("actions/run", r#"{"name": "file.save"}"#, Level::Act),
];

/// Each request that the families describe reaches the program from a session whose level holds
/// the one that it asks, and is refused, the program seeing nothing of it, from one below: a
/// request added without its line above fails here.
#[test]
fn every_request_is_refused_below_the_level_that_it_asks() {
    for family in [PLAY, WORLD, EDITING] {
        let family = described(family);
        for line in family.lines() {
            let mut words = line.split(' ');
            if let (Some("request"), Some(method)) = (words.next(), words.next()) {
                assert!(
                    ASKED.iter().any(|(asked, ..)| *asked == method),
                    "{method} has no level here"
                );
            }
        }
    }
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "levels",
        || {},
    )
    .expect("it listens");
    let address = listener.address().clone();
    let done = Arc::new(AtomicBool::new(false));
    let program = std::thread::spawn({
        let done = Arc::clone(&done);
        move || {
            let mut served = Vec::new();
            while !done.load(Ordering::Relaxed) {
                match listener.next() {
                    Some(incoming) => {
                        served.push((incoming.level(), incoming.request().asks()));
                        incoming.answer(Reply::Done);
                    }
                    None => std::thread::sleep(Duration::from_millis(1)),
                }
            }
            served
        }
    });
    let named = Named::new("levels", "1");
    let mut expected = Vec::new();
    for level in [Level::Look, Level::Act, Level::Everything] {
        let tool = Client::connect(
            &address,
            &token.for_agent(level, &named, &named),
            &named,
            &named,
        )
        .expect("the pass lets it in");
        for (method, params, asks) in ASKED {
            let params = params.parse().expect("JSON");
            let (outcome, _) = tool
                .send_call(method, params)
                .expect("sent")
                .wait_outcome()
                .expect("answered");
            if asks <= level {
                assert!(outcome.is_ok(), "{method} at {level}: {outcome:?}");
                expected.push((level, asks));
            } else {
                let fault = outcome.expect_err(method);
                assert_eq!(fault.code, Fault::NOT_ALLOWED, "{method} at {level}");
                assert!(
                    fault.message.contains(&asks.to_string()),
                    "{method} at {level}: {fault:?}"
                );
            }
        }
    }
    done.store(true, Ordering::Relaxed);
    assert_eq!(program.join().expect("the program ends"), expected);
}
