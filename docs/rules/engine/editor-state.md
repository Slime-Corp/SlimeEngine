# The editor's state: which side changes what

Concerns: `crates/slime-editor/src/shared.rs`, `crates/slime-editor/src/session.rs`, `crates/slime-editor/src/session`,
`crates/slime-editor/src/window.rs`, `crates/slime-editor/src/window/requests.rs`, `crates/slime-editor/src/window/setup.rs`

What the editor's core, which holds the level and its steps, shows its window, and how the window has it change something. For
whoever adds to either, or moves a part of the state.

- **The window reads the core in a value that they share** (`State`): the level, what is selected, the history, Play, what agents
  propose. It is the one exception to the rule that [a presentation reads the world alone](simulation.md): this state is never
  saved with the level, replicated nor undone.
- **The window changes nothing of the level itself: it asks the core,** by typed requests (`Request`). One handler answers them and
  the tools' (`Session::handle`), so that a person and an agent act the same way. Two reads that change nothing go apart: [a page of the
  journal](editor-journal.md), and what became of [a proposal](editor-agents.md), which an agent may wait for. A failure is told to the person in the window, to an agent in its answer.
- **Each part of the shared value has one side that changes it:** a type with private fields, whose methods that change it are seen by
  that side's modules alone, so that the compiler refuses the other's. It does not refuse a part replaced whole, nor a queue emptied by
  the side that fills it: neither is ever written. Refused: a flat value that either side writes, where a
  change of one subject is read against all the others.
- **Two parts are queues,** which one side fills and the other empties: what the window asks of the core, and what the core has the
  window run.
- **What the person is told is the one part that both sides fill.** They read it in the order it came, which two queues would lose.
- **What one side alone uses is not shared:** the window's settings are the window's.
- **The session joins its parts and does the work of none.** Opening, the history, Play, proposals, what is selected and the
  operations have a file each, in `session`; what concerns one goes there.

## See also

- [The editor's program and its operations](editor-program.md), [the core](editor-core.md)
