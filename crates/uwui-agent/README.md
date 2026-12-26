# uwui-agent

uwui's core for agents: the session through which an agent, or any tool, reads and drives a
program on uwui, and the engine's development channel speaks
([ADR-0218](../../docs/adr/0218-one-core-for-agents-in-uwui.md),
[ADR-0246](../../docs/adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)).

Its name is provisional: the names of uwui's crates are settled at M6d.10a
([ADR-0226](../../docs/adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)).

## Status

M6d.9a1b2: the session and its messages, both ends, several requests in flight, answered in any
order, bounded and cancellable
([ADR-0250](../../docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)),
and events by subscription
([ADR-0254](../../docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md));
M6d.9a1b3a: the interface's family
([ADR-0259](../../docs/adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md));
M6d.9a1b3b1: long lists read by pages ([ADR-0260](../../docs/adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)).
M6d.9a2c1: each family described, and held to its version
([ADR-0308](../../docs/adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)).
M6d.9a2c4a: the interface's wait, `interface` 4
([ADR-0314](../../docs/adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md)).
M6d.9a3a2c1: the person's consent, asked or granted, and the author of what a session does
([ADR-0321](../../docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).
M6d.9a3b1: the level of a session, and the one that each request asks
([ADR-0343](../../docs/adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)).
M6d.9a3b2: the level that the person chooses, which the welcome says, and a detach that holds for
the run
([ADR-0360](../../docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
M6d.9b2: the family of the declared actions, `actions` 1
([ADR-0386](../../docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)).
Previews before applying are a program's own, in a zone of `uwui` that no agent presses
([ADR-0377](../../docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)).

## Role

- A session without input or output. It opens no socket, starts no thread and reads no clock: its
  *carrier*, the code that owns the connection, gives it the bytes that came and sends the bytes
  that it gives back. Whoever dialled, the program answers. The engine's carrier is
  `slime-channel`'s, on the machine's own address with a token; the web's, Android's and
  `uwui dev`'s come later, the session unchanged.
- Messages are JSON-RPC 2.0, one a line. A request has its number, at most `MAX_EXACT_INTEGER`,
  its method, `family/name`, and its parameters; an answer has the number, and a result or a `Fault`, with a
  code; an event is a notification. A message that carries bytes, an image's pixels, counts them
  in its envelope, `"bytes": 8294400`, and they follow its line at once, written by the
  connection's one writer.
- `Reader` reads messages from bytes as they come, in pieces of any size, within `Limits`: a line
  or bytes past them, or a line that is not JSON-RPC 2.0, are refused, and the connection closed.
- The first message, `hello`, names the agent and the program that carries it, as they say they
  are, gives the carrier's secret, says how large an answer the tool reads (`Limits`), and lists
  the *families* that the tool speaks, each at its version: a family is a named group of requests and events, `play` for `play/pause`. The
  `ProgramSession` judges it by its `Door`, then welcomes it with the families that the program
  serves at the same versions, and refuses the others one by one, each with the version that it serves, if any (`Refusal`), so that
  a tool tells which side is older
  ([ADR-0275](../../docs/adr/0275-a-familys-refusal-gives-the-version-that-the-program-serves.md)), or refuses the hello whole for another version of the core
  (`CORE_VERSION`). A request of a family not served is answered `NOT_SERVED`.
- **Consent.** The *door* (`Door`) judges each hello the same whoever dialled
  ([ADR-0321](../../docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).
  A hello whose secret is the carrier's token is welcomed, and one that gives a *grant* that the
  person gave, by a door that asks; the carrier compares the secret, in a time that does not depend
  on where it differs, and says what it proves (`Proof`): the person's own tool, a token or a pass,
  or a grant, at a level. One of an agent and client that the person refused in this run is refused.
  One that they detached is let in by no secret, but by a grant given since. Any other is refused by
  a door that asks no one, `Door::closed`, for a program that a tool started or that has no window;
  a door that asks, `Door::asking`, gives `FromTool::Ask` instead. The hello then waits, and the
  session answers any request meanwhile `INVALID`, until the carrier gives the person's answer:
  `ProgramSession::allow`, at the level that the person chose, this time, or always with the grant
  of 128 bits that the carrier drew,
  which the welcome gives the tool (`Welcome::grant`); or `ProgramSession::refuse_asked`, which
  the door keeps for the run. `Author` names who did something to a program: the person, or an
  `Agent`, as it names itself, with its client, the executable that the system named and its
  session's number. `Decision` is what the person decided at the prompt or the mark, about the agent
  of a session, and `Attached` an agent that the mark names: data that the interface which shows
  them and the carrier share, neither knowing the other
  ([ADR-0336](../../docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)).
- **Levels.** A session has a `Level`, *look*, *act* or *everything*, each holding those before it,
  and each request of a family asks one, which its host's type says, as `interface::Request::asks`
  does for uwui's own. The carrier refuses a request past its session's level, `NOT_ALLOWED`; the
  session itself, which reads no request's meaning, does not. The person's `Decision` gives a level
  with each yes, lets an agent look alone or act again, and the door keeps for the run the agents
  and clients that only look or that were detached (`Door::lets_in`). The welcome tells the tool the
  level at which it starts (`Welcome::level`)
  ([ADR-0343](../../docs/adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md),
  [ADR-0360](../../docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
- `ToolSession` numbers the requests, refuses to send one of a family not served, and matches each
  answer to the request that waits for it.
- A request is *in flight* from when the tool sends it until its answer comes: several may be, the
  welcome stating how many and how many bytes of their lines (`InFlight`, whose rustdoc gives the
  default). The program begins them in their order and answers each when it is done, in any order,
  by its number. `ToolSession::request` refuses one past the bounds, `AgentError::Full`, so that
  its carrier waits for an answer; the program answers one that passes them anyway `BUSY`, and
  one whose number is in flight already `INVALID`. A request's place frees once its carrier takes
  its answer to write it, and says so, `ProgramSession::written`.
- The tool cancels a request in flight with the core's event `cancel`. The program still answers
  it once: with its result if it had changed something, `CANCELLED` if it had not, and then never
  does it. An answer larger than the tool reads becomes the fault `TOO_LARGE`, without its bytes.
- A family declares its *events*, each `family/name`, `play/time`, which the program gives its
  session, and the welcome lists for the families served. The core's requests `subscribe` and
  `unsubscribe` name some of them, and are refused whole for one not declared, `BAD_PARAMS`, or of
  a family not served, `NOT_SERVED`. An event tells a state: its current value comes after the
  answer to `subscribe`, then each change, a newer value replacing one that the carrier has not
  yet handed to the connection; none comes after the answer to `unsubscribe`. The session checks
  the names, and its carrier keeps the subscriptions and starts them as it takes their answers
  ([`slime-channel`](../slime-channel/README.md)). An event larger than the tool reads is not
  written.
- `page` reads a long list by pages. A request of a list gives `cursor`, none for its start,
  and may ask `limit` items and `bytes` of JSON; its answer gives `next` while more may follow,
  an opaque text that the tool gives back for the rest. `Page::new` is the most that a page holds
  on a connection, within the tool's line, which the welcome gives the carrier
  (`FromTool::Welcomed::reads`); `Page::within` narrows it to what a request asks. `Pager` counts
  a page's visits, items and bytes, and stops it once full or, past a floor of visits, once the
  time that its host gives it has passed, which `time_passed` also reads between the pieces of a
  text: a page may be short, or empty, and still give `next`.
  `Listing` writes and reads a cursor, bound to the process by a number that the carrier draws,
  to the *maker* that made it, a world, an interface or a journal, by a number of its own, and to
  its list and its filter: one of another process or maker faults `STALE`, one that does not read
  or of another list or filter `BAD_PARAMS`. `cut` cuts a text to a number of bytes of JSON, so
  that no item is larger than a page; `json_char_size` gives the bytes of JSON of one character,
  which `cut` counts, and which a page of a text counts too.
- `interface` holds the messages of the interface's family, uwui's own, version 6: an interface's
  elements listed by pages, each with its target, the element at a pixel of a target, an action done as a
  person's input would, an element's part of its target's image, where the code that wrote an
  element's own style is, and a wait for elements to match a role, a name and states, or for none
  to, which gives `after`, the elements seen, so that the next wait sees each change once
  ([ADR-0314](../../docs/adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md)).
  A secret field, `PasswordInput`, gives no value, and no action sets it
  ([ADR-0319](../../docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)). They are plain types, so that a tool speaks the family without building
  uwui. `uwui` answers them with its feature `agents`; a host carries them, as `slime-channel`
  does. The module stands apart from the core, so that it can become a crate of its own without a
  change of the wire.
- `actions` holds those of the family of the actions that a program declares: a page of them, each with
  a JSON Schema of its arguments, whether it is the person's alone and why it cannot run now; and one
  run by its name, whose reply says how far it is and which steps it moved
  ([ADR-0386](../../docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)).
- Each family's messages, and the core's own, are described in `families/`, one line for each
  value and field, and held to their versions by a test: `description`'s rustdoc gives the rule,
  and [`CONTRIBUTING.md`](../../CONTRIBUTING.md#making-a-change) what a change of them does. The
  module serves the families' tests, here and in a carrier's; it reads and writes files only as
  one calls it.

## Entry points

```rust
use serde_json::Value;
use uwui_agent::{
    CORE_VERSION, Door, Family, FromProgram, FromTool, Hello, InFlight, Level, Limits, Named,
    ProgramSession, Proof, Reader, ToolSession,
};

// Each end reads what the other wrote through a reader of its own.
fn read(bytes: &[u8]) -> uwui_agent::Frame {
    let mut reader = Reader::new(Limits { line: 1 << 20, bytes: 0 });
    reader.push(bytes);
    reader.message().expect("a message").expect("whole")
}

let mut program = ProgramSession::new(
    "my game",
    vec![Family::new("play", 1)],
    vec!["play/time".to_owned()],
    InFlight::DEFAULT,
);
let mut tool = ToolSession::new();
let hello = tool
    .hello(&Hello {
        core: CORE_VERSION,
        agent: Named::new("my agent", "1.0"),
        client: Named::new("my server", "0.1"),
        secret: "the token".to_owned(),
        families: vec![Family::new("play", 1)],
        limits: Limits { line: 1 << 20, bytes: 1 << 30 },
    })
    .expect("written");
let FromTool::Welcomed { reply, .. } = program
    // A real carrier compares a token in a time that does not depend on where it differs.
    .receive(read(&hello), &Door::closed(), |hello| {
        if hello.secret == "the token" { Proof::Token(Level::Act) } else { Proof::Neither }
    })
    .expect("read")
else {
    panic!("welcomed");
};
assert!(matches!(tool.receive(read(&reply)), Ok(FromProgram::Welcomed(welcome)) if welcome.starts_at() == Some(Level::Act)));
let (id, request) = tool.request("play/pause", Value::Null).expect("served");
let FromTool::Request { name, .. } = program.receive(read(&request), &Door::closed(), |_| Proof::Neither).expect("read")
else {
    panic!("a request");
};
assert_eq!(name, "pause");
let (answer, _) = program.answer(id, Ok(Value::Null), 0).expect("written");
assert!(matches!(tool.receive(read(&answer)), Ok(FromProgram::Response { .. })));
```

The rustdoc holds each item's contract: the codes of a `Fault`, the limits, the errors.

## Dependencies

- `serde` and `serde_json`: the messages, JSON-RPC 2.0, the format that MCP, the web and Android
  carry as they are (ADR-0246).
- `thiserror`: derives `AgentError`'s and `DescriptionError`'s `Display` and `Error`
  implementations (ADR-0282).
- `schemars`, for the tests alone: the JSON Schema of the messages, which `description` reads
  (ADR-0308).

## Must not

- Depend on another crate of uwui's or of the engine: a tool speaks the protocol without building
  uwui's text and layout.
- Open a socket, start a thread or wait: its carrier does.
- Read past its limits, or panic on what a connection sends.
- Write a hello's secret anywhere but in the hello, or a welcome's grant anywhere but in the
  welcome: their `Debug` forms hide them.
