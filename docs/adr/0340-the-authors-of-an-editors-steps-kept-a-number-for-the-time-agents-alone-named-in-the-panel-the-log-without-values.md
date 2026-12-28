# 0340. The authors of an editor's steps, kept: the time a number, agents alone named in the panel, the log without values

- Status: Accepted; superseded in part by
  [0343](0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)
  (how the log tells the tool that drives for the person)
- Date: 2026-12-24

## Context

[ADR-0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)
decided that a program keeps the author of a change: the person or an agent, by its name, its
client, its executable and its session; that each step of the editor holds its author and time in
its history and its journal, version 2; and that the engine logs what an agent changes in a world
and does on an interface.
[ADR-0293](0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md) keeps
undo and the journal the program's. Left open: how the time is written, what the history panel
shows of the person, how the tools read the authors, and what the log may say.

An agent reaches the editor's history by four ways: a request of the family `editing`; a value set
or a command applied, which the editor makes a step of; an act on the editor's own interface, whose
action the window reads a frame later; and an operation that the window runs later still, as a
paste, whose text the system gives after that.

## Decision

**A signature** (`slime_editor::Signature`) is an author and a time. Each step has the signature of
who made it, and of who last undid it or did it again. An author is known or it is not: nothing is
taken for the person's by default.

**The time is a number** in the journal, milliseconds since 1970-01-01, UTC: the owner's choice. The
journal is read by programs first, and needs no calendar. It is the machine's clock, which may be
set back; the order of the steps is the journal's, never the times'.

**The author ends its signature.** The journal's entry holds the time, then the agent, then
`author`. A crash that cuts the entry leaves no `author`, and the signature is read as unknown: a
number cut short never dates a step, nor names another session.

**Version 1 is read, never lost.** Its steps come back of unknown authors. The editor goes on with
it as version 2: the version's line is written again, the entries as they were, whole or not at all
beside the journal, which stays byte for byte when that fails, and the person is told that nothing
is lost. A step of version 1 that holds part of a signature, which that version never wrote, is
refused: the version 2 made from it would hold it as true. An editor of before refuses version 2 and leaves it
as it is.

**The panel names agents alone**, the owner's choice: `agent claude-code` at the right of its step,
muted, the name cleaned and cut to 24 characters; nothing on the person's steps; "unknown author"
where it is not known. The word before the name tells an agent's step whatever the agent calls
itself: a blank, or "unknown author". The step's name, which an agent chooses too, is shown on one
line, cut to 64 characters, and leaves the author its room. A screen reader hears one name for the row, the author
included.

**The tools read authors beside the labels.** `editing/history` keeps `done` and `undone`, and adds
`done_by`, `undone_by` and `agents`, where each agent is once, named by its place: a long history
does not repeat it at each step. `slime-mcp`'s `editor_history` numbers them so, which tells two
agents of one name apart, and escapes the steps' names, which agents choose. Fields added to a reply
raise no version
([ADR-0308](0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)).

**A request gives its agent**, `uwui_channel::Incoming::agent`, as `Listener::attached` names it.
The run's `Context` keeps the last 64 agents that acted on the interface, and gives the author of
an action from its origin (`Context::author`): the action holds a number alone, as uwui's core
does not know the channel.

**The log says what was done, never what was given.** One line for a request that changed
something, with the agent, its client and its session: the property set, the count of commands, the
operation, the element and the action. No value nor text, as every agent reads the log: a command
given to an interface is logged without its name, which may be any text until programs declare their
commands ([M6d.9b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9b--actions-declared-once)). What was refused is not logged;
commands applied before a refusal are. The tool that drives the program for the person, as an editor
its played game
([ADR-0333](0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md)),
is logged at `DEBUG`: its changes are the person's, and would fill the editor's console. It is told
by an agent and a client of one name that the mark does not name, so that an MCP client that calls
itself `slime-mcp`, let in by the program's token, is logged there too.

## Alternatives considered

- **A date as text in the journal**, `2026-12-24T10:15:00Z`: read at a glance, but a calendar to
  write, to read and to refuse when malformed, for a file that people rarely open.
- **Every author named in the panel**, "you" on the person's rows: the same word on nearly every
  row, which hides the few that matter.
- **An agent whole at each step of the reply**: simpler to read for a tool, and some 200 bytes
  more a step.
- **Version 1 read without being written again**: a journal of two versions, or none signed until
  the level is written.
- **The author guessed as the person's in version 1**: agents already edited through it.
- **`interface/act` carrying the whole agent to uwui's `Origin`**: uwui's core would hold names that
  only the carrier knows, in each action.

## Consequences

- An entry of an agent's step grows by some 200 bytes; one of the person's, by some 40.
- A session's number names an agent within one run of the editor: across runs, its name, its client
  and its executable do.
- An editor of before, 0.7 not being released, cannot open a level whose journal the new one keeps.
- The log says nothing of the keys that an agent puts down, which a game's rules read as the
  person's, nor of what it does to the run: a pause, a view's settings, a save.
- A person's text that an agent's act commits, as the focus moved away, is the person's step: uwui
  gives the commit the origin of who typed. An agent's `accept` in the field commits it as the
  agent's.
- The log keeps its last 1,000 lines for the tools: an agent that changes as many things pushes the
  rest out ([`debt.md`](../debt.md)).
- The panel draws a row for each step, and three elements for one that names its author.
