# Hulls

Concerns: `crates/slime-physics`

What a rock, a wedge or a piece of debris is to [`slime-physics`](../../../crates/slime-physics/README.md): a *hull*, the smallest convex shape around some points; what it keeps of these points, and what holds it on what it touches. What holds
boxes is on [the page of contacts](physics-contacts.md).

## What a hull is

- **On which side of a plane a point is comes from whole numbers, never rounded.** The points are first put on a grid some two thousand million steps wide (`src/wrapping.rs`), so that the shape is closed and convex whatever is given. Refused: to allow for a small error in
  `f32` or `f64`, by which a point is out of a triangle and not of the one beside it that is in the same plane, and a hole is left.
- **The triangles that are all but in one plane are one face,** and a corner that hardly sticks out is left out. Refused: each triangle a face, with which what rests on a face split in two rocks from one half to the other. By how much is in
  the documentation of `Hull`.
- **A hull follows from its corners alone, to the last bit:** neither the order of the points, nor those within it, nor those left out change anything, and one made again of its own corners is the same. So a game that keeps the corners in a file finds the same world, and two equal hulls go
  the same way. For this it is made again of the corners kept until all are, and each triangle looks for the farthest of all the points, not of those left to it as the method is usually told.
- **A hull is built once and shared,** as the triangles of a ground are: a clone holds the same one.
- **The game tells the points from where it likes.** What places the shape places that origin, not its centre of mass, which the library finds.
- **What makes no hull is refused, and says why:** no point, points in one place, on one line or in one plane, a number that is not one, too many corners. Refused: to thicken what is flat, or to leave out corners until few enough are left, in silence: what a player
  sees and what they strike would differ, and nobody would know.
- **What is a box is given as one:** its corners make a hull that goes as it does, and costs more.

## Where it touches

- **Two that are far enough are told apart first,** by a few directions (`src/apart.rs`): most of those that are near each other do not touch. It may fail to tell, and never says it of two that touch.
- **Two flat shapes touch along the direction that parts them the most,** a face's, or one across an edge of each: by a face unless the other parts them by a millimetre more, or the feature changes at each step, as with two boxes.
- **But never by a face on which nothing bears.** An edge may hold the two right beside it: the rock would fall until the edge is the wider by that millimetre, be put back, and rock so without end.
- **A corner that may come down within the step is a place where they touch too,** though it is on another face: a rock that strikes by one end turns, and is borne by its other end before the step is over.

## What holds it

- **The points that hold a hull are those that bear,** found one after the other by working out how those already found would stop it (`src/bearing.rs`). A rock stands on three corners and has others a few millimetres up, often wider apart. Refused: the widest four, as for a box,
  whose corners below are all in a plane: the rock is then held by corners that are in the air, and goes in by those that are not.
- **A point that bore goes on for as long as it touches,** even if it is not needed at this step. Else it is dropped at one step, missed at the next, and what rests shakes.
- **When nothing is near enough to touch, there is no contact at all.** One kept with points too far to touch would hold what flies over a ground.
- **On a ground, and between bodies of several shapes, up to eight points hold it,** as they do boxes.

Checked by `tests/hulls.rs`: rocks thrown at a slab and on hills, heaps that come to rest, a rock that lies and does not creep, the corners of a box beside the box.

## Not built yet

- **No file holds a hull.** A game gives its points in memory; the format, and what makes hulls out of a model, wait for the owner, with [physics in games](physics-in-games.md#not-built-yet).

## See also

- [Bodies and contacts](physics-contacts.md): what a body is made of, and what holds a pile
- [Grounds of triangles](physics-grounds.md): which side holds, and what a body stands on
- [Questions to physics](physics-questions.md): what a ray meets, hulls included
