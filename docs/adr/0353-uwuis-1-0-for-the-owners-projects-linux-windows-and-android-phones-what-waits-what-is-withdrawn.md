# 0353. uwui's 1.0 for the owner's projects, on Linux, Windows and Android phones; what waits, what is withdrawn

- Status: Accepted; supersedes in part [0181](0181-uwuis-scope.md) (the web's trial before the API
  is declared stable; its core built for iOS), [0190](0190-uwuis-requirements.md) (what uwui runs on
  and offers at its 1.0; its publication then), [0197](0197-uwuis-repository-public-from-now.md)
  (the announcement, releases, the site and contributions at the 1.0),
  [0199](0199-uwuis-targets-tools-and-references-narrowed.md) (when `uwui new` and `uwui bundle`
  come), [0213](0213-uwuis-reach-its-lead-its-themes-and-agents.md) (macOS, the trial on iOS, the
  budget of porting, the gallery and the agent bench before the 1.0),
  [0214](0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md) (when uwui's patronage
  opens), [0233](0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md) (macOS, televisions and iOS
  aimed at for the 1.0; tvOS built in CI from the move),
  [0243](0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md) (the canvas on
  WebGL2 and OpenGL ES), [0247](0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md)
  (the canvas on WebGL2 and OpenGL ES),
  [0276](0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md) (releases taken from
  crates.io at the 1.0),
  [0279](0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md)
  (the engine moved onto uwui's windowing layer on macOS before the 1.0),
  [0289](0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md) (when
  uwui's contributions open), [0292](0292-a-quick-check-without-nix-when-contributions-open.md)
  (when uwui's contributions open) and
  [0338](0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)
  (when M6d.7d3 and M6d.7d4 run); superseded in part by
  [0399](0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md) (when the web comes) and
  [0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) (macOS's window at the 1.0)
- Date: 2026-12-24

## Context

uwui's roadmap and ADR-0190 held 118 promises. Read on 2026-12-24 against what the engine and the
owner's eight programs write that they need:

- 42 are asked by the engine or its games, most of them by programs too;
- 34 more by the owner's programs alone;
- 29 are useful, and nothing that is planned needs them before the 1.0;
- 13 are asked by nobody, or replaced by something simpler.

A public launch, with its site, its comparisons and its strangers' needs, is work of its own, which
the owner's projects do not wait for.

## Decision

The owner's decisions of 2026-12-24, one at a time.

**uwui's 1.0 is for the owner's own projects:** the engine and its games, and the programs that
[ADR-0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md) orders.
**The public launch comes after it,** a stage of its own: publication, announcement and outside
contributions; the site, the book and the small finished applications; `uwui new`, `uwui bundle` and
`uwui doctor`; the gallery of mock-ups, the same application written with each rival, the agent bench
against six rivals and the test of signature; patronage. Nothing is on crates.io before it: the engine
and each program name uwui by one exact commit, a release's own once there are some.

**At the 1.0: Linux, Windows and Android phones.** After it:

- **macOS's rest.** M6d.7d2 ends, both M6d.7d2a and M6d.7d2b, and CI keeps building and testing uwui on macOS;
  M6d.7d3 and M6d.7d4 wait. Until then uwui reads no key on macOS, and the 1.0's documents say so.
  The engine stays on winit there.
- **The web,** its trial included, through WebGPU alone. CI keeps building uwui's core for it, so
  that nothing closes the way. The path that draws on WebGL2 and OpenGL ES, a second store of the
  canvas's items and CI's part `gles`, is removed before Stage 2 draws its effects: each would be
  written and tested twice.
- **Televisions, iOS and tvOS,** their trials included, with Aerith, which asks them. CI does not
  build for iOS nor tvOS until then.
- **The renderer on the CPU, HDR images, video without a copy, extensions, the live inspector,
  updates.**

**Withdrawn,** and back if one of the owner's projects asks: AVIF, JPEG XL, HEIC and Lottie; spelling
checked; the stylus's pressure and tilt, a stylus acting as a mouse; the map of tiles; shortcuts that
work without the focus; one service of files and the network for every platform. The budget of
porting stays between Linux and Windows, and is dropped elsewhere.

**Neither uwui nor an application on it ever aims at one maker of GPUs.** Each asks the device what it
can do. A workaround for one driver's bug is named, kept to the case that shows it and never needed
elsewhere. The documents name the GPUs on which uwui was really run.

**The lead of three times stays,** on each line where the rival's own cost is larger than the
measures' noise; elsewhere, beating the line is the bar.

## Alternatives considered

- **The public launch at the 1.0,** as ADR-0190 had it: strangers find defects that the owner's
  programs hide, but some ten milestones of comparisons, tools and pages before the owner's projects
  are served.
- **The web withdrawn whole:** recommended, since no project asks it, and the shared code would no
  longer mind the browser's limits. The owner keeps it for the launch: a showcase that runs in the
  browser.
- **The web on WebGPU and WebGL2:** nearly every browser, and old machines without Vulkan, but each
  mask, blur and shape written twice, or held to what WebGL2 can do.
- **macOS finished now:** the subject is fresh, but two milestones more for a platform that the 1.0
  leaves out.
- **Everything kept for after the 1.0:** no door closed, but each choice of architecture bound by
  promises that nobody waits for.

## Consequences

- On 2026-12-24, WebGPU reaches 88 % of visitors by caniuse. Firefox on Linux and on Android lacks
  it, and Chrome on Linux with an AMD GPU keeps it behind a flag: read again before the launch.
- An old computer without Vulkan nor Direct3D 12 does not run uwui at its 1.0.
- uwui is untried on NVIDIA's and Intel's GPUs: the 1.0 says that it is designed for every maker and
  names those that it was tried on.
- Bringing the web's old path or a withdrawn format back is a work of its own.

## Validation and reconsideration

Read: the needs that eight programs and the engine write, each count checked against their text;
WebGPU's state in the browsers' own list. Estimated: the milestones. Another decision is justified if
one of the owner's projects needs what waits, or if the Pixel's Vulkan driver cannot draw uwui.
