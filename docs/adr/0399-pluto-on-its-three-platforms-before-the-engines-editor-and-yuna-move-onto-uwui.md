# 0399. Pluto on its three platforms before the engine's editor and Yuna move onto uwui

- Status: Accepted; supersedes
  [0398](0398-pluto-first-on-uwui-on-the-desktop-on-android-and-on-the-web-before-its-1-0.md); supersedes in part
  [0345](0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md) (when the engine is
  ported to uwui's stages),
  [0353](0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)
  (when the web comes) and
  [0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md) (the order of uwui's
  stages, what each holds, Stage 1's end, what the engine's panels wait for, when Yuna's interface comes); superseded in part by
  [0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) (the sizes of uwui's stages, and what comes before the engine's port)
- Date: 2026-12-27

## Context

ADR-0398 put Pluto, the client through which the owner drives agents, before the other programs, but kept two
things in front of it: the engine's editor ported in Stage 1, and Yuna's first interface. The owner meant Pluto
before both.

- Pluto is the program that the owner uses most, every day and for every project. Its port shows what uwui
  lacks while it can still be corrected.
- [What Pluto needs](https://github.com/Slime-Corp/Pluto/blob/main/docs/uwui-needs.md#a-first-slice-on-three-platforms),
  read on 2026-12-27: of a game's interface, four things that it cannot do without. Its drawn pages use five
  effects more, which plain colours were to stand for. The owner refused on the same day: no screen is taken up
  again for its look (Pluto's ADR-0133). It asks no glass that bends light, no mask that moves, no shape that
  morphs, no blend mode, no gamepad.
- The editor, 16,510 lines without comments, works today on the uwui of its commit
  ([ADR-0276](0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md)).
- WebGPU, on 2026-12-26, was on by default in Chrome on Windows, macOS and most Android phones, and in Safari
  26. On Linux, Chrome has it on recent GPUs of Intel's and on NVIDIA's under Wayland, not on AMD's; Firefox has
  it in its nightly builds alone.
- Tried on 2026-12-27, on an RX 9070 XT under Linux, in a browser on Chromium 159: no adapter by default, nor
  with `--enable-unsafe-webgpu` alone. With `--use-angle=vulkan` and `--enable-features=Vulkan` too, it computed,
  and drew in a Wayland window of a headless Yuna, for some seconds.

## Decision

The owner's decision of 2026-12-27.

**Pluto comes right after Stage 1, on its three platforms:** the desktop, then Android phones, then the web, with
the desktop's interface there. **The engine's editor and Yuna's first interface wait until all three are done.** A
game's interface, Slatty and Opium follow.

**The stages keep their numbers,** which many documents name; the web's is 5b. They run in this order, their
sizes in milestones, a program's own port apart:

| Stage | What it is | It ends when | Size |
|---|---|---|---|
| 1 | Writing an application | "Hello, World!" and Slatty's library take no more lines nor concepts on it than with GPUI and gpui-kit; one value changed in an inspector written on uwui alone draws one element again | 16 |
| 4 | Pluto on the desktop | its native client holds no egui, at least as good as today | 10, 3 for its effects, and what else it takes from Stages 2 and 3 |
| 5 | Pluto on Android phones, uwui tried first on the Pixel, a trial thrown away | it is at least as good as its Kotlin application on each figure | 12, 3 for its effects, and the trial |
| 5b | Pluto on the web | the desktop's interface runs in a browser, on Pluto's server | not estimated |
| — | The engine ported, in its repository | its editor runs whole on uwui as it is then | not estimated |
| — | uwui hosted by Yuna, beside it | the choice of what to share, Yuna's first interface, shows in Yuna on the GPU that it lends | 3 |
| 2 | A game's interface | a HUD and a pause menu are driven by a gamepad alone within their budgets, and the owner judges the menu | 29, less what Stage 4 took |
| — | A trial, thrown away: a plane under glass | its report | with the Pixel's, 4 |
| 3 | Slatty | the owner's launcher runs on uwui, on Linux and Windows, at least as well as today | 12, less what Stage 4 took |
| 6 | Opium on the desktop, then the 1.0 | Opium runs on it, and no program asked a break of the core for four weeks | 8 |

**What moves into Stage 4:** from Stage 2, text styled by ranges, images decoded aside in a bounded cache, a
texture updated at each frame, and short motion, a place, a size or an opacity; from Stage 3, notifications, the
tray, choosing files, one instance and the adapter for tokio. The trial on the Pixel opens Stage 5.

**Pluto's five effects move too,** each built before the screens that draw it, each with a plain form for a modest
machine, for saving power, and for less motion or transparency:

| Effect | Stage | Size, a first estimate |
|---|---|---|
| Gradients of several stops, straight and radial, dithered, with a grain | 4 | 1 |
| A straight fade at the edge of what scrolls, over a ground that is not one colour | 4 | 1 |
| Motion that lasts, at a capped rate, still while saving power | 4 | 1 |
| What lies behind a held element blurred, the element kept as an image and scaled | 5 | 2 |
| Motion that follows the finger, let go without a jump | 5 | 1 |

Stage 5b draws the desktop's three. The rest of Stage 2's drawing and motion stays there. The trial on the Pixel
times the blur.

**The engine is ported once, after Stage 5b:** its editor, its games and its examples, with the versions of wgpu,
accesskit and rmcp that uwui then uses. Until then it keeps the uwui of its move, and takes only the fixes that
it needs. From Stage 2 on, a milestone of the engine ports it at each stage's end, as ADR-0345 has it.

**What waits for that port:** the editor's new look, its panels still to come, those of the engine's systems, and
so the release 0.7. The rest of the engine's Stages 6c and 7 goes on beside uwui's stages. Games' interfaces wait
for Stage 2.

**Yuna's contract does not wait:** its types and its tests
([ADR-0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)) are written now.
The code that draws in Yuna does.

**The web joins the 1.0's platforms,** beside Linux, Windows and Android phones, through WebGPU alone. The path
that draws on WebGL2 and OpenGL ES is still removed. The desktop's budgets do not hold there; Stage 5b sets the
web's own.

**The rest of ADR-0353 and ADR-0354 stands:** the other stages' ends, what the 1.0 freezes, what waits for after
it, what is withdrawn.

**Left to M6d.10b:**

- the size of Pluto's effects, read again on Stage 1's cut;
- the web's size, and whether Pluto begins with one thin slice, the list of threads, a conversation read and a
  message sent, on Linux, on the Pixel and in a browser, as Pluto proposes. It would show the three platforms
  early, which answers ADR-0354's refusal: nothing to see for long;
- where a fix that the engine needs before its port is written, since uwui's `main` moves away from its commit
  and ADR-0276 takes commits of `main` alone;
- how uwui's GPU time is judged before Stage 2, since the engine's benchmarks, which judge it today
  ([ADR-0394](0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md)), stay on the old uwui.

## Alternatives considered

- **The editor and Yuna right after Pluto on the desktop,** Android and the web later: recommended to the owner,
  since the editor would wait some 13 milestones more, not 28 and the web's, and fall behind less. The owner chose
  Pluto whole first: one thing at a time, and the simplest order.
- **Plain colours first, Pluto's effects after Stage 2:** Pluto some 6 milestones sooner, but each screen drawn and
  judged twice. The owner refused it.
- **The whole of Stage 2 before Pluto:** 29 milestones, most of which no screen of Pluto uses.
- **The order of ADR-0398:** the editor tries the element's contract first, on many panels; but the program of
  every day waits for it and for Yuna.
- **The order of ADR-0354:** a game's interface tries the renderer first, by masks, blur and glass; but Pluto
  comes after some 36 milestones.
- **The web after the 1.0:** less to do before the freeze, but the web's limits, no thread that waits and no
  file, would meet a core already frozen.
- **The web on WebGL2 too:** it runs in nearly every browser today, but each effect is written and tested twice,
  for a lack that browsers are filling.

## Consequences

- The editor's panels, its look and 0.7 wait for Stages 1, 4 and 5, 44 milestones estimated, and the web's; 0.8
  too, which never ships before 0.7. Games' interfaces wait for Stage 2 after them, and so does the end of the
  engine's Stage 7.
- The port is one, onto a uwui that Pluto has tried, but larger: four stages of changes at once. If it outgrows
  a milestone, the owner is told before it goes on (ADR-0345).
- Meanwhile the engine keeps its versions of wgpu, accesskit and rmcp too: a newer one that it needs would bring
  the port forward, or be a decision of its own.
- Nothing as large as the editor tries the element's contract before Pluto. E1 designs it on the editor's own
  inspector, which lowers that risk.
- The weekly build of the engine on uwui's `main` fails once Stage 1 breaks its API. It blocks nothing.
- Pluto comes some 6 milestones later for its effects, and Stage 2 shrinks by about as much.
- The renderer meets a fade and a blur while Pluto is built, not after. What tries it hardest, glass, moving masks
  and shapes that morph, still comes after Pluto: a fault found there may ask to touch a Pluto already ported.
  Stage 1 still times paths, a mask and a blur.
- The 1.0 grows by the web. On Linux with an AMD GPU, a person sets three options of the browser until it needs
  none.
- On the web, Pluto writes again how it reaches its server and keeps its data. Its panel that shows web pages
  cannot exist there as it is.
- Pluto's, Slatty's, Opium's and Yuna's own plans follow this order.

## Validation and reconsideration

Read: what Pluto writes that it needs, the browsers' state. Tried: WebGPU, as above. Measured: a blur, a group
drawn apart and a transform, on the canvas's prototype, on a desktop GPU
([ADR-0243](0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)). Estimated: every size, by
ADR-0354, but the effects', estimated here from what each asks of the canvas. Not tried: uwui itself in a browser or
on the Pixel, its blur included. An effect that cannot hold its budget keeps its plain form, and the owner is told. The browsers are read again as Stage 5b begins.
Another order is justified if Stage 1's figures show that the renderer must change for masks or blur, if the
first screens of Pluto need more of Stage 2 than is written here, if the engine must take a newer wgpu, or if
its editor or its games need uwui sooner.
