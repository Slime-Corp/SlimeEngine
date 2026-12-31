# The editor recovered

Concerns: `crates/slime-editor/src/editor/recovering.rs`, `crates/slime-editor/src/journal/whole.rs`,
`crates/slime-editor/src/session/opening.rs`

How an editor that crashed, or stopped without saving, comes back from [its journal](editor-journal.md), and what of a journal is never lost.

- **The editor recovers by itself, as it opens a level** whose journal holds a step made, undone or done again since
  the last save: a crash leaves that, and so does a stop without saving. Otherwise, the journal starts anew from the
  level's files, and the earlier history is gone. ([ADR-0135](../../adr/0135-the-editors-program.md))
- **It goes on with the same journal once every entry is played.** A recovery that fails leaves it as it was.
  ([ADR-0135](../../adr/0135-the-editors-program.md))
- **A journal that a crash cut opens with every whole step.** What follows the cut is left out, and never erased: the
  journal as it was is kept beside, `<journal>.cut`, or `.cut.2` and on, and the person is told.
  In one of version 3 or before, a last step that lost whole lines of its end may read as whole: such a journal is always kept too, `<journal>.version-3` where it was not cut.
- **A save that a crash of the machine undid is seen.** When the level's files, together, hold what they did before the last save, which the journal says was made, the level opens from them, the steps are kept in
  a journal beside it, `<journal>.unsaved`, with which `--journal` brings them back, those made since the save included, and the person is told. When some files alone do, with every step saved, the level opens from the files as they are and the whole journal is kept as `.unsaved`. Refused: playing them unasked, since a program that puts a level back, as Git does, leaves the same.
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
  that holds steps and whose start is damaged, which no crash does.
  ([ADR-0135](../../adr/0135-the-editors-program.md),
  [ADR-0383](../../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md))
- **`--discard` opens the level from its files,** whatever the journal holds, and sets the journal aside, as
  `<journal>.discarded`, or `.discarded.2` and on, never over one set aside before.
  ([ADR-0135](../../adr/0135-the-editors-program.md))

## See also

- [The editor's journal](editor-journal.md): what it holds, and when it is on the disk
- [The files read and written](files-read.md): files written safely, set aside, kept beside
