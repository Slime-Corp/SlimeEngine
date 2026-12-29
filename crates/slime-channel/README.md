# slime-channel

The development channel: the link between a running game and the tools that drive it, the
engine's MCP server, tests, and the editor, which drives the game that it plays
(`docs/adr/0110-how-the-editor-runs-a-games-code.md`, `docs/adr/0122-the-development-channel.md`).

## Status

The engine's families on the session of uwui's core for agents (`uwui-agent`,
`docs/adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md`), carried by
uwui's channel for agents (`uwui-agent-channel`) since M6d.9a3a2b: `play`,
`world`, `editing`, `interface` and `actions`, each at its version (`FAMILIES`). They hold the host's
controls (pause, resume, speed, steps, stop), the game's window minimized
(`docs/adr/0187-a-hidden-window-at-rest.md`), commands that set
a part of a component, the world's commands applied from their texts, which an editor sends the game
that it plays (`docs/adr/0165-editing-while-playing.md`), questions on the world, captures of the
game's image or of one of its views (`docs/adr/0126-views-apart-from-the-renderer.md`), the settings
of its views read and changed (`docs/adr/0127-the-settings-of-a-view.md`), its reports read
(`docs/adr/0128-asset-requests.md`), the entity at a pixel of a view picked
(`docs/adr/0130-picking.md`), the interface's family, scripted keys, the game's state, log and frame times, its run
saved to a file and loaded from one (`docs/adr/0125-saves-per-scene.md`), and an editor's requests
(`Request::Edit`): steps of commands as text, undo and redo, its history, its journal by pages,
waiting at its end for the entries written next, its selection
and its level written back (`docs/adr/0135-the-editors-program.md`), and where the game that it plays
listens, with a pass into it (`docs/adr/0165-editing-while-playing.md`). The family of the declared
actions is uwui's, `uwui_agent::actions`, re-exported as `actions`, carried as `Request::Actions` and
`Reply::Actions`: an editor's operations, or what a game's interface declares, listed and run by name
(`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`).
The interface's family is
uwui's own: its messages are `uwui_agent::interface`'s, re-exported as `interface`, carried as
`Request::Interface` and `Reply::Interface`, and `uwui` answers them with its feature `agents`
(`docs/adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md`):
the elements of an interface listed by role and name, with their targets and what their fields
hold, found at a pixel, acted on, a field, a slider, two panels, a list to choose from or a color
well given a value, an element dropped onto another
(`docs/adr/0168-rearranging-the-hierarchy.md`), captured
(`docs/adr/0143-what-agents-see-of-the-interface.md`, `docs/adr/0146-screen-readers.md`), and where
the code that wrote an element's own style is. Its one event, `play/time`,
tells how game time stands to a connection that subscribed to it. Only programs built with
`slime-app`'s `development` feature listen; a build for shipping holds no channel.

## Role

