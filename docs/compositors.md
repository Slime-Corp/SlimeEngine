# The series of headless compositors

The editor and *Hunna Wood* run in five compositors without a screen: Yuna, in which the project's
checks run, and the reference of each family, sway (wlroots), KWin (KDE), Mutter (GNOME), and X11
through Xvfb ([ADR-0195](adr/0195-a-series-of-headless-compositors.md),
[ADR-0240](adr/0240-the-series-input-its-table-and-its-jobs.md),
[ADR-0337](adr/0337-yuna-in-westons-place.md)). This file holds what each gives and how the
engine adapts there; uwui's, for its own desktop host, is [in its
repository](https://github.com/Slime-Corp/uwui/blob/main/docs/platforms.md).
[`scripts/compositors.sh`](../scripts/compositors.sh) observes each row of the table below and fails where an observation differs from its cell: a change of behaviour then changes
the table, or the code. CI's `compositors` workflow runs it for each compositor. Its figures, the
frames' pacing, are in [`measurements.md`](measurements.md).

```sh
nix develop .#compositors -c scripts/compositors.sh yuna|sway|kwin|mutter|x11
```

Each run writes its report, the compositor's protocols as `wayland-info` lists them, and its logs to
`target/compositors/<compositor>/`. KWin and Mutter draw with Mesa on the CPU, as on CI's runners,
which have no GPU; on a machine that has one, Mutter still opens it to allocate its buffers. Since
6.8, KWin draws nothing without a graphics card or `/dev/udmabuf`, the kernel's buffers in memory,
which CI's workflow opens to it. CI's runs set the table.

## What each gives, and what the engine does there

A cell that starts with "—" is not observed: what it says comes from elsewhere.

| | Yuna | sway | KWin | Mutter | X11 (Xvfb) |
|---|---|---|---|---|---|
| Version | — 0.1.0 | — 1.12 | — 6.8.4 | — 51.1 | — 21.1.25 |
| Input | — wlroots' virtual pointer and keyboard | — wlroots' virtual pointer and keyboard | — libei | — libei | — XTest |
| Backend | wayland | wayland | wayland | wayland | x11 |
| Output's refresh | 240 Hz | 240 Hz | 60 Hz | 240 Hz | — none |
| Presentation times | CLOCK_MONOTONIC | CLOCK_MONOTONIC | CLOCK_MONOTONIC | CLOCK_MONOTONIC | — none |
| Presentation feedback asked | no | no | no | no | — none |
| Decorations | the compositor's | the compositor's | the compositor's | the program's, no protocol | — none, no window manager |
| Fractional scale's protocol | used | used | used | used | — none |
| Window's scale | 1.5 | 1.5 | 1.5 | 1.5 | — X11 gives no scale for an output |
| Cursor | by shape | by shape | by shape | by shape | — X11's own cursors |
| Clipboard | opened | opened | opened | none | opened |
| Clipboard's protocol | ext | ext | ext | none | — X11's selections |
| Clipboard round trip | round trip | round trip | round trip | nothing pasted | round trip |
| Game minimized | at rest | draws its frames | at rest | at rest | draws its frames |
| Agents' sessions and rest | pass | pass | pass | pass | pass |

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

## What differs

- **Decorations.** Mutter draws none: winit's are drawn, without a title. Yuna takes the server's side of xdg-decoration and draws no bar, as a tiling
  compositor may: a window there has none.
- **Clipboard.** Mutter gives no protocol of the clipboard's managers: the engine opens no clipboard
  there, and its fields copy and paste nothing ([`debt.md`](debt.md)). Yuna, sway and KWin give
  `ext_data_control_v1`, X11 its selections.
- **A minimized window.** sway minimizes nothing, and Xvfb, without a window manager, iconifies
  nothing: the window stays shown, and the game rightly draws its frames. Mutter configures a
  minimized window again about 3 s later, which wakes the game once, then leaves it at rest.
- **Rates and clocks.** KWin's virtual output refreshes at 60 Hz: neither an option nor a custom
  mode of its settings changes it. Xvfb gives no refresh rate: the engine's frames there follow its
  own schedule.
- **Presentation feedback.** No program of the engine asks for it today.
- **Focus on X11.** Without a window manager, Xvfb gives no window the keyboard's focus: the series
  gives it to the window under the pointer, as a manager whose focus follows the pointer would.

## What the series does not check

- Variable refresh rates: no headless compositor emulates one; they are checked by hand on the
  owner's displays (ADR-0195).
- A compositor that gives integer scales alone, another presentation clock than `CLOCK_MONOTONIC`,
  no `wp_cursor_shape_v1` or no `xdg_activation_v1`: none of the four on Wayland is such
  ([`debt.md`](debt.md)).
- On X11, decorations, a window manager's minimizing and its cursors: Xvfb runs no window manager.
- Input methods: none is tried in the editor nor in the game.
- KWin at 240 Hz, which its virtual output does not give.
- Windows and macOS, tested on CI's hosted machines, and by hand for what those lack.
