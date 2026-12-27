# The series of headless compositors

The editor and *Hunna Wood* run in five compositors without a screen: Yuna, in which the project's
checks run, and the reference of each family, sway (wlroots), KWin (KDE), Mutter (GNOME), and X11
through Xvfb ([ADR-0195](adr/0195-a-series-of-headless-compositors.md),
[ADR-0240](adr/0240-the-series-input-its-table-and-its-jobs.md),
[ADR-0337](adr/0337-yuna-in-westons-place.md)). This file holds what each gives and how the
engine adapts there. [`scripts/compositors.sh`](../scripts/compositors.sh) observes each row of the
table below and fails where an observation differs from its cell: a change of behaviour then changes
the table, or the code. CI's `compositors` workflow runs it for each compositor. Its figures, the
frames' pacing, are in [`measurements.md`](measurements.md).

```sh
nix develop .#compositors -c scripts/compositors.sh yuna|sway|kwin|mutter|x11
```

Each run writes its report, the compositor's protocols as `wayland-info` lists them, and its logs to
`target/compositors/<compositor>/`. KWin and Mutter draw with Mesa on the CPU, as on CI's runners,
which have no GPU; on a machine that has one, Mutter still opens it to allocate its buffers. CI's
runs set the table.

## What each gives, and what the engine does there

A cell that starts with "—" is not observed: what it says comes from elsewhere.

| | Yuna | sway | KWin | Mutter | X11 (Xvfb) |
|---|---|---|---|---|---|
| Version | — 0.1.0 | — 1.12 | — 6.7.5 | — 50.4 | — 21.1.24 |
| Input | — wlroots' virtual pointer and keyboard | — wlroots' virtual pointer and keyboard | — libei | — libei | — XTest |
| Backend | wayland | wayland | wayland | wayland | x11 |
| Output's refresh | 240 Hz | 240 Hz | 60 Hz | 240 Hz | — none |
| Presentation times | CLOCK_MONOTONIC | CLOCK_MONOTONIC | CLOCK_MONOTONIC | CLOCK_MONOTONIC | — none |
| Presentation feedback asked | no | no | no | no | — none |
| Decorations | the compositor's | the compositor's | the compositor's | the program's, no protocol | — none, no window manager |
| Fractional scale's protocol | used | used | used | used | — none |
| Window's scale | 1.5 | 1.5 | 1.5 | 1.5 | — X11 gives no scale for an output |
| Cursor | by shape | by shape | by shape | by shape | — X11's own cursors |
| Clipboard | none | opened | opened | none | opened |
| Clipboard's protocol | none | ext | ext | none | — X11's selections |
| Clipboard round trip | nothing pasted | round trip | round trip | nothing pasted | round trip |
| Game minimized | at rest | draws its frames | at rest | at rest | draws its frames |
| Agents' sessions and rest | pass | pass | pass | pass | pass |
| uwui's host at rest | pass | pass | pass | pass | pass |
| uwui's host's bar | the compositor's | the compositor's | the compositor's | uwui's, no protocol | — no window manager under Xvfb |
| uwui's host's bar's parts | not run, the compositor's | not run, the compositor's | not run, the compositor's | moved, resized by its margin, passed through beyond it, maximized, restored, minimized, closed | — the window manager's |
| uwui's host's frame | not run, the compositor's | not run, the compositor's | not run, the compositor's | margins, regions and alpha given | — the window manager's |
| uwui's host's period told | 4.167 ms | none, measured from the signals | 16.667 ms | 4.167 ms | none, measured from the signals |
| uwui's host's keys | typed | typed | typed | typed | typed |
| uwui's host's cursor | by shape | by shape | by shape | by shape | by shape |
| uwui's host's scale | 1.5 | 1.5 | 1.5 | 1.5 | 1.5 |
| uwui's host's losses | drawn again | drawn again | drawn again | drawn again | drawn again |
| uwui's host's windows | two at rest, closed one by one | two at rest, closed one by one | two at rest, closed one by one | two at rest, closed one by one | two at rest, closed one by one |
| uwui's host's clipboard | copied and pasted, lost after its program's end | copied and pasted, lost after its program's end | copied and pasted, lost after its program's end | copied and pasted, kept after its program's end | copied and pasted, lost after its program's end |
| uwui's host's input method | kept when left; at rest; never ends; composed, written | kept when left; at rest; ends, another comes; composed, written, deleted, told | kept when left; at rest; never ends; composed, written, deleted, told | — GNOME Shell's alone, checked by hand | — not served |
| uwui's host's screen readers | read and used, right at scale 1.5, margins of 0 and 0 | read and used, right at scale 1.5, margins of 0 and 0 | read and used, right at scale 1.5, margins of 0 and 0 | read and used, right at scale 1.5, margins of 24 and 22 | read and used, right on the screen, the window moved |

The rows:

- **Version**: nixpkgs' at the revision that `flake.lock` pins; Yuna's own, at the revision that
  `flake.nix` does.