- The transport is uwui's: `uwui-agent-channel`, under MIT OR Apache-2.0, holds both ends, where a game
  listens, who may connect, the token, the session's requests in flight, their bounds, the events'
  subscriptions and the threads
  ([`crates/uwui-agent-channel/README.md`](https://github.com/Slime-Corp/uwui/blob/main/crates/uwui-agent-channel/README.md),
  [ADR-0321](../../docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).
  This crate holds the engine's families, `Engine`, which it serves through it: `Listener`,
  `Incoming`, `Client`, `Pending` and `Notice` are uwui's types for them, and the transport's
  items are re-exported.
- A game started with a token in its environment, `TOKEN_ENV_VAR`, listens at a Unix socket or a
  named pipe of the user's own, which it writes on its standard output (`ANNOUNCEMENT`). It
  accepts a connection only from a process of the user's, with the token and the same version of
  the core, and tells a connection that it refuses why.
- It carries the session of uwui's core for agents, `uwui-agent`: JSON-RPC 2.0 a message a line,
  a request named by its method, `family/name`, `play/pause`. The first message, the hello, names
  the agent and the program that carries it, as they name themselves, which the game logs, gives
  the token, and lists the families that the tool speaks: one of another version is refused alone,
  and the rest served. `Request` and `Reply` are the families' messages, written through `serde`;
  a reply carries bytes of its own after its line, an image's pixels; `Reply::Failed` crosses as an
  error of the core's, with its code both ways: `REFUSED` when the game refused, `STALE` for a
  cursor that no longer holds, and the core's and the families' others. Entities are named by
  persistent identities, values given and answered as text in the engine's notation, which the
  game reads with its types: a tool needs none of them.
- `Request::asks` and `Edit::asks` give the level that each request asks: those that read, *look*;
  those that change something, *act*; `play/save`, `play/load`, `play/minimize` and
  `play/limit_agent`, *everything*, which only the tool that started the game has
  ([ADR-0343](../../docs/adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)).
  `play/limit_agent` takes away from an agent, by its names, its right to act or its place
  (`AgentLimit`): an editor asks it of the game that it plays, which takes it from the tool that
  drives it for the person alone
  ([ADR-0360](../../docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
- A connection may have several requests in flight, which the game answers in any order: a read
  passes an edit that waits for a person's drag. A request that waits for a change, a page of the
  journal with `wait` or a wait on the interface's elements, holds its place until answered or
  cancelled; a game holds fewer such requests of a connection than its places (`MAX_WAITS`,
  counted by `Incoming::same_connection`), so that its other requests pass.
- The world's entities, the interface's elements and the log are read by pages
  ([ADR-0260](../../docs/adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md), `page`, re-exported from `uwui-agent`). `Incoming::page` gives the most that
  a page holds for a request, within the line that its tool reads, and bound to the process by a
  number that the listener draws once from the system's randomness; a request narrows it with
  `limit` and `bytes`. The entities resume after the last slot read, in a world of the same
  number (`World::number`); the log after its last line given, its lines cut once kept past
  `MAX_LOG_LINE`. The game, not this crate, makes the pages.
- A connection subscribes to the events that the families declare (`FAMILIES`, `Event`), which
  the welcome lists
  ([ADR-0254](../../docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md)):
  `play/time`, which a game publishes at the end of a frame.
- `editing/propose` gives an editor a step that changes nothing until the person keeps it, and
  `editing/proposal` tells what became of it, or waits for it; both ask the level *look*
  ([ADR-0377](../../docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)).
- The messages of `play`, `world` and `editing` are described in `families/`, and held to their
  versions by a test, as `uwui_agent::description` says
  ([ADR-0308](../../docs/adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)). The replies, which the three
  families share, go whole into each one's file: a reply's field removed raises all three.

## Entry points

```rust
use std::thread;
use slime_channel::{Client, Door, Grants, Listener, Named, Reply, Request, Token};

# // The channel listens in the user's own folder, on Linux, macOS and Windows alone.
# if cfg!(not(any(target_os = "linux", target_os = "macos", windows)))
#     || (cfg!(target_os = "linux") && std::env::var_os("XDG_RUNTIME_DIR").is_none())
# {
#     return;
# }
let token = Token::generate().expect("random bits");
// The token's tool alone, its door asking no one, no grant kept.
let listener = Listener::open(Some(token.clone()), Door::closed(), Grants::for_the_run(), "my game", || {})
    .expect("a socket");
let address = listener.address().clone();
// A game answers in its frames, after their steps and commands; here, a thread answers one request.
let game = thread::spawn(move || loop {
    if let Some(incoming) = listener.next() {
        assert_eq!(incoming.request(), &Request::Pause);
        incoming.answer(Reply::Done);
        break;
    }
    thread::yield_now();
});
let agent = Named::new("my agent", "1.0");
let server = Named::new("my MCP server", "0.1");
let client =
    Client::connect(&address, &token, &agent, &server).expect("the token is the game's");
assert_eq!(client.program(), "my game");
let (reply, _) = client.request(&Request::Pause).expect("an answer");
assert_eq!(reply, Reply::Done);
game.join().expect("the game answered");
```

- `Engine`: the engine's families, `FAMILIES`, for `uwui_agent_channel::Families`.
- `Listener::open(token, door, grants, program, wake)`: the game's end, which `slime-app`'s `run`
  opens when the environment gives a token or the person turned listening on, its door asking the
  person then (`Listener::asked`, `attached`, `decide`), and which calls `wake` as each request
  comes or is cancelled, so that a game that waits runs a frame; `Listener::round` gives a request of each connection that has
  one, `Listener::next` one alone, which the game answers with `Incoming::answer`, or with
  `Incoming::answer_with` when the reply carries an image's pixels, shared; `Incoming::cancelled`
  says whether its tool gave it up, and `Incoming::cancel` answers it so. `Listener::wants` says
  whether a connection subscribed to an event, and `Listener::publish` leaves it for each, which a
  game does at the end of a frame.
- `launch(&mut command, timeout)`: starts a game with a new token, and waits for it to say where it
  listens; `Client::connect(&address, &token, &agent, &client)` then opens a connection for an
  agent and the program that carries its requests, and `Client::request` sends a `Request` and
  waits for its `Reply`, from any thread; `Client::send` sends it without waiting, its `Pending`
  answer read with `Pending::wait` or given up with `Pending::cancel`. A tool that speaks a family
  at the core's level, as uwui's MCP library does, sends with `Client::send_call`, a method and its
  JSON, and reads the answer as the core read it with `Pending::wait_outcome`;
  `Pending::canceller` gives what cancels the request from another thread while one waits for it
  (`Canceller`). The requests of uwui's families go that way alone: `Client::send`
  refuses `Request::Interface` and `Request::Actions`, whose replies' JSON may read as one of the
  game's own. `Client::refused`
  gives the families that the game does not serve, as its welcome said, and `why` writes a failure
  and its causes on one line, as a tool tells them. `Client::connect_with` hands each event and the
  connection's end to a function of the tool's, on the client's own thread, and
  `Client::subscribe` subscribes. The game's standard input is a pipe that the tool holds, and the
  game ends once it closes, so that no game outlives the tool that started it. `launch_unless`
  gives the start up once the caller says so, as an editor's Play does when its user stops a game
  that is still starting (`docs/adr/0164-play.md`).
- `find()`: the programs of the user's that listen.

The rustdoc holds the contracts: each request and its reply, the limits, the errors.

## Dependencies

- `uwui-agent-channel`: the transport, which carries the engine's families.
- `uwui-agent`: the session's messages, and the interface's family.
- `serde`: the families' messages, which `uwui-agent` writes as JSON.
- `schemars`, for the tests alone: the JSON Schema of the messages, which the families' test
  describes.

## Must not

- Hold transport of its own: what carries the messages is `uwui-agent-channel`'s.
- Depend on the windowing system, the GPU or a game's types: the MCP server links it, and needs
  none of them.
- Write a token into a log, a message other than the hello, or a command line: the families'
  messages hold none but `editing/played`'s, which an editor gives its tool.
