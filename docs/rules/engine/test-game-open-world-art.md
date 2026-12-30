# The art of the open world's test game

Concerns: `games/open-world/place`, `games/open-world/assets`

How the place of [the test game](test-game-open-world.md) is made, and the bar that its art is held to. Who made what, and under which licence: [the source assets](cooking.md#the-sample-games-source-assets).

- **Scripts make it all, in `games/open-world/place` (owner, 2026-12-30: Blender alone):** the pieces, the pictures of their matters, the scene files. An arrangement changed in the editor is taken back to the scripts, which would
  else write over it. Refused for now: models made by generative tools.
- **A piece's paint is a flat colour times the picture of a *matter*,** brick, asphalt, cloth, one of the 42 that all pieces share, laid at its true size: a brick is 194 by 57 mm on every wall. A few pictures then
  dress the whole place. Refused: a set of pictures for each piece, which would fill the memory.
- **Two faces never lie in the same place:** the build draws them a millimetre apart, or they would flicker as one walks.
- **What the renderer lacks is stood in for, and goes when it comes, at Stage 9a:** a faint glow of the ceilings, for the light that bounces; metals half metal, for the reflections; lamps turned down as spots, as the light of a bare
  one crosses walls.

## Not built yet

- **The whole place, its street, its wood and the town around, is made again as near to a photograph as can be, its pieces modelled by hand in Blender, not by scripts (owner, 2026-12-30):** [one corner first](../../plan/m7.4.md), then the rest at its level, the whole in one Blender file before any of it enters the engine (owner, 2026-12-31). That file is then the source of
  what is made so; until the engine takes it, the scripts keep the game's pieces and its scene files.
- **The garage's front is the least that each element of the place is held to (owner, 2026-12-31),** what is only seen from afar or never reached among them: a new piece is judged beside it, in the same light. The vehicles are made
  last, once the rest of the place is.
- **A model made so enters the engine in three steps (owner, 2026-12-30):** the owner approves it on sight; a second look, by one who did not make it, says what still lacks realism; the owner chooses what is corrected.
- **The best studios' work is what it must beat, not what it comes near (owner, 2026-12-30).** The time that takes is no argument against a choice. What is below it is said, and never called better
  before [a comparison side by side](../../quality-bar.md).
- **Wear of its own for each piece** comes with [the surface's layers](materials.md#not-built-yet), at [M7.5d1](../../plan/m7.5d1.md): masks laid over the matters that the pieces share already. Until then, two placements of a piece wear alike, and a worn
  one is a piece apart.
- **What the eye singles out is unique,** a rock by the path, a sign, a tool **(owner, 2026-12-30).** What exists in number in life, tyres, posts, bolts, shares a base, each with its own
  wear and tilt. A check counts each mesh's placements and refuses more than its kind allows, at [M7.4c](../../plan/m7.4.md).
- **A scan under CC0 is raw matter, never placed as it comes (owner, 2026-12-30):** taken at its highest resolution, then given its shape, its wear and its colour for the place. None is used yet: scripts draw every matter.
  Pictures of matters may be fetched; a model made by others, a car or a tree, is asked for first.
- **The car that is driven is an invented one,** without a real model's shape or name. The owner accepts its outline, then its driving place, before it is finished. It and the person are published under CC0, so
  whatever they are made from must be: MPFB's packs under CC-BY, and MB-Lab, whose output is under the AGPL, are left out.
- **Shop windows stand open, the panes of vehicles are opaque, and the person is covered,** by a cap, a mask and gloves, until Stages 9a and 9b: today glass is opaque, and neither skin nor hair is drawn as such.
- **A `.blend` retouched by hand is kept with the assets' releases,** once checked for personal paths, and listed as they are; what a script makes keeps the script as its source. None enters this
  repository.
