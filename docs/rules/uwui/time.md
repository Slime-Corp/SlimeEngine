# The time that motion reads

Concerns: `crates/uwui-types/src/time.rs`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

Which clock uwui's motion, its waits and its events read, and what a paused game holds. The types are `uwui::time`'s, from the
crate `uwui-types`. The *host* is what runs the interface: [uwui's desktop host](desktop.md), or
[the engine](../engine/engine-host.md).

## The host's clock

- **One clock for every time that a host gives,** which goes on while the machine sleeps: a reminder set for ten minutes ends
  ten minutes later, sleep or not. A time that the platform gives on a clock that stops meanwhile is converted, the time slept
  added. The web, to come, has the browser's clock, whatever it counts.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **What waits still ends on time after a sleep:** the host's own wait follows that clock, or is armed again as
  [the system resumes](resume.md). The engine's, on the library winit, still ends late ([known debt](../../debt.md)).
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **Two types that cannot be mixed:** `Instant`, a time of the host's clock, and `RootTime`, one of a root's, in whole nanoseconds;
  the gap between two is a `Duration`. A float is made from a gap alone, never from a time: in `f32`, seconds go by steps of
  7.8 ms after a day. ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **Never `std::time::Instant`** for these times: it stops while Linux or macOS sleeps, and it panics on the web.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))

## A frame's time

- **Motion reads when its frame shows,** not when it starts: it then moves by the display's even steps, not by the program's
  wakes. The host gives that time, and where it comes from, before each frame (`Ui::set_frame_shown`).
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **The host gives the best time that it can read:** the refresh at which the image should show, predicted from when the last ones
  did; else the platform's last signal plus whole periods of the display, never added up from frame to frame; else the frame's
  start, as [the engine](../engine/engine-host.md) does. In a test, the time that the test gives.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md),
  [ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md))
- **Each *target*, a window or an image drawn into, has its own time,** read by all that follows the host's clock there. What
  waits, as a tooltip or a notification's end, reads the latest time given, of any frame or event. Neither time goes back.
  ([ADR-0258](../../adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md))
- **A root or a layer moved to another target ends its transitions at once:** they were placed on the time of the one it left.
  ([ADR-0258](../../adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md))
- **Motion is where the clock puts it,** worked out from its start at each frame, never moved on step by step. A late frame shows it
  further on, and a window shown again shows it ended: nothing is held back.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **A transition starts at the time of its first frame,** not at that of the input that caused it, so that its first step shows.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **What waits only to change the drawing wakes nothing while its window does not show,** and applies at its next frame; but for a
  window that a screen reader reads, which wakes for it.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md),
  [ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))

## An event's time

- **Each input event carries when it came,** on the host's clock, and where that time comes from: the platform's own time where it
  gives one, else its reception, as in the engine. Times on another clock keep the gaps between them: the whole is placed by the
  least gap between an event and its reception over a sliding window, never after its reception, and anew as the system resumes.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md),
  [ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))

## A root's clock

- **A host may give a root a clock of its own,** a time and a speed at each frame (`Ui::set_root_clock`): 1 for the host's pace, 0
  for a pause. Else the root follows the host's. A game gives the game time that the frame shows, between its last two steps as
  its world is drawn. The engine gives none yet: no game's interface runs on uwui.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md), [ADR-0251](../../adr/0251-the-engines-host-clock-and-its-times.md))
- **What answers a person follows the host's clock, always:** the transitions of the states `Hovered`, `Pressed` and
  `FocusVisible`, and uwui's own timings: tooltips, submenus, the caret, scrolling, double clicks and long presses,
  notifications, the waiting bar. A slowed game's interface still answers the pointer.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **All else follows the root's clock,** as the other transitions of its styles. While its speed is 0, they hold where they are and
  ask for no frame. ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md),
  [ADR-0251](../../adr/0251-the-engines-host-clock-and-its-times.md))
- **A layer follows the clock of the root that it opens over:** a menu of a paused game's interface holds with the game.
  ([ADR-0251](../../adr/0251-the-engines-host-clock-and-its-times.md))
- **What runs during a pause is a root of its own,** on the host's clock, beside the game's in the same window: a pause menu, a
  dialog over the paused game. ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **A root's clock that goes back,** as when a save is loaded, or the first one given to a root, ends no transition: each goes on
  from how far it had gone. ([ADR-0251](../../adr/0251-the-engines-host-clock-and-its-times.md))

## Not built yet

### With uwui's first stage

- **A task's timer** ends when its clock, the host's or its root's, reaches its deadline; never while that root is paused. The
  host wakes for it without a frame, in a hidden window too, as for [any task that wakes](state.md); a frame follows only if what
  it changes shows. A host promises only the first wake that its platform allows. Until then, uwui asks for frames alone.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md), [ADR-0251](../../adr/0251-the-engines-host-clock-and-its-times.md))
- **What code reads:** `now()`, the host's present time; `shown_at(root)`, when that root's frame shows, or its next one; and
  `next_frame()`, awaited by a task that must run at each frame. None is a signal: code would run at each frame of a motion.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **The time of day comes from the host:** the civil time, the zone's name, its offset from UTC and its next change. A clock on
  screen follows one timer, which ends at the next second or minute of that time, read again at each tick, as the system
  resumes, and as it tells that its clock or its zone changed. It rests while its root does not show. Formats and the
  rules of zones are not the host's.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))

### Later

- **Motion that goes on from the input's own,** a fling or a drag let go, starts at the input's time and place, with its speed, so
  that it never jumps back: at uwui's [Stage 5](stages.md).
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Better times of frames,** each with the host that reads it: the one that Apple's systems and Android give ahead; one that the
  host asks for, taken as the earliest, not as a promise; on a display whose rate varies, the frame's start plus the time that
  recent frames took to show, never sooner than one refresh after the last. ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **Motion in step with sound** reads the sound's clock at the frame's time; no milestone brings it yet.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))

## See also

- [When uwui's desktop host draws](frames.md)
- [Motion and effects at their lowest cost](motion.md): how often a motion asks for a frame
- [The time of a frame and of a game](../engine/time.md)
