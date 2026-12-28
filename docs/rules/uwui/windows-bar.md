# uwui's bar on Windows

Concerns: `crates/uwui-windowing/src/windows`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How uwui's bar and Windows' own frame share a window: which of the two draws, moves and resizes it, and how a press on the bar
comes back to uwui. The code is the *platform layer*'s, `crates/uwui-windowing/src/windows/`; the *host* that it calls is
`uwui-desktop`. What the bar holds is told in [the window's frame](frame-bar.md).

## Windows' frame around the bar

- **Windows keeps its frame, uwui draws the bar alone.** The window keeps its Win32 style: Windows draws its shadow, and on
  Windows 11 its rounded corners and thin border. uwui adds no margins, shadow nor rounded corners
  (`WindowFrame::platform_frame`).
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **A window opened without uwui's bar** (`Opening::bar` at 0) keeps Windows' caption.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **Only the top of Windows' frame is taken back.** Windows computes its frame first (`WM_NCCALCSIZE`); the content then starts at
  the window's top, below the thin border that Windows 11 draws there. In full screen, the window has no border and no bar.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **A maximized window's content** starts below the part of the frame that overhangs the display, and stops two pixels short of a
  side where a taskbar hides, for the pointer to reach it. If the display's scale changes, the layer places the window over the
  work area again, with the frame of the new scale: Windows suggests the old one's.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **A screen reader finds one bar.** Asked for Windows' own (`OBJID_TITLEBAR`), a window whose bar the host draws answers that it
  has none.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))

## What a point is

- **Windows asks, uwui answers at once.** To each question of Windows' (`WM_NCHITTEST`), its own answer comes first, and stands on
  the borders that it keeps. Within the bar's height, the layer asks the host (`Handler::point`), which answers from
  `Ui::point_kind` on the last layout. The bar is described nowhere else, so that its rules are not written twice.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **The answers are Windows' codes:** `HTCAPTION` for the caption; the top edge's and its corners'; `HTMINBUTTON`, `HTMAXBUTTON`
  and `HTCLOSE` for the buttons. Any other point is the content's, and so is every point while the host cannot be asked, as during
  its own turn.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md),
  [ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))

## What Windows does itself

- **It moves the window by the caption,** snaps it by a drag, maximizes it by a double click at the system's own speed, and moves
  it by touch and the pen. It resizes it by its own borders on the sides and the bottom, and at the top by the band of the
  window's pixels that uwui's frame tells. uwui asks nothing for a press there.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **uwui is told of that press first,** as the pointer there, its button pressed and released, then gone: an open menu closes, as
  at any press outside it, and nothing waits for a release that Windows takes.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **The layer shows the system menu,** where the secondary button went down and up on the caption: Windows shows none on a caption
  that it does not draw. The layer enables its commands as the window's state allows, and posts the one chosen.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))
- **No loop of Windows' runs within the host's turn:** it would stop every window until the person lets go. To maximize, restore
  or minimize, the layer posts the system menu's command, on which Windows acts after the turn; the menu opens from the layer's
  wait.
  ([ADR-0334](../../adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md))

## The buttons

- **They stay uwui's,** which draws them and asks what they do. Their codes let Windows 11 show *Snap Layouts*, its choice of
  places for the window, at the button of maximizing.
  ([ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))
- **What Windows tells of them is given to uwui as the window's input, and answered,** so that Windows presses no button of its
  own. The mouse's messages take the same path as over the content, a double click's second press being a press.
  ([ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))
- **A press on a button takes the mouse's capture,** as over the content, so that a drag off the button and its release reach the
  host.
  ([ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))
- **The mouse leaves once.** The layer keeps which it lies in, the content or the buttons: a leaving of the other tells nothing,
  and a move on the caption after a button tells that it left.
  ([ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))
- **A finger or the pen that goes down on a button is the host's until it lifts,** wherever it goes and whatever becomes of the
  bar; so is the pen that hovers one. One that goes down elsewhere on the bar stays Windows', even across a button. A pen that
  hovered the window leaves it there.
  ([ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))

## Checking a change

- **CI checks the bar on a hosted Windows machine,** by `uwui-desktop`'s test `windows`: Snap Layouts too, and a finger and a pen
  that it injects on the buttons. Where Windows shows no Snap Layouts, the test says so and passes, but fails where
  `UWUI_TEST_EXPECTS_SNAP_LAYOUTS` is set, as in CI. If a change of Windows' makes it fail so, the variable is taken out of CI
  until the test finds them again.
  ([ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))
- **A real touch screen and a real pen** are the owner's to check.
  ([ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))

## See also

- [The window's frame and uwui's bar](frame-bar.md): what the bar holds, and what a program may put in it later
- [Windows: keys, pointers](windows-input.md): a capture that another window takes, touch and the pen over the content
- [Windows held, covered, opened](windows.md)
