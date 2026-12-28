#![doc = include_str!("../README.md")]

#[cfg(test)]
mod described_tests;
mod message;

use uwui_agent::{AgentError, Value};
pub use uwui_agent_channel::{
    AGENTS_ENV_VAR, AGENTS_LISTEN, ANNOUNCEMENT, Address, Canceller, ChannelError, Families, Found,
    Grants, Keys, Launched, MAX_WAITS, Outcome, TOKEN_ENV_VAR, Token, busy, find, in_rounds,
    launch, launch_unless, not_allowed, why, within,
};

pub use message::{
    AgentLimit, ComponentText, Edit, EditorFile, EditorHistory, EntitySummary, Event, GameState,
    GameTime, LogLine, Reply, Request, StepAgent, StepAuthor, StepAuthors, ViewSummary,
    written_in_words,
};
/// Why a request failed, with its code: what [`Reply::Failed`] carries.
pub use uwui_agent::Fault;
/// The declared actions' family, whose requests and replies [`Request::Actions`] and
/// [`Reply::Actions`] carry: uwui's own too.
pub use uwui_agent::actions;
/// The interface's family, whose requests and replies [`Request::Interface`] and
/// [`Reply::Interface`] carry: uwui's own, which `uwui` answers with its feature `agents`.
pub use uwui_agent::interface;
/// How many bytes of JSON a value writes: what a page of a list counts of its items.
pub use uwui_agent::json_size;
/// A long list read by pages: what bounds a page, its cursor, texts cut to fit
/// ([`Incoming::page`]).
pub use uwui_agent::page;
pub use uwui_agent::{Agent, Attached, Author, Decision, Door, Level, Named};
/// A family that a tool spoke and the game does not serve, with the game's reason and the version
/// that it serves, if any ([`Client::refused`]), and the family and version that it names.
pub use uwui_agent::{Family, Refusal};

/// The engine's families: [`FAMILIES`], their messages [`Request`], [`Reply`] and [`Event`], on
/// uwui's channel for agents.
pub struct Engine;

/// A game's end of its development channel: uwui's listener, serving the engine's families.
pub type Listener = uwui_agent_channel::Listener<Engine>;
/// A request that a connection made, which the game answers once.
pub type Incoming = uwui_agent_channel::Incoming<Engine>;
/// A tool's connection to a game, speaking the engine's families.
pub type Client = uwui_agent_channel::Client<Engine>;
/// A request in flight, whose answer comes later.
pub type Pending = uwui_agent_channel::Pending<Engine>;
/// What a client tells its owner: an event of the engine's families, or the connection's end.
pub type Notice = uwui_agent_channel::Notice<Event>;

impl Families for Engine {
    type Request = Request;
    type Reply = Reply;
    type Event = Event;

    const FAMILIES: &'static [(&'static str, u32, &'static [&'static str])] = &FAMILIES;

    fn read_request(family: &str, method: &str, params: Value) -> Result<Request, Fault> {
        Request::read(family, method, params)
    }

    fn asks(request: &Request) -> Level {
        request.asks()
    }

    fn write_request(request: &Request) -> Result<(String, Value), ChannelError> {
        request.call()
    }

    fn write_reply(reply: &Reply) -> Result<Result<Value, Fault>, AgentError> {
        reply.outcome()
    }

    fn reply_size(reply: &Reply) -> usize {
        reply.json_size()
    }

    fn read_reply(outcome: Result<Value, Fault>) -> Result<Reply, ChannelError> {
        Reply::read(outcome)
    }

    fn write_event(event: &Event) -> Result<(String, Value), AgentError> {
        uwui_agent::call(event)
    }

    fn read_event(method: &str, params: Value) -> Result<Event, Fault> {
        uwui_agent::read_call(method, params)
    }
}

/// The family of the host's controls of a game, its keys, images, views, reports and log:
/// `play/pause`.
pub const PLAY: &str = "play";
/// The family of a game's world, read and changed: `world/entities`.
pub const WORLD: &str = "world";
/// The family of an editor's requests, which [`Request::Edit`] carries: `editing/undo`.
pub const EDITING: &str = "editing";

/// The families of requests that the channel carries, each at its version, with the names of the
/// events that it declares ([`Event`]): a tool and a game that speak another version of one refuse
/// that family alone, and the rest is served
/// (`docs/adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md`). The
/// version of the core's session is `uwui_agent::CORE_VERSION`.
pub const FAMILIES: [(&str, u32, &[&str]); 5] = [
    (PLAY, 2, &["time"]),
    (WORLD, 3, &[]),
    (EDITING, 4, &[]),
    (
        uwui_agent::interface::FAMILY,
        uwui_agent::interface::VERSION,
        uwui_agent::interface::EVENTS,
    ),
    (
        uwui_agent::actions::FAMILY,
        uwui_agent::actions::VERSION,
        uwui_agent::actions::EVENTS,
    ),
];

/// The most lines of its log that a game keeps, the oldest dropped first.
pub const MAX_LOG_LINES: usize = 1000;

/// The most bytes of a line of its log that a game keeps: a longer line is cut on a character's
/// boundary, and marked ([`LogLine::cut`]).
pub const MAX_LOG_LINE: usize = 16 << 10;

/// Which types may cross threads (`docs/rules/engine/threads.md`): checked when the tests are
/// compiled.
#[cfg(test)]
mod threads {
    use super::*;

    fn send_and_sync<T: Send + Sync>() {}

    #[test]
    fn the_channel_s_types_cross_threads() {
        send_and_sync::<Request>();
        send_and_sync::<Reply>();
        send_and_sync::<Event>();
        send_and_sync::<Listener>();
        send_and_sync::<Incoming>();
        send_and_sync::<Client>();
    }
}
