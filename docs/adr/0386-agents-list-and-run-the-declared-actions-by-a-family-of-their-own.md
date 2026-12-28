# 0386. Agents list and run the declared actions by a family of their own

- Status: Accepted; supersedes in part
  [0156](0156-the-editors-window-and-its-operations.md) (how agents list and run the editor's
  operations),
  [0343](0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)
  (a command by its name) and
  [0382](0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)
  (an agent's command until M6d.9b2, and which of the editor's operations are the person's);
  superseded in part by [0403](0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md) (what the interface refuses an agent while a person types)
- Date: 2026-12-26

## Context

[ADR-0382](0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)
has a program declare its actions once, and left to M6d.9b2 how agents list and run them, and which
builds let them. Until then two ways existed beside each other:

- The editing family's `Operations` and `Run`, for the editor alone, their arguments as text.
- The interface family's `command`, for any interface, without arguments, kept for the tool that
  started the program because nothing said what a name does.

Three facts weigh on the choice:

- An editor run without a window has no interface, yet its operations run there.
- An operation such as *Undo* or *Delete* acts on what the program holds now. The person, or another
  agent, may have changed it since the agent looked.
- An agent sent an action and learnt `done`, whatever came of it.

## Decision

**A family of uwui's, `actions`, at version 1** (`uwui_agent::actions`), served by every host that
serves agents. It replaces both ways, which are removed.

| Request | Level | What it gives |
|---|---|---|
| `actions/list` | *Look* | A page of the declarations that a text finds: name, label, description, family, a JSON Schema of the arguments, whether it asks the person, whether undo takes it back, why it cannot run now; and the names of the undo and the redo |
| `actions/run` | *Act* | How far the action is: `done`, `started` for what goes on after the answer, `given` for a program that takes its actions from the interface's queue and does not say what came of them; the program's own words; the steps moved by an undo, a redo or a jump in the history, with their authors |

**An action declared for agents asks the level *Act*.** The declaration says what a name does, which
was what kept commands for the starting tool. The rest of *Everything* stays as ADR-0343 has it: a
run saved or loaded at any path, and the window minimized.

**One rule says what may run**: `Actions::allowed`, asked by the list, by the run and by the program's
own handler. An agent is refused, always with why:

- a name that nothing declares, or an argument missing, unknown or of another kind;
- the person's action, whatever the level (`Fault::REFUSED`, so that no agent asks the person to
  raise its level for it);
- an action of the window's in a run without one;
- one that cannot run now;
- any while the person is asked whether an agent may enter, and one that the window asks of them now.

**An agent takes nothing from a field that the person is typing in**, until what they typed there is
committed:

- The interface refuses, on that window, every act but a scroll, and every action declared to work
  on what the window shows (`Declaration::in_the_window`).
- What an agent has the program open neither takes the focus nor replaces a palette that the person
  opened.
- The editor refuses what changes the level, what is selected or the level open while the person
  types in a field that shows them: such a change builds the field again, or takes it away.

While the person is asked whether an agent may enter, the editing and the world's families change
nothing either, but for the editor that drives the game that it plays, for the person.

**A program with an editor's core answers by itself** (`Editing::actions`, `Editing::run`), with or
without a window, and says what came of the action. Any other is answered by its interface, whose
action joins the queue as a person's does, with the agent as its author.

**An agent acts on what it saw** (`slime_editor`, `seen.rs`), the owner's choice. The editor keeps, for each agent, the
history and the selection that it read or made last:

- `edit.undo`, `edit.redo` and `edit.go_to_step` are refused when the history changed since; what works
  on the selection is refused when the selection did, or when another level was opened. The agent reads
  the history again, then asks again. One that works alone meets it after an undo or a redo, which
  selects what was selected at that step.
- What it changes through the window's panels, a value or a row dropped, follows the same rule: they
  show what is selected, whichever entity that is.
- A step that an earlier run made is no agent's own: the sessions' numbers start again at each run.
- An agent's *Copy* and *Paste* use a clipboard of its own, never the person's.

**The person's settings stay the person's**, the owner's choice: beside *Listen for agents*, the
editor's *Reset layout*, *Keys of most editors* and *Keys of Blender*. They replace at once what the
person set, for every run to come, and no undo gives it back. A panel that an agent moves or closes
stays so at the next run too, but one at a time, and the person puts it back as easily: agents keep
those two. Any program that declares an action of the person's does the same, by saying nothing.

**Which builds answer is each application's choice**, the owner's decision. The declaration is in every build. Answering
agents is behind uwui's feature `agents`, which an application turns on for its shipped build or not;
in one that has it, nothing listens until the person turns listening on.

**The versions raised**, since requests go: `interface` 6, `editing` 4; and `play` 2 and `world` 3,
whose replies in the engine's one list of them lose the operations.

**The tools**: `list_actions` and `run_action`, in uwui's MCP library, in place of `list_operations`
and `run_operation`. Each says in its description what it returns, and carries MCP's hints:
`list_actions` only reads; `run_action` may change and destroy. A hint protects nothing: the program
alone refuses. `slime-mcp` adds `played`, so that an agent that drives the played game still reaches
the editor's actions, *Stop* among them.

## Alternatives considered

- **The interface's `command` given arguments:** no family more, but nothing for a run without an
  interface, and no list.
- **The editing family's kept for the editor beside:** two ways to run one action, which two rules
  would guard.
- **A tool for each action:** agents see arguments' schemas at once, but the editor's operations alone
  are more than the whole of `slime-mcp`'s tools, sent at each session's start, and the set differs with
  the program.
- **An undo done whatever changed, and its step told:** the agent learns too late that it took back
  the person's work.
- **An undo of the agent's own steps alone:** a step in the middle of the history does not come off
  without those above it.
- **Every shipped build answers, or none:** the first links the channel into programs that never want
  it; the second keeps their users' agents out for good.
- **A reply once the interface's queue ran:** `given` would become `done`, but every program would have to
  tell uwui how each action ended.

## Consequences

- Tools of the versions before are refused by family: the MCP server and the programs are built
  together.
- An agent that the person lets act runs the declared actions of an application, where it had to find
  their buttons.
- An operation of the editor's window is answered `given`: whether it failed shows in the window
  alone ([`debt.md`](../debt.md)).
- A program that grows a command dangerous to lend leaves it the person's, by saying nothing.
- Reversing it means giving the interface's family its command back, and the version with it.

## Validation and reconsideration

The design was attacked before it was finished: the undo of another's work, the clipboard and the
outcomes come from there. The session tests run each of the editor's operations through the MCP
server without a window, and undo each one that makes a step. The start of the MCP server is in
[`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#m6d9b2-the-declared-actions-as-tools).

A shipped application whose users ask for some actions and not others, or an agent that a refusal
keeps from its work with the person beside it, would call for this to be reopened.
