# What the world draws

Concerns: `crates/slime-world-render`

Which things of a world are seen, and what turns them into the list that the renderer draws at each frame. The world is
in `slime-world`, the renderer in `slime-render`; the *bridge* between them is `slime-world-render`.

## In the world

- **The world says what is drawn, and holds no GPU object:** its components name meshes by asset ID. The GPU objects live
  in a cache outside it (`slime_render::AssetCache`). A lost GPU device, or meshes cooked again, therefore leave the world
  as it is, and it runs without a GPU. ([ADR-0079](../../adr/0079-the-engines-own-world.md),
  [ADR-0084](../../adr/0084-what-the-world-draws.md))
- **Three components decide.** `Meshes` places cooked meshes, each drawn with the material that the cooked mesh names,
  and says whether they cast shadows. `Light` places a light at its entity's origin, along its −Z axis. `Hidden` leaves
  out its entity, all its descendants, and their lights. Another material for one entity waits for a game that needs it.
  ([ADR-0084](../../adr/0084-what-the-world-draws.md))
- **The sun is given once:** a directional light of the world that says it shows in the sky (`in_sky`). The bridge gives
  it to the sky, as its sun, and to the lights, first among them, so that its shadows are the ones drawn if it casts any.
  If several say so, the first is the sun, and the log says it. The sky's colours come from the game, through the bridge
  (`FrameBuilder::set_sky`). ([ADR-0084](../../adr/0084-what-the-world-draws.md))
- **The cameras, the exposure and the bloom** are the game's, not the world's.
  ([ADR-0084](../../adr/0084-what-the-world-draws.md))

## The bridge

- **The renderer does not depend on the world,** nor the world on any crate of the GPU: only the bridge knows both.
  ([ADR-0079](../../adr/0079-the-engines-own-world.md), [ADR-0084](../../adr/0084-what-the-world-draws.md))
- **What is drawn is loaded without the game asking.** The bridge asks [the cache](loading.md) for each mesh that it
  lacks, and leaves it out of the frame meanwhile. `Frame::loading` counts the meshes on their way: a game that shows a
  scene whole waits until there are none. ([ADR-0084](../../adr/0084-what-the-world-draws.md),
  [ADR-0128](../../adr/0128-asset-requests.md))
- **Each frame is built again from the whole world,** which stays the one truth. From one frame to the next, the bridge
  keeps only memory that it reuses, and caches of what it is given, such as the sky's environment; never a second model of
  the scene, no more than [the renderer](renderer.md) does. ([ADR-0111](../../adr/0111-the-frame-contract.md))

## Which entity is at a point

- **Each instance carries its entity's handle** (`Instance::pick`), so that [picking on the GPU](editor-drawing.md) gives
  the entity itself. The world says whether it still lives. ([ADR-0130](../../adr/0130-picking.md))
- **Picking works without a GPU too:** `Picker::cast` gives the entity whose mesh a ray meets first, each mesh placed as
  the bridge places it. The ray meets both faces of a triangle and nothing hidden. It also stops at what a material's
  mask cuts out, which picking on the GPU lets through. ([ADR-0130](../../adr/0130-picking.md))

## Not built yet

- **Only what changed, built again:** the bridge will keep what it draws from one frame to the next, and update what the
  world's ticks say changed. What it keeps is a cache, which can be made again from the world at any time. This comes when
  building a frame costs more than drawing it (the benchmarks `world.frame.100k` and `render.instances.100k`), and
  before the large worlds of [Stage 10a](../../ROADMAP.md#stage-10a--large-worlds--012) at the latest.
  ([ADR-0111](../../adr/0111-the-frame-contract.md))

## See also

- [A frame that owns what it draws, its views and their settings](views.md): what the bridge hands the renderer
- [The time of a frame and of a game](time.md): where a thing is drawn between two steps
- [Light](lights.md): which lights are drawn when there are too many, or when one is wrong
- [The viewport](editor-view.md): what the editor's user hides, which is not the level's
