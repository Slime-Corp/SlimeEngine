# 0375. Agents spoken to in the editor: five used as they are, any other by ACP; the engine's own later, in the same list

- Status: Accepted; supersedes in part [0209](0209-platforms-the-editor-and-agents.md) (agents in the
  editor: the panel that shows them, and the assistant)
- Date: 2026-12-25

## Context

[ADR-0209](0209-platforms-the-editor-and-agents.md) planned two things for Stage 11: a panel that shows
what agents do, and an optional assistant that talks with the person. Since then, agents attach to an
open editor with the person's consent, at the level *Look* or *Act*
([ADR-0360](0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)),
their steps keep their author
([ADR-0340](0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md)),
and [M6d.9a3b3](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3b3--previews-in-the-editor) will show what they propose before it is
applied. But the person still speaks to them elsewhere, in a terminal or another application.

The owner wants a real conversation in the editor, sooner than Stage 11, and people to keep the agent and
the account that they have.

The facts, from the makers' own pages, as
[Pluto](https://github.com/Slime-Corp/Pluto/blob/main/docs/vendors.md), the owner's client of agents, read
them on 2026-12-14, and from ACP's on 2026-12-25:

| Agent | How its maker lets another program drive it |
|---|---|
| Claude Code | the installed program without its terminal, messages in JSON in and out (`claude -p`, `stream-json`); no ACP |
| Codex | its `app-server`, JSON-RPC, which its maker still calls experimental; no ACP |
| Antigravity | `agy acp`: ACP is its maker's own door |
| OpenCode | its own server on the machine, or `opencode acp` |
| Grok Build | `grok agent stdio`: ACP too |

- ACP, the Agent Client Protocol, is an open protocol between a program and an agent that it starts, over
  the agent's standard input and output. Claude Code and Codex reach it only through adapters that others
  write, which break often and leave out a part of what these agents do.
- An agent started so keeps its own account, its model and its settings. A provider may let a person's
  subscription serve in its own agent, and forbid another program to offer its sign-in.
- An agent *may* ask the person before a command (ACP's `session/request_permission`, and each agent's own
  equal); nothing obliges it to.

## Decision

The owner's decisions of 2026-12-25.

**The agent's tile is a conversation.** The person writes, attaches what is selected or an image of the
view, reads the answer as it comes, and stops it. What the agent does shows in it: each step on the level;
each proposal, compared over the view, kept, kept in part or refused in either place; each command that it
runs, and what it asks. It replaces ADR-0209's panel of what agents do, for the agent spoken to. The mark in
the bar names this agent as it names any other, its tile open or closed
([ADR-0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).

**Undo stays the history's.** A step of the agent is one of the level's: Ctrl Z takes back the last one, whoever
made it, and says whose it was. *Back to before it*, beside a step in the conversation, goes where a press on
the history's row goes ([ADR-0163](0163-placing-prefabs-and-the-history-panel.md)): it takes back the steps
made since too, and says first how many, and how many of them are the person's.

**Five agents are used as they are: Claude Code, Codex, Antigravity, OpenCode and Grok Build.** The editor
starts the program installed on the machine, unmodified, and speaks to it by the way that its maker
documents, the fullest one where there are two. Each has a *driver* of its own in the editor, so that what
is its own is not lost: a message sent while it works, a stop, a conversation taken up again, its models,
its modes, the limits of its plan. For Antigravity and Grok Build that way is ACP, and their drivers add to
it what ACP does not say.

**Any other agent goes through ACP**, by one client: the person names the program, and the editor asks it
what it can do.

**The tile sees one kind of agent.** Each driver gives it the same things: what is said, what is done, what
is asked and what is proposed; what an agent lacks is not shown. Each is given the engine's MCP server by
its own means. The agent signs in by itself, with the account that it has: the editor asks for no key and no
password, and keeps none.

**No maker's library in the editor.** Claude's is in TypeScript and Python, and would bring its runtime. The
drivers speak each program's messages themselves; for ACP, its Rust library, `agent-client-protocol`, is put
to the owner at the milestone, as every dependency.

**In this order:** the client of ACP, which gives Antigravity, Grok Build and every other agent; then Claude
Code, Codex and OpenCode. The tile is delivered with the five.

**Later, the engine's own agent, one more choice in the same list.** At Stage 11, for who has no agent: the
person's own key for a service, or a local model, no provider imposed. The hosted assistant that is paid for
([ADR-0214](0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)) is one more choice too. None
offers a provider's sign-in where that provider keeps it to its own programs.

**Two rights, and where each ends.**

- *In the editor and the game that it plays*, the agent has the level *Look* or *Act*, as one attached from
  outside, *Look* at first; the program checks each request (ADR-0360).
- *On the machine*, its files and its commands follow the agent's own rules. The editor shows what it asks,
  *Refuse* first, and grants nothing in the person's place. Undo does not reach there, and the tile says so
  where it asks. *Look* does not bind it there, and the tile says that too, where *Look* is chosen: a driver
  starts an agent at *Look* in the agent's own mode that only reads, where it has one.

**A file of the open level that another program writes is a choice, never a dead end.** An agent may write it
with its own tools; so may a change of branch. Today the editor refuses to write over it, and offers nothing
else. It is to tell as soon as it happens, and to ask: *Take the file's*, or *Keep mine*. What is not taken, the
person's steps or the file's text, is set aside beside the file, and the message says where.

**Nothing starts, and nothing is sent, until the person chooses an agent.** The tile says which of the five are
on the machine, which it knows without starting any; whether one is signed in shows once it is chosen.

**When: just after 0.7, beside Stage 7.** It needs the editor on uwui's Stage 1, M6d.9a3b3's proposals and
[M6d.9b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9b--actions-declared-once)'s actions. It does not hold 0.7 back. The
drivers are a crate of their own, which an editor can be built without. Its first version draws what uwui's
Stage 1 gives: paragraphs, lists and code, each a text of one style, with *Copy* on each answer and each code.
Words styled within a paragraph come with uwui's Stage 2, a selection across answers with its Stage 4.

## Alternatives considered

- **Pluto, the owner's client of agents, forked into the editor:** everything at once, but a
  large server in TypeScript, which follows another project, and a client on another interface library, to
  carry for good beside an interface that the engine draws itself.
- **The engine's own agent first:** the same for everybody, but keys to buy where people have a
  subscription, a loop of tools to write and to keep at the level of agents that have whole teams, and
  nothing that ACP does not give sooner.
- **ACP for every agent:** one client to write in place of four, but Claude Code and Codex would stand behind
  adapters by others, without what is their own.
- **A driver for every agent, and no ACP:** nothing generic to write, but an agent that nobody foresaw has no
  way in.
- **A terminal in the editor**, where the agent runs: little to write, but neither proposals shown on the
  level, nor undo beside what was done, nor the editor's look.
- **All of it at Stage 11**, as ADR-0209 had it: the engine and its games are made with agents
  today, and the conversation would wait for the last stage.

## Consequences

- Stage 11 keeps the engine's own agent, and several people and agents in one level at once.
- [ADR-0099](0099-ai-agents-drive-the-engine.md)'s rule stands: what the agent of the tile can do, any agent
  attached from outside can. The tile gives it nothing of its own.
- The threat model ([ADR-0096](0096-the-files-the-engine-reads.md)) gains a program that the editor starts,
  and what it answers: text from a program that is not trusted, bounded, drawn and never run.
- Each driver follows a program that changes several times a month. It reads leniently what it does not
  know, says which versions it was tried with, and is tested in CI on conversations recorded once, with no
  account. Pluto's crates `pluto-engine-claude` and `pluto-engine-acp`, in Rust and under MIT OR Apache-2.0,
  already read two of these languages: they are where the work starts.
- Before the editor is distributed with the tile, the terms of the five are read again: Claude Code run
  within a product asks for its maker's commercial terms, and Grok Build's own could not be read.
- The open level's file changed by another program, detected and asked about, comes before the tile or with
  it; it serves the person without any agent.
- The conversation, its long texts, its code and its differences, is a component that Pluto's client on uwui
  needs too: [`uwui-needs.md`](../uwui-needs.md).

## Validation and reconsideration

- Drawn in the [mock-ups](../mockups/editor/README.md): an agent chosen, spoken to, that proposes, asks,
  fails, or is absent. No agent was connected.
- Assumed: that the makers keep these doors open. A driver whose door closes goes to ACP if the agent speaks
  it, and is dropped otherwise.
- Reconsidered for an agent, Claude Code or Codex first, once its maker gives as much through ACP: its driver
  then goes.
