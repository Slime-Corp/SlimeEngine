# Grounds of triangles

Concerns: `crates/slime-physics`

What a hill, a road or a cave is to [`slime-physics`](../../../crates/slime-physics/README.md): a *ground*, triangles listed or heights on a grid, which never move. What bodies are made of and what holds a pile is on [the page of contacts](physics-contacts.md),
what a ray is owed on [that of questions](physics-questions.md).

## What a ground is

- **Triangles are held by one side,** that from which their corners turn against the hands of a clock. What comes from behind goes through, and a ray does not see it: there is no inside to be pushed out of, unlike a box. Refused: two
  sides, with which a body that sank by a hair is pushed under, and a thing half through a sheet is held from both.
- **The centre of a part tells which side it is on.** As long as it is before the triangles, what is under them is pushed out; once it is behind, nothing holds it. So what comes from behind is brought to the front when more than half of it is there. Refused: to
  tell it by the corner that is the deepest, which a crate poked by a corner has behind.
- **Triangles that share a side know it,** by the places of their corners, whether these are listed once or several times. All that is below stands on this: a model whose corners do not meet has rims there.
- **Triangles are built once and shared:** a clone, a second ground and a second set of walls hold the same ones.
- **A list with a triangle that is not well made is refused whole, with its rank.** A flat one has no direction, and to leave it out in silence would leave a hole that someone finds later.

## Rays

- **No ray passes between two triangles that share a side,** nor by a corner. The side is seen from the ray the same way for both, and what is doubtful is worked out exactly. Checked by `tests/ground_rays.rs`, over the 650,000 rays of a car, right along the sides.
- **A ray that begins on a ground, or up to a millimetre under it, begins on it:** it meets it at once if it goes in, and not at all if it goes out. What rests sinks by a fraction of that. This is told by the nearest place of the whole ground, never triangle by triangle, or a ray
  that begins at a side would be too deep for the one and beside the other. At a corner, all that meet there tell the side, each by its angle: one of them alone, whichever is chosen, is wrong between steep ones. Deeper, the ray is under the ground, and goes through as from behind.
- **A sheet listed from both sides has no under:** a ray meets the side that it comes to, however near it begins, and one that begins right on it is on the side that it goes to, or it could not go on from where another ended.

## What stands on them

- **A body has no contact with a triangle, but *footings*:** what holds it along one direction, whatever the triangles and its parts. They are found again at each step, from the ground alone, and take over what the last step's pushed
  by their directions and the places of their points (`src/footing.rs`). Refused: a contact for each triangle, kept as that of two boxes: what slides would leave behind, at each side, what held it.
- **A direction that is not across a triangle pushes only where the ground really does:** out of a crest, a corner or a rim, when nothing of the triangles beside rises above the plane across it (`Built::pushes`, `src/facet.rs`). So nothing stops at a side that is flat or
  hollow. Refused: the angle of each side alone, as in Jolt, which either stops what slides or lets it sink, by the angle chosen.
- **A triangle is no deeper in a box than along the direction by which they come apart the soonest,** even one that does not push. Without it, a box that brushes a slope from its side is pushed out of the whole of it, and leaps by half a metre. Refused, each tried: to
  leave such a triangle out, with which boxes sink between two that each count on the other.
- **What is over a triangle and could come down on it by turning within the step touches it too,** though something beside is nearer: a fast rod would else pass its other end through.
- **No part of a body ends a step behind a ground that it was before:** once bodies have moved, the way of each part's centre is a ray, and one that went in, or ends less than 50 µm over it and would go in by going on for as long again, is brought back straight out of it (`src/crossing.rs`). What holds it cannot do so alone: a knife struck by an end
  turns by a radian within a step, and ends with its middle under; one under a crate is pressed through. One wedged in a cleft, which leaves a side only to enter the other, is put where the step found it, still. Checked by `tests/grounds.rs`, up to 150 m/s and under two tonnes.
  - Refused: to bring it back along its way, which nails to its place a rod that spins at the height of the ground. To look only at what sank by more than what holds it says, which is less than it did.
  - Only a part whose centre went farther than the nearest plane is looked at: nothing that rests is.
- **How narrow a triangle is changes nothing:** whether what is beside rises is measured straight away from the side that is shared, never at the far corner, which a triangle of a millimetre by ten metres puts anywhere.
- **Level ground of triangles holds as a slab does,** within a centimetre after ten metres of sliding. Checked by `tests/grounds.rs`, whatever the size of the triangles. What it costs, and where it still gives way, is in [the debt](../../debt.md#physics).

## Not built yet

- **No file holds a ground.** A game gives its triangles in memory; the format, and what cooks it, waits for the owner, with [physics in games](physics-in-games.md#not-built-yet).
- **One triangle changed is a whole ground built again,** until [M7.5a8](../../plan/m7.5a.md#step-1-shapes-and-queries).

## See also

- [Physics](physics.md): the library itself, the same bits, every core
- [Bodies and contacts](physics-contacts.md): what holds a pile
