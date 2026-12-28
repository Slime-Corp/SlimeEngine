# The window's frame and uwui's bar

Concerns: `crates/uwui`, `crates/uwui-desktop`, `crates/uwui-windowing`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Who draws a window's *frame*: its bar, its shadow and the edges that resize it; what a press there does; the shape that it gives
the window. The crate `uwui` draws it (`Ui::set_window_frame`) for its *host*, `uwui-desktop`, which reaches the system through a
*platform layer*, `uwui-windowing`. On Windows, the system shapes the window and acts on its bar, all but the buttons: [a page of
its own](windows-bar.md) tells it.

## The bar

- **uwui draws the bar where the platform draws none,** and only there: on Windows; on Wayland, where the compositor does not
  offer to draw it (by the protocol xdg-decoration), as GNOME's, or leaves it to the window. X11's window manager and macOS draw
  theirs. ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md),
  [ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **The program does nothing for it,** nor places it: one that forgot it would have none. The host tells uwui the title, the
  window's states and what the platform allows.
  ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **It holds** the title in its middle and, at its end, the buttons that the platform allows, in a fixed order: minimize,
  maximize, close; mirrored from right to left. A window in full screen has no bar.
  ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **It is 36 logical pixels high** (`BAR_HEIGHT`), under any theme. The sizes that a program asks are its content's, on every
  platform: the platform layer adds the bar's height where uwui draws it.
  ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **It stands apart from the program's interface,** in a tree of elements of uwui's own, the lowest of the window. No modal root
  stops it; it takes no focus; Tab and F6 never reach it. A [layer](layers.md) over it takes the points that its box holds, but a
  tooltip. ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **A host that draws views into a window's image before uwui's canvas gives that window no frame:** uwui, which clears the image
  where it draws the window, would erase them.
  ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))

## What a press does

- **On the caption,** the bar outside its buttons, a drag past the usual threshold moves the window, a double click maximizes or
  restores it, and a secondary press asks the platform's menu of the window.
  ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **On an edge,** a press resizes the window at once. A window maximized or in full screen has none, nor has a tiled side.
  ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **On a button,** the primary press acts on its release over it; any other does nothing. Closing is asked of the application, as
  by the platform's own button.
  ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **The host serves a move at once,** while the button is held, as Wayland needs. Once a move, a resize or the menu is asked, uwui
  gives the press up: its release may never come, and asks nothing if it does.
  ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))

## The window's shape

- **uwui's frame decides the shape,** its margins and its corners, from its look and what the host told. The platform layer
  applies it and decides nothing: the shadow and the margin that holds it are decided in one place.
  ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))
- **The margins lie around the window, within its image,** and hold its shadow and its edges. Each is as wide as the shadow
  reaches, the window active or not, and at least as the edges reach. A window maximized or in full screen has none, nor has a
  tiled side. A press beyond the edges' reach passes to what lies behind.
  ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))
- **Nothing but the frame's shadow is drawn there.** The program's roots, every layer and what dims the window under a dialog are
  cut at the window's sides and rounded corners.
  ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))
- **The four corners are rounded** by the look's radius; one with a side tiled, maximized or in full screen is square.
  ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))
- **A *solid* frame has no margins, shadow nor rounded corners;** its edges are a band of four logical pixels of the window's own.
  The frame is solid under the person's [less transparency](preferences.md); on the lowest tier, where the processor draws for
  want of a GPU; and while the window has no surface that offers premultiplied alpha. The host tells uwui whenever these last two
  change. ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md),
  [ADR-0332](../../adr/0332-the-frames-shadow-forced-by-a-variable-of-the-environment-its-pixels-read-on-westons-screen.md))
- **The program has no say in it.** `UWUI_FRAME_SHADOW`, a variable of the environment neither empty nor `0`, keeps the shadow on
  the lowest tier: for tests, and for a person who wants it. The host reads it as it starts and says so in its log.
  ([ADR-0332](../../adr/0332-the-frames-shadow-forced-by-a-variable-of-the-environment-its-pixels-read-on-westons-screen.md))
- **The shape goes with the image drawn for it.** The host gives it before each image is drawn (`Layer::set_shape`). On Wayland,
  the window's geometry, the image's scale and size, and the opaque and input regions go just before the present, in that image's
  commit, not as a new size is acknowledged.
  ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md),
  [ADR-0332](../../adr/0332-the-frames-shadow-forced-by-a-variable-of-the-environment-its-pixels-read-on-westons-screen.md))
- **The surface has alpha only while the window has margins or rounded corners,** through a lost device and a surface made again
  too. ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))

## Checking a change

- **Only Mutter, GNOME's compositor, shows uwui's frame in CI,** in [the series](../engine/compositors.md); `scripts/check.sh`
  never does, as Yuna leaves a program no frame of its own. The shadow's pixels are tested where uwui draws them, by
  `uwui-render`'s test `drawing`. ([ADR-0337](../../adr/0337-yuna-in-westons-place.md))

## Not built yet

The first four are [asked of uwui](../../uwui-needs.md), whose plan says when; until then, all of the above holds.

- **A program fills the bar's free place,** from its start to the buttons, and gives the bar's height with it. The bar, its
  buttons, its edges and its moves stay uwui's, so that no program can be without them. One that gives nothing keeps today's bar.
  ([ADR-0376](../../adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md))
- **A point on a control of the program is the interface's;** any other of the bar is the caption's. uwui keeps a part of the
  caption beside its buttons, which the program cannot cover: a window can always be moved.
  ([ADR-0376](../../adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md))
- **The program's controls belong to its interface:** Tab and F6 reach them, a modal root stops them. The window's buttons stay
  reached by neither, and stopped by nothing. In full screen, they go, and what the program gave stays.
  ([ADR-0376](../../adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md))
- **Where the platform draws the bar,** what the program gave stands at the top of its content: it writes one bar and does not ask
  which case it is in. On macOS, its menus go to the system's bar once uwui puts a program's own commands there; until then, one
  button of the bar holds them. [macOS's own milestone](../../plan/m6d.7d4.md) settles whether the
  rest shares the place of the system's three buttons.
  ([ADR-0376](../../adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md))
- **The desktop's own order of the buttons,** GNOME's setting, replaces the fixed one at uwui's first stage, with the desktop's
  other settings. ([ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md),
  [ADR-0380](../../adr/0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md))

## See also

- [The host's API](host-api.md): `Ui::point_kind`, what a point of a window is
- [Roots, targets, their sizes](targets.md): what fills the window below the bar
- [Who lets an agent in](agent-rights.md): the mark of agents, whose place a program may reserve in its bar
