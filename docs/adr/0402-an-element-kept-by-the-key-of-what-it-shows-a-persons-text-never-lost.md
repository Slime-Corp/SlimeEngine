# 0402. An element kept by the key of what it shows; a person's text never lost

- Status: Accepted; supersedes in part [0140](0140-the-tree-of-elements.md) (two siblings of one key),
  [0145](0145-text-edited.md) (a text given while a person types, a value refused, Escape in a field),
  [0387](0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md) (a text given
  while an input method composes) and
  [0319](0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)
  (what a person types as the interface changes)
- Date: 2026-12-27

## Context

Today a list may move what a person types to another row, a sync replaces a text half typed, and two equal keys stop
the program. The contract of uwui's elements
([ADR-0401](0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
settles each. Below, *the person's own act* is as
[ADR-0403](0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md) judges it.

## Decision

The owner's decisions of 2026-12-27: the text that waits, its mark, and Escape. The rest follows from the prototype.

**A key names the entry shown, not its place.** Scroll, selection, caret, undo, composition and focus follow it. A
song twice in a playlist is two entries.

**A row where a person is busy is *held*:** it has the focus, a drag or an open layer. It stays though it scrolls
away, is filtered out, or leaves the data.

- A key pressed while it is out of view brings it back. Enter or Space presses nothing then.
- What it commits once its entry left says so. An agent is refused in it.
- The person removes the entry: the program says so, `let_go`, and the row goes at once.
- An entry changes its key: `rekey(old, new)`, before the build that gives the new one.
- Every other row that leaves drops its state.

Outside a held row, a field that the program removes, or replaces under its key by another kind, gives what was typed
as committed first.

**Two equal keys stop nothing.** The second is shown under its key and its rank; a message, in every build, names the
key and the list.

**What a person types wins.** While they type in a field, another text that the program gives:

- applies at once if it answers their own act, and they typed nothing since: a message sent empties its field;
- else *waits*, a composition going on. The program is told once of each that waits, `ActionKind::Waits`; the field
  shows a mark. Committing keeps the person's text and drops what waited; giving up shows it. The program giving the
  first text again takes back what waited, without a word.

A layer that the program opens takes no focus either from a person who types.

**Escape gives up, in a value.** A field of numbers is a *value*, and any field of one line that the program declares
one, a name. If its text was changed, a first Escape gives the text back, before any layer closes; the next one goes
on. Ctrl+Z brings back what was given up. In a message, a long text or a search, Escape does as today, and the mark is
pressed to take what waits. `revert`, the action, is the person's alone.

**A program that refuses a value says so,** `Ui::refuse`: the field shows again what the program holds.

## Alternatives considered

- **The program always wins,** as today: the field shows what the program holds, but a sync eats a sentence.
- **The other text dropped, the program told:** no mark, but every program must think of giving it again.
- **Escape in every field:** one rule, but a message is taken away by habit, and a palette closes at the second press.
- **No key, the mark alone:** no accident, but slow at the keyboard.
- **The description given again after each commit,** so that a refusal needs no word: tried, then taken out. A program
  that only reads what is committed, and builds nothing again, loses what was typed.
- **A panic at two equal keys:** a server's fault stops the program.

## Consequences

- A field may show for a while a value that the program no longer holds: the mark says it.
- A program that forgets `rekey` keeps a row too many until the person is done; one that forgets `refuse` leaves on
  the screen a value that it does not hold.
- An element does not go with its state from one parent to another: a limit accepted.
- The program keeps what must last beyond a row.

## Validation and reconsideration

Tried, a person typing then composing in a row: moved, sent across the edge, removed by a sync and by the person,
doubled, filtered out, numbered again. Tried too: the late answer, the dialog, Escape, the refusal. Not tried: the
mark; the list named beside two equal keys; what a commit says of an entry gone; where the focus goes when the person
removes its row; a plain box that scrolls, whose content is not held.
