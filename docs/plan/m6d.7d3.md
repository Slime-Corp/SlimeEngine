# M6d.7d3 — macOS's keyboard, and a window's life

- **When.** After uwui's 1.0 ([ADR-0353](../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).
- **Goal.** A person types in an application on macOS, and one that nobody sees draws nothing.
- **Delivers.** The keys, layouts, dead keys, modifiers and focus; a window minimized, hidden or
  covered whole holding its frames; the wake's notice; when each image showed; VoiceOver, through
  AccessKit's adapter in the layer ([ADR-0397](../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md)).
- **Done when.** In CI on macOS, a name typed in the example's field is found, and a window covered
  whole draws nothing, then draws again; CI is green.
- **By hand.** On a Mac with Apple's chips, once one is at hand ([ADR-0233](../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md), [`debt.md`](../debt.md)):
  the person's layout, dead keys; a sleep, then the wake.
