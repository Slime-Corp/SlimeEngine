# The tree of elements: keys, layout, lists, what a frame does again

Concerns: `crates/uwui/src/tree.rs`, `crates/uwui/src/tree`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

An interface is a tree of *elements*, boxes, texts, buttons, that lasts from one frame to the next. How a program builds it, what
keeps an element itself from one build to the next, how it is laid out, and what a frame does again. The code is `uwui::tree`.

## Elements and their keys

- **There is one tree, uwui's own.** Its elements are not entities of a game's world: an interface goes on while the game is paused, and
  is never saved. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md))
- **A key names an element among its siblings,** a name or a number that whoever builds it gives. The keys from below the root down
  to an element are its *path*, by which agents, tests and saved layouts name it. Two siblings of one key panic: a bug of the
  program's. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md), [ADR-0140](../../adr/0140-the-tree-of-elements.md))
- **An element is kept while its key and its kind stay the same.** Built again so, it keeps its state and its scroll, and takes its
  new description. Of another kind, it is removed and another made; no longer given, it is removed. A [field](fields.md) that goes
  so first commits what was typed. ([ADR-0140](../../adr/0140-the-tree-of-elements.md))

## What runs a builder

- **A builder runs again only for a reason:** the *revision*, a number that `Ui::build` takes and that the program moves when what the
  builder reads changes; a list below that shows rows not built yet; another [tab](../../adr/README.md#topics-without-a-page) chosen in a bar that it made.
  ([ADR-0140](../../adr/0140-the-tree-of-elements.md), [ADR-0148](../../adr/0148-widgets.md))
- **A panel stands in a slot** (`Children::add_slot`): an element whose children a builder of its own gives, by its own revision, and
  that is kept as it is when its parent is built again. ([ADR-0140](../../adr/0140-the-tree-of-elements.md))

## Layout

- **taffy, a library of layout, works on uwui's own tree,** by CSS's flexbox and grid. There is no second tree to keep in step, and no
  type of taffy's leaves `uwui`. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0140](../../adr/0140-the-tree-of-elements.md))
- **No element is placed out of its parent's flow.** One that covers another shares its cell of a grid; what opens over the interface
  is a [layer](layers.md). ([ADR-0140](../../adr/0140-the-tree-of-elements.md))
- **Styles are in logical pixels, the layout in the screen's.** Each style is converted, at the scale of the window, before taffy reads
  it: boxes, borders and clips fall on whole pixels at every scale, and a text is measured at the scale that it is drawn at.
  ([ADR-0140](../../adr/0140-the-tree-of-elements.md), [ADR-0149](../../adr/0149-the-looks-foundations.md))
- **Sides are the *start* and the *end* of a line,** not left and right. A root whose lines run from right to left is laid out from
  left to right, then mirrored whole, corners and shadows too. A text keeps its own direction within its box.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md), [ADR-0140](../../adr/0140-the-tree-of-elements.md))
- **A scroll lays nothing out again.** It places again what lies below the box that scrolled, by whole pixels of the screen, never past
  the content, which is cut inside the box's border. ([ADR-0140](../../adr/0140-the-tree-of-elements.md))

## Lists

- **A list builds and lays out only the rows that show,** each alone, at the list's width and at one height for all. A row's key is its
  number, which places it. ([ADR-0140](../../adr/0140-the-tree-of-elements.md))
- **A long list goes in a slot.** Its frames then cost what it shows, and a change in its rows lays nothing else out again. A list
  made with its panel builds the whole panel again whenever other rows show.
  ([ADR-0140](../../adr/0140-the-tree-of-elements.md))

## What a frame does again

- **Each element marks what changed in it:** its style, its layout, its drawing, its meaning for screen readers and agents. A frame
  redoes that alone. A change of layout also marks the elements above, up to the root, or to the list for what a row holds. Where
  nothing changed, the frame only gathers what each element drew before.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md), [ADR-0140](../../adr/0140-the-tree-of-elements.md))

## Not built yet

All of it comes with uwui's Stage 1, but for what
[its roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages) gives to a later stage. Until then, all of the
above holds.
([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))

### Keys that follow what is shown

- **A key names the entry shown, not its place.** Scroll, selection, caret, undo, composition and focus follow it as rows move. A song
  twice in a playlist is two entries. Until then, what a person types stays at the row's number.
  ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **Two equal keys stop nothing.** The second is shown under its key and its rank; a message, in every build, names the key and the
  list. ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **A row where a person is busy is *held*:** it has the focus, a drag or an open layer. It stays though it scrolls away, is filtered
  out or leaves the data. A key pressed while it is out of view brings it back; Enter or Space then presses nothing. Once its entry
  has left, what it commits says so, and an agent is refused in it.
  ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **The program tells two things:** `let_go`, when the person removes an entry, whose row then goes at once; `rekey(old, new)`, when an
  entry changes its key, before the build that gives the new one.
  ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **Every other row that leaves drops its state,** and no element takes its state from one parent to another: the program keeps what
  must last. ([ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))

### What is built and done again

- **`Ui::build` closes to programs** in Stage 1. A root's builder is the program's view, given once: [signals](state.md) then change what it shows.
  The engine's editor keeps its uwui until [its port](../engine/following.md).
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **Where the elements themselves depend on a signal,** a program adds `Children::live(key, element, builder)`. The builder runs again
  each time a signal that it read changes; a list's, when other rows show too. The first builder given is kept as long as the child
  stays: changes come to it by signals, never by the values that a later builder captured.
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **The tree writes down what each call of a [widget](../../adr/README.md#topics-without-a-page) read,** to measure, draw or give its meaning: its state, its style, a
  signal. When that changed, the call is made again, and no other. A check, on in tests, makes every call again and compares.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))

### Longer lists

- **Rows may have any height.** While the heights above are corrected, what the person looks at stays in place, to the pixel.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **What is chosen in a list has a type of uwui's, closed:** *these keys*, or *all but these*. *All*, which only the person may ask, is
  the whole list as it was filtered, with what is not loaded and what comes later: a program that acts on it, by an *Add to
  playlist*, must take *all but these*. Another filter chooses nothing. What the person left out stays out, though it leaves the
  list and comes back.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))

## See also

- [Roots and targets](targets.md): the size and the scale of a root
- [The canvas](canvas.md): what a frame sends to be drawn
- [uwui's budgets](budgets.md), a long list's among them
