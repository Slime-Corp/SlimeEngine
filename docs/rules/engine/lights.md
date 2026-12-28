# Light: its units, which lights are drawn, the sky's light

Concerns: `crates/slime-render/src/light.rs`, `crates/slime-render/src/environment.rs`, `crates/slime-world-render`

The lights of a scene, their units, which of them the renderer draws, and the light of the sky. The renderer is
`slime-render`; `slime-world-render` gives it the lights of a world. What a light does not reach is on
[the shadows' page](shadows.md).

## Units

- **Light is in physical units,** those of glTF, the scene format that the engine imports. A *directional* light's strength
  is an illuminance, in lux; a *point* or *spot* light's, an intensity, in candela. What surfaces reflect and emit, and the
  sky, are in nits, candela per square metre. Distances are in metres, angles in radians.
  ([ADR-0037](../../adr/0037-lights-in-physical-units-and-pre-exposure.md))
- **A light's color and its strength are two values.** The color is linear and not negative; the strength alone carries
  the unit. ([ADR-0037](../../adr/0037-lights-in-physical-units-and-pre-exposure.md))
- **The reference is Khronos's glTF Sample Viewer:** how a light fades with distance, up to its range and across its cone,
  and how surfaces reflect the sky. But within 1 cm of a point or spot light, a surface receives what it would at 1 cm,
  where the formula would grow without bound.
  ([ADR-0037](../../adr/0037-lights-in-physical-units-and-pre-exposure.md),
  [ADR-0039](../../adr/0039-image-based-lighting-computed-on-the-cpu.md))

## Which lights are drawn

- **Sixteen at most** (`MAX_LIGHTS`). Of a scene with more, the renderer draws the first ones, in the scene's order, and
  leaves the others out, with a warning the first time that it meets such a scene. It does not panic: a game's lights come
  from its data. ([ADR-0042](../../adr/0042-lights-beyond-the-most-drawn-and-checked-scene-values.md))
- **The game puts first those that matter.** For a world, `Frame::scene` does it when there are too many: the sky's sun,
  the other directional lights, which reach everywhere, then the point and spot lights nearest to a point that the game
  gives, such as its main camera's eye or its player's place.
  ([ADR-0106](../../adr/0106-the-measured-quick-wins.md),
  [ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **Every view of a frame draws the same lights:** those that can be drawn from the camera of each.
  ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **One rule says what a light may be,** `SceneLight::check`, in `slime-assets`. The cooker, the reader of cooked scenes,
  the world's `Light` component and the renderer's `Light::check` all call it; copies of it would drift apart. The
  renderer's adds the position, the direction and the shadow distance.
  ([ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **The renderer leaves out a light that its check refuses,** and draws the first sixteen of the others. It does not panic:
  a player edits such data, a disk damages it. A warning names the light when it is first left out, not at every frame.
  `slime-world-render` does the same for a light that its entity's transforms place where no number reaches, and
  chooses the sky's sun among the others. ([ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))

## The sky's light

- **What surrounds a scene is its environment** (`Scene::environment`), which a program makes from a `Sky`: its colors and,
  if it has one, its sun. It lights every surface and shows where there is none. Without it, the background is black, and
  only the lights and what surfaces emit light the scene: there is no ambient light beside it.
  ([ADR-0039](../../adr/0039-image-based-lighting-computed-on-the-cpu.md))
- **The sun lights surfaces through one light of the scene,** never through its disc in the sky. So its light is not
  counted twice, and a shadow takes the sun's light away and keeps the sky's. The disc is drawn with the background, and is
  not in the light that surfaces receive from the environment.
  ([ADR-0039](../../adr/0039-image-based-lighting-computed-on-the-cpu.md))
- **The sky and the scene are given the same sun.** A world gives it once, by [a mark on its light](world-draws.md); a game
  that draws without a world gives the same light to `Sky::sun` and to `Scene::lights`.
  ([ADR-0039](../../adr/0039-image-based-lighting-computed-on-the-cpu.md),
  [ADR-0084](../../adr/0084-what-the-world-draws.md))
- **Only a material's occlusion texture darkens the sky's light,** and it darkens nothing else. No shadow and no object
  does: the whole sky lights the inside of a box ([known debt](../../debt.md)).
  ([ADR-0039](../../adr/0039-image-based-lighting-computed-on-the-cpu.md))
- **An environment is made once for a sky, not at every frame:** it takes the processor tens of milliseconds. A sky that
  changes needs a new one. ([ADR-0039](../../adr/0039-image-based-lighting-computed-on-the-cpu.md))
- **A sky's color out of its range panics** (`Environment::new`), and so does a sun that the check refuses: unlike a light
  of the scene, it is a bug of the caller's. ([ADR-0039](../../adr/0039-image-based-lighting-computed-on-the-cpu.md),
  [ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))

## Not built yet

- **Many lights,** at [Stage 9a](../../ROADMAP.md#stage-9a--production-renderer--010), by a method chosen then, on
  measures, that keeps several ways of lighting possible in one frame. The cap of sixteen goes, and with it the choice of
  the first ones.
  ([ADR-0042](../../adr/0042-lights-beyond-the-most-drawn-and-checked-scene-values.md),
  [ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md))
- **The sky computed on the GPU,** at Stage 9a, which a game may replace.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))

## See also

- [From light to the image](hdr-image.md): the exposure, which turns nits into what a screen shows
- [Materials](materials.md): how a surface reflects light
- [What the world draws](world-draws.md): a light on an entity
- [Light, geometry and learned models from Stage 9a](light-ahead.md)
