# slime-editor

SlimeEngine's editor: its core, a level changed through commands, undone and redone, journaled,
and written back (`docs/adr/0109-stable-references-and-undo.md`,
`docs/adr/0134-the-editors-core.md`); its operations, every action of its menus, shortcuts,
palette and agents, by name; and its program, in a window of its own on the engine's interface,
or without one, which a person uses and tools and agents drive through the development channel
alike (`docs/adr/0135-the-editors-program.md`,
`docs/adr/0156-the-editors-window-and-its-operations.md`). The window shows a menu bar, its panels
in regions of tabs, a hierarchy of the level's entities, the components of what is selected in the
dev overlay's world panel, the viewport, the history and the console, and a status bar; the
editor's other panels come with Stage 6c's next milestones.

## Role

- `Editor::open` opens a level: a scene file, its asset ID read from its metadata file, spawned
  into a world under the key that the game spawns it under, the prefabs that it places resolved
  through a library of the cooked scenes; a level of several files, whole, with each of its parts
  (`docs/adr/0362-levels-of-several-files.md`). A level of an earlier layout
  (`EditError::EarlierLayout`) and a part alone (`EditError::PartAlone`, which names its level) are
  refused, and left as they are. So is one that names a part out of its directory, by `..`, a whole
  path or a link, the file itself included (`EditError::PartOutside`), or whose metadata file is such
  a link (`EditError::LinkOutside`), as is the record of a save that reaches out of it
  (`EditError::Record`), and a level whose own file is a link out of its directory
  (`EditError::LevelLinked`, which says where to open it): a level comes with a folder that anyone may
  have made, and the editor writes in that folder alone. The cooker, which finds a part by its ID and writes
  none, takes it.
- `Editor::new_part` gives the command that adds a file to the level, `Editor::files` lists them; a
  command's `file` says which holds an entity put under the level's root. Nothing touches the disk
  before the next `Editor::write`
  (`docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`).
- `Editor::apply` and `Editor::apply_text` change the level through the world's commands
  (`slime_world::Command`), given as values or as text, grouped into a step that is made whole or
  not at all; a command that would change what is not under the level's root is refused.
  `Editor::undo` and `Editor::redo` undo the last step and make it again, within a bound of memory
  (`HISTORY_BUDGET`). Commands name entities by their persistent identities, which hold where
  handles do not: undoing a deletion creates the entities again, under the same identities, at the
  same places, and the references to them point at them again.
- `Editor::select` and `Editor::selection`: what is selected, by persistent identity. Selecting is
  not a step, but undoing or redoing a step selects again what was selected before or after it.
- `Editor::new_id` gives what the editor creates the identity that the level's file gives it,
  `zone/torch-0rdxk3`, at once.
- `Editor::write` writes the level back to its files, all of them or none, with their comments kept
  (`slime_serialize::keep_comments_among`), a comment following its entity to another file, and never
  over a file that changed apart from the editor since it read or last wrote it
  (`EditError::Changed`). Of a level of several files, it writes those whose entities changed, through
  a record beside the level, `zone.scene.writing`, which the next writing or opening ends if a crash
  cut it (`Editor::finish_saving`, which a program calls before it cooks), or which
  `Editor::give_up_saving` takes back where another program's change leaves it no end; `Saved` names
  the files written, those that wait and those left as another program changed them
  (`docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`).
- `Editor::keep_journal` keeps a journal of the steps, as text, written as they are made, from the
  level as it is before any step, and forces each entry to the disk without making the editor wait;
  `Editor::recover` opens the level from the journal and plays it again, with its history and its
  selection, what replays a session of tests or of an agent; `Editor::resume` goes on with the
  journal too, what recovers an editor that crashed. A journal that a crash of the system cut gives
  every whole step, and `Editor::cut` says where it was cut and what keeps the rest. `Editor::keep_journal`'s documentation describes a
  journal's entries; its first line names its format's version (`Editor::JOURNAL_VERSION`), and
  a later version is refused, and left as it is (`EditError::LaterJournal`). One of version 1,
  which named no author, is recovered of unknown authors; one of an earlier version is written again as version 4, each entry sealed, before the editor
  goes on with it
  (`docs/adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md`).
  A level written
  whose journal's `# written` entry a crash lost is recovered as written. A tool reads the
  journal by pages through the development channel (`slime_channel::Edit::Journal`), each read by
  seek on the editor's thread
  (`docs/adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md`),
  and waits at its end for the entries written next, which `Editing::wait` answers without
  reading the file while none came.
