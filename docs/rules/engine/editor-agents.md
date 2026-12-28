# Agents in the editor

Concerns: `crates/slime-editor/src/proposal.rs`, `crates/slime-editor/src/proposal_bar.rs`,
`crates/slime-editor/src/signature.rs`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

What a coding agent does in the editor beside a person: how its steps are told from theirs, how it proposes a change, and the
conversation to come. An agent *attaches* from outside to an open editor, with the person's consent, at the level *Look* or *Act*
([who lets an agent in](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md)). In `slime-editor` (`proposal.rs`, `proposal_bar.rs`).

## Whose step it is

Each step is [signed by its author](editor-journal.md#who-made-each-step): the person, an agent, or unknown.

- **The history panel names agents alone:** `agent claude-code` beside its step, "unknown author" where it is not known, nothing
  on the person's steps. The word before the name tells an agent's step, whatever the agent calls itself.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **A name that an agent chooses,** its own or its step's, is shown there on one line, cleaned and cut, so that it never hides who
  made the step.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **A pause, a speed or a view that an agent set stays** when the person lowers it to *Look* or detaches it: the person sees it, and
  undoes it as their own.
  ([ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))

## A step proposed

- **An agent proposes, at *Look* too; the person alone answers,** by the buttons of a bar at the foot of the viewports. No operation,
  shortcut or command of the palette keeps a proposal, and the core refuses an answer that is not the person's.
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **A proposal changes nothing,** neither the level, the history, the journal nor the game that plays: the editor tries it on a copy
  of the world, which the viewports draw when the person asks. Kept, whole, it is a step as any other, signed by the agent.
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **The bar says what the editor counts,** *deletes 3 entities, changes 2*, before the agent's words, which stand between quotes that
  they cannot end. While the person looks, it also says the first changes, deletions first, and how many of the entities no viewport
  shows.
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **The person compares two sides, *Now* and *Proposed*.** On both, what the proposal touches is boxed in the pink of what agents do,
  and what is selected stays outlined, since the editing keys act on it.
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **The person keeps only what they saw.** *Keep* comes once the viewports drew what the proposal does, its meshes loaded. If
  anything that it changes, replaces or deletes, what lies below a deletion included, then differs from what they saw, *Keep* waits
  half a second again, or goes until they look again; what it does not touch never holds *Keep* back.
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **A proposal follows the level.** The person edits, saves, undoes and plays as if there were none. While they look, each change
  of the level tries it again, and the bar says what is no longer as it was when proposed. While the level refuses it, the bar says
  why and offers *Refuse* alone, and the agent is told.
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **One proposal waits for each session.** A newer one takes its place, but is refused while the person looks at the one before.
  It goes with its session and with its level; an agent lowered to *Look* keeps its own. An editor without a window refuses any:
  nobody would answer.
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **Proposals never hold up the edits,** which go first, and all that an agent gives is bounded. Whatever agents send, checking takes
  a tenth of the editor's time at most, and trying again the one looked at, another tenth.
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **Proposals are the editor's** until a second program needs them, and then move to uwui's core. uwui gives
  [the zone that no agent presses](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-acts.md).
  ([ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))

## Not built yet

All at [M7.17](../../plan/m7.17.md), after 0.7, but the last rule.

- **A file of the open level that another program writes** is told as soon as it happens, and asked about: *Take the file's*, or
  *Keep mine*. What is not taken is set aside beside the file, and the message says where. Until then, the editor refuses to write
  over the file, and offers nothing else.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))
- **A conversation with an agent, in a tile of the editor.** The person writes, attaches what is selected or an image of the view, and
  stops the answer. The tile shows the agent's steps, its commands and its proposals, kept, kept in part or refused there or in the
  view. It gives the agent nothing that one attached from outside lacks.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))
- **Undo stays the history's:** it takes back the last step, whoever made it, and says whose it was. *Back to before it*, beside a
  step of the conversation, takes back those made since too, but first says how many, and how many are the person's.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))
- **Five agents are used as they are:** Claude Code, Codex, Antigravity, OpenCode and Grok Build. The editor starts the installed
  program, unmodified, and speaks to it by the fullest way that its maker documents, through a driver for each; no maker's library
  enters the editor. Any other agent goes through one client of ACP, the open Agent Client Protocol, built first. The tile comes
  with the five. Each agent is given the engine's MCP server.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))
- **The tile sees one kind of agent:** each driver gives it the same things, and what an agent lacks is not shown.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))
- **The drivers are a crate of their own,** which an editor can be built without. They read leniently what they do not know, and CI
  tests them on recorded conversations. What an agent answers is bounded, drawn, and never run.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))
- **Nothing starts, and nothing is sent, until the person chooses an agent;** the tile says which of the five are installed without
  starting any. An agent signs in by itself: the editor asks for no key and no password, and keeps none. The terms of the five are
  read again before an editor with the tile is distributed.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))
- **Two rights.** In the editor and its game, the agent has *Look* or *Act*, *Look* at first. On the machine, its own rules hold:
  the editor shows what it asks, *Refuse* first, and grants nothing in the person's place. The tile says that neither undo nor
  *Look* reaches there; an agent at *Look* starts in its own mode that only reads, where it has one.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))
- **The engine's own agent,** at Stage 11, is one more choice in the same list, with the person's key for a service or a local model;
  the hosted assistant that is paid for is another. No provider is imposed, and none offers a provider's sign-in where that
  provider keeps it to its own programs.
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md))

## See also

- [Play](editor-play.md): an agent in the game that the editor plays
- [The editor's core](editor-core.md): steps, undo, and what an agent must have read before it undoes
- [The channel to a running game or editor](engine-channel.md): what the log says of agents
