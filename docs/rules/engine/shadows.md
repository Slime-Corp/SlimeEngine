# Shadows

Concerns: `crates/slime-render/src/shadow.rs`

What casts shadows, and what keeps them steady, clean and within their memory. All of it is in the renderer,
`slime-render`.

A *shadow map* is an image drawn from a light: each of its pixels, its *texels*, holds how far the light reaches before it
meets something. A point farther than that is in shadow. The shadows of the *sun*, the one directional light that casts
them, are in four maps, its *cascades*, each for a deeper slice of what the camera sees. A spot light has one, its *tile*.

## What casts a shadow

- **One directional light:** the first of those [drawn](lights.md#which-lights-are-drawn) whose `casts_shadows` is on, as it
  is by default. The others light what they face, through everything.
  ([ADR-0038](../../adr/0038-shadow-mapping.md),
  [ADR-0042](../../adr/0042-lights-beyond-the-most-drawn-and-checked-scene-values.md))
- **Every spot light drawn,** unless its `casts_shadows` is off: a game with many turns off those that need none.
  ([ADR-0058](../../adr/0058-shadows-for-every-spot-light-in-one-atlas.md))
- **No point light:** it lights what objects hide ([known debt](../../debt.md)).
  ([ADR-0038](../../adr/0038-shadow-mapping.md))
- **Every object of the scene, unless its `Instance::casts_shadows` is off;** it receives shadows all the same. The choice
  is the object's, not its material's: one material serves a floor that casts none and a wall that does. A whole *kind* of
  material may cast none, as the unlit one. ([ADR-0049](../../adr/0049-instances-that-cast-no-shadow.md),
  [ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **Every face of an object blocks the light,** whichever way it faces. Where a masked material cuts its surface out, light
  goes through. ([ADR-0038](../../adr/0038-shadow-mapping.md))
- **What is within 5 cm of a spot light casts no shadow from it,** so that the lamp around the light does not hide it. A
  larger lamp must not cast shadows, or the light must stand outside it.
  ([ADR-0061](../../adr/0061-projecting-the-shadows-of-spot-lights.md))
- **A spot light's cone casts shadows up to 80° from its axis.** A wider one lights through everything beyond.
  ([ADR-0061](../../adr/0061-projecting-the-shadows-of-spot-lights.md))
- **A floor hundreds of kilometres wide should be split into smaller triangles,** which the engine does not do: some GPU
  drivers lose precision across a single one, and may shadow it wrongly at a map's edge.
  ([ADR-0049](../../adr/0049-instances-that-cast-no-shadow.md))

## The sun's four maps

- **How far the sun casts shadows is the light's own setting,** `shadow_distance`, in metres from the camera, 50 by default.
  Shorter gives finer shadows. Beyond the last map, nothing is in shadow; shadows fade out at its edge.
  ([ADR-0050](../../adr/0050-a-shadow-region-that-follows-the-camera.md),
  [ADR-0064](../../adr/0064-cascaded-shadow-maps.md))
- **Each slice is twice as deep as the one before.** Where they end depends on that distance alone, not on the camera's near
  plane. ([ADR-0064](../../adr/0064-cascaded-shadow-maps.md))
- **Shadows never shimmer as the camera moves or turns.** Across the light, a map covers the sphere around its slice, whose
  size does not change as the camera turns; it moves by whole texels, on a grid fixed in the world. Fitted tighter, to the
  view or to the objects, it would change size, and they would shimmer.
  ([ADR-0050](../../adr/0050-a-shadow-region-that-follows-the-camera.md),
  [ADR-0064](../../adr/0064-cascaded-shadow-maps.md))
- **The finest map that holds a point shades it,** even past its own slice. At its edge, it fades into the next over a tenth
  of its width, so that no line shows between them. ([ADR-0064](../../adr/0064-cascaded-shadow-maps.md),
  [ADR-0065](../../adr/0065-reading-the-cascades.md))

## A lit surface never shadows itself

A surface is compared with its own depth in the map, which rounding and the texels' width make inexact.

- **The depth bias covers rounding alone:** a constant, the same for every light, that does not grow with the slope.
  ([ADR-0050](../../adr/0050-a-shadow-region-that-follows-the-camera.md),
  [ADR-0061](../../adr/0061-projecting-the-shadows-of-spot-lights.md))
- **An offset covers the slope:** a point is looked up in the map moved off its surface, towards the light, by 4.5 texels
  times the sine of the angle between the surface's normal and the light's axis; for a spot light too, though its rays
  leave that axis. A shadow may stand that far off what casts it ([known debt](../../debt.md)).
  ([ADR-0062](../../adr/0062-looking-spot-shadows-up-off-the-triangle.md),
  [ADR-0063](../../adr/0063-a-smoother-shadow-filter.md))
- **That normal is the triangle's own,** never the mesh's smooth one: the facets of a coarse mesh would shadow themselves.
  ([ADR-0062](../../adr/0062-looking-spot-shadows-up-off-the-triangle.md),
  [ADR-0065](../../adr/0065-reading-the-cascades.md))
- **The filter decides the offset and the margins.** Every map is read through one filter, Castaño's, over 5 × 5 texels, which
  softens a shadow's edge. It reads up to three texels away; from that come the offset's 4.5, the 8 texels that a tile sees
  beyond its cone, and the 4 that a cascade leaves unused inside its edges: a filter that reads farther
  needs larger ones.
  ([ADR-0063](../../adr/0063-a-smoother-shadow-filter.md), [ADR-0065](../../adr/0065-reading-the-cascades.md))
- **A cascade's range of depths is at least as deep as the map is wide,** however close together the objects lie: over a
  shallower one, the bias is less than the rounding. Whoever changes how it is fitted checks the bias again on three
  drivers: lavapipe and WARP, which draw on the processor, and RADV, for AMD's cards on Linux.
  ([ADR-0047](../../adr/0047-reversed-depth-with-an-infinite-far-plane.md),
  [ADR-0065](../../adr/0065-reading-the-cascades.md))

## Memory

- **Two images hold the maps,** the *atlases*, 64 MiB each: one for the sun, one for the spot lights. The first frame that
  needs one makes it, and the renderer keeps it: a program without such shadows holds neither.
  ([ADR-0061](../../adr/0061-projecting-the-shadows-of-spot-lights.md),
  [ADR-0064](../../adr/0064-cascaded-shadow-maps.md))
- **Every spot light that casts shadows has a tile,** of a size that their number alone decides: 2048 texels a side for up
  to four, 1024 from five to sixteen. So one light more may soften the shadows of all.
  ([ADR-0058](../../adr/0058-shadows-for-every-spot-light-in-one-atlas.md))
- **Views share both.** The first view of a frame that draws shadows draws the spot lights' tiles, for all of them. The sun's
  atlas holds one view's maps at a time: each view draws its own before it reads them.
  ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md), [ADR-0127](../../adr/0127-the-settings-of-a-view.md))

## Not built yet

- **The shadows of point lights,** at [Stage 9a](../../ROADMAP.md#stage-9a--production-renderer--010).
  ([ADR-0056](../../adr/0056-stage-3d-anti-aliasing-and-spot-light-shadows.md))
- **Tiles sized by how large each light shows on screen,** at Stage 9a. The renderer must first know a light from one frame
  to the next, so that one near the limit of two sizes does not change at every frame. The API stays as it is.
  ([ADR-0058](../../adr/0058-shadows-for-every-spot-light-in-one-atlas.md))

## See also

- [What the renderer draws](renderer.md): reversed depth, what is drawn out of the camera's sight, parts of one image
- [Views and their settings](views.md): a view without shadows, or that shows them alone