- `Signature`: who made a step, undid it or did it again, the person or an agent, and when; none
  is guessed. What makes, undoes or does again a step takes one, the history (`Editor::done`,
  `Editor::undone`, each step a `HistoryStep`) and the journal keep it, and the history panel names
  the agent beside its step
  (`docs/adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md`).
- `Editor::unwritten`: how many steps the level's file does not hold, which the window's title
  and status bar show.
- `Editor::gesture`, `end_gesture` and `cancel_gesture`: the *open step* of a person's gesture,
  its commands applied live, neither journaled nor in the history, made one step as it ends or
  undone as it is cancelled; while it is open, every other change is refused
  (`EditError::Gesture`), and the program keeps a tool's requests waiting
  (`docs/adr/0161-the-open-step-and-the-handles.md`).
- What an agent proposes, by the channel alone (`src/proposal.rs`, `src/proposal_bar.rs`): a step
  checked as any is, on a copy of the level's world, changing neither the level, the history, the
  journal nor the game played. A bar at the foot of the viewports says who proposes and what the
  editor counts of it; the person shows it, compares *Now* and *Proposed*, what it touches boxed in
  the agents' pink, then keeps it, a step signed by the agent, or refuses it. No agent answers it,
  nor does a click made in the half second after what it asks changed. One waits for each session,
  tried again as the level changes under the person's look, and gone with its session or its level.
  Checks and looks are held to a limit and a rest each, so that agents never take the editor's thread;
  an editor without a window takes no proposal
  (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).
- `Editor::copy` and `Editor::paste`: the text of the commands that create entities again, as a
  step of the journal writes them, and that text pasted as one step under new identities, the
  references inside the copy pointed at the copy and a placement's overrides kept
  (`docs/adr/0162-creating-copying-and-arranging.md`).
- `Operation`, `actions()`, `SHORTCUTS`, `GESTURES` and `BLENDER_SHORTCUTS`: the editor's
  operations, each its name, `file.save`, its label, its parameters and what it changes
  (`Changes`), of which only steps enter the history, declared as `uwui`'s actions; the editor's
  table of shortcuts, `editor.keys.kdl`, which binds keys to operations' names and the mouse's
  buttons to its gestures over the viewport, `Primary` naming Ctrl, or ⌘ on macOS; and what Blender's way changes of it,
  `editor-blender.keys.kdl`, laid over it when the user chooses it. The shortcuts below write Ctrl
  as Linux and Windows show it.
