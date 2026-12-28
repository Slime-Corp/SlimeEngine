# 0397. Screen readers in uwui's desktop host: AccessKit's adapters in the layer, always there

- Status: Accepted; amends [0146](0146-screen-readers.md) (uwui's own host holds the adapters without a
  feature), [0187](0187-a-hidden-window-at-rest.md) and [0227](0227-the-time-that-motion-reads.md) (what a
  hidden window draws, and wakes for, while a screen reader reads it)
- Date: 2026-12-26

## Context

The engine's windows are read by screen readers through winit and `accesskit_winit`, behind a feature
([ADR-0146](0146-screen-readers.md)). uwui's desktop host speaks each platform itself, through its
layer `uwui-windowing`, which gave screen readers nothing. AccessKit has an adapter for each service:
`accesskit_unix` for AT-SPI, on Wayland and X11, and `accesskit_windows` for UI Automation. They ask
different things of a program:

- **Windows asks at any time.** `WM_GETOBJECT` comes to the window's procedure, within the layer's own
  calls or a loop of Windows', before the first frame too. The adapter must be made before the window
  shows, and go before it is destroyed.
- **Linux asks from a thread of the adapter's**, which holds a lock as it does.
- **AccessKit panics** where an update given to an adapter that waits for a whole tree is not one, and
  where Windows refuses an event ([its issue 912](https://github.com/AccessKit/accesskit/issues/912)).
- **A hidden window draws nothing** ([ADR-0187](0187-a-hidden-window-at-rest.md)), and only a frame lays
  the interface out. A person who turns the screen off and listens would hear nothing of what they do.

The cost of the adapters, always there, was measured before the choice
([`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#m6d8d-screen-readers-in-uwuis-desktop-host)): no time at start that
a run can tell, no wake at rest, up to 2 MB of memory, 4 MB of program on Linux.

## Decision

The owner's decisions of 2026-12-26 are the first, the fourth and the fifth.

1. **The adapters are always there**, without a cargo feature: an application on uwui is readable without
   its author asking for it.
2. **They live in the layer.** `uwui-windowing` depends on `accesskit` and on both adapters, and gives the
   host two things: what readers asked of a window (`WindowHappened::reader`) and `Layer::update_reader`.
   `uwui-desktop` translates, through `uwui-accesskit`, and names no adapter.
3. **The layer answers alone, the host at its next turn.** What a reader asks is kept and the loop woken;
   until the host gives the tree, the adapter shows a window that holds nothing on Windows, and none on
   Linux. No borrow and no lock of the layer's is held as an adapter is called. Where AccessKit panics,
   the program goes on, and the log tells it once: in any call on Linux, as an event is announced on
   Windows, where an update that the host made wrong still ends the run.
4. **A hidden window that is read draws within a bound.** Each ask from outside, a reader's above all, is
   worth up to three frames, 100 ms apart, while the interface needs one; the times that the interface
   waits for, a notification's end, wake it. Then it rests, an endless motion in it or not.
5. **The question about an agent is said at once.** The prompt's first line is an alert, *An agent asks to
   drive* the program, by its name; the names that the agent gives itself are read after it, never announced.
6. **What a reader does is the person's act**, done after the turn's input and before the agents' requests,
   so that an answer or a *Detach* holds for what an agent asks at the same turn. It carries the host's time,
   in the engine's host too: at rest, no frame has told it, and an element guarded for its first half second
   would refuse the reader for ever.

## Alternatives considered

- **A cargo feature**, on or off by default: less to build, but programs that no one can read, by an
  oversight of their author's.
- **The adapters in the host:** it would need the window before it shows and a hook in its procedure, and
  would speak platforms.
- **The tree given within `WM_GETOBJECT`:** the first answer whole, but the host run within any call of
  Windows'. `accesskit_winit`, which Narrator and NVDA read, answers as decided here.
- **A hidden window that draws as long as something moves:** simpler to say, but an endless motion would
  then draw ten times a second for ever.
- **The agent's name in the announcement:** more told at once, by a text that the agent chooses.

## Consequences

- Every application on uwui's host builds the adapters: 67 more crates on Linux, 4 on Windows.
- Three advisories on unmaintained crates of zbus 5 now concern each of them, no longer the examples alone.
- macOS' layer has no adapter yet.
- The limits that come from AccessKit are in [`debt.md`](../debt.md), *Screen readers*.

## Validation and reconsideration

On Linux, `scripts/screen-reader-check.sh application` reads and uses the example through AT-SPI, in Yuna in
CI and in each compositor of the series by hand. On Windows, the tests `screen_readers::` of `uwui-desktop`
do through UI Automation, in CI. Orca and Narrator are the owner's to try. Another decision is justified if
the adapters cost a wake at rest, or a start that a measure can tell.
