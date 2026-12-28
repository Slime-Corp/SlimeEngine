# The system's resume and the session's end

Concerns: `crates/uwui-desktop/src/session.rs`, `crates/uwui-windowing/src/clock.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What uwui's desktop host, the crate `uwui-desktop`, tells an application when the machine wakes from a sleep, and when the person's
session ends: a restart, a shutdown, a log-off. Its [layer](desktop.md), `uwui-windowing`, hears both from the system.

## A resume

- **The program reads it among its actions,** as `ActionKind::Resumed`, with the time slept and without an element: what it holds of
  the world may be old.
  ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **Only a host tells one,** by `Ui::resumed`: `Ui::act` leaves out one that the program or an agent sends. The interface itself
  changes nothing, since what it waits for counts on [a clock that goes on during a sleep](time.md).
  ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **It comes before the turn's inputs and the application's step,** so that the program knows before it acts on any input. The host
  logs it too. ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **It counts as asked from outside:** a window that [holds its frames](frames.md) draws once its signal is late, since a signal asked
  before the sleep may never come.
  ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **The clocks tell it, and how long the sleep was:** how much more the host's clock went than one that stops during a sleep, read at
  each turn of the loop. A second or more tells a resume, once; less is not told, nor counted later. All of it is in one place,
  `clock.rs`.
  ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **The system's notice only turns the loop,** so that a window at rest learns of the resume at once. No timer wakes the loop to
  look. ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **On Linux, the kernel gives that notice,** without D-Bus or systemd: it cancels a timer of the loop's as the system resumes, or as
  someone sets the clock. A clock set turns the loop once and tells nothing. The notice never ends the run: where it cannot be armed,
  the log says so, and a resume is told at the next turn that something else starts. A sleep during which the kernel's clocks keep
  running, as in many virtual machines, is not told ([known debt](../../debt.md)).
  ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **On Windows, each window registers for the notices** of a suspend and of a resume: some machines tell a suspend to no other
  window. There alone, where Windows tells a resume and the clocks part by less than a second, the sleep is counted from Windows' last
  notice of a suspend, and is told from a second on. That notice is forgotten at each resume told, so that none is told twice or
  measured from an old suspend.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md))

## The session's end

- **On Windows and macOS, it is never held back,** and the application is not asked: no `App::close_requested`. One that refused could
  be ended all the same, without its `stop`, its work lost.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md),
  [ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **The host makes its last call within the system's own,** `Handler::session_ends`, once: it calls `App::stop`, the windows still open,
  and ends its [crash record](errors.md). The layer then ends the process at once, with the host's status. On Windows, no library's
  handler of a process's exit runs: one could wait for a thread that Windows already stopped.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md),
  [ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **On Windows, `stop` has five seconds:** Windows may then end the process, and what is not saved is lost.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md))
- **An end that comes during the host's own turn is logged,** and the system ends the process without `App::stop`.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md))
- **An installer that closes the program,** through Windows' Restart Manager, does not end the session: the run ends as after a close
  that the application allowed, `App::stop` called once the windows closed, then the application dropped.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md))
- **On macOS, the reason of the quit decides.** One that the system asks as it restarts, shuts down, logs off or quits every
  application is the session's end. Any other, as the Dock's, asks the application, which may keep its windows.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **On Linux, the layer makes no such call:** [a termination signal](desktop.md) asks the application.
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md),
  [ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md))

## Not built yet

- **macOS's own notice of a wake** comes through the same door, at
  [M6d.7d3](../../plan/m6d.7d3.md), after uwui's 1.0. Until then, a resume is told there at the
  next turn that something else starts, and a wait armed before the sleep ends late by its length ([known debt](../../debt.md)).
  ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **A suspend about to come, and memory that runs low,** are told to no program: each waits for its reader, a host on a phone. On
  Linux, logind tells a suspend, with a lock that delays it, if a program ever needs to save before one.
  ([ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md),
  [ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **An application that Windows starts again after an update** (`RegisterApplicationRestart`) is left for uwui's first stage.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md))

## See also

- [uwui's desktop host](desktop.md): an application's calls, what ends its run
- [Windows: windows held, covered, opened](windows.md): a session locked, a display off
- [Checks and CI](../engine/ci.md): the kernel's notice tested by a clock set, never on a person's machine
