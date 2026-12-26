//! The family of the actions that a program declares: what an agent lists of them, and runs by
//! their names
//! (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`).
//!
//! Its messages alone live here, so that a tool speaks the family without building uwui; `uwui`
//! answers them from a program's declarations with its feature `agents`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Level;

/// The family's name, the first part of each of its methods: `actions/run`.
pub const FAMILY: &str = "actions";

/// The family's version.
pub const VERSION: u32 = 1;

/// The events that the family declares: none.
pub const EVENTS: &[&str] = &[];

/// The [`Reply::Ran`]'s outcome of an action done when the answer came.
pub const DONE: &str = "done";

/// The outcome of an action that began, and goes on after the answer: a game that starts.
pub const STARTED: &str = "started";

/// The outcome of an action given to the program, which takes its actions as a person's: what came of
/// it is not known, and is read in the program.
pub const GIVEN: &str = "given";

/// What a tool asks of the actions that a program declares, each answered by a [`Reply`], named on
/// the wire by its method, `actions/list`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "method", content = "params")]
#[non_exhaustive]
pub enum Request {
    /// A page of the actions, in the order in which the program declares them:
    /// [`Reply::Actions`], with `next` while more may follow ([`page`](crate::page)). A cursor of a
    /// program whose set of actions changed since is stale.
    #[serde(rename = "actions/list")]
    List {
        /// What the name, the label, the description or the family of those wanted holds, whatever
        /// its case; empty for every action.
        text: String,
        /// Where the page starts: the `next` of the page before; none for the list's start.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cursor: Option<String>,
        /// The most actions wanted; none for the program's most.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u64>,
        /// The most bytes of JSON that the actions take; none for the program's most.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bytes: Option<u64>,
    },
    /// Runs an action by its name, as a person does from a menu, a shortcut or the palette:
    /// [`Reply::Ran`]. Refused, saying why, for a name that the program does not declare, an action
    /// that is the person's alone, whatever the session's level, an argument missing, unknown or of
    /// another kind than its parameter's, an action that needs the program's window in a run without
    /// one, one that cannot run now, and a target that the program does not show; while the program
    /// asks the person whether an agent may drive it, or for that very action; while the person
    /// types in a field of the window that the action works on; and by a program that keeps what
    /// each agent saw, for what would change what this one did not see.
    #[serde(rename = "actions/run")]
    Run {
        /// The action's name: `file.save`.
        name: String,
        /// Its arguments, by their parameters' names; none for an action that takes none.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        arguments: BTreeMap<String, Value>,
        /// The target that it acts on, a program's window, by its number, 0 for the main one; none
        /// for the *active target*, the target of the last key or button that the interface was
        /// given.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<u32>,
    },
}

impl Request {
    /// The level that it asks of its session. An action that is the person's alone is refused at
    /// every level, by the program that declares it.
    pub fn asks(&self) -> Level {
        match self {
            Self::List { .. } => Level::Look,
            Self::Run { .. } => Level::Act,
        }
    }

    /// What it does, as a program's log says it once it is not refused, `asked for "file.save"`, and
    /// never its arguments, as agents read logs; none for a request that only reads.
    pub fn told(&self) -> Option<String> {
        match self {
            Self::List { .. } => None,
            Self::Run { name, .. } => Some(format!("asked for {name:?}")),
        }
    }
}

/// What a program answers to a [`Request`] of the family, but a refusal, which is a fault.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "reply", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Reply {
    /// The actions found.
    Actions {
        /// They, in the order of their declarations.
        actions: Vec<ActionSummary>,
        /// The cursor to the rest, while more may follow; none at the list's end.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        next: Option<String>,
        /// The name of the action that takes back the last thing done that can be; none for a
        /// program that declares none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        undo: Option<String>,
        /// The name of the action that does it again.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        redo: Option<String>,
    },
    /// The action was run, or handed over to be.
    Ran {
        /// How far it is: [`DONE`], [`STARTED`] or [`GIVEN`]. A tool shows one that it does not know
        /// as it is: the action ran all the same.
        outcome: String,
        /// What the program says of it, in its own words, a sentence each.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        says: Vec<String>,
        /// The steps that it took back or did again, the last moved first, at most
        /// [`MAX_STEPS`] of them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        steps: Vec<StepMoved>,
    },
}

