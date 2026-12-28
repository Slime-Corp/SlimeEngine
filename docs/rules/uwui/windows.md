# uwui's windows on Windows: opened, paced, held while hidden

Concerns: `crates/uwui-windowing/src/windows`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What is Windows' own in the windows of [uwui's desktop host](desktop.md): where one opens, how the code calls Windows, what paces
the frames, and what stops them while nobody sees the window. The *layer* here is the module `windows` of the crate
`uwui-windowing`; the *host* above it, the crate `uwui-desktop`; a *run* goes from the program's first window to its last.

## Opening

- **A new window takes the focus as it opens,** but not while a move, a resize or a menu of the program's runs, which its activation
  would end: it then shows without the focus.
  ([ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **It opens on the display of the window in use,** the last activated, a step below and right of it: a title bar's height and a
  frame's, at its scale. It stays within the display's work area, back at its edge along an axis where it would leave it. The first
  window opens where Windows places it.
  ([ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **A window that stops filling its display** comes back at its place, at its size in logical pixels, at the scale of the display that
  then holds it.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))

## Calling Windows, and being called

- **Win32 is called through `windows-sys`,** with features that add no crate. The crate `windows` serves only what is reached
  through COM, Windows' object interfaces: [input methods](input-methods.md) and [the GPU](gpu.md).
  ([ADR-0317](../../adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md),
  [ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **No borrow of the run's state is held across a call of Win32 that may send a message:** Windows calls a window's procedure within
  that call, which would panic on the borrow.
  ([ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **Each call of a window's procedure keeps that window's state alive** (an `Rc`), so that a window closed goes at once, even within its
  own drag, whose loop is asked to end first.
  ([ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **The layer's threads and wakes post to one *window of messages*,** which never shows: not to the thread, whose messages Windows'
  own loops drop, nor to a window's handle, which Windows may give again to another program's window. A message names a display or a
  window by the layer's own number, and is dropped if that window went. The window of messages is made before the first window, and
  goes once every thread that posts to it has ended.
  ([ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **While the person moves or resizes a window, or opens its menu, Windows runs a loop of its own,** a *modal loop*. The layer turns the
  host from within it, so that every window draws during the drag of one.
  ([ADR-0317](../../adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md),
  [ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **There, a turn that the layer's own message asks waits while input waits,** on a timer. Windows reads posted messages first: turns
  longer than a refresh would keep it from ever reading the mouse. What it sends a window as it moves it still turns the host at once.
  ([ADR-0329](../../adr/0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md))

## What paces the frames

- **A window's [signal of frames](frames.md), which tells it when to draw, is the vertical blank of the display that holds it:** the
  moment between two of its images. Both the display and its rate are read again as the window moves to another, and the rate as the
  displays change. DWM's signal, Windows' compositor's, follows the fastest display instead.
  ([ADR-0317](../../adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md))
- **One thread waits for it on each display in use,** and only while a window there asks. Where the wait fails, or returns too soon
  to be a refresh, as with the display off, a timer at the display's period takes its place for that refresh.
  ([ADR-0317](../../adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md),
  [ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **A window is given only a refresh that came after it asked,** and none while hidden or covered, though another window on that
  display draws. One asked before it hid is held too.
  ([ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))

## Hidden windows

- **Five things hide a window, each counted apart:** it is minimized; it is *cloaked*, kept from the screen by Windows, as on another
  virtual desktop; its session is locked; its session's display is off, a dimmed one still showing it; other windows cover all of it.
  While one lasts, the window holds its signal, and asks it again once none does.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md),
  [ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md))
- **Cloaks are heard for the program's own windows alone,** so that other programs' wake nothing.
  ([ADR-0320](../../adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md),
  [ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))

## Windows covered by others

Windows tells no window that others cover it: one thread for the process looks through the windows above each.

- **What covers** is a window shown, opaque and rectangular, always-on-top or not, the program's own too: not one that is minimized,
  cloaked, clicked through, translucent, keyed by a colour or acrylic, nor a tool window or a popup. Two of these cover all the
  same: the taskbar, and a borderless popup that fills its display, in the foreground, as a game's. The module `win32_cover` has the
  exact conditions, and knows Win32 by its numbers alone, so that every platform tests them.
  ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md),
  [ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **A window is covered once nothing is left to see of its client area on the displays.** Where the layer cannot tell, it is seen.
  ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md))
- **Held late, released at once.** Two looks, a quarter of a second apart at least, must agree before a hold: a window fading in has
  then drawn. What can only uncover the window releases it.
  ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md))
- **While held, it is looked at again without any event,** soon, then every two seconds: an event missed freezes a seen window for two
  seconds at most.
  ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md))
- **Never held** while the person moves it, nor while Alt+Tab, the view of the tasks or the taskbar shows previews of the windows,
  which is asked of Windows at each look. Another window that the person moves covers nothing meanwhile.
  ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md),
  [H1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines))
- **Nothing of this runs at rest.** Windows' events are heard only while the host draws a window that nothing else hides; else the
  window counts as seen, as it does once the thread ends, by a panic too.
  ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md),
  [ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **Each window tells that thread its own changes:** the thread hears the events of other programs alone.
  ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md),
  [ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **`UWUI_COVERED_DRAWS`,** set neither empty nor `0`, lets a covered window draw: the person's way out of a wrong hold, which
  [cannot always be avoided](../../debt.md). The four other reasons still hold it.
  ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md))

## Not built yet

- **An application's own choice to draw while covered,** as a game that must go on, waits for uwui's first stage; until then, the
  variable alone. ([ADR-0322](../../adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md))

## See also

- [Keys, touch and the mouse on Windows](windows-input.md)
- [uwui's bar on Windows](windows-bar.md)
- [The system's resume and the session's end](resume.md)
