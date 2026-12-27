# 0398. Pluto first on uwui: on the desktop, on Android and on the web, before its 1.0

- Status: Accepted; supersedes in part
  [0353](0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)
  (when the web comes) and
  [0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md) (the order of uwui's
  stages and what each holds)
- Date: 2026-12-27

## Context

ADR-0354 put a game's interface, then Slatty, before Pluto, the client through which the owner drives
agents. It refused "Pluto first": the largest port, and nothing to see for long. ADR-0353 left the web for
after the 1.0: no project asked for it.

- Pluto is the program that the owner uses most, every day and for every project. Its port shows what uwui
  lacks while it can still be corrected.
- [What Pluto needs](https://github.com/Slime-Corp/Pluto/blob/main/docs/uwui-needs.md#a-first-slice-on-three-platforms),
  read on 2026-12-27: of a game's interface, four things alone, and no glass, blur, mask nor gamepad.
- WebGPU, on 2026-12-26, was on by default in Chrome on Windows, macOS and most Android phones, and in Safari
  26. On Linux, Chrome has it on recent GPUs of Intel's and on NVIDIA's under Wayland, not on AMD's; Firefox has
  it in its nightly builds alone.
- Tried on 2026-12-27, on an RX 9070 XT under Linux, in a browser on Chromium 159: no adapter by default, nor
  with `--enable-unsafe-webgpu` alone. With `--use-angle=vulkan` and `--enable-features=Vulkan` too, it computed,
  and drew in a Wayland window of a headless Yuna, for some seconds.

## Decision

The owner's decision of 2026-12-27.

**Pluto is the first program after Stage 1:** on the desktop, then on Android phones, then on the web, with the
desktop's interface there. A game's interface, Slatty and Opium follow. A stage still ends when a program
runs on it.

**The stages keep their numbers,** which many documents name; the web's is 5b. They run in this order:

| Stage | What it is | It ends when | Size |
|---|---|---|---|
| 1 | Writing an application | the engine's editor runs whole on it, and one value changed draws one element again | 16 |
| — | uwui hosted by Yuna | the choice of what to share, Yuna's first interface, shows in Yuna on the GPU that it lends | 3 |
| 4 | Pluto on the desktop | its native client holds no egui, at least as good as today | 10, and what it takes from Stages 2 and 3 |
| 5 | Pluto on Android phones, uwui tried first on the Pixel, a trial thrown away | it is at least as good as its Kotlin application on each figure | 12, and the trial |
| 5b | Pluto on the web | the desktop's interface runs in a browser, on Pluto's server | not estimated |
| 2 | A game's interface | a HUD and a pause menu are driven by a gamepad alone within their budgets, and the owner judges the menu | 29, less what Stage 4 took |
| — | A trial, thrown away: a plane under glass | its report | with the Pixel's, 4 |
| 3 | Slatty | the owner's launcher runs on uwui, on Linux and Windows, at least as well as today | 12, less what Stage 4 took |
| 6 | Opium on the desktop, then the 1.0 | Opium runs on it, and no program asked a break of the core for four weeks | 8 |

**What moves into Stage 4:** from Stage 2, text styled by ranges, images decoded aside in a bounded cache, a
texture updated at each frame, and short motion, a place, a size or an opacity; from Stage 3, notifications, the
tray, choosing files, one instance and the adapter for tokio. The trial on the Pixel opens Stage 5.

**The web joins the 1.0's platforms,** beside Linux, Windows and Android phones, through WebGPU alone. The path
that draws on WebGL2 and OpenGL ES is still removed. The desktop's budgets do not hold there; Stage 5b sets the
web's own.

**The rest of both ADRs stands:** each stage's exit, what the 1.0 freezes, what waits for after it, what is
withdrawn, and Yuna's place.

**Left to M6d.10b:** the web's size, and whether Pluto begins with one thin slice, the list of threads, a
conversation read and a message sent, on Linux, on the Pixel and in a browser, as Pluto proposes. It would show
the three platforms early, which answers ADR-0354's refusal.

## Alternatives considered

- **The order of ADR-0354:** a game's interface tries the renderer first, by masks, blur and glass; but the
  program of every day comes after some 36 milestones.
- **Pluto on the desktop and on Android, the web after the 1.0:** less to do before the freeze, but the web's
  limits, no thread that waits and no file, would meet a core already frozen.
- **The web on WebGL2 too:** it runs in nearly every browser today, but each effect is written and tested twice,
  for a lack that browsers are filling.

## Consequences

- Games' interfaces wait longer in the engine: at least the 22 milestones of Stages 4 and 5, and the web's; so
  does the end of its Stage 7, which holds them. Its editor's and its systems' panels wait for Stage 1, as before.
- What tries the renderer hardest comes after Pluto: a fault found there may ask to touch a Pluto already
  ported. Stage 1 still times paths, a mask and a blur, which shows a part of it early.
- The 1.0 grows by the web.
- On Linux with an AMD GPU, a person sets three options of the browser until it needs none.
- On the web, Pluto writes again how it reaches its server and keeps its data. Its panel that shows web pages
  cannot exist there as it is.
- Pluto's, Slatty's and Opium's own plans follow this order.

## Validation and reconsideration

Read: what Pluto writes that it needs, the browsers' state. Tried: WebGPU, as above. Estimated: every size, by
ADR-0354. Not tried: uwui itself in a browser or on the Pixel. The browsers are read again as Stage 5b begins.
Another order is justified if Stage 1's figures show that the renderer must change for masks or blur, if the
first screens of Pluto need more of Stage 2 than is written here, or if the engine's games need their
interfaces sooner.