/// The most steps that a [`Reply::Ran`] names: the program says how many others it moved.
pub const MAX_STEPS: usize = 20;

impl Reply {
    /// The action whose outcome is `outcome`, of which the program says nothing more.
    pub fn ran(outcome: &str) -> Self {
        Self::Ran {
            outcome: outcome.to_owned(),
            says: Vec::new(),
            steps: Vec::new(),
        }
    }
}

/// An action that a program declares, as [`Reply::Actions`] lists it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ActionSummary {
    /// The name that runs it: `file.save`.
    pub name: String,
    /// What a person reads in a menu or the palette: `Save`.
    pub label: String,
    /// What it does, in a sentence or two; empty where the program says nothing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The family of actions that it is among: `file`.
    pub family: String,
    /// The JSON Schema of its arguments, an object of its parameters; none for an action that takes
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Value>,
    /// Whom it asks: `act`, an agent that may act, or `person`, the person alone, whom an agent can
    /// tell to run it. A tool shows any other, which a later program says, as an action that it does
    /// not know how to run.
    pub asks: String,
    /// Whether the program's undo takes it back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub undoable: bool,
    /// Why it cannot run now, as nothing to undo or a run without a window; none for one that can, as
    /// far as the program knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<String>,
}

/// A step of a program's history that an action took back or did again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct StepMoved {
    /// The step's name, which who made it chose: another agent, perhaps.
    pub label: String,
    /// Whether it was undone, rather than done again.
    pub undone: bool,
    /// Who made it: `person`, `agent`, or `unknown`.
    pub author: String,
    /// The agent that made it, as it names itself; none for another author.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// Whether the agent that asks made it, in this session.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub yours: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{call, read, read_call, write};

    #[test]
    fn every_request_comes_back_from_its_method_and_its_parameters() {
        let requests = [
            Request::List {
                text: String::new(),
                cursor: None,
                limit: None,
                bytes: None,
            },
            Request::List {
                text: "undo".to_owned(),
                cursor: Some("actions:1:2:3:4".to_owned()),
                limit: Some(20),
                bytes: Some(32768),
            },
            Request::Run {
                name: "file.save".to_owned(),
                arguments: BTreeMap::new(),
                target: None,
            },
            Request::Run {
                name: "view.zoom".to_owned(),
                arguments: BTreeMap::from([("factor".to_owned(), json!(2.5))]),
                target: Some(2),
            },
        ];
        for request in requests {
            let (method, params) = call(&request).expect("written");
            assert!(method.starts_with("actions/"), "{method}");
            assert_eq!(read_call::<Request>(&method, params), Ok(request));
        }
        let secret = Request::Run {
            name: "file.open".to_owned(),
            arguments: BTreeMap::from([("path".to_owned(), json!("hunter2"))]),
            target: None,
        };
        assert_eq!(secret.told().as_deref(), Some("asked for \"file.open\""));
        let bare = read_call::<Request>("actions/run", json!({ "name": "file.save" }));
        assert!(
            matches!(bare, Ok(Request::Run { arguments, target: None, .. })
            if arguments.is_empty())
        );
    }

    #[test]
    fn every_reply_comes_back_an_outcome_not_known_yet_among_them() {
        let replies = [
            Reply::Actions {
                actions: vec![ActionSummary {
                    name: "view.zoom".to_owned(),
                    label: "Zoom".to_owned(),
                    description: "Shows the document larger.".to_owned(),
                    family: "view".to_owned(),
                    parameters: Some(json!({ "type": "object" })),
                    asks: "act".to_owned(),
                    undoable: true,
                    unavailable: Some("nothing is open".to_owned()),
                }],
                next: Some("actions:1:2:3:4".to_owned()),
                undo: Some("edit.undo".to_owned()),
                redo: None,
            },
            Reply::ran(DONE),
            Reply::Ran {
                outcome: "queued for tomorrow".to_owned(),
                says: vec!["The file holds all of it.".to_owned()],
                steps: vec![StepMoved {
                    label: "Light the gate".to_owned(),
                    undone: true,
                    author: "agent".to_owned(),
                    agent: Some("an agent".to_owned()),
                    yours: true,
                }],
            },
        ];
        for reply in replies {
            assert_eq!(read::<Reply>(write(&reply).expect("written")), Ok(reply));
        }
    }
}