- What an agent saw last of the history and of the selection, and what it copied (`src/seen.rs`): its
  *Undo*, *Redo* and jump in the history, and what it does to the selection, are refused once
  another changed them, until it reads the history again; and what changes the level, the selection
  or the level open, while the person types in a field that shows them
  (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`).
- `run(&Program)`: the editor's program, which a game's editor package calls with the game's level,
  key, cooked data and types, and the `editor` example with the yard's. An application of
  `slime-app` whose simulation is the editor's core and whose presentation is its window, both
  sharing a value each part of which one side changes and the other reads (`src/shared.rs`), the
  window asking the core through requests that one handler answers, as it answers the development
  channel's; its frames run on demand (`AppConfig::on_demand`). It opens the level, keeps its journal in the user's data
  directory, one per level's file, held by this program alone, and recovers it as it starts when it
  holds steps that the level's file does not; a journal that it cannot read, play again or write
  stops it, and one of a later version is left as it is. It opens another level by `file.open`,
  given a path, or by `file.choose` (Ctrl+O), which opens the system's dialog behind a modal layer
  where the path can be typed too, and runs
  `file.open` with the file chosen; started by a tool, it opens no dialog, and the layer waits for
  the path (`docs/adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md`). It keeps the levels
  opened last in the user's state directory for the File menu, and tells one hint at its first run.
  Its panels lie in regions of tabs that `uwui`'s dock builds: a border between two regions
  dragged moves the two beside it, a tab chosen shows its panel, and a tab's context menu moves its
  panel into another region, to an edge of the window or afloat, as `view.move_panel` does by its
  name, or closes it; F6 goes from one region to the next (`docs/adr/0172-regions-of-tabs.md`). A
  panel closed keeps its place, and *View* > *Panels* opens it there again; a floating panel's bar
  has the tabs' context menu. The layout is kept per user and per program in the user's state
  directory, written once it stands still and as the window closes, and shown at the next start; a
  layout made from another default layout, or that cannot be read, is set aside, the default shown
  and the user told; one of a later format is left as it is; *View* > *Reset layout* shows the
  default. A layout is a document of KDL, `<program's name>.layout.kdl`, migrated once from the
  file of TOML that earlier editors kept, `<program's name>.layout`, which stays as a backup. The
  default is the editor's (`editor.layout.kdl`), or the one that a game's editor package gives
  (`Program::layout`) (`docs/adr/0174-layouts-kept-floating-panels-and-closed-panels.md`,
  `docs/adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md`). Its viewport shows the level,
  lit as `Program::lighting` says, through its own asset cache and frame builder, drawn again only
  when what it shows changed; the right button held flies through it with W, A, S, D, Q and E, at a
  speed that suits the level's size as it opens, or the one last used in it, kept in the user's
  state directory, which the wheel changes, Shift quickens and the status bar shows while it flies;
  Alt and the left button orbit, the middle button pans, F frames the selection, and tools capture
  it by the name `viewport` (`docs/adr/0158-the-viewport.md`). A click selects the outermost
  placement of what is drawn there, a click again a level deeper, a marquee what it holds, Alt and a
  click the meshes behind; what is selected is outlined, and the View menu shows the base color, the
  light alone, the normals, the shadows and the wireframe of the selection; tools pick in the
  viewport by its name (`docs/adr/0159-picking-and-the-selection.md`). *View* > *Two viewports*
  shows a second, named `viewport 2`, the one navigated drawn at the full rate; *View* > *Keys of
  Blender* chooses Blender's way, kept in the user's state directory for every program of the editor
  (`docs/adr/0160-two-viewports-and-blenders-way.md`). Handles move (W), turn (E) and scale (R) what
  is selected, in the world's axes or the selection's, snapped if *Edit* > *Snap* is ticked, each
  drag one step that Escape cancels; End drops what is selected on what lies below it, Shift and End
  its bottom (`docs/adr/0161-the-open-step-and-the-handles.md`). *Edit* creates an entity
  (Ctrl+Shift+N), duplicates (Ctrl+D), copies and pastes through the system's clipboard (Ctrl+C,
  Ctrl+V), deletes (Delete), groups (Ctrl+G) and repeats the last operation (Shift+R), and Ctrl and
  the arrows, Page Up and Page Down nudge what is selected
  (`docs/adr/0162-creating-copying-and-arranging.md`). *Edit* > *Place a prefab…* places one of the
  cooked data's scenes, found in the palette, and a panel shows the history, a press on a row going
  to its step (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`). The hierarchy
  (`Hierarchy`, `docs/adr/0167-the-hierarchy.md`) shows the level's entities as a tree, its rows
  built where they show, folded and unfolded, a click selecting, Ctrl adding and Shift selecting the
  rows between, the arrows moving the selection while its rows hold the focus; a selection made
  elsewhere unfolds and shows its row; its search finds names, `c:` components and `p:` prefabs once
  the typing paused; F2 renames what is selected in place (`edit.rename`), the rename and what was
  typed kept on its entity as rows move under it ([ADR-0319](../../docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)). A row dragged onto
  another goes before it, after it or into it, as a line or the row's box shows, and Alt and the
  arrows move what is selected among its siblings, beside its parent or into the sibling above, each
  entity kept where it is in the world, each move one step (`hierarchy.move_up`,
  `hierarchy.move_down`, `hierarchy.outdent`, `hierarchy.indent`,
  `docs/adr/0168-rearranging-the-hierarchy.md`). Each row's eye and lock hide and lock its entity
  and those below it, what is hidden drawn, picked and framed nowhere, what is locked drawn but
  picked by no click, marquee, Alt and a click, nor tool; they are the user's, kept in memory while
  the level is open, never written nor undone (`docs/adr/0169-the-eye-and-the-lock.md`). Play (F5, a
  toolbar above the viewports) runs the game that `Program::play` starts on the level as the editor
  holds it, its steps not written handed over as private copies, paused, stepped, at a speed and
  stopped, its toolbar following game time as the game tells it, whoever changes it
  (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`),
  its log in a console below the viewports (`docs/adr/0164-play.md`); the steps made,
  undone and done again while it runs reach it, the game's refusals told
  (`docs/adr/0165-editing-while-playing.md`), and so does what the person takes away from an agent
  at the editor's mark
  (`docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md`).
  Play builds the game with cargo as `Program::build`
  says, as it starts it and again as its code changes while it plays, the game then starting again
  on a save of its run (`Played::resume`), a build that fails told
  (`docs/adr/0166-building-the-game-again.md`); the editor's log says how long the game took to give
  control, its time no longer held, which `slime-benches`' `play` benchmarks read; and when its
  window first draws its level whole, every mesh loaded, since the start
  (`docs/adr/0189-first-measures-of-time.md`). Options: `--level`, `--assets`, `--journal`,
  `--discard`, `--headless`, `--frames <count>`, which runs that many frames on the schedule, then
  quits, as `hyperfine` times a start; `run`'s documentation says how a
  journal is chosen and recovered.
