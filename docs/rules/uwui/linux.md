# Linux: Wayland and X11

Concerns: `crates/uwui-windowing/src/wayland`, `crates/uwui-windowing/src/x11`, `crates/uwui-windowing/src/xkb.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What [the windowing layer](desktop.md) of uwui's desktop host does on Linux: which of its two systems it opens a window on, and how it
reads the keyboard, the pointer, the scale and the cursor on each. In `uwui-windowing`, the modules `wayland`, `x11` and those that
both share.

## On both

- **Wayland comes first:** where `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` names a compositor that opens the window; else X11, where `DISPLAY`
  names a server.
  ([ADR-0311](../../adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md),
  [M6d.7b1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7b1--x11s-window-frames-and-pointer))
- **The loop is the layer's own,** one wait shared by both (`wait.rs`): the system's socket, a wake from another thread, the deadline and
  [the kernel's notice of a resume](resume.md). No library runs it, such as `calloop`.
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))
- **Keys are read through libxkbcommon,** loaded as the program runs, by code that both share (`xkb.rs`). Each becomes a `KeyEvent` that
  keeps the same contract as the engine's: Control is never applied to a character, and a named key's text is the same on every
  platform.
  ([ADR-0273](../../adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md),
  [ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))
- **Dead keys compose by the tables of the person's locale,** which `LC_ALL`, `LC_CTYPE` or `LANG` names, else `C`. Where none loads, keys
  type without composing, and the log says so once.
  ([ADR-0273](../../adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md))
- **The keyboard's tests compose from a file of their own,** `crates/uwui-windowing/tests/compose/Compose`, never the developer's.
  ([ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))
- **A window hears of the modifiers only while it has the focus:** those held as it takes it, all released as it loses it.
  ([ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))
- **Each finger is a pointer of its own,** named anew at each touch; the mouse is pointer 0. A pen reaches the window only where the
  system gives it as a mouse.
  ([ADR-0302](../../adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md),
  [ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))

## Wayland

- **The layer orders each request itself,** on `wayland-client`, not on smithay-client-toolkit: the frame callback and the notice of when
  the image shows are asked just before the commit, which Vulkan's driver makes.
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))
- **An event goes to the window whose surface the compositor names,** the pointer's, the keyboard's and each finger's.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **Displays are followed as they come and go; one seat is read at a time,** the first that the compositor names, another once it goes. A
  *seat* is one person's keyboard and pointers. Where the compositor tells no period, it is that of the current mode of the display that
  the image was in step with.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **The layer repeats a key held,** since Wayland leaves it to programs: the last key pressed that the keymap says repeats, at the
  compositor's pace, until its release, the focus's loss or a new keymap. A repeat's time is its deadline.
  ([ADR-0273](../../adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md))
- **The scale** is the fractional one, through a viewport, where the compositor gives both protocols; else the integer one that it
  prefers for the surface; else the largest integer one of the displays that the window lies on; else 1. The pointer's places and the wheel's
  pixels are multiplied by it: uwui counts in physical pixels.
  ([ADR-0273](../../adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md))
- **The cursor's shapes go through `wp_cursor_shape_v1` alone.** A compositor without it keeps its own cursor ([known
  debt](../../debt.md)): to draw a theme's images needs `wayland-cursor`, put to the owner once a compositor that people use lacks the protocol.
  ([ADR-0273](../../adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md))
- **A window comes to the front by a token,** through `xdg_activation_v1`. The launcher's, `XDG_ACTIVATION_TOKEN`, activates it as it
  opens. `Window::bring_to_front` asks one with the person's last input, `request_attention` without, which compositors show as a window
  that asks for attention. Without the protocol, both do nothing, and the log says so once.
  ([ADR-0273](../../adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md))

## X11

- **The layer has a connection of its own, through `x11rb`,** apart from the one that Vulkan's driver presents on. It never reads the
  driver's, nor lets another thread read its own: the loop would wait on a socket already emptied.
  ([ADR-0311](../../adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md),
  [M6d.7b1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7b1--x11s-window-frames-and-pointer))
- **Frames follow Present's notices** of the display that holds the window, whose period RandR gives; where the server has no Present, a
  timer at that rate. ([ADR-0311](../../adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md))
- **The loop turns the host only for what tells it something.** A click, the wheel or a modifier over another window, or a program that
  writes on the root window each second, never does.
  ([ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))
- **Keys come from XInput2, with the server's times and its own repeat.** Each is read in the state that its own event carries. The keymap
  is the one that the server holds, read again as the server tells that it changed; never one compiled from its name, since a person
  may have changed it.
  ([ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))
- **The focus is asked of the server at each event of it,** never read from the event, which misleads. The window has it when the
  server's focus is the window itself, or, while the pointer lies over the window, when that focus follows the pointer or is on an
  ancestor of the window. Another program that grabs the keyboard takes it until the grab ends, or until a key reaches the window.
  ([ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))
- **The scale is the X resources' `Xft.dpi` over 96,** held within 0.5 and 8, one for the whole screen. It is read at the start and each
  time a window takes the focus: to follow it would wake the loop at every change of the root window. A window keeps its pixels as the
  scale changes.
  ([ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))
- **The cursor's shapes come from the person's theme,** else from the server's own font of cursors.
  ([ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))
- **Touch needs XInput 2.2:** a server that gives 2.1 alone gives none.
  ([ADR-0313](../../adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md))

## See also

- [Input and focus](input.md): what the interface does of it
- [Input methods](input-methods.md), [the clipboard](clipboard.md), [screen readers](accessibility.md)
- [The window's frame and uwui's bar](frame-bar.md): where the compositor draws none
- [When uwui's desktop host draws](frames.md)
- [The headless compositors that the checks run in](../engine/compositors.md)
