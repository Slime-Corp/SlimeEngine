# The test game of the realistic open world

Concerns: `games/open-world`, `games/open-world-rules`, `games/open-world-editor`, `games/hunnawood`, `docs/plan/m7.4.md`, `docs/plan/checkpoint-b.md`

What the first test game is, how its art is made and what judges it. It stands in plain blocks, and replaces *Hunna Wood*, the sample game, at the end of
[M7.4](../../plan/m7.4.md); until then *Hunna Wood* holds the checks and the measures. Why the engine has test games: [What SlimeEngine is for](aims.md#not-built-yet).

## Its code

- **Its rules are a crate of their own, `games/open-world-rules` (owner, 2026-12-28),** which builds without a window, a GPU, sound or uwui, so that a server, a replay or a test runs them alone.
  `scripts/check.sh` refuses such a dependency.
- **What the renderer tells the rules, as how lit a place is, enters a step as a recorded value,** as the player's inputs do: two machines do not draw the same image, and would play two games.
  Nothing does yet.
- **The station's state has one home, the component `Station`.** What depends on it, a lamp that burns, a thing that is used, says so by a component in the scene file: another lamp or another hoist
  changes no code.
- **A test plays the real place, step by step, from a seed, and asks the world after each step** (`tests/played.rs`): a game that reaches its end may have broken its rules on the way. The same inputs give the
  same bits.
- **A run goes on in a place that changed since its save.** Refused: *Hunna Wood*'s way, which sets such a save aside; while the place is being made, every change would end every run.
- **Each piece is a file of its own, which the scene file places.** A finished one takes its block's file and keeps its asset ID, so that nothing is placed again. Refused: the place in one mesh, which
  [the editor](../../plan/m6c.7.md) could not arrange.

## The game

- **It is not a copy of *Hunna Wood* (owner, 2026-12-30):** a place thought for the engine, which looks like nothing of that game. Refused: today's forest under another name.
- **Its place is a mountain station in an old quarry, beside a pass road (owner, 2026-12-30):** a yard, a canopy and its pumps, an open workshop, a gantry with its hoist, ramps. The quarry's
  walls close the view, since the engine draws a far landscape poorly, without fog nor streaming, and bound the rock to make. The road leaves by a gorge that bends out of sight, blocked by a rockfall until Stages 9a and
  10a let the pass open. Refused: an open pass, whose horizon would look false and whose rock would repeat; a bare quarry, poorer for a story; a coast, its sea false until
  Stage 10a; a city, its glass opaque and its streets empty; a grey ground alone, which judges no realism.
- **It stays small and dense:** a heart about as large as *Hunna Wood*'s zone, 60 by 110 m. Another place is added once the last is finished. Large worlds are measured on
  [test worlds of their own](aims.md#not-built-yet).
- **The station is out of order, at night, and the player sets it going again (owner, 2026-12-30):** find the fuse, bring the power back, and lamps and hoist work. What one does then grows with
  the engine: blocks lifted, the car driven, the road cleared.
- **An opponent comes with the animations, never before (owner, 2026-12-30),** at [M7.10](../../plan/m7.10.md) at the soonest. Refused: one from the first version, which would glide like a statue; and none at
  all, since no other test game tries realistic fighting.

## Not built yet

The place stands in plain blocks; its art comes with [M7.4](../../plan/m7.4.md).

### Its art

- **The best studios' work is what it must beat, not what it comes near (owner, 2026-12-30).** The time that takes is no argument against a choice. What is below it is said, and never called better
  before [a comparison side by side](../../quality-bar.md).
- **Blender alone makes it (owner, 2026-12-30):** the car, the person, the station, the road, the shapes of the cliffs, by scripts, then by hand where the eye asks for it. Refused for now: models made by
  generative tools.
- **A scan under CC0 is raw matter, never placed as it comes (owner, 2026-12-30):** taken at its highest resolution, then given its shape, its wear and its colour for the place. One that loses the comparison is
  made again in Blender.
- **No piece is recognised twice (owner, 2026-12-30).** What the eye singles out, a rock by the path, a sign, a tool, is unique. What exists in number in life, tyres, posts, bolts, shares a base, each with its own
  wear and tilt. A check counts each mesh's placements and refuses more than its kind allows.
- **The car is an invented one,** without a real model's shape or name. The owner accepts its outline, then its driving place, before any texture. It and the person are published under CC0, so
  whatever they are made from must be: MPFB's packs under CC-BY, and MB-Lab, whose output is under the AGPL, are left out.
- **The workshop is open and the person covered,** by a cap, a mask and gloves, until Stages 9a and 9b: today an interior receives the whole sky, glass is opaque, and neither skin nor hair is drawn as such.
- **A `.blend` retouched by hand is kept with the assets' releases,** once checked for personal paths, and listed as they are; what a script makes keeps the script as its source. None enters this
  repository.

### When it takes over

- **The engine's work does not wait for its beauty (owner, 2026-12-30):** what needs a game begins on its plain blocks, beside *Hunna Wood*.
- **It is beautiful before it replaces *Hunna Wood* (owner, 2026-12-30):** the best that the engine can draw at that time, accepted by the owner on sight. Glass, fog and realistic light, from
  Stage 9a, are not waited for. Refused: replacing it at the stage of plain blocks, the forest kept as a scene of measure.
- **The [surface's layers](materials.md#not-built-yet) come before the place is dressed (owner, 2026-12-30).** Without them, wear of its own costs each piece textures of its own, which fill the memory. Refused: dressing with
  today's one lit material, then making every surface again.
- **One corner is finished first, and judged in the engine,** before the rest is dressed. The place's budgets are measured there, for each [tier](tiers.md), and put to the owner; until then those of *Hunna Wood*'s zone hold.
- **The old figures and the new are linked:** both zones are measured on one commit, one machine and one day, before the forest leaves.
