# 0382. The declared action: a name, typed parameters, the person's by default, checked against three systems

- Status: Accepted; supersedes in part
  [0293](0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md) (each operation
  runnable without a window); superseded in part by
  [0386](0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)
  (an agent's command until M6d.9b2, and which of the editor's operations are the person's);
  superseded in part by [0403](0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md) (the person's Enter in a palette that an agent opened or searched)
- Date: 2026-12-25

## Context

[ADR-0293](0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md) has an
application declare its actions once, in uwui's core, for its shortcuts, its palette, its menus and
agents, and leaves the declaration's shape to
[M6d.9b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9b--actions-declared-once). It asks that Android's AppFunctions, Apple's
App Intents and Windows' registry of agents be read first, so that an adapter to one of them never
changes the declaration: once programs declare their actions, each change is theirs too.

Two facts of the code weigh on it:

- An agent that may act drives the interface as the person does
  ([ADR-0343](0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)).
  An action kept from agents by its name alone would stay open through its button.
- What a program does is told by who pressed last. An agent that moves the focus to a button, then
  waits, has the *person's* next Enter press it.

## The three systems, and MCP

Read on 2026-12-25, in their current documentation (AppFunctions 1.1.0-alpha02, App Intents of
December 2026, Windows' App Actions and its registry of MCP servers, MCP 2026-07-28).

| | AppFunctions | App Intents | Windows | MCP | uwui |
|---|---|---|---|---|---|
| Name | an identifier in the package | a persistent identifier | an id in the package | 1 to 128 of `A-Za-z0-9_-.` | 1 to 64 of `a-z0-9._-`, from a letter |
| Text | a description, no title | a title, an optional description | a description, no title | both optional | a label; a description, asked where agents run it |
| Parameters | typed, named, described | typed, named | kinds, named | JSON Schema | typed, named, described, all given |
| Choices | text or whole numbers | a type, with words for each case | none | schema | a value and its words |
| Right asked | an access level | an authentication policy | the programs that may see it | none; the host asks | the person, or an agent that may act |
| Undo | none | the program's own manager | none | none | whether it can be undone; which action undoes |
| Family | a schema's category | a domain, a category | none | none | a name |
| Can it run now | switched as it runs | not documented | switched as it runs | the list changes | said as it runs, with why |
| Without a window | a service may run it | modes, background among them | whether it may show an interface | none | whether it needs one |
| Read from | the package | the package | the package | the program, as it runs | one function without input |

What follows from it:

- **Three of them read the set without running the program.** It cannot depend on a file, a setting
  or a level.
- **None gives a parameter's default to rely on**: AppFunctions ignores a declared one. A call gives
  every parameter; optional ones can come later without a break.
- **What each has alone stays the adapter's**: an icon, Windows' templates, Apple's phrases,
  hints that the systems themselves call advisory.

## Decision

**`uwui::declaration`, in every build.** A `Declaration` holds a name, a label that a person reads, a
description that an agent chooses by, a family, its parameters, what it asks, whether it can be
undone, and whether it is the program's undo or redo. A parameter is a text, a path, a whole number,
a finite number, or one of several choices, each with its value and its words. `Actions` gathers them
and refuses a set that contradicts itself, at the program's first start.

**The set is one function's answer, the same at each run of a version.** A name is never given again
to another action. A component that a program holds adds its own (`Actions::with`).

**`Actions::call` alone makes a `Call`.** A name that nothing declares, a missing argument or one of
another kind never becomes an action to run, whoever asks. The program reads `ActionKind::Run`, with
who asked, and matches it: it has no other check to write.

**The person's by default.** An action asks the person (`Asks::Person`) until its declaration says
`for_agents`; a program that forgets keeps agents out. No agent runs an action of the person's: not by
its name, nor through what shows it.

- **What runs it is guarded** as an element that asks the person is
  ([ADR-0377](0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)):
  no agent presses it or gives it the focus, and the person's press waits half a second once it
  shows. A program built without agents guards nothing.
- **The palette that an agent opened, or whose field it wrote in,** gives the person's Enter no such
  action: the person opens it again, or presses the row.
- **What a program does to its interface for an agent, it does as that agent** (`Ui::as_origin`), so
  that a palette, a menu or a dialog opened for one takes no focus from what asks the person.
- **The focus remembers who gave it.** What an agent focused may come to run the person's action
  later: a row of a list that shows other lines, a button built again. The person's key then presses
  nothing there, and no chord that such a focus alone gives runs an action of the person's; a click
  does, or the focus that the person gives again.

**Undo stays the program's, without a trait.** The declaration names the action that undoes and the one
that redoes; running them is running any action. "Whether it can" of ADR-0293 is told, not asked:
`Ui::set_unavailable` says that an action cannot run now, and why. It greys what runs the action, and
refuses nothing: what the interface was told is a frame old, and a key pressed meanwhile is for the
program to judge.

**An action that works on what the window shows says so** (`Declaration::in_the_window`), and a run of
the program without a window refuses it, saying why: the owner's decision of 2026-12-25, in place of
ADR-0293's "each runnable without a window". Of the editor's 61 operations, 29 are such: the palette,
the panels' places, how a viewport draws, the handles, the hierarchy's rows. What changes the level
is not among them, but the rename started in the hierarchy, whose step an agent makes itself.

**What a button of the mouse does while it is held is no action.** The program names its gestures
(`Ui::set_gestures`), so that a table of shortcuts that misspells one is refused as for an action.

**M6d.9b is cut in two:** the declaration in uwui with the editor's operations as its first client
(M6d.9b1); then agents, who list and run the declared actions by a family of their own, with and
without a window (M6d.9b2). Until M6d.9b2, an agent's command by its name is checked against the
declaration, and keeps the level that ADR-0343 gives it.

## Alternatives considered

- **For agents by default, the person's when said:** less to write; but a payment, a deletion or the
  door to agents would be open wherever a program forgot a word.
- **An agent's run of the person's action dropped, its element left as any other:** the first design.
  The person's own Enter then runs what an agent put under it.
- **A trait of undo that the program fills:** nothing in uwui would call it, since the program takes
  its actions from a queue.
- **Who gave the focus judged as it is given, not kept:** built first. The closing review had an
  agent focus a row of the palette that it might run, then search until the same row ran the person's.
- **An action that cannot run refused by uwui:** a shortcut pressed in the frame after the first
  change would be lost, where the program answers it rightly today.
- **An interface built unseen for a run without a window:** nearly every operation runs, as
  ADR-0293 had it; but tens of milliseconds and an interface's memory for effects that nobody sees,
  the person's keys and layout to keep out of its reach, and a selection still not framed without a
  GPU.
- **The window's state moved to the editor's core:** what an agent changes there could be read; a
  large rework, and a palette opened nowhere would say that it did.
- **Parameters as a JSON Schema:** every kind that a system may want, but a second reader to write
  and values that the program must check again. The kinds are written as one when they go to an agent.
- **The set built from what is open:** an adapter could not write it in a package.

## Consequences

- `ActionKind::Command(String)` and `PaletteCommand` go: every program that uses uwui declares its
  actions and names its gestures. A shortcut's table that names neither is refused, with its line.
- In a build that serves agents, an item of the person's pressed within half a second of its menu's
  opening waits for a second press. A program declares `for_agents` what agents may run: of the
  editor's 61 operations, *Listen for agents* alone stays the person's.
- `edit.repeat` runs again the last step of who asks it, not another's: after an agent's deletion, the
  person's Shift+R does not delete again.
- Which builds serve declared actions to agents, a shipped program's among them, stays with M6d.9b2.
- A result, optional parameters and hints can be added without breaking a declaration.
- Reversing it means changing every program's declarations.

## Validation and reconsideration

The pages above, read against the declaration by a second reader, who also attacked the design: the
focus, the palette and the default come from there. No adapter was built. A system that asks for what
the declaration cannot hold, or a program whose actions cannot be known before it runs, would call for
this to be reopened.

Sources: Android, [AppFunctions](https://developer.android.com/ai/appfunctions) and
[`AppFunctionManager`](https://developer.android.com/reference/kotlin/androidx/appfunctions/AppFunctionManager);
Apple, [App Intents](https://developer.apple.com/documentation/appintents); Windows,
[App Actions](https://learn.microsoft.com/en-us/windows/ai/app-actions/actions-json) and
[MCP servers](https://learn.microsoft.com/en-us/windows/ai/mcp/servers/mcp-mcpb);
[MCP's tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools).
