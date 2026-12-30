# What SlimeEngine is for, and the games that lead it

Concerns: `docs/ROADMAP.md`, `docs/minutes-of-play.md`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Whom the engine is made for, which games weigh on its design, when it opens to others and what it owes them. Read it before a
design or a change of direction. What each system must reach is on [another page](promises.md).

## Whom it is for

- **The engine is judged as a whole,** against Unreal, Unity and Godot, and is to be better as a whole, never on one feature
  alone. ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **It is made first for a solo creator or a small team, helped by AI agents (owner, 2026-12-30),** making games of the
  class that large studios make. Large-team tools come later. Refused: small teams alone, and rewriting Blender inside the
  engine. ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **Until it opens, the owner's games direct it.** A need from outside enters only if it is general. Other uses, as film or
  architecture, are welcome, but no feature enters for them alone.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **3D comes first, and there is no separate 2D renderer.** The same one draws 2D and stylised games, through pieces that the stages
  add where they are needed, as sprites or crisp sampling for pixel art.
  ([ADR-0052](../../adr/0052-amend-roadmap-before-0-1.md))
- **The owner decides, alone, until 1.0.** Others propose; what is decided is public, in the pages of rules.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))

## The games it is weighed against

- **Three *profiles*, kinds of games, lead the stages:** the realistic open world, stylised action and the 2D game. Each stage is
  planned and checked against them.
  ([ADR-0346](../../adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md))
- **No design blocks the other profiles,** which the [roadmap](../../ROADMAP.md#vision) lists. Each design is weighed against
  the three that lead, and checked not to block the others. Nothing is built for those ahead of time.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **What a profile asks is in its [minute of play](../../minutes-of-play.md).** The minutes are read again when a stage is planned; a
  new kind of game joins the profiles with its own.
  ([ADR-0346](../../adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md))
- **Each style aims at the best image possible:** realistic, anime, painted or drawn by hand. A game sets *visual targets*,
  reference images on its target hardware at its frame rate. A technique of rendering enters the engine to close a measured gap,
  between the game's image and these or [a rival's](market.md), never because another engine has it.
  ([ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md))
- ***Hunna Wood*, in `games/hunnawood`, is the sample game** until the test games below: a role-playing game of the owner's. Its
  README tells only what can be played; its story and its world, but for what the stages need, stay out of the repository.
  ([ADR-0067](../../adr/0067-hunna-wood-replaces-nightwatch.md))

## What is given to others

- **Finished or absent.** A feature is in a release only once it meets its bar, its budgets, its tests and its documentation, on
  the platforms that it promises. Before that, it waits behind an option marked experimental, its documentation says its state,
  and it is never presented as finished. ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **A version comes out when it is ready:** no calendar, no version of long support. Before 1.0 any API may break,
  [the user's data never](save-files.md#the-users-data). ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **The engine and the editor send nothing over the network of their own accord,** ever.
  [Crash reports](errors.md#not-built-yet) will leave by the user's choice alone. A game may add statistics, through an
  optional crate, only with the player's consent, which the player can withdraw.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md),
  [ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **The repository is public, the engine not announced,** until version 0.14, [Stage 11](stages.md)'s, and there is no private alpha.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **The engine is complete without [what is sold around it](../../ROADMAP.md#horizon):** online services, a store of plugins and
  assets, support for studios, a programme of partners, whose voice on priorities is an opinion, never a decision. These are
  closed products, outside this repository, on which no ADR depends.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md),
  [ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **Bringing one's own AI agent stays free and open for good,** through [the engine's server for agents](engine-tools.md). The paid
  assistant to come, hosted for the editor, sends a project only when the user asks it to.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))

## Art and the logo

- **Art comes first from libraries under CC0,** as Poly Haven or Kenney, and from scans that the owner takes. What cannot be found
  is commissioned, first for the 2D game sold and one stylised scene of reference; the first test game's is
  [made in Blender](test-game-open-world.md#its-art) (owner, 2026-12-30). Captured faces are those of volunteers who consented in writing.
  ([ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md))
- **The engine is neutral on how a game authors its source assets (owner, 2026-12-30; amends
  [ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md)):** models in the engine or its official tools keep
  [strict licence and training-data rules](dependencies.md#fonts-and-learned-models); a game's generative 3D or synthetic
  voices are judged by the quality bar alone, with an optional AI flag in
  [provenance manifests](solo-production.md#provenance-status-and-three-tier-checks).
- **The engine's logo is not under the code's licence:** its author keeps its rights. It may be shown, unchanged, to refer to
  SlimeEngine; it may not be another project's, a fork's included, nor suggest that a project is SlimeEngine or endorsed by it.
  ([ADR-0184](../../adr/0184-the-engines-logo.md))

## Not built yet

- **Each leading profile has a small *test game*:** `games/open-world`, `games/stylised` and `games/metroidvania`. It grows only by
  what the stage in progress needs, and every stage ends with them grown and run.
  ([ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md),
  [ADR-0346](../../adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md))
- **`games/open-world` takes *Hunna Wood*'s place** at [M7.4](../../plan/m7.4.md), as [a game of its own](test-game-open-world.md) (owner, 2026-12-30), no longer
  today's zone under another name. *Hunna Wood* leaves for a private repository,
  under the engine's licence, its assets still under CC0, and resumes when the engine is ready, as a client from outside.
  ([ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md))
- **The realistic open world is played in the first and the third person,** changed at any moment, from
  [M7.9](../../plan/m7.9.md). Both are one body and one simulation: aim comes from the input, never
  from the view, which changes the camera and what is drawn. A game may offer one view alone.
  ([ADR-0346](../../adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md))
- **The first game sold is the 2D test game,** around Stage 9b, after [its free demo](stages.md). Its code is public, under MIT-0;
  its whole content, levels, art, music and identity, is in a private repository, the demo's too. Its genre is decided when the
  demo is planned.
  ([ADR-0346](../../adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md))
- **The engine opens at 0.14,** when an outside project can be built without touching it: it is announced,
  [takes code from outside](licence.md), and has [what a newcomer needs](../../ROADMAP.md#stage-11--production-readiness--014-then-10),
  in English: templates, each drawn from a real game, a book, a site. CI checks the templates, and builds and runs the book's
  examples. ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **At Stage 10b, the engine's server, its relay for games that a player hosts and their protocols** are published with it, and run
  anywhere: what is sold is their hosting and their operation.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **After 1.0, nothing public breaks within a major version:** neither the C ABI nor a façade of Rust chosen for games, which a tool
  checks. What must change is first deprecated, and announced; a 2.0 comes with a tool that migrates code, projects and assets.
  What lies behind the façade stays free to change. ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))

## See also

- [The stages and releases still to come](stages.md)
- [The engine measured against the market](market.md), and [the quality bar](quality-bar.md)
- [The licence, contributions and vulnerabilities](licence.md)
- [The workspace](workspace.md): what belongs to the engine, to an official module or to a game
