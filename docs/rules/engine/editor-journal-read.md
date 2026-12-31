# The editor's journal, read by tools

Concerns: `crates/slime-editor/src/journal/page.rs`, `crates/slime-editor/src/journal.rs`, `crates/slime-editor/src/session/editing.rs`

How a tool reads [the journal](editor-journal.md) of the editor that runs, and follows it.

A tool reads it by [pages](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-protocol.md), with `editing/journal`. A page gives a *cursor*, which says
where the next one starts.

- **A page changes nothing,** so it does not go through the one handler of the editor's requests, which would publish
  the history to the window and ask for a frame. Another read that changes nothing and is bounded by its request's
  time joins this exception on the owner's decision alone, as the wait below did.
  ([ADR-0267](../../adr/0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md),
  [ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md))
- **It is read on the editor's thread, never the whole file at once,** up to the bytes asked, or its share of the
  frame's start; whatever the time, its first 4 KiB, or the bytes asked if fewer. It stops at a line's end where it can, and gives one character
  at least: a reader always moves on.
  ([ADR-0265](../../adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md))
- **It ends at what the editor wrote in whole entries:** never a torn entry, nor what another program added. An entry may be there before it is on
  the disk. Once one could not be written, every page is refused.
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

## See also

- [The editor's journal](editor-journal.md): what it holds; and [the editor recovered](editor-recovery.md) from it
- [`slime-mcp`'s tools](engine-tools.md): `editor_journal`
