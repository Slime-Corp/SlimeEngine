# M6d.7d4 — macOS's bar in uwui's layout

- **When.** After uwui's 1.0 ([ADR-0353](../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).
- **Goal.** uwui's bar holds macOS's own buttons.
- **Delivers.** The title bar given a place in uwui's layout, its three buttons, its moves and its
  double click the system's.
- **Done when.** In CI on macOS, the window is moved and closed by its bar. What was asked of uwui's desktop host as a whole still holds: its example
  rests on every compositor of the series; its input to present is within 4.17 ms in a headless compositor at 240 Hz; the check that a program on
  uwui compiles neither the renderer, the world nor the editor, and the engine's none of uwui's hosts, fails on one made to; a program made to crash
  leaves its report on the machine; CI is green, macOS included.
- **By hand.** On a Mac with Apple's chips, once one is at hand ([ADR-0233](../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md), [`debt.md`](../debt.md)):
  the bar, full screen, the green button's menu.
