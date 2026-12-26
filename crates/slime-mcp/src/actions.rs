//! The family `actions` as tools: an agent lists and runs the actions that the program declares,
//! an editor's operations among them, or those of the game that the editor plays, which it asks for
//! by `played`: the game's tools driving that game do not take the editor's actions away
//! (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`).

use std::future::Future;
use std::pin::Pin;

use rmcp::handler::server::router::tool::{ToolRoute, ToolRouter};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::service::RequestContext;
use rmcp::{ErrorData as McpError, RoleServer, schemars};
use serde::Deserialize;
use uwui_mcp::{Family, ListActions, RunAction, actions_tools, failure, list_actions, run_action};

use crate::Server;

/// What the family `actions` tells an agent among the server's instructions.
const INSTRUCTIONS: &str = "The program's declared actions, what its menus, its shortcuts and its \
     palette run, are run by their names: `list_actions` names them, or tells whole those that a \
     text finds, and `run_action` runs one. An editor's are all its operations: undo and redo, \
     save, open, create, delete, copy and paste, the hierarchy, Play, and those of its window, \
     which a run without one refuses. An editor's reach the editor whatever the game's tools \
     drive; `played: true` reaches the game that it plays, once `drive_played_game` drives it. \
     Those that are the person's alone, no agent runs: ask the person.";

/// The family `actions`, for the server: the library's tools, which choose the program beside.
pub(crate) fn family() -> Family<Server> {
    let [list, run] = actions_tools();
    let list = list.with_input_schema::<List>();
    let run = run.with_input_schema::<Run>();
    let tools = ToolRouter::new()
        .with_route(ToolRoute::new(list, list_route))
        .with_route(ToolRoute::new(run, run_route));
    Family::new(slime_channel::actions::FAMILY, INSTRUCTIONS, tools)
}

/// What `list_actions` takes.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct List {
    #[serde(flatten)]
    asked: ListActions,
    #[serde(flatten)]
    of: Of,
}

/// What `run_action` takes.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Run {
    #[serde(flatten)]
    asked: RunAction,
    #[serde(flatten)]
    of: Of,
}

/// Which program's actions.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Of {
    /// Whether they are those of the game that the editor plays, which `drive_played_game` drives,
    /// rather than the editor's; left out for those of the program that `start_game` started or
    /// `attach_program` attached to.
    played: Option<bool>,
}

/// What a tool's handler gives: its result, once the program answered.
type Handled<'a> = Pin<Box<dyn Future<Output = Result<CallToolResult, McpError>> + Send + 'a>>;

fn list_route(
    server: &Server,
    Parameters(List { asked, of }): Parameters<List>,
    context: RequestContext<RoleServer>,
) -> Handled<'_> {
    Box::pin(async move {
        let played = of.played.unwrap_or(false);
        Ok(match server.acting(played) {
            Ok(program) => of_which(list_actions(&program, asked, &context).await, played),
            Err(why) => failure(why),
        })
    })
}

fn run_route(
    server: &Server,
    Parameters(Run { asked, of }): Parameters<Run>,
    context: RequestContext<RoleServer>,
) -> Handled<'_> {
    Box::pin(async move {
        let played = of.played.unwrap_or(false);
        Ok(match server.acting(played) {
            Ok(program) => of_which(run_action(&program, asked, &context).await, played),
            Err(why) => failure(why),
        })
    })
}

/// `result`, which says first that it is of the game that the editor plays, when `played`.
fn of_which(mut result: CallToolResult, played: bool) -> CallToolResult {
    if played {
        let said = ContentBlock::text("the game that the editor plays:");
        result.content.insert(0, said);
    }
    result
}

#[cfg(test)]
mod tests {
    use rmcp::handler::server::common::schema_for_input;

    use super::*;

    /// The library's arguments and the program's read together, and the schema tells both.
    #[test]
    fn an_action_is_asked_of_the_program_or_of_the_game_that_it_plays() {
        let read = |arguments: &str| serde_json::from_str::<Run>(arguments).expect("read");
        let run = read(r#"{ "name": "file.open", "arguments": { "path": "a" }, "played": true }"#);
        assert_eq!(run.of.played, Some(true));
        assert_eq!(run.asked.arguments.expect("given")["path"], "a");
        assert_eq!(read(r#"{ "name": "edit.undo" }"#).of.played, None);
        let schema = schema_for_input::<Run>().expect("an object");
        let properties = schema["properties"].as_object().expect("properties");
        for name in ["name", "arguments", "target", "played"] {
            assert!(properties.contains_key(name), "{name}: {schema:?}");
        }
    }
}
