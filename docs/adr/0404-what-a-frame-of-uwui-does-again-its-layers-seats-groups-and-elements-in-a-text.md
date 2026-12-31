# 0404. What a frame of uwui does again; its layers, seats, groups and elements in a text

- Status: Accepted; supersedes in part [0142](0142-input-and-focus.md) (the focus of a modal root) and
  [0150](0150-layers.md) (who opens a layer, what closes it, where the focus goes)
- Date: 2026-12-27

## Context

The contract of uwui's elements
([ADR-0401](0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
must leave room for a frame that does less, and hold the shapes that uwui's stages bring: long lists, layers, two
persons before one screen, slanted groups, elements in a line of text. Each was tried on E1's prototype.

## Decision

The owner's decision of 2026-12-27: *all* is *all but these*, what comes later included. The rest follows from the
prototype.

**The tree writes down what each call read,** its state, its style, a signal. What was read changed: that call is made
again, and no other. A live value is read once a frame, whoever asks. A check, on in tests, makes every call again and
compares. A signal read by its own `get` within a call is written down too. What a run of an effect makes, signals and
handlers, goes when it runs again.

**The meaning is computed from the tree,** never from what was drawn, so that a drawing kept from one frame to the
next takes nothing from a screen reader. No drawing is kept yet; the contract leaves room for it.

**What a frame sends is bounded by what shows,** one item for each box, shadow, gradient, image and glyph that shows,
whatever the tree holds: 3,234 on the benchmarks' tree of 12,488 elements, where one element that moves is the only
one drawn again.

**The tree is to hold the graph of its signals:** a signal of another tree's is an error, not another value.

**A list of rows of any height** keeps in place, to the pixel, what the person looks at, while heights above are
corrected.

**What is chosen in a list is uwui's own closed type:** *these keys*, or *all but these*.

- *All* means the whole list, what is not loaded and what comes later too. The program that acts on it, an *Add to
  playlist*, must take *all but*.
- *All* is of the list as it was filtered: another filter chooses nothing.
- What the person left out stays left out, though it leaves the list and comes back.
- It is the person's alone to ask.

**A layer is a child of the element that opens it,** a program's as a widget's, and closes with it. It is placed as
ADR-0150 says, beside an element, at a point or floating, or at the top of the window.

- Escape closes it. So does a press outside, unless it is *modal*: it then keeps the press, and nobody is told. The
  press on what opened it is that element's.
- Its owner is told that it closed; it stays closed until a build gives it no more. One declared to *ask first* stays,
  its owner told.
- As it opens, it takes the focus only if declared to, a modal one too; never when an agent caused it, nor from a
  person who types.
- As it closes, the focus goes back to what had it, else to its owner, unless the person moved it.
- It keeps its meaning and its owner's row, though that row scrolls out of view.
- A floating panel keeps [ADR-0154](0154-floating-panels-and-held-keys.md)'s rule: it takes no focus and gives none
  back.
- In a menu, the keys, the pointer and submenus do as ADR-0150 says.

**Each person has a *seat*:** a focus, a pointer, modal windows, a text under way, made by the host of its keyboards,
pointers and gamepads. A root belongs to one seat, its layers follow, and another's input does nothing there. An agent
moves the focus of the seat whose root holds the element that it names, unless that person types. A program with one
seat sees nothing of this.

**A group slanted or cut by a shape** is placed after the layout: moving it lays out and draws nothing again. A widget
reads the pointer in its own coordinates; outside the shape there is no press. A mask that only fades stops nothing.
Screen readers and layers beside it get the straight box around.

**An element in a line of text** is one character, U+FFFC, whose room is the element's. Erasing takes it whole, an
input method sees one character; the same character typed, pasted or given by an agent names no element.

## Alternatives considered

- **What is chosen, as the keys known at that moment:** nothing is added later, but what is not loaded is forgotten
  without a word, and 100,000 keys take 15 ms.
- **`get` that panics within a call,** proposed at first: a helper that reads a signal would close an interface;
  writing it down forgets nothing.
- **A set of dependencies declared by each widget:** faster to check, but one forgotten shows an old value.
- **Two persons on one focus:** a gamepad would take the other's.

## Consequences

- A widget whose state changed is measured again, though its size may not depend on it.
- On an element that moves alone, the walks over the tree and the unchanged part of the list, sent again, are most of
  the frame: what to save first, later
  ([figures](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#an-indicator-that-moves)).
- **Each way of drawing of [ADR-0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) gives three
  things more:** a group turned about its middle, a group cut by a shape, and glyphs that say whose fonts they are of.
- In a list of 100,000 rows, choosing all takes under 1 ms; from the first to the last, Shift and End, 25 to 29 ms,
  some seven images at 240 Hz late on one gesture
  ([figures](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#a-feed-of-100000-rows-of-uneven-heights)).
  Ranges beside the keys would save it: uwui's own type, so without a break.
- *Limits of the prototype,* for uwui's stages to take up: a thin line between two slanted boxes that touch; a group
  within a group cut by the straight box around the outer shape; one palette of commands for a `Ui`; screen readers
  follow the seat that acted last; the first seat gives an agent the person's consent; the wheel scrolls a slanted
  list as if it were straight; an element does not go through the clipboard.

## Validation and reconsideration

Tried by tests: what each call read, the feed, *all but these*, layers beside an element or at the top, seats, groups
turned and cut, elements in a text. The items are counted on one tree.

Not tried:

- that a call is made again only if what it read changed: the check compares the results, it does not count the calls;
- the graph held by the tree, which the prototype's host holds; a `get` written down; a live value;
- a filter that changes under *all*; a layer at a point or floating; a mask that only fades; a drag held at an edge,
  which scrolls;
- a frame timed with two seats, a view shown twice, a group turned or an element in a text;
- a real gamepad, input method or screen reader.

If *all but* asks too much of programs whose servers know only lists of keys, the program may ask for the keys of what
is loaded.
