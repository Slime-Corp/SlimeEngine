# The editor: its program, its window and its operations

Concerns: `crates/slime-editor/src/program.rs`, `crates/slime-editor/src/session.rs`,
`crates/slime-editor/src/window.rs`, `crates/slime-editor/src/window`, `crates/slime-editor/src/operation.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How the editor is built, how its window and agents reach the level, and what an action added to it must say. How a change is made
and undone is on [the core's page](editor-core.md); what a user does in a level, on [its own](editor-level.md).

## The program

- **One crate, `slime-editor`,** holds the core, the window, the viewport and Play, as modules, until Stage 8's plugins show where
  to cut it. It uses the engine's public API alone, as a game does.
  ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md), [ADR-0155](../../adr/0155-the-editors-design.md))
- **The core needs no GPU and no window,** and is tested without them. It holds the level and its steps. In the program, it is the
  [simulation](simulation.md) that `slime-app` runs, and the window is the presentation. The program also runs without its window
  (`--headless`), for CI's agents.
  ([ADR-0134](../../adr/0134-the-editors-core.md), [ADR-0155](../../adr/0155-the-editors-design.md))
- **The editor runs none of the game's rules** in the world that it edits. ([ADR-0134](../../adr/0134-the-editors-core.md))
- **Each game has its editor,** a thin program in a package beside the game's, `games/hunnawood-editor`. It links the game's
  library, by which the editor knows the game's types, their checks and their upgrades, and calls `slime_editor::run`; the
  example `editor` does so with the engine's types. The game never depends on it, so that a shipped game holds nothing of the
  editor. ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md), [ADR-0134](../../adr/0134-the-editors-core.md))
- **`slime-editor` names no type of a game.** It reaches a game's components through [reflection](reflection.md) alone, so that it
  serves every game. ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md))

## The window and the core

- **The window reads the core in a value that they share,** which the core writes: what is selected, the history, the steps not
  yet written to the level's files, Play's state. It is the one exception to the rule that [a presentation reads the world alone](simulation.md): this
  state is never saved, replicated nor undone. ([ADR-0155](../../adr/0155-the-editors-design.md))
- **The window changes nothing itself: it asks the core,** by typed requests (`Request`). One handler answers them and the tools',
  so that a person and an agent act the same way; only [a page of the journal](editor-journal.md) is read apart. A failure is told
  to the person in the window, to an agent in its answer. ([ADR-0155](../../adr/0155-the-editors-design.md),
  [ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md),
  [ADR-0267](../../adr/0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md))

## Operations

- **What the menus, the shortcuts, the palette, the toolbar and agents run is an *operation*,** by its name, `file.save`. One
  table, in the core, holds them all (`Operation`), each declared as [an action of uwui](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/actions.md) is. So a new one
  reaches agents without a new tool.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md),
  [ADR-0382](../../adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md))
- **These are not operations:** what a button of the mouse does while it is held over [the viewport](editor-view.md), a
  *gesture*; the [eye and the lock](editor-level.md#hidden-and-locked) of a row, buttons that an agent presses as a person does;
  the answer to [what an agent proposes](editor-agents.md), the person's alone.
  ([ADR-0169](../../adr/0169-the-eye-and-the-lock.md),
  [ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md),
  [ADR-0382](../../adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md))
- **Nothing is for the mouse alone:** every drag, handle moved, drop and panel moved has a way by the keys, and one for agents.
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **An operation that changes the level makes a [step](editor-core.md),** which undo takes back. One that changes what is selected,
  or the window alone, its view, its camera or its layout, never enters the history.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md))
- **Its shortcut is in the table of shortcuts,** `editor.keys.kdl`, never beside the operation: the menus and the palette read it
  there. A test finds every item of the menus and every entry of the tables among the operations and the gestures.
  ([ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md),
  [ADR-0160](../../adr/0160-two-viewports-and-blenders-way.md))
- **The palette lists those without a parameter.** One that takes one waits for what fills it: *Open a level…* asks for a path,
  then runs `file.open`. ([ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md),
  [ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))
- **One that works on what the window shows says so,** and a run without a window refuses it, saying why. None changes the level,
  but the rename started in the hierarchy, whose step an agent makes itself.
  ([ADR-0382](../../adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md))
- **The person's settings stay the person's:** no agent runs *Reset layout*, *Keys of most editors* or *Keys of Blender*, which
  replace at once what the person set, for every run to come, with no undo; nor *Listen for agents*, by its name or through the
  interface. An agent may move or close a panel: it stays so at the next run, but the person puts it back as easily.
  ([ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))

## Opening and quitting

- **An agent never meets a dialog of the system.** Opening, saving and importing take a path, which a dialog only fills in for a
  person. A program that a tool started shows none: *Open a level…* then waits for the path typed. It waits so too when no
  file comes within half a second of asking, sooner than a person cancels: no dialog showed.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))
- **The program opens its level at once.** If the cooked data is missing and the program names its sources, it cooks them first. No
  start page and no manager of projects come before Stage 11. The first run gives one hint: the palette finds every operation.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md))
- **Quitting asks nothing, and loses nothing:** [the journal](editor-journal.md) brings back the steps not written at the next
  start. The window's title and the status bar say how many there are, all along. Another level opens the same way, in the place
  of the one open.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md))

## Not built yet

- **Texts through tables of translation,** so that a translation stays possible, from Stage 6c's next panels on, which wait for
  [the editor's port](following.md). The editor speaks English alone; until then, its texts are plain strings.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **A level saved under another name,** at [M6c.6b](../../plan/m6c.6b.md), gets an asset ID
  and identities of its own. ([ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md))
- **A game's own editing tools,** an inspector or a handle in the view, come with
  [Stage 8](../../ROADMAP.md#stage-8--extensibility--09)'s plugins. A game's types exported as data wait for their first user:
  one editor built for every game, or an add-on of Blender. ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md))
- **What the editor makes, from Stage 7 on, is the world:** levels, terrain, vegetation, light, gameplay, quests and dialogue,
  cinematics, interfaces, materials, sounds, effects. Modelling, sculpting, rigging and animation made from nothing stay in
  Blender; the editor retouches [a character's performance](characters.md).
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0347](../../adr/0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md))
- **A graph for each domain, none for all logic:** dialogue and quests, the states of animation, materials, sounds, characters'
  AI, combat. A game's logic in general is code, Rust or scripts.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))
- **At [Stage 11](../../ROADMAP.md#stage-11--production-readiness--014-then-10), several people and agents in one level at once,**
  each seeing the others' changes as they are made, on the editor's commands and journal; and Git, with LFS for large files: the
  state of files, their history, levels merged by [the merge tool](scenes.md#not-built-yet). Lore and Perforce come later, as
  optional crates. ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))

## See also

- [The viewport](editor-view.md), [Play](editor-play.md), [the look and the layouts](editor-look.md)
- [The engine's window](windows.md): how a dialog of the system runs