- **Input**: how the series gives a person's input ([`scripts/compositor-input.py`](../scripts/compositor-input.py)).
- **Backend**: the windowing system that winit chose, as the engine's log says.
- **Output's refresh** and **Presentation times**: the output's current rate, and the clock of
  `wp_presentation`, as `wayland-info` lists them; the series asks Yuna, sway and Mutter for
  240 Hz.
- **Presentation feedback asked**: whether the program, its Vulkan driver included, asked for
  `wp_presentation`'s feedback, in the editor's log written with `WAYLAND_DEBUG=client`.
- **Decorations**: the compositor's when it accepts `zxdg_toplevel_decoration_v1`'s server side;
  otherwise winit draws them ([`debt.md`](debt.md): no title in them).
- **Fractional scale's protocol** and **Window's scale**: whether the editor bound
  `wp_fractional_scale_manager_v1`, and the scale that the `window` example reports on an output at 1.5.
- **Cursor**: how the editor set its cursor as the pointer entered its window, by
  `wp_cursor_shape_v1`'s shape or by an image of a theme.
- **Clipboard**, **Clipboard's protocol**, **Clipboard round trip**: whether the engine opened the
  system's clipboard, through which protocol of the clipboard's managers, and whether a text copied
  with Ctrl+A and Ctrl+C in a field of the editor, then pasted with Ctrl+V, came back, the keys
  typed through the compositor.
- **Game minimized**: *Hunna Wood* minimized, its game time running, watched a few seconds later
  (slime-mcp's `drive`): at rest, waking now and then, or drawing its frames, as where the
  compositor keeps its window shown.
- **Agents' sessions and rest**: slime-mcp's `edit_window` and `drive`, which find the editor and
  the game at rest ([ADR-0185](adr/0185-rest-checked-in-ci.md)).
- **uwui's host at rest** and **uwui's host's bar**: `uwui-desktop`'s `application` example, on
  uwui's own layers, `uwui-windowing`'s Wayland's and, under Xvfb, X11's
  ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md),
  [ADR-0311](adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md)):
  an image presented and at rest after its start; the pointer put on its button *Add*, whose hover
  draws frames, and at rest again; then ended by SIGTERM through its closing (its test `rest`); and whether the compositor took
  `zxdg_toplevel_decoration_v1`'s server side, in its log written with `WAYLAND_DEBUG=client`,
  else uwui draws the bar
  ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)).
  Xvfb has no window manager, which would draw the bar on X11. On X11, the example stays at rest
  too while `xdotool` clicks, scrolls and types Shift over the root window, far from its own
  ([ADR-0313](adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md)).
- **uwui's host's bar's parts**: where uwui draws the bar, the same example's window, its frame's shadow forced on lavapipe (`UWUI_FRAME_SHADOW=1`), moved by
  its caption, resized by its bottom right corner from its margin, a click in its bottom margin
  beyond the edges' reach passing through to what lies behind, maximized without margins, its
  image opaque, and restored, then minimized, by its buttons, each by the request that the
  compositor took, seen from the window's place under the pointer, its geometry and the size of
  its buffers; then a second run closed by its button, which ends it with status 0 (its test
  `rest`).
- **uwui's host's period told**: the display's period that `wp_presentation` tells with the same
  example's first image shown, in its log; where it tells none, the host takes the current mode's
  period of the output that the image was in step with, since M6d.7e1a, and where that output
  tells none either, measures the period from the signals' gaps: the row tells the compositor's
  presentation alone. On X11, Present tells the images shown where the driver presents through it,
  which lavapipe does not, and RandR the period, which Xvfb does not: the trace of the same run
  tells whether any showed
  ([ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)).
- **uwui's host's keys**, **uwui's host's cursor** and **uwui's host's scale**: the same example,
  its field clicked, `s` and `a` typed through the compositor,
  and the row that *Add* makes named `sa`; its cursor set by `wp_cursor_shape_v1`'s shape, or left
  to the compositor; the scale that its window drew at on an output at 1.5, its
  image's width over its logical width
  ([ADR-0273](adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md)).
  On X11, the keys go to the window that the series gives the focus, the one under the pointer,
  Xvfb running no window manager; the cursor
  and the scale are read from `uwui-windowing`'s own test under the same server: each cursor's
  shape over the window as XFixes shows it to another client, and the scale that the window drew
  at with the X resources' `Xft.dpi` set to 144
  ([ADR-0313](adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md)).
- **uwui's host's losses**: the same example, its GPU device lost on purpose, then its surface
  given up, each followed by a new swap chain's image presented and the example at rest; then the
  fourth device lost ending it with status 1, the application stopped
  ([ADR-0305](adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md)).
- **uwui's host's windows**: the same example opens a second window, both draw their first image
  and rest; the first closes while the second goes on and settles; a third opens; a termination
  signal is asked once for both, which end with the run; then the only window closed ends the run
  with status 0
  ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).
