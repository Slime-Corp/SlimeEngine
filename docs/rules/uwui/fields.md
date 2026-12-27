# Fields and secrets

What a field of text or of numbers of the crate `uwui` keeps, what the program reads of it and when, and who may read a secret
typed in one.

## In force

### What a person types

- **The field keeps it:** its text, its selection, its undo, and what an [input method](input-methods.md) composes. The
  program reads what changes as actions. ([ADR-0145](../../adr/0145-text-edited.md))
- **Two actions tell the program:** `ActionKind::Changed` at each edit, and `ActionKind::Committed` when Enter, in a field of
  one line, or the focus that leaves *commits* the text. A field commits only if the person changed it since it took the focus
  or since its last commit: a program never writes a value that nobody touched. ([ADR-0145](../../adr/0145-text-edited.md))
- **A field that goes loses nothing.** Removed by the program, or replaced under its key by a field of another kind, it first
  gives as committed what was typed and not committed yet.
  ([ADR-0319](../../adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md),
  [ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **The program's text replaces the field's only when it is new:** when it differs from the later of the text that the program
  gave before and the one that the field last committed, and from what the field holds. So building the interface again, or
  giving back each change, keeps what is typed. A program clears a field once a message is sent, or takes back a text that it
  refuses, by giving the text that it gave before. ([ADR-0145](../../adr/0145-text-edited.md))
- **A field's undo is its own;** typing joins in one step, as the steps of one drag do. uwui keeps no other history: [undoing
  what the program did](actions.md) is the program's. ([ADR-0145](../../adr/0145-text-edited.md),
  [ADR-0293](../../adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md))
- **One way to lay a text out:** a field's goes by the same path as a label's, its fonts named the same way. The library
  parley only moves the selection on it; its own editor would show the same text in other fonts.
  ([ADR-0145](../../adr/0145-text-edited.md))

### Numbers

- **A field of numbers shows its number whole,** and commits one only when the person changed it. A text that reads as no
  number commits nothing: the field shows again the later of the number that the program gave and the one that it last
  committed. ([ADR-0145](../../adr/0145-text-edited.md))
- **A program that holds an `f32` says so,** by `Element::single_precision`: the field then shows `0.1`, not
  `0.10000000149011612`. uwui never guesses it from the number, which would shorten an `f64`.
  ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md))

### Secrets

- **A secret, as a password, has a field of its own,** of one line, `Element::secret_field`. It draws a mask, one character
  for each that is typed, the caret and the selection placed on it. What is typed is never drawn: a capture shows the mask
  alone.
  ([ADR-0319](../../adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md))
- **The program reads its text, as any field's.** A screen reader reads its role and its mask, and may set it, being the
  person's own. An agent reads its role and no value, and may not set it.
  ([ADR-0319](../../adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md))
- **It is never copied nor cut, and has no undo.** The questions that a host asks about [the text around the
  caret](host-api.md) get nothing, even once the field became an ordinary one.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0319](../../adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md),
  [ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **No log holds what is typed, in any field:** neither a key's text, nor an input method's, nor the value that a screen
  reader sets. What writes the log cannot know which field is a secret.
  ([ADR-0319](../../adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md))

## Decided, not built

### With uwui's first stage

- **What a person types wins.** Another text that the program gives while they type applies at once only if it answers [their
  own act](agent-acts.md) and they typed nothing since, as when a message sent empties its field. Else it *waits*, and what an
  input method composes goes on: the program is told once of each that waits, `ActionKind::Waits`, and the field shows a mark.
  Until then, a new text replaces what is being typed, and the field's undo goes.
  ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **The person settles what waits:** to commit keeps their text and drops it; to give up shows it. The program takes it back,
  without a word, by giving the first text again.
  ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **Escape gives up, in a *value*:** a field of numbers, or one of a single line that the program declares so, as a name. If
  its text was changed, a first Escape gives back the text before, and closes no [layer](layers.md); the next goes on. Ctrl+Z
  brings back what was given up. This action, `revert`, is the person's alone.
  ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **In a message, a long text or a search,** a press on the mark takes what waits. Escape does as it does in every field until
  then: it closes a layer, else it reaches the program as `Intent::Cancel`, the text unchanged.
  ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **A program that refuses a value says so,** `Ui::refuse`: the field shows again what the program holds.
  ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **`Committed` says why:** Enter, the focus that left, a layer that closed, an entry of a list gone. A chat sends its message
  on Enter alone.
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))

### Later

- **A type for secrets, `Secret`,** at a later stage of uwui, unless
  [M6d.10b](../../stage-6d.md#m6d10b--uwuis-first-stage-planned) brings it sooner. Its copies share one text, it prints as a
  mask, and its memory is wiped. The program is given it, never a plain text, and reads it by one explicit call. Until then a
  secret stays in memory, and an action printed shows it.
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md),
  [ADR-0403](../../adr/0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md))
- **The person alone shows a secret** of that type, by a button that no agent can press. A screen reader then reads it; an
  agent does not, nor does its capture hold it. Until then, a program shows a secret by an ordinary field in its place, which
  agents and captures read.
  ([ADR-0403](../../adr/0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md))
- **The system's keyring keeps secrets:** no milestone brings it yet. ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **A longest text for a field,** set by the program and counted in characters as a person sees them, the cut told to the
  person, with a milestone of its own on what a huge text costs. Until then a field takes any length.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))

## See also

- [The clipboard](clipboard.md)
- [A widget, uwui's or a program's](widgets.md): the units and the drags of a field of numbers
- [The tree of elements](tree.md): a row kept while a person types in it
- [What an agent's act may do beside a person](agent-acts.md)
