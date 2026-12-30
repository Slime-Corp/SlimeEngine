# The platforms that the engine runs on

Concerns: `crates/slime-platform`, `crates/slime-gfx`, `.github/workflows`

On which systems the engine and its games run, how each is checked, and which may come later. It concerns every milestone, and
every crate that speaks to the system. Applications on uwui alone follow [uwui's page](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/platforms.md).

## Linux and Windows

- **Linux and Windows come first, together:** games run on both. The supported targets are `x86_64-unknown-linux-gnu` and
  `x86_64-pc-windows-msvc`. ([ADR-0014](../../adr/0014-amend-roadmap-for-stage-2-and-windows.md),
  [ADR-0015](../../adr/0015-platforms-and-ci.md))
- **On Windows, Microsoft's toolchain (MSVC), not MinGW:** its binary interface is the system's own, which the tools that debug
  and profile there expect, and no MinGW runtime goes with a game. ([ADR-0015](../../adr/0015-platforms-and-ci.md))
- **Every milestone is checked on both:** [CI](ci.md) builds and tests there, and how windows behave is checked by hand.
  ([ADR-0014](../../adr/0014-amend-roadmap-for-stage-2-and-windows.md))

## Windows, checked by hand

- **What CI cannot check on Windows** (windows, input, drawing on a real GPU, the pace of frames) is checked by hand, by the
  milestone that changes it. ([ADR-0015](../../adr/0015-platforms-and-ci.md))
- **These checks are made on a machine that GitHub hosts,** `windows-2025`, from a branch made for them and thrown away. The
  program is driven by SendInput, which gives keys and a pointer, and by UI Automation, which screen readers use. Each result
  is read in a capture, a window's title, a trace or the log
  ([how](../../../CONTRIBUTING.md#checking-windows-on-a-hosted-machine)).
  ([ADR-0363](../../adr/0363-windows-checked-by-hand-on-hosted-machines.md))
- **What must hold from then on becomes a test** of CI's Windows jobs, each within 20 minutes.
  ([ADR-0363](../../adr/0363-windows-checked-by-hand-on-hosted-machines.md))
- **What such a machine cannot tell waits for the owner,** in
  [the plan's list](../../checks-by-hand.md), for a Windows PC: a real driver and speed, two displays,
  Windows 11 itself, Narrator's voice, a sleep, touch, a pen. The machine runs Windows Server 2025, whose shell is Windows 11's
  but for Win+V's panel and Game Bar. ([ADR-0363](../../adr/0363-windows-checked-by-hand-on-hosted-machines.md))
- **A check of the game there says what happens, never how fast:** one image of the sample game's zone takes tens of seconds.
  ([ADR-0363](../../adr/0363-windows-checked-by-hand-on-hosted-machines.md))
- **The branch, its log and its captures are public** while they last.
  ([ADR-0363](../../adr/0363-windows-checked-by-hand-on-hosted-machines.md))
- **No virtual machine for Windows on the owner's PC,** but one that the owner starts for a named measure.
  ([ADR-0363](../../adr/0363-windows-checked-by-hand-on-hosted-machines.md))

## macOS

- **macOS is not supported, and the documentation says so plainly.** Nothing of the engine is built nor tested
  there; [uwui's crates](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/repository.md) are, in their repository. ([ADR-0173](../../adr/0173-the-platforms-of-applications.md),
  [ADR-0338](../../adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md))

## What a change must keep possible

- **Consoles.** This repository holds no code under a console maker's agreement, and no choice that would keep a console out: the
  platform layer, `slime-platform`, stays narrow, and the engine's core builds without the system's services.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))
- **Virtual reality.** Nothing in the renderer may stop two views in stereo at a high rate. Its [views](views.md), held apart from
  it, already allow them. ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))

## Not built yet

- **On Windows, Windows 11 alone (owner, 2026-12-31),** once [the engine's own Direct3D 12](gpu-backends.md) replaces wgpu; until then, nothing refuses Windows 10. Refused, for Windows 10's sake:
  Microsoft's Agility SDK in each game, and an older shader model, whose code Stage 9a would replace.
- **In practice, from Windows 11's version 24H2,** of 2024. A device is asked for what the code needs, never for its version; the framing's trial and Microsoft's documentation find it all from 24H2 on, not in 22H2. 23H2 was not tried. Microsoft no longer updates either.
- **The Steam Deck is a platform of the first rank,** not merely one more machine that runs Linux. Before each game's release,
  Steam's criteria for a verified game are checked on the owner's Steam Deck: controls and their glyphs, sizes of text, sleep
  and wake, the keyboard on screen.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))
- **Steam's integration is an optional crate,** needed before the first game is sold, around [Stage
  9b](../../ROADMAP.md#stage-9b--content-production--011): Steam Input with each controller's glyphs, the keyboard on screen,
  saves in Steam's cloud, achievements and statistics. GOG's and Epic's come after it, each a crate of its own.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0331](../../adr/0331-local-play-2d-levels-cameras-video-and-what-a-shipped-game-needs-written-into-the-roadmap.md))
- **macOS is supported once a Mac with Apple's chips can check it by hand,** which may come before
  [Stage 11](../../ROADMAP.md#stage-11--production-readiness--014-then-10). A short step then brings the checks by hand of how
  windows behave, and macOS's package, signed and notarized by Apple, which needs an Apple developer account. The engine then
  draws there [with Metal](gpu-layer.md). ([ADR-0173](../../adr/0173-the-platforms-of-applications.md),
  [ADR-0196](../../adr/0196-checks-by-hand-on-macos.md))
- **Each console is a layer of its own,** once the owner has the console and its kit: in a private repository, which this
  repository's CI never sees, given to the studios that its maker approves. It comes under the API that `slime-platform` has.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md))
- **Headsets of virtual reality** come through OpenXR, the standard that they share, after
  [Stage 9c](../../ROADMAP.md#stage-9c--what-the-native-gpu-backends-open), when a game asks.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))
- **Games on Android and on the web** are studied after the engine's 1.0, for its other users, once uwui runs there and a user
  asks. The owner's games stay without mobile. ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))
- **Phones stay possible meanwhile,** without being aimed at. From [Stage 7](../../PLAN.md), a game suspended, or its surface
  lost, is a normal state. At [Stage 9a](../../ROADMAP.md#stage-9a--production-renderer--010), textures are cooked in a format that
  phones read, and one phone is measured as the GPU's floor is fixed.
  ([ADR-0350](../../adr/0350-what-the-genres-ask-written-into-the-roadmap.md))

## See also

- [Checks and CI](ci.md): what CI runs on each system, and code that one of them cannot test
- [The headless compositors](compositors.md): how Linux's windows are checked without a screen
- [Hardware tiers and the GPU's floor](tiers.md): the machines, the Steam Deck among them
- [The engine's window](windows.md), and [how the engine reaches the GPU](gpu-layer.md)