- **uwui's host's clipboard**: the same example, twice: a text copied by the keys in one's field and
  pasted by them, a long one copied by one program and read by the other, then whether the copy is
  still there once its program ended, which is the compositor's choice, or on X11 the clipboard
  manager's, none running under Xvfb
  ([ADR-0379](adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md),
  [ADR-0384](adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md)).
- **uwui's host's input method**: the same example's fields written in through the compositor's input
  method, `zwp_text_input_v3`, which the test drives (its tests `rest`): what it composes, commits
  and deletes around the caret, the text and the caret's place told back to it; a composition kept as
  its field, or its window, is left, or ended by the program's own text, none of it coming late in
  the next field; a method that ends, and another that comes; the example at rest while its field
  takes text. sway takes the method as a client, and KWin starts it. Yuna's is for agents alone: it
  deletes nothing, and tells it only that a field takes text
  ([ADR-0387](adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)).
- **uwui's host's screen readers**: the same example read and used through AT-SPI, on a private bus, by
  [`scripts/screen-reader-check.sh`](../scripts/screen-reader-check.sh): whether each element's box is
  where the example says that it is, at the output's scale, and the margins of the frame that uwui draws,
  which the boxes leave out. X11 tells the window's place on the screen, Wayland none
  ([ADR-0397](adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md)).
- **uwui's host's frame**: where uwui draws the frame, the same example, its shadow forced on
  lavapipe, gives the compositor its window's shape with its images, as its protocol tells: the
  window within margins of its surface, wider below; its geometry, the window's size; an input
  region of the window and the edges' reach into each margin, short of its end; an opaque region
  of the window less its rounded corners; its image with alpha
  ([ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)).

## What differs

- **Decorations.** Mutter draws none: winit's are drawn, without a title; uwui draws its host's
  own bar there. Yuna takes the server's side of xdg-decoration and draws no bar, as a tiling
  compositor may: a window there has none.
- **Clipboard.** Mutter gives no protocol of the clipboard's managers, nor does Yuna on an agent's
  seat, the one that takes the series' input: the engine opens no clipboard there, and its fields
  copy and paste nothing ([`debt.md`](debt.md)). sway and KWin give `ext_data_control_v1`, X11 its
  selections, which uwui's desktop host uses too. On Wayland, the host reads and writes through the
  core protocol instead, which all four give to the program that holds the keyboard
  ([ADR-0379](adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md)).
  Mutter alone keeps a copy once its program ended; it refuses, without a word, a second copy that
  names the same press while the first lives, which the host lets go of before.
- **Input methods.** sway takes any program that speaks `zwp_input_method_v2`, KWin the one that its
  settings name, Yuna its own. Mutter gives a program none: GNOME's is IBus, through GNOME Shell. When
  the window loses the keyboard, KWin writes what was being composed, sway, Yuna and GNOME leave it to
  the program. GNOME sends what it composed in the last field after the next one started.
- **A minimized window.** sway minimizes nothing, and Xvfb, without a window manager, iconifies
  nothing: the window stays shown, and the game rightly draws its frames. Mutter configures a
  minimized window again about 3 s later, which wakes the game once, then leaves it at rest.
- **Rates and clocks.** KWin's virtual output refreshes at 60 Hz: neither an option nor a custom
  mode of its settings changes it. Xvfb gives no refresh rate: the engine's frames there follow its
  own schedule. Its Present still notifies each refresh asked, on a timer of the server's own at
  60 Hz, in microseconds of `CLOCK_MONOTONIC`: uwui's host's frames follow them (read on
  2026-11-19, Xvfb 21.1.24). It refuses, about once, a connection made just as another closes: the X11
  layer's own tests wait a tenth of a second before each window.
- **Presentation feedback.** No program of the engine asks for it today: uwui's desktop host reads it
  from M6d.7a2 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)).
- **Focus on X11.** Without a window manager, Xvfb gives no window the keyboard's focus: the series
  gives it to the window under the pointer, as a manager whose focus follows the pointer would.

## What the series does not check

- Variable refresh rates: no headless compositor emulates one; they are checked by hand on the
  owner's displays (ADR-0195).
- A compositor that gives integer scales alone, another presentation clock than `CLOCK_MONOTONIC`,
  no `wp_cursor_shape_v1` or no `xdg_activation_v1`: none of the four on Wayland is such
  ([`debt.md`](debt.md)).
- The shadow of uwui's frame on a screen: Mutter's headless output keeps no image to read, so
  GNOME's is checked by hand, and uwui draws no frame in Yuna.
- On X11, decorations, a window manager's minimizing and its cursors: Xvfb runs no window manager.
- Real input methods, with their dictionaries and their windows: tried by hand, headless, fcitx5 in
  sway and KWin, IBus in GNOME Shell.
- KWin at 240 Hz, which its virtual output does not give.
- Windows and macOS, tested on CI's hosted machines, and by hand for what those lack.
