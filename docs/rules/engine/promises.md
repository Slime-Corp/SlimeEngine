# What the engine's systems promise

Concerns: `docs/ROADMAP.md`, `docs/minutes-of-play.md`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What each system of the engine brings with it as it is built, and what those still to come must give a game: sound, characters, mods,
the network and the rest. Their figures are budgets of the [quality bar](../../quality-bar.md#budgets). Physics, light, worlds and
characters' bodies have [pages of their own](#see-also).

## Every system

- **A system is done when it has four things:** a format in text that merges, dense curves apart in binary, made again from their
  source; a preview in the editor, simple, with the settings that need an eye; its tools for agents, whose answers serve
  without seeing an image; and an automatic check, without a window.
  ([ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))
- **Its crate brings the format and the check;** the preview and the tools close the stage at the latest. The graph of its domain, as
  that of materials or of characters' AI, comes with its stage; the procedural sound graph waits for Stage 11 (owner, 2026-12-30). Stage 11 keeps the full editors, and their polish.
  ([ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))
- **A promise is a budget,** checked in CI where it can be. The stage that builds a system measures it; until then, its figure is a
  target. ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **The figures of physics, sound and animation** are confirmed by each system's first milestone, which may tighten them without
  asking; only the owner loosens one. Hair, cloth and faces have none: the milestone that builds each measures first, then puts
  one to the owner. ([ADR-0372](../../adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md))
- **No provider of AI is needed:** a system's tools serve any agent, through [the engine's server](engine-tools.md), and the guides
  for agents are plain text. The servers of other tools, as Blender's own, are recommended beside it, never needed.
  ([ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))

## Not built yet

### While a game runs

- **No GPU pipeline is created after a level starts,** from [Stage 9b](../../ROADMAP.md#stage-9b--content-production--011). A
  *pipeline* is the shaders of a draw, compiled by the driver: created during play, it makes a frame late. All those that a level
  uses are listed as the game is cooked, created while the level loads, behind its progress, then kept in the driver's cache. CI
  replays a game and checks that each one it asks for is in the list. Shaders reloaded while a game is developed are outside the
  rule. Until then, the renderer creates all of its own as it is made.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **A game has a budget of pipelines,** set with Stage 9b's graph of materials: it bounds the variants that a graph can make.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **A change is seen within a second,** measured from Stage 8 on: an asset, a scene or a shader, in the running game and in the
  editor. So is a game's Rust code, reloaded with its state kept; Stage 8 weighs how. [Today's reloads](hot-reload.md) have no such
  figure.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **Recorded runs are played again through the test games at each push,** from [M7.6](../../plan/m7.6.md),
  to find the commit that breaks or slows one. ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))

### Sound, fights, characters

- **Sound is the engine's own, and complete.** Music follows the action, from [M7.11](../../plan/m7.11.md); loudness
  normalisation and bus ducking come in Stages 7 and 9b, and the procedural sound graph moves to Stage 11 beside the full
  sound editor ([solo production](solo-production.md#audio-mix-basics-and-procedural-sound), owner, 2026-12-30). Bridges to
  FMOD and Wwise are optional crates.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **Each animation has a track of combat,** at Stage 9b: a blow's start, its active frames and its recovery, the zones that hit, when it
  may be cancelled, its stops on impact. The simulation reads it, and replays it the same.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **Characters' AI,** at Stage 9b, beside navigation: seeing and hearing, behaviours edited as graphs, schedules, factions and the
  memory of what the player did, both saved with the story's state. The rules of a particular game stay in the game.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **That AI is classical, language models apart.** In tools, they write variants of lines, which authors read and freeze. In play,
  they are an optional module, off by default, which each game chooses: on the player's machine, within measured budgets, bound
  by facts that the authors write; on a server, only a game's own. They say words, and never decide what changes the world.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))

### Scripts and mods

At [Stage 8](../../ROADMAP.md#stage-8--extensibility--09).

- **A game's scripts and its mods share one sandboxed runtime,** reloaded while the game runs. The language is open; WebAssembly is a
  candidate. What consoles forbid, code made while a game runs, is checked against their terms before the choice.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **Mods serve every game that enables them,** data first: levels, assets, quests. Code runs only in the sandbox, with the rights
  that it declares and limits of memory and time; a mod that fails is stopped alone. The manifests of mods are signed, and so are
  plugins. The editor is the modders' tool. A mod cooks its own materials, whose pipelines are created as it loads.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))

### The network

At [Stage 10b](../../ROADMAP.md#stage-10b--networking--013).

- **The server holds the authority,** and finds cheating on its side. No anti-cheat in the system's kernel, ever: it would shut out
  Linux and the Steam Deck. Easy Anti-Cheat and BattlEye are optional crates.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **What a player feels is measured,** from an input to its effect seen, not the server's rate alone. A simulator of bad networks,
  latency, loss and jitter, runs in the editor and in CI, agents playing several clients.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **A game goes on when the player who hosts it leaves,** with another host. Players of different stores play together: a player's
  identity belongs to no store. ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))

### For every player

- **Accessibility:** at Stage 7, controls that can be remapped, subtitles, modes for colour-blind players, camera shake and motion
  blur that can be turned off. Then the Xbox Accessibility Guidelines are the list, native and checked: menus read aloud, sounds captioned with their
  direction, the game's sound lowered while a screen reader speaks, help to aim, sizes of text, controls with one hand. A game
  chooses what it turns on. ([ADR-0175](../../adr/0175-the-quality-bar.md),
  [ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **Languages,** at Stage 9b: tables of translation through Fluent, which [uwui brings](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/text.md), with plurals and the
  formats of dates and numbers; voices for each language; text from right to left. A fake language in CI, longer and accented,
  finds texts untranslated or cut. ([ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md),
  [ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))

### For agents

- **What agents gain comes in an order:** what [compares and finds](engine-tools.md#not-built-yet), as soon as a milestone
  touches it; [more ways to play](engine-families.md#not-built-yet), at Stage 7; then tools that a game declares.
  ([ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))

## See also

- [A simulation and a presentation](simulation.md), and [the same bits on every system](tasks.md#the-same-bits-on-every-system)
- [Physics](physics.md); [characters and performances](characters.md)
- [Light, geometry and learned models](light-ahead.md); [worlds, and how content is made](worlds-content.md)
- [The engine measured against the market](market.md): what is judged against rivals
- [The files read and written](files-read.md): what players send each other
