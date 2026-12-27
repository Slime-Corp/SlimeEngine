# 0405. What fails in uwui: a signal gone, a widget that panics, a `Ui` dropped whole

- Status: Accepted; supersedes in part
  [0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md) (a panic while dropping,
  and whether a move of an interactive box is known)
- Date: 2026-12-27

## Context

Yuna, the owner's compositor, holds interfaces of uwui's in its own process: a fault in one must take neither the
others nor the session. ADR-0359 asked E1 that a `Ui` be dropped after a panic at any point, that nothing shared be
left half changed, that the renderer be made again without touching a `Ui`, and that a moved interactive box be known.
ADR-0205 left open what a signal does once its scope is gone.

## Decision

Follows from the prototype, within the contract that the owner adopted
([ADR-0401](0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md)).

**A signal whose scope is gone.** `get` panics, naming where the signal was made and where it was read. `try_get`
gives none: the call for a task that may outlive its view. A late write is dropped with a message.

**A panic in a widget is caught by the host,** never by uwui. The `Ui` is then only dropped. uwui drops each state,
each description and each signal in a catch of its own, and `Ui::close` gives how many panicked again. For this a
state never leaves the tree while a call runs, `unmount` included.

**Each `Ui` has its fonts.** What is drawn names the fonts that it is of, so that one renderer serves several
interfaces.

**The renderer is made again, or replaced,** without touching a `Ui`, which holds nothing of the GPU's.

**Every move of an interactive box is told,** by a number that changes when one moves, comes, goes, is enabled or not,
or when a root or a layer comes over it or leaves it: what starts ADR-0359's delay again.

**A `Ui` stays on the thread that made it,** for good: a promise of the contrary cannot be added after the 1.0.

## Alternatives considered

- **The last value of a signal gone:** no panic, but the fault is hidden.
- **What is left after a second panic leaked whole,** as ADR-0359 had it: simple, but a widget's fault keeps the
  memory and the tasks of all.
- **uwui catches the panic and goes on without the widget:** its state may be half changed, and what others made of it
  too.

## Consequences

- *Not contained:* a state that holds two values that both panic as they go; a program built to abort at a panic; what
  ADR-0359 already names.
- What only draws over a box, in the box's own root, is not told.
- What a set of the system's fonts for each interface costs is not measured.

## Validation and reconsideration

Tried: a signal gone, read and written; a panic at each of 491 calls in turn, each a second time with every state that
panics as it goes; the interface beside, with the same fonts, draws the same picture; a renderer made again gives the
same bytes. The panics of signals were counted by a call of their own, since the prototype's host holds them. Not
tried: within Yuna.
