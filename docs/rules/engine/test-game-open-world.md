# The test game of the realistic open world

Concerns: `games/open-world`, `games/open-world-rules`, `games/open-world-editor`, `games/hunnawood`, `docs/plan/m7.4.md`, `docs/plan/checkpoint-b.md`

What the first test game is, and when it takes over. [How its art is made](test-game-open-world-art.md) has a page of its own. Its place is whole, its look accepted by the owner on 2026-12-30, and it replaces *Hunna Wood*, the sample game, at the end of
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
- **Another test walks everywhere** (`tests/reached.rs`): each door, and each thing that is used, is offered from a place that a person reaches on foot; every place leads back, or a run saved there would be lost; and
  no door, once open, bars the way. One that would on one side opens to the other alone (`Door::opens`).
- **A run goes on in a place that changed since its save.** Refused: *Hunna Wood*'s way, which sets such a save aside; while the place is being made, every change would end every run.
- **Each piece is a file of its own, which a scene file places.** One made again takes its file and keeps its asset ID, so that nothing is placed again. Refused: the place in one mesh, which
  [the editor](../../plan/m6c.7.md) could not arrange.

## The game

- **It is not a copy of *Hunna Wood* (owner, 2026-12-30):** a place thought for the engine, which looks like nothing of that game. Refused: today's forest under another name.
- **Its place is a street of New Slime, an American town, the day after a storm (owner, 2026-12-30):** Ledger Street, its filling station, Gelato, its shops, its motel, the lane behind them, and the wood in the
  ravine behind the station: 118 by 115 m in all. Refused: the first
  place, a mountain station in an old quarry, which held too little to go into; an open pass, whose horizon would look false.
- **Every inside is entered but a few (owner, 2026-12-30),** furnished as such places are, their doors worked by hand.
- **All of it is credible (owner, 2026-12-30):** the buildings, their materials, the plants, the vehicles and the signs are those of such a town, the storm's harm no more than a storm does. Each name is
  invented and could be true: the town is New Slime, its police the NSPD. No real make, number or person, no
  joke; the club is one of a night's shows, without nudity nor sexual image.
- **The view is closed by things that close a street:** a train stopped on its crossing, a fallen tree, the police's barriers. Beyond stand layers of the town, each made twice, by day and by night, its colours already mixed
  with the air: the engine draws no fog yet, and streams nothing. The ground itself ends at a limit that nobody sees, behind the buildings ([debt](../../debt.md)).
- **It stays small and dense.** Another place is added once the last is finished. Large worlds are measured on [test worlds of their own](aims.md#not-built-yet).
- **The street is without power, at night, and the player brings it back (owner, 2026-12-30):** find the fuse at the garage, go through the shop to the panel in its back room, and lamps, signs and hoist work. What one does then
  grows with the engine: blocks lifted, a car driven, the road cleared.
- **An opponent comes with the animations, never before (owner, 2026-12-30),** at [M7.10](../../plan/m7.10.md) at the soonest. Refused: one from the first version, which would glide like a statue; and none at
  all, since no other test game tries realistic fighting.

## Not built yet

- **What nobody can reach is as credible as what they walk in (owner, 2026-12-30):** the homes, the industry, the downtown and the horizon have the measures, the matters, the plants and the variety of a real town, by day,
  by night and after the storm, for the place shows what the engine can do. What stands today is the whole at its true places, distances and heights, in simple shapes, on which each part is then redone. Refused: an inside behind a door that never opens, which nobody sees; what a window shows counts.

- **It is beautiful before it replaces *Hunna Wood* (owner, 2026-12-30):** the best that the engine can draw at that time, accepted by the owner on sight. Glass, fog and realistic light, from
  Stage 9a, are not waited for. Refused: the forest of *Hunna Wood* kept as a scene of measure.
- **Leaves are measured in its wood once *Hunna Wood* has left (owner, 2026-12-30).** It is walked today, in simple shapes. Refused, for this measure: a forest made by a program for the tests alone. The [test worlds](worlds-content.md) of Stage 10a stay generated.
- **The place's budgets are measured in it,** for each [tier](tiers.md), and put to the owner. Until then those of *Hunna Wood*'s zone hold for that zone alone: the street [is past them](../../debt.md).
- **The old figures and the new are linked:** both zones are measured on one commit, one machine and one day, before the forest leaves.
