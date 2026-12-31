# The editor's journal

Concerns: `crates/slime-editor/src/journal.rs`, `crates/slime-editor/src/journal/forced.rs`, `crates/slime-editor/src/journal/whole.rs`,
`crates/slime-editor/src/editor/recovering.rs`, `crates/slime-editor/src/session/journals.rs`

**Not checked yet, but for what it holds and how it is recovered: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

The file where the editor writes each step as it is made, so that a crash loses none: what it holds, when it is played
again, and where it lies. A *step* is one change of a level, as [the core](editor-core.md) makes
it. `slime_editor::Editor::keep_journal` describes each entry.

## What it holds

- **All that was done to the level, as text:** its files as the editor opened them, each in an entry of its own; then,
  in their order, each step with its commands and what it selected, each undo and redo, each selection made apart,
  each save. Played again, it gives back the level, the history and the selection.
  ([ADR-0134](../../adr/0134-the-editors-core.md),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **The commands made, never what they deleted:** played again, they make the undoing too.
  ([ADR-0134](../../adr/0134-the-editors-core.md))
- **A save does not cut it:** it keeps the level's first text, so that a step made before the save can still be undone
  after a crash. ([ADR-0134](../../adr/0134-the-editors-core.md))
- **Each entry is handed to the system as it is made:** a crash of the editor loses none, but a selection made just
  before it. CI kills the editor at moments drawn at random, and compares it with one that was not:
  `crates/slime-editor/src/session/killed.rs`.
- **Then it is forced to the disk at once, by a thread of the journal's own:** a crash of the
  machine loses the last milliseconds alone. The editor waits for the disk only [as the level is
  saved](editor-core.md#saving), and as it quits. Refused: forcing each step on the editor's thread, which misses frames whenever the disk is busy
  ([measured](../../measurements.md#m6cq4b-the-journal-forced-to-the-disk)); and forcing now and then, which loses work for nothing gained.
- **What is written at once is sealed** by a line `# end`, which holds the start of its fingerprint: a crash of the machine may leave
  a part of it, or zeros in its place. A step without its last command would else read as another step.
- **Nothing is done that it would not hold.** When it cannot be written, or forced to the disk, once a step is made, the
  step stands and the program stops. ([ADR-0135](../../adr/0135-the-editors-program.md))
- **Its first line names the version of its format,** and a change of its entries raises it
  (`Editor::JOURNAL_VERSION`). An earlier version is read, then written again in this one,
  whole or not at all: when that fails, the person is told that nothing is lost. A later version is refused, and left as
  it is.
  ([ADR-0297](../../adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md),
  [ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))

## Who made each step

- **Each step is signed** (`slime_editor::Signature`) with an author and a time: who made it, and who last undid it or
  did it again.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **An author is never guessed.** It is the person, an agent, or unknown. The steps of a journal of version 1, which
  named no author, stay unknown: agents could have made them.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **The author ends its signature.** One that a crash cut in a journal of version 3 or before, not sealed, has no author, and is read as unknown whole: a number cut
  short never dates a step, nor names another agent's session.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **The time is a number,** the milliseconds since 1970-01-01, UTC, by a clock that may be set back: the order of
  the steps is the journal's.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **An agent's session number holds within one run of the editor.** Across runs, its name, its client and its
  executable tell an agent.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))

## Recovering

- **The editor recovers by itself, as it opens a level** whose journal holds a step made, undone or done again since
  the last save: a crash leaves that, and so does a stop without saving. Otherwise, the journal starts anew from the
  level's files, and the earlier history is gone. ([ADR-0135](../../adr/0135-the-editors-program.md))
- **It goes on with the same journal once every entry is played.** A recovery that fails leaves it as it was.
  ([ADR-0135](../../adr/0135-the-editors-program.md))
- **A journal that a crash cut opens with every whole step.** What follows the cut is left out, and never erased: the
  journal as it was is kept beside, `<journal>.cut`, or `.cut.2` and on, and the person is told.
  Of a journal of version 3 or before, one case is not seen: a last step whose last commands are missing whole.
- **It does not grow by what was saved.** Once more than 256 KiB of entries, some thousand steps, come before the level's last save, a recovery starts the
  journal anew from the level's files as that save left them: the steps made before can then no longer be undone. Refused: at every
  recovery, which would take that from who crashes just after a save. It stays whole while its last save is not enough to give the level back: a step made before
  it was undone since, the files could not hold all that the level held, or they changed. What was never saved is kept, however long.
- **Its file is read whole once,** as its level opens. The search of a level's journal reads the start and the end of each.
- **A move that an earlier editor allowed is played again,** though refused now: the steps after it rest on it.
  The save tells what it leaves out.
- **A save that a crash kept out of the journal counts,** when the files hold what playing the journal gives. The
  journal's mark of a save holds the fingerprint of each file. ([S1b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#s1b--the-editors-journal),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **What cannot be played keeps the level from opening,** the journal as it is, with a message that names
  `--discard`: a file that the steps changed and that another program changed too, a whole entry refused, a journal
  whose start is damaged, which no crash does.
  ([ADR-0135](../../adr/0135-the-editors-program.md),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **`--discard` opens the level from its files,** whatever the journal holds, and sets the journal aside, as
  `<journal>.discarded`, or `.discarded.2` and on, never over one set aside before.
  ([ADR-0135](../../adr/0135-the-editors-program.md))

## Where it lies

- **In the user's data directory,** never beside the level: `slime-editor/<the level's asset ID>.journal`. A copy of a
  level keeps its asset ID, so the journal also names the level's file by its whole path, no link nor `..`:
  the copy has a journal of its own, `<asset ID>.2.journal` and on, found whichever others are gone. Of several, one that
  holds steps never saved is taken first; the person learns of others.
- **`--journal` names another file,** refused when it is that of another level's file, which is there, or of another key.
- **The journal of a level moved or renamed** names a file that is gone. The person is told of what it holds unsaved,
  and brings it back with `--journal`. Refused: taking it unasked, since it may be a deleted copy's.
- **One program at a time holds a journal** (`slime_files::HeldFile`): a second editor stops. Two editors of one
  level, each with a journal of its own, both open it; the second to save [is refused](editor-core.md#saving).
  ([ADR-0135](../../adr/0135-the-editors-program.md))

## See also

- [The files read and written](files-read.md): files written safely, held, set aside
- [Agents in the editor](editor-agents.md): how the history shows who made a step
- [The journal read by tools](editor-journal-read.md)
