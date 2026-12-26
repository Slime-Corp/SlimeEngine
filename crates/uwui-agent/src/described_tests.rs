//! The core's messages, the interface's family and the declared actions', each held to its version by its description
//! (`docs/adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md`).
//! A change of their messages fails here until their description is written again, and their
//! version raised where `crate::description` says.

use std::path::Path;

use schemars::{JsonSchema, schema_for};

use crate::description::{Description, Kind, WRITE_VARIABLE, check};
use crate::session::{Cancel, Subscription};
use crate::{CORE_VERSION, Fault, Hello, Level, Welcome, actions, interface};

/// Where the families' descriptions are kept.
fn directory() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/families"))
}

/// Whether the descriptions are to be written ([`WRITE_VARIABLE`]).
fn write() -> bool {
    std::env::var(WRITE_VARIABLE).is_ok_and(|value| value == "write")
}

fn schema<T: JsonSchema>() -> crate::Value {
    schema_for!(T).to_value()
}

#[test]
fn the_core_is_described() {
    let mut core = Description::new();
    core.message(Kind::Request, crate::HELLO, &schema::<Hello>())
        .expect("described");
    core.message(Kind::Reply, crate::HELLO, &schema::<Welcome>())
        .expect("described");
    core.message(Kind::Request, crate::CANCEL, &schema::<Cancel>())
        .expect("described");
    for subscription in [crate::SUBSCRIBE, crate::UNSUBSCRIBE] {
        core.message(
            Kind::Request,
            subscription,
            &schema::<Subscription<'static>>(),
        )
        .expect("described");
        core.line(&format!("reply {subscription} . object"));
    }
    // The envelope is written by two private types in `message.rs`, which no schema describes;
    // its error is a `Fault`, read from its type.
    for line in [
        "envelope message . object",
        "envelope message jsonrpc string const=\"2.0\"",
        "envelope message id integer|null optional",
        "envelope message method string optional",
        "envelope message params any optional",
        "envelope message result any optional",
        "envelope message error object optional",
        "envelope message bytes integer optional",
    ] {
        core.line(line);
    }
    core.message(Kind::Reply, "error", &schema::<Fault>())
        .expect("described");
    check(directory(), "core", CORE_VERSION, &core, write())
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn the_actions_family_is_described() {
    let mut family = Description::new();
    for (kind, messages, tag, content) in [
        (
            Kind::Request,
            schema::<actions::Request>(),
            "method",
            Some("params"),
        ),
        (Kind::Reply, schema::<actions::Reply>(), "reply", None),
    ] {
        family
            .tagged(kind, &messages, tag, content, |_| true)
            .expect("described");
    }
    check(
        directory(),
        actions::FAMILY,
        actions::VERSION,
        &family,
        write(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let level = |method: &str, params: &str| {
        let params = params.parse().expect("JSON");
        crate::read_call::<actions::Request>(method, params).map(|request| request.asks())
    };
    assert_eq!(level("actions/list", r#"{"text": ""}"#), Ok(Level::Look));
    assert_eq!(level("actions/run", r#"{"name": "a"}"#), Ok(Level::Act));
}

/// The requests of the interface's family.
fn interface_requests() -> Description {
    let mut family = Description::new();
    family
        .tagged(
            Kind::Request,
            &schema::<interface::Request>(),
            "method",
            Some("params"),
            |_| true,
        )
        .expect("described");
    family
}

#[test]
fn the_interface_s_family_is_described() {
    let mut family = interface_requests();
    family
        .tagged(
            Kind::Reply,
            &schema::<interface::Reply>(),
            "reply",
            None,
            |_| true,
        )
        .expect("described");
    check(
        directory(),
        interface::FAMILY,
        interface::VERSION,
        &family,
        write(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
}

/// Every request of the interface's family asks its level: those that read, to look; each action,
/// to act. An action or a request added without its line here fails.
#[test]
fn every_request_of_the_interface_asks_its_level() {
    let reads = [
        ("interface/elements", r#"{"role": "", "name": ""}"#),
        ("interface/element_at", r#"{"x": 1, "y": 1}"#),
        ("interface/capture_element", r#"{"element": "a"}"#),
        ("interface/style", r#"{"element": "a"}"#),
        ("interface/wait", r#"{"target": 0, "role": "", "name": ""}"#),
    ];
    let actions = [
        ("press", ""),
        ("focus", ""),
        ("scroll", r#", "x": 0, "y": 0"#),
        ("set_value", r#", "value": "1""#),
        ("drop", r#", "onto": "b", "at": 0.5"#),
        ("next", ""),
        ("previous", ""),
        ("up", ""),
        ("down", ""),
        ("left", ""),
        ("right", ""),
        ("accept", ""),
        ("cancel", ""),
    ];
    let level = |method: &str, params: &str| {
        crate::read_call::<interface::Request>(method, params.parse().expect("JSON"))
            .unwrap_or_else(|fault| panic!("{method} {params}: {fault:?}"))
            .asks()
    };
    for (method, params) in reads {
        assert_eq!(level(method, params), Level::Look, "{method}");
    }
    for (kind, rest) in actions {
        let params = format!(r#"{{"element": "a", "action": {{"kind": "{kind}"{rest}}}}}"#);
        assert_eq!(level("interface/act", &params), Level::Act, "{kind}");
    }
    for line in interface_requests().lines() {
        let method = line.split(' ').nth(1).expect("a method");
        assert!(
            method == "interface/act" || reads.iter().any(|(read, _)| *read == method),
            "{method} has no level here"
        );
        if let Some((_, kind)) = line.split_once("action<kind=\"") {
            let (kind, _) = kind.split_once('"').expect("a kind");
            assert!(
                actions.iter().any(|(action, _)| *action == kind),
                "{kind} has no level here"
            );
        }
    }
}
