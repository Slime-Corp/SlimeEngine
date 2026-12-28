# uwui-types

The types that uwui's core, `uwui`, shares with what stands beside or below it: with the layer over
each system's windows, `uwui-windowing`, which knows nothing of the interface, and with a host's own
platform layer, as the engine's `slime-platform`. `uwui` gives its modules again, `uwui::input` and
`uwui::time`: what names `uwui` names this crate no more
([ADR-0407](../../docs/adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)).

## Role

**It holds the types that the core shares with a crate built without it, and nothing else.** A type
that the core alone reads belongs to the core.

- `input`: a person's input, without a windowing library
  (`docs/adr/0142-input-and-focus.md`, `docs/adr/0145-text-edited.md`).
  - `KeyEvent` is a key going down or up: its position, `KeyCode`, what it means, `Key`, which names
    a `NamedKey` or holds a character, the text it produces, and whether it repeats.
  - `Modifiers`, `MouseButton`, `ButtonState` and `ScrollDelta`: the modifier keys held, a mouse
    button, whether a key or a button went down or up, and how far the wheel scrolled.
  - `Pointer`: which pointer an event comes from, the mouse, a finger or a stylus, by its
    `PointerId`, the mouse's 0, and its `PointerDevice`, a stylus with its pressure and tilt.
  - `Ime`: what an input method does while the person composes text through it, the text being
    composed, then the text committed. `CursorShape`: the pointer's shapes, which the interface asks
    for and the window shows.
- `time`: the host's clock, when each event came and each frame shows, and each root's clock
  (`docs/adr/0227-the-time-that-motion-reads.md`).
  - `Instant`, a time of the host's clock, and `RootTime`, of a root's clock, in whole nanoseconds,
    which cannot be mixed; a gap between two is a `Duration`.
  - `EventTime` and its `EventSource`: when an input event came, and whether the platform stamped it,
    the host received it, or a test gave it.
  - `FrameShown` and its `FrameSource`: when a target's frame shows, and where that time comes from.
  - `RootClock`: a root's clock at a frame, its time and its speed.

The macros `for_each_key_code!` and `for_each_named_key!` list the names of the key codes and of the
named keys, once: the enumerations are declared from them, and a platform layer translates its
library's values by them. `KeyCode::name` and `KeyCode::from_name`, and `NamedKey`'s, give each as
text and back, as the tools of agents name keys.

## Entry points

The crate's rustdoc; programs read it through `uwui`.

## Depends on

Nothing but the standard library: its errors are written by hand.

## Must not

- Depend on another crate, its tests' included. `scripts/check.sh` checks it.
- Hold a type because it has no other place.
