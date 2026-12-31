# Questions to physics

Concerns: `crates/slime-physics`

What a game asks of the bodies, the walls and the grounds of [`slime-physics`](../../../crates/slime-physics/README.md) without moving them, and what an answer owes to who asks. So far: what a *ray*, a line with a beginning and an
end, meets. What stands on it, a car's wheels or a guard's eyes, is [above the library](physics-in-games.md#what-stands-above-it).

- **An answer is what looking at every shape gives, to the last bit.** The tree of boxes only says what may be left out, and takes each box a little larger than told, by what roundings may put
  aside. Checked by `src/sight.rs`, beside every shape.
- **The order of the answers is told by where things are:** the nearest first; of several as near, by their places, their rotations, their sizes, their surfaces and their layers. The names come last, for things alike in all this, since they follow the
  order in which things were added. Refused: the order of the names at once, with which a level saved in another order plays otherwise. Checked by `tests/rays.rs`.
- **The same ray gives the same distance, to the last bit, wherever the scene is,** up to 10 million kilometres from the origin, if it begins on the grid of the positions: the line is brought near the shape before anything is rounded. Checked by `tests/rays.rs`.
- **A game looks once, then asks** (`World::look`). A sight holds the bodies as they were: several systems and threads ask it while the world changes, and what they
  read does not follow which of them comes first. Refused: a world asked directly, whose tree would be put right again by the first question after each change, a tenth of a millisecond hidden in a loop that asks, pushes, asks again.
- **What begins inside a shape meets it at once and is told no direction,** rather than one made up. What begins on a surface, up to 10 µm under it, and does not go in, does not meet it: a ray may go on from where another ended, whose place is rounded. One that begins on a floor of tiles, where two meet, meets one of them if it goes down. Not one that begins deeper, on the very seam: it goes along a side of each, and a box alone does not tell a seam from its free side. So a ray that looks for the ground begins above it.
- **Layers say what a question sees, and nothing of what touches what.** Each part and each wall is in some of 32, and a question looks at some. No step reads them: to change one moves nothing, not by a bit. The body that asks is left out by its name, not by a layer, or two
  cars would not see each other.
- **A question that is not well made is refused,** never answered by nothing: a way of zeros has no direction, and "nothing on the way" would let a guard see through a wall.

## See also

- [Physics](physics.md): the library itself, the same bits, far from the origin
- [Bodies and contacts](physics-contacts.md): what a body is made of
- [Grounds of triangles](physics-grounds.md): which side holds, and what a body stands on
- [Physics in games](physics-in-games.md): what stands above the library
