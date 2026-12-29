# The engine's window, on winit

Concerns: `crates/slime-platform`, `crates/slime-app/src/windowed.rs`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

What the engine opens its window with, and what a change there must respect: the library behind it, the system's dialogs, the
mouse held. All of it is in `slime-platform`, which `slime-app` drives. uwui's desktop host has
[a windowing layer of its own](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/desktop.md).

## The library

- **winit, the library that opens windows and reads their events, is used in `slime-platform` alone.** So are those of the
  clipboard (arboard) and of the dialogs (rfd). None of their types is in the crate's API: to replace one changes no other crate.
  ([ADR-0011](../../adr/0011-windowing-with-winit.md), [ADR-0132](../../adr/0132-the-engines-ui-framework.md))
- **One standard passes on purpose:** `Window` implements the traits of `raw-window-handle`, by which a graphics library draws into
  a window that another library opened. ([ADR-0011](../../adr/0011-windowing-with-winit.md))
- **The system's libraries of windows are loaded as the program runs,** when it opens its window. A run without one needs none of
  them. ([ADR-0011](../../adr/0011-windowing-with-winit.md))
- **The title bar that winit draws has no title.** It draws one where the compositor draws none, as GNOME's; its text would bring
  `ttf-parser`, which no one maintains and which the dependency checks refuse. The title still shows in task switchers.
  ([ADR-0011](../../adr/0011-windowing-with-winit.md))
- **One window for each process.** A panel floats inside it, not in a window of its own, which Wayland cannot place, until
  [Stage 11](../../ROADMAP.md#stage-11--production-readiness--014-then-10).
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **One try for each process, even a failed one,** at winit's loop of events: a program that could not open its window cannot try
  again. ([ADR-0011](../../adr/0011-windowing-with-winit.md))

## The system's dialogs

- **A dialog never stops the loop.** `Window::choose_file` opens it on a thread of its own: the window goes on drawing, and tools
  are answered. What the person chose arrives as an event, `Event::FileChosen`.
  ([ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))
- **Every dialog is answered,** by no file where the person cancels, where the system can show none, or where rfd panics: the
  program never waits for ever. ([ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))

## The mouse held

- **To turn a camera, the program holds the cursor,** hidden, where it is (`Window::set_cursor_held`), and lets it go after. The
  mouse's own motion, `Event::RawMotion`, is told only meanwhile: read at any time, it would turn the camera as the cursor
  crosses the window, and wake a program at rest twice for each move.
  ([ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))
- **The window lets the cursor go as it loses the focus,** before the program hears of it: a program that forgot would keep the
  person's cursor hidden and trapped. ([ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))
- **Where the system refuses to hold it,** the cursor stays free, and the program tells the person. On Windows, winit takes
  for a mouse a pointer that gives positions rather than motion, as a virtual machine's: it is held, and the camera jumps
  ([known debt](../../debt.md)).
  ([ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))

## Not built yet

- **uwui's windowing layer takes winit's place** at [the engine's port onto uwui](following.md), on each platform once it
  passes the engine's tests of a window's life and its budget of pacing.
  `slime-platform` keeps its API and becomes a thin adapter. The held cursor and the raw motion go into the layer; what games
  alone need, as display modes, stays in `slime-platform`, built when a game asks.
  ([ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md))
- **winit 0.31,** once released and stable, and once AccessKit's adapter for screen readers takes it: a change to
  `slime-platform` alone. ([ADR-0011](../../adr/0011-windowing-with-winit.md),
  [ADR-0248](../../adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md))
- **Files dropped on the window** come at [M6c.7](../../plan/m6c.7.md) on Windows and X11, and with winit
  0.31 on Wayland, where the editor imports through its dialogs until then.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md))
- **A dialog to save a file under another name** opens the same way, at
  [M6c.6b](../../plan/m6c.6b.md).
  ([ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))
- **Gamepads (2026-12-29)** are read by [a part of the engine's own](independence.md#the-boundary), since winit gives none, at
  [M7.7](../../plan/m7.7.md).
  ([ADR-0011](../../adr/0011-windowing-with-winit.md),
  [ADR-0373](../../adr/0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md))

## See also

- [When the engine draws](frames.md): a window at rest, hidden or covered
- [The run](main-loop.md): how it starts, stops and fails
- [The engine, a host of uwui](engine-host.md): how the window's events reach the interface; its clipboard, its screen readers
- [The editor's program](editor-program.md): why an agent meets no dialog of the system
