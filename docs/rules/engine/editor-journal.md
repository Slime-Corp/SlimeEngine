# The editor's journal

Concerns: `crates/slime-editor/src/journal.rs`, `crates/slime-editor/src/journal`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

The file where the editor writes each step as it is made, so that a crash loses none: what it holds, when it is played
again, where it lies, and how a tool reads it. A *step* is one change of a level, as [the core](editor-core.md) makes
it. The rustdoc of `slime_editor::Editor::keep_journal` describes each entry.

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
  before it. It is forced to the disk only [as the level is saved](editor-core.md#saving): a crash of the machine may
  lose the last ones. ([ADR-0134](../../adr/0134-the-editors-core.md),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **Nothing is done that it would not hold.** When it cannot be written once a step is made, as on a full disk, the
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
- **The author ends its signature.** One that a crash cut has no author, and is read as unknown whole: a number cut
  short never dates a step, nor names another agent's session.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **The time is a number,** the milliseconds since 1970-01-01, UTC, by the machine's clock, which may be set back. The
  order of the steps is the journal's, never the times'.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **An agent's session number holds within one run of the editor:** a step that an earlier run made is no agent's own.
  Across runs, its name, its client and its executable tell an agent.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))

## Recovering

- **The editor recovers by itself, as it opens a level** whose journal holds a step made, undone or done again since
  the last save: a crash leaves that, and so does a stop without saving. Otherwise, the journal starts anew from the
  level's files, and the earlier history is gone. ([ADR-0135](../../adr/0135-the-editors-program.md))
- **It goes on with the same journal once every entry is played.** A recovery that fails leaves it as it was.
  ([ADR-0135](../../adr/0135-the-editors-program.md))
- **A move that an earlier editor allowed is played again,** though this one refuses it, as an entity taken out of its placement: the
  steps after it rest on it. The save tells what it leaves out. Refused: `--discard`, which would lose every step.
- **A save that a crash kept out of the journal counts,** when the files hold what playing the journal gives. The
  journal's mark of a save holds the fingerprint of each file. ([S1b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#s1b--the-editors-journal),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **What cannot be played keeps the level from opening,** and the journal as it is, with a message that names
  `--discard`: a file that the steps changed and that another program changed too, an entry refused, or the last one
  torn by a crash of the machine, a journal that cannot be read or is not text.
  ([ADR-0135](../../adr/0135-the-editors-program.md),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **`--discard` opens the level from its files,** whatever the journal holds, and sets the journal aside, as
  `<journal>.discarded`, or `.discarded.2` and on, never over one set aside before.
  ([ADR-0135](../../adr/0135-the-editors-program.md))

## Where it lies

- **In the user's data directory,** never beside the level: `slime-editor/<the level's asset ID>.journal`. A copy of a
  level keeps its asset ID, so the journal also names the level's file by its whole path, without a link or a `..`:
  the copy has a journal of its own, `<asset ID>.2.journal` and on, found whichever others are gone. Of several of one level, one that
  holds steps never saved is taken first, and the person is told of the others that do.
- **`--journal` names another file,** refused when it is the journal of another level's file, which is there, or of
  another key.
- **The journal of a level moved or renamed** names a file that is gone. The person is told of what it holds unsaved,
  and brings it back with `--journal`, which gives it to the level where it is now. Refused: taking it unasked, since it
  may be that of a copy deleted.
- **One program at a time holds a journal** (`slime_files::HeldFile`): a second editor stops. Two editors of one
  level, each with a journal of its own, both open it; the second to save [is refused](editor-core.md#saving).
  ([ADR-0135](../../adr/0135-the-editors-program.md))

## Read by tools

A tool reads it by [pages](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-protocol.md), with `editing/journal`. A page gives a *cursor*, which says
where the next one starts.

- **A page changes nothing,** so it does not go through the one handler of the editor's requests, which would publish
  the history to the window and ask for a frame. Another read that changes nothing and is bounded by its request's
  time joins this exception on the owner's decision alone, as the wait below did.
  ([ADR-0267](../../adr/0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md),
  [ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md))
- **It is read on the editor's thread, never the whole file at once,** and stops at the bytes asked, or when its share
  of the frame's start has passed. It gives one character at least, so that a reader always moves on.
  ([ADR-0265](../../adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md))
- **It ends at what the editor wrote in whole entries:** never a torn entry, nor what another program added.
  ([ADR-0265](../../adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md))
- **Each journal draws a number as it is made,** which its cursors hold. When another level is opened, they are
  `STALE`, and the tool starts again.
  ([ADR-0265](../../adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md))
- **Of a file that another program cut,** a cursor is `STALE`, but the start is `REFUSED`: else a tool would start
  again for ever.
  ([ADR-0267](../../adr/0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md))
- **Bytes that are not UTF-8 are replaced,** and the page says so (`lossy`): refused, they would stop every reading
  there.
  ([ADR-0265](../../adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md))
- **A tool that follows the steps asks to wait.** A page that reaches the end gives `end`, a cursor there; asked from
  it with `wait`, the next is answered [once an entry is written](engine-channel.md#when-it-answers). Until then, the
  file is not read.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md),
  [ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md))
- **What waits only reads** (`Editing::wait`), as it is asked again in each frame that runs. A request that changes
  the level is asked once (`Editing::edit`).
  ([ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md))

## Not built yet

At [M6c.Q4](../../plan/m6c.q4.md):

- **The journal is forced to the disk between saves too,** and one cut in the middle of an entry opens with every
  whole step. CI kills the editor at random as it edits, and finds no work lost.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md))

## See also

- [The files read and written](files-read.md): files written safely, held, set aside
- [Agents in the editor](editor-agents.md): how the history shows who made a step
- [`slime-mcp`'s tools](engine-tools.md): `editor_journal`