- `window_image(&Program, arguments, operations, selection, scale)`: the window drawn into an image
  without a window of the system, as it shows once the level is open, the operations named run, each
  with its arguments, and the entities named selected, which the image tests compare and the
  `editor` example's `--output` writes; `file.choose` shows the layer that waits for the system's
  dialog, which no window opens there.
- `Offscreen`: the window without a window of the system, on a GPU given, frame by frame, as the
  program runs it: `Offscreen::open` with the program's arguments, `run` an operation by its name,
  `select` by persistent identities, `update`, the core's part of a frame, `frame`, the interface
  built, styled, laid out and gathered, which gives what it did (`InterfaceFrame`), and `draw`
  through the canvas. `slime-benches`' `editor.window` benchmarks time and count it
  (`docs/adr/0186-counters-and-ratios-in-ci.md`), and `window_image` draws through it. It reads and
  writes none of the user's state but the journal that `--journal` names, or the user's.

## Depends on

`slime-world`, whose commands, levels and identities the editor uses through their public API;
`slime-serialize` and `slime-reflect`, for its journal and the comments of levels; `slime-cook`,
whose metadata files give a level's asset ID; `slime-files`, which writes its files whole or not
at all, holds its journal, sets aside what it cannot read and finds the user's directories;
`slime-app`, with its `development` feature, on which its program runs, `slime-channel`, whose
requests it answers, and `slime-assets`, the cooked data of the prefabs that a level places; for its
window, `uwui`, which `slime-app`'s bridge draws, and `slime-look`, the editor's look, `slime-render`, the
viewport's renderer, `slime-world-render`, what the viewport draws of the world, `slime-gfx` and
`slime-color`, the GPU and the color an image starts from, `slime-platform`, the window's events,
and `slime-devui`, whose world panel the window shows; `serde_json`, which reads cargo's messages
as Play builds the game; `thiserror`, which derives `EditError`, and `tracing`, the program's log.

## Must not

- Hold a game's types: it reaches a game's components through reflection only, the world's
  registry and reflected values (`docs/adr/0110-how-the-editor-runs-a-games-code.md`).
- Change a world that something else changes meanwhile: what it undoes is what it did.
- Use a GPU or a window in its core, which a test runs without either: only its window's drawing
  does, and its window's model, its menus and requests, runs without a GPU in the tests.
- Let the window change the level but through the core's requests: one handler answers a person
  and an agent alike, but for a page of the journal, a read that changes nothing
  (`docs/adr/0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md`).
