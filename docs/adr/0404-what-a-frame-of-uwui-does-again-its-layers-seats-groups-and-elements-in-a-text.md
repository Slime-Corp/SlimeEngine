# 0404. What a frame of uwui does again; its layers, seats, groups and elements in a text

- Status: Accepted
- Date: 2026-12-27

## Context

The contract of uwui's elements ([ADR-0401](0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
must leave room for a frame that does less, and hold the shapes that uwui's stages bring: long lists, layers, two persons before one
screen, slanted groups, elements in a line of text. Each was tried on E1's prototype.

## Decision

The owner's decision of 2026-12-27 is what *all* means. The rest follows from the prototype.

**The tree writes down what each call read,** its state, its style, a signal. What was read changed: that call is made again, and no other. A
check, on in tests, makes every call again and compares. A signal read by its own `get` within a call is written down too.

**The meaning is computed from the tree,** never from what was drawn, so that a drawing kept from one frame to the next takes nothing from a
screen reader. No drawing is kept yet; the contract leaves room for it.

**What a frame sends is bounded by what shows,** one item for each box and image, one for each glyph, whatever the tree holds: 3,234 on the
editor's tree of 12,488 elements, where one element that moves is the only one drawn again.

**The tree holds the graph of its signals:** a signal of another tree's is an error, not another value.

**A list of rows of any height** keeps in place, to the pixel, what the person looks at, while heights above are corrected.

**What is chosen in a list is uwui's own closed type:** *these keys*, or *all but these*.

- *All* means the whole list, what is not loaded and what comes later too. The program that acts on it, an *Add to playlist*, must take *all but*.
- *All* is of the list as it was filtered: another filter chooses nothing.
- It is the person's alone to ask.

**A layer is a child of the element that opens it.** It closes with it. Escape and a press outside close it and tell its owner, unless
declared to ask first; closed so, it stays closed until a build gives it no more. The press on what opened it is that element's. It gives
the focus back to what had it, unless the person moved it.

**Each person has a *seat*:** a focus, a pointer, modal windows, a text under way, made by the host of its keyboards, pointers and gamepads. A
root belongs to one seat, its layers follow, and another's input does nothing there. An agent moves the focus of the seat whose root holds the
element that it names. A program with one seat sees nothing of this.

**A group slanted or cut by a shape** is placed after the layout: moving it lays out and draws nothing again. A widget reads the pointer in its own
coordinates; outside the shape there is no press. A mask that only fades stops nothing. Screen readers and layers beside it get the straight box around.

**An element in a line of text** is one character, U+FFFC, whose room is the element's. Erasing takes it whole, an input method sees one character;
the same character typed, pasted or given by an agent names no element.

## Alternatives considered

- **What is chosen, as the keys known at that moment:** nothing is added later, but what is not loaded is forgotten without a word, and
  100,000 keys take 15 ms.
- **`get` that panics within a call,** proposed at first: a helper that reads a signal would close an interface; writing it down forgets nothing.
- **A set of dependencies declared by each widget:** faster to check, but one forgotten shows an old value.
- **Two persons on one focus:** a gamepad would take the other's.

## Consequences

- A widget whose state changed is measured again, though its size may not depend on it.
- On an element that moves alone, the walks over the tree and the unchanged part of the list, sent again, are most of the frame: what to save
  first, later ([figures](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#an-indicator-that-moves)).
- **Each way of drawing of [ADR-0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) gives three things more:** a group turned about
  its middle, a group cut by a shape, and glyphs that say whose fonts they are of.
- In a list of 100,000 rows, choosing all takes under 1 ms; from the first to the last, Shift and End, 25 to 29 ms, some seven images at 240 Hz late on
  one gesture ([figures](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#a-feed-of-100000-rows-of-uneven-heights)). Ranges beside the keys
  would save it: uwui's own type, so without a break.
- *Limits of the prototype,* for uwui's stages to take up: a thin line between two slanted boxes that touch; a group within a group cut by the
  straight box around the outer shape; one palette of commands for a `Ui`; screen readers follow the seat that acted last; an element does not go
  through the clipboard.

## Validation and reconsideration

Tried: all of it by tests, but a signal of another tree refused, a `get` written down, a filter that changes under *all*, a real gamepad, input
method or screen reader. The items are counted on one tree. If *all but* asks too much of programs whose servers know only lists of keys, the
program may ask for the keys of what is loaded.
