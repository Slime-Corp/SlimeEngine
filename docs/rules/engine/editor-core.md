# The editor's core: steps, undo, and saving a level

Concerns: `crates/slime-editor/src/editor.rs`, `crates/slime-editor/src/history.rs`, `crates/slime-editor/src/level.rs`,
`crates/slime-editor/src/saving.rs`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How a change to a level is made, undone, and written to the level's files. The *core*, `slime_editor::Editor`, holds
the level inside [the editor's program](editor-program.md).

## Steps

- **A level changes by steps.** A *step* is one command or several, under one name, made whole or not at all. Each is
  read once the one before it is applied, and may name what that one created. When one is refused, those before it are
  undone. ([ADR-0134](../../adr/0134-the-editors-core.md))
- **Its commands are the world's,** `slime_world::Command`, not a type of its own: the dev overlay, agents and games
  send the same, and a running game accepts them. One sent to the editor is a step of its history, whoever sent it.
  ([ADR-0109](../../adr/0109-stable-references-and-undo.md), [ADR-0134](../../adr/0134-the-editors-core.md))
- **The history, the selection and the [journal](editor-journal.md) name entities by
  [persistent identity](identities.md),** never by handle: an entity created again has a new handle.
  ([ADR-0109](../../adr/0109-stable-references-and-undo.md), [ADR-0134](../../adr/0134-the-editors-core.md))
- **Only what is under the level's root changes.** The core refuses a command on an entity that is not the level's,
  one that deletes or moves the root, and one that leaves an entity without a parent.
  ([ADR-0134](../../adr/0134-the-editors-core.md))

## Undo

- **Applying a command gives back the one that undoes it** (`World::apply`): that is how a step is undone, then
  redone. ([ADR-0134](../../adr/0134-the-editors-core.md))
- **A level has one history,** not one for each file, kept by the editor, not by uwui. Its memory is bounded: it
  forgets first the steps undone furthest from the present, then the oldest done, never the last one.
  ([ADR-0134](../../adr/0134-the-editors-core.md), [ADR-0155](../../adr/0155-the-editors-design.md),
  [ADR-0293](../../adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md))
- **A deletion undone creates the same entities again,** under the same identities, at the same places, and what
  referred to them does again. ([ADR-0109](../../adr/0109-stable-references-and-undo.md),
  [ADR-0134](../../adr/0134-the-editors-core.md))
- **Selecting is no step.** But a step records what was selected before and after it: undoing it selects the first
  again, redoing it the second. ([ADR-0134](../../adr/0134-the-editors-core.md))

## A drag

- **A drag that moves, turns or scales what is selected is one step.** While it lasts, the core holds an *open step*
  (`Editor::gesture`): its commands are applied to the level at once, but neither journaled nor in the history. Let
  go, the last ones sent become a step; cancelled, they are undone. A crash loses the drag alone.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))
- **Nothing else changes the level meanwhile.** A step, an undo, a redo and a save are refused. What an agent asks
  that changes the level or the selection waits, from the press on, and is done in its order once the drag ends; what
  it reads is answered at once. Agents have no open step: they send the final one.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))

## An agent beside the person

- **An agent acts on what it saw.** Its undo, its redo and its jump to a step are refused if the history changed since
  it last read or changed it. What it does to the selection, through the window's panels too, is refused if the
  selection changed since, or if another level was opened. It reads the history again, then asks again.
  ([ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **While the person types in a field that shows the level or the selection,** an agent can neither change them nor
  open another level, until what was typed is committed: the field would be built again, or taken away.
  ([ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))

## The files of a level

- **A level of [several files](scenes.md) is opened whole.** One of its *parts*, the files beside the level's own, is
  refused alone, its level named: changed alone, it could lose an entity that another file names, and the level would
  no longer open. ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **A level's files are in its directory,** or in one inside it (owner): a level comes with a folder that anyone may
  have made, and the editor reads and writes nothing out of it. A path that goes up or starts elsewhere, and a link
  that leads out, be it the level itself, a part, a metadata file or the record of a cut save, is refused, and the
  person told what to move or open. Refused: following the person's own link to a level, which cannot be told from one
  that came with the folder. The cooker, which writes no part, takes one from elsewhere. Checked by
  `crates/slime-editor/tests/files.rs`.
- **A command says the file of an entity that it puts right under the root:** a part's ID, or `.` for the level's own.
  One lower down is in its parent's file. When none is said, an entity moved there stays in its file, and a new one
  goes to the level's own.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **Adding a file is a step** (`AddPart`), which touches no disk: the next save makes it. Undone after that, the next
  save sets it aside, `north.scene.withdrawn`, never deleted, and only if it holds exactly what the editor wrote.
  Nothing else takes a file out of a level.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))

## Saving

- **A save writes the files that changed, and no other,** so that it takes back nobody else's change, and a file
  written by hand keeps its form until something in it changes. A level of one file is always written.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **It never writes over another program's change.** A file to write that changed elsewhere since the editor read or
  wrote it stops the save before anything is written; so does one that the level no longer names, or names at another
  path. One changed elsewhere that need not be written stays as it is, if the level still reads with it, and the save
  says so. Only a change made in the instant before the new file takes its place escapes.
  ([ADR-0135](../../adr/0135-the-editors-program.md),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **All the files are written, or none.** The journal is forced to the disk first, so that no file holds a step that a
  power cut took from it. A save of several files then writes a *record* beside the level, `zone.scene.writing`, of
  what each held and is to hold; then each file; then removes the record. Without the record, the save failed; once it
  is there, the save is made: a crash or a refusal of the system only delays it.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **The next save or opening ends a save that was cut.** A file gets its new text only if it still holds the old one.
  If it holds neither, another program wrote it: the opening stops, names it, and changes nothing.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **`--discard`, given as the editor starts, gives that save up,** with
  [the steps not saved](editor-journal.md#recovering): the files take back what they held, but the one that another
  program wrote. An entity that moved between them may be in both, or in none: the editor says so, and keeps the
  record as `zone.scene.writing.discarded`.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **Never commit a record, nor remove it by hand:** open the level in the editor, which ends the save. The cooker
  refuses a level that has one.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **A program that writes a level's files without the editor** does all this, or writes one file at a time.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))

## Not built yet

- **Opening some files of a level,** at [M6c.6a2b](../../plan/m6c.6a2b.md): the
  whole level shows, the files not opened locked and never written. With it come the file that new entities go to, and
  a part that opens its level.
  ([ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **A slider or a field's number, dragged,** holds the open step too, at a milestone not named yet. Until then, the
  level changes once it is let go. ([ADR-0155](../../adr/0155-the-editors-design.md))

## See also

- [Creating, placing and arranging in a level](editor-level.md): what makes the steps
- [Agents in the editor](editor-agents.md): a step proposed; what the person will choose when another program writes a
  file of the level
- [Documents](serialization.md): the comments of a file, kept when it is written again
