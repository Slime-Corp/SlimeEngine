# The engine measured against the market

Concerns: `docs/measurements.md`, `docs/ROADMAP.md`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

What the engine, its editor and its games are judged against: the *rivals*, the market's best games and engines. How they
are named and measured, by how much the engine leads them, and what people judge where no figure can. *The rival engine*
is the one of that rank in which anyone can build a scene. [The quality bar](../../quality-bar.md) names them all
and holds the figures. None is measured beside the engine yet.

- **A game is named as a bench alone,** in the roadmap's [rivals](../../ROADMAP.md#rivals) and in [the measurements](../../measurements.md),
  with its version, its settings and the date; an engine, wherever this one is compared with it. Never as an inspiration: nothing about a game of the owner's names another
  game. ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **Each measure on the owner's games and account waits for the owner's consent.**
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **The best rival on each criterion is the bar, and the engine leads it by a margin.** Against games, on what a player
  lives, hitches, the time to control, loads and latency: 2.5 times better, and a steadier image. Against the rival engine,
  on the same scenes: 4 times less processor, memory, start and build size; 1.75 times less GPU time and power for an equal
  image; for an equal GPU time, an image closer to that of the [reference path tracer](light-ahead.md), slow and exact. The
  least is to beat the best on every line. ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **The rivals are measured first,** then the engine, as the stage that a figure touches is built. A figure missed is debt
  until it is met. ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **The engine has no look of its own.** Faces and characters come from people captured or from artists, never from one
  library ready to use. The store of plugins and assets, once there is one, pushes no look. No library of ready-made
  effects of menus is made: it would make menus alike.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))

## Not built yet

### Measuring the rivals

- **Games are measured from outside, the rival engine on the same scenes.** A tool measures a game on PC, on the owner's
  machine and on the Steam Deck. The rival engine draws scenes rebuilt alike with the engine's own assets: every cost at
  equal content, the image against the path tracer's.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **The tools come at [Stage 6e](../../ROADMAP.md#stage-6e--the-market-measured),** beside Stage 7: that one; a light sensor
  on the screen, which times an input to the light it causes; a tool of blind tests; the rivals' editors on the same level,
  and their compiling. They and the scenes rebuilt are there before Stage 7's criteria are judged.
  ([ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md),
  [ADR-0345](../../adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md))
- **Physics, sound, characters' AI, animation and the network** are judged against games and the rival engine, with the
  same margins. Their figures are set as the stage that builds each starts: years before, they would be guesses.
  [Those of physics, sound and animation](promises.md) are set.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0372](../../adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md))
- **The editor** opens the same level as the rivals' editors, and is 4 times better than the best on each line.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))

### Judged by people

- **Blind tests end each stage that touches rendering.** People compare captures of the engine and of the rival engine on
  the same scenes, or of the engine and of games, without knowing which is which: the owner and relatives first, the
  community after 0.14. ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **The *test of signature* ends these stages too.** Judges shown the engine's looks among other engines' games guess which
  share an engine: they must recognise the engine's no more often than chance. Hence
  [nothing that makes a look is on by default](hdr-image.md).
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **Realism is judged subject by subject,** skin, faces, vegetation, water and the rest: against the path tracer,
  photographs taken in known conditions and the rivals' captures, with its cost on each [tier](tiers.md).
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **Stylised games and menus are of the first rank too.** A scene for each style and a menu of reference are made with the
  engine's own art; no scene copies a game's look. They are judged blind against the rivals of their kind, the styles at the
  same cost on each tier. The menus' foundations come at Stage 7; the styles' tools, which the artist drives, at
  Stage 9a; animation in steps, and a timeline that animates menus without code, at Stage 9b.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))

### Worlds and characters

Measured from [Stage 10a](../../ROADMAP.md#stage-10a--large-worlds--012).

- **Characters have three levels of life.** Those in sight are at least 2.5 times as dense as in the best game's busiest
  street, for the same frame budget. Each one near the player has a schedule, perception and a memory of the player's acts:
  no hollow extra within a distance that Stage 9b sets. Those out of sight are simulated, lighter.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **There is no visible limit to the distance seen.** Everything shows at its true distance, to the horizon and from any
  height. Shadows and light hold far, simpler. No detail appears in sight.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))

### Creating, and agents

- **The *creation bench*:** fixed tasks done in the engine and in the rival engine by the same person and agents, the
  quality judged blind. 4 times less waiting for the machine; 2.5 times less human time, whose bias is written beside each
  figure; solo human hours per accepted asset (retakes and integration included) are recorded beside them (owner, 2026-12-30;
  [solo production](solo-production.md#provenance-status-and-three-tier-checks)).
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **The *agent bench*, at each release:** the same tasks given to the same agents in the engine and in its rivals, each with
  its own tools for agents. The goal, provisional: at least the best's success, on fewer tokens. Agents of several providers
  run it, a cheap or local model among them. Before the first run come a command that makes a new game, and cooking that
  works outside this repository. ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md),
  [ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))
- **Documentation written for agents ships with the engine,** and each new game gets an `AGENTS.md`.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- ***Tester agents* end each stage,** from Stage 7 on: they play the test games from end to end through the engine's MCP
  server, and report what blocks, crashes or misses a budget.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md))

## See also

- [The quality bar](quality-bar.md): frames, latency, memory, power
- [Building within budgets](build.md): the rivals' compiling
- [Worlds by density, and how content is made](worlds-content.md)
