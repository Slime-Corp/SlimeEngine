# slime-physics

The engine's own physics: bodies that fall, strike, slide and pile, a step at a time, to the same bits on every system.

## Status

Begun. Bodies made of boxes, balls, capsules and hulls, moved by forces or never moving, on every core; grounds of triangles, listed or as heights on a grid; rays that say what a line meets. What comes, in five steps, is in
[its milestones](../../docs/plan/m7.5a.md): shapes moved through the world to see what they would meet, thin walls that nothing passes, joints. No
game uses it before [M7.8](../../docs/plan/m7.8.md). What is missing or weak meanwhile is in [the debt](../../docs/debt.md#physics).

## Role

- Moves the bodies of a *world* by its pull, by what they strike and by what holds them, among *walls* and *grounds*, which nothing moves.
- Copies a world whole, puts it back, and runs on from there to the same bits.
- Answers what a line meets among bodies, walls and grounds, in an order that depends on where they are alone.
- Knows neither the game's world of entities, nor the renderer, nor a file: a server and a test run it.

## Entry points

```rust
use slime_physics::{Body, Filter, Ground, Hull, Part, Ray, Settings, Shape, Struck, Surface, Triangles, Wall, Walls, World};
use slime_math::{DVec3, Quat, Vec3};

// A floor whose top is at the height 0, and a table dropped from two metres above it: a board on two legs.
let floor = Wall {
    position: DVec3::new(0.0, -0.5, 0.0),
    rotation: Quat::IDENTITY,
    shape: Shape::Box { half_size: Vec3::new(50.0, 0.5, 50.0) },
    surface: Surface::default(),
    ..Wall::default()
};
let walls = Walls::new([floor]).map_err(|(_, refused)| refused)?;
let mut world = World::new(Settings::default())?;
let part = |position, half_size, mass| Part { position, shape: Shape::Box { half_size }, mass, ..Part::default() };
let parts = [
    part(Vec3::new(0.0, 0.75, 0.0), Vec3::new(1.0, 0.05, 0.5), 20.0),
    part(Vec3::new(-0.9, 0.35, 0.0), Vec3::new(0.05, 0.35, 0.5), 5.0),
    part(Vec3::new(0.9, 0.35, 0.0), Vec3::new(0.05, 0.35, 0.5), 5.0),
];
let dropped = Body { position: DVec3::new(0.0, 2.0, 0.0), ..Body::default() };
let id = world.add(dropped, &parts)?;
for _ in 0..30 {
    world.step(&walls);
}
// A copy, put back: the world runs on again to the same bits.
let copy = world.snapshot();
let mut run = || {
    world.restore(&copy);
    for _ in 0..90 {
        world.step(&walls);
    }
    world.hash()
};
assert_eq!(run(), run());
let height = world.body(id).unwrap().position.y;
assert!(height.abs() < 0.001);
// What is under a place two metres above the table: its board, whose top is 80 cm above the floor.
let sight = world.look();
let down = Ray { from: DVec3::new(0.0, 2.8, 0.0), way: DVec3::new(0.0, -10.0, 0.0) };
let hit = sight.nearest(&walls, &down, &Filter::default())?.unwrap();
assert!(matches!(hit.what, Struck::Part { body, .. } if body == id));
assert!((hit.distance - 2.0).abs() < 0.001);
// And under it, for a question that does not see the table.
let filter = Filter { except: Some(id), ..Filter::default() };
assert_eq!(sight.nearest(&walls, &down, &filter)?.unwrap().what, Struck::Wall(0));

// Hills in the place of the floor: three rows of three heights, two metres apart, whose middle is at the origin.
let hills = Triangles::from_heights(3, 2.0, &[0.0, 0.5, 0.0, 0.2, 0.0, 0.2, 0.0, 0.5, 0.0]).map_err(|(_, refused)| refused)?;
let hills = Ground { position: DVec3::new(-2.0, 0.0, -2.0), ..hills.into() };
let walls = Walls::new([]).and_then(|none| none.with_grounds([hills])).map_err(|(_, refused)| refused)?;
let hit = sight.nearest(&walls, &down, &filter)?.unwrap();
assert!(matches!(hit.what, Struck::Ground { ground: 0, .. }));

// A wedge thrown beside the table: the smallest shape around six points.
let side = |z| [Vec3::new(0.0, 0.0, z), Vec3::new(0.6, 0.0, z), Vec3::new(0.6, 0.3, z)];
let wedge = [side(0.0), side(0.4)].concat();
let wedge = Part { shape: Shape::Hull(Hull::new(&wedge)?), mass: 8.0, ..Part::default() };
world.add(Body { position: DVec3::new(4.0, 1.0, 0.0), ..Body::default() }, &[wedge])?;
# Ok::<(), slime_physics::Refused>(())
```

- `Body` and `Part`: where a body is and how it moves; what it is made of, one shape or several, each with its place in it, its mass and its surface.
- `World`: `add`, `remove`, `set` and `body` its bodies; `parts`, `part`, `add_part`, `set_part` and `remove_part` what they are made of; `step` among some walls, or `step_on` a count of threads; `snapshot`, `restore` and `hash`; `look`, for a `Sight`.
- `Walls`: built once, given to each step, of one world or of several, and to each question; `with_grounds` lays grounds among them.
- `Hull`: the smallest convex shape around some points, for what is neither a box nor round. It is built once and shared. [The rules](../../docs/rules/engine/physics-hulls.md) say what it keeps of the points, and what holds it.
- `Ground`: `Triangles`, a list or the heights of a grid, with their place and their surface. They are built once and shared by all that hold them. [The rules](../../docs/rules/engine/physics-grounds.md) say which side holds.
- `Sight`: the bodies as they were when the world was looked at. `nearest`, `any` and `all` say what a `Ray` meets among them and some walls: a `Hit` names the body and its part, or the wall, or the ground and its triangle, the place, the
  direction of the surface and its kind. A `Filter` says what a question sees, by `Layers`, and which body asks.
- `Refused`: why a body, a part, a wall or a setting was not taken. The bounds of each are in its documentation.

The documentation of each item holds its contracts.

## How a step goes

A shape (`shape.rs`) is seen as all that lies within a radius of a *core*: a box, a segment for a capsule, a point for a ball. A hull is flat as a box is, with faces and edges of its own: `hull.rs`, whose corners `wrapping.rs` finds.

`matter.rs` works out what the parts of a body weigh together: its centre of mass, and how hard it is to turn around each axis. The solver sees nothing else of them.

`src/step.rs` runs a step, in this order. Each part is a file whose first lines say its method and where it comes from.

1. `near.rs`: which parts of unlike bodies are near each other. A part has a *range*, larger than itself, and is looked for again only once it leaves it;
   `bounds.rs` holds the tree of boxes that this asks.
2. Where two shapes touch, each point found again from one step to the next: up to four between two boxes, `collide.rs`; one for a ball, two for a capsule, `round.rs`, which asks `round_hull.rs` about a hull.
   Between a hull and what is flat, `apart.rs` rules out most of those that do not touch, `faceted.rs` finds where the others do, and `bearing.rs` which of these places hold them.
   Those of two bodies that touch by the same two flat faces are then joined in one contact, or in two where four points do not hold them, `joined.rs`: a crate cut in eight lies as a crate.
3. What holds bodies on grounds, found again from the triangles near each, whatever held it before: `footing.rs`, which asks `facet.rs`, and for a hull `facet/hulls.rs`, where a shape touches one triangle. It is solved with the contacts.
4. `colours.rs`: which contacts share no body, eight of which, with as many points, are then solved at once, in the registers of `wide.rs`, and many eights on as many threads.
5. `solve.rs`: eight small sub-steps, in each of which every contact pushes once, and holds from sliding, from turning and, if it is round, from rolling.
6. The bodies move, by what the sub-steps left them. One that touches nothing follows its parabola. One of which a part went into a ground is brought back over it: `crossing.rs`.

The threads of the engine's pool share each part, by blocks of bodies or of contacts, and [stay awake](../slime-tasks/README.md) from one to the next. Their count changes no
bit: [the rules](../../docs/rules/engine/physics.md#on-every-core) say how.

`state.rs`, whose names are in `slots.rs`, holds all that the next step depends on, and is what a copy takes; `Scratch`, in `step.rs`, holds the rest, which each step
makes again. [The rules](../../docs/rules/engine/physics.md) that a change must keep say why.

## How a question is answered

`sight.rs` holds the bodies, looked at once after a step, in a tree of their own; the walls have theirs. The trees say which shapes may be on the way, `ray.rs` and, for triangles, `ground.rs` where the line enters each, and `sight.rs` which comes first.
[The rules](../../docs/rules/engine/physics-questions.md) say what an answer owes to whom asks.

## How it is judged

- `tests/calculated.rs`: what calculation gives exactly, a fall, a bounce, a slope, a blow, a spin.
- `tests/round.rs`: balls and capsules that roll, stop, fall over, strike each other aside, bear and are borne.
- `tests/piles.rs`: piles, a pyramid, a heap, far from the origin too.
- `tests/parts.rs`: bodies of several shapes, beside the same bodies whole, holding others, and changed while they run.
- `tests/hulls.rs`: what makes no hull; stones that spin, fall, rest and pile, on a slab and on hills; the corners of a box beside the box.
- `tests/long.rs`: beams and plates that fall and spin, a floor in several pieces.
- `tests/rays.rs`: what rays meet, beside how far from each shape they pass; where they begin; far from the origin; whatever the order in which things were added. `src/sight.rs` holds the test of the trees, beside every shape.
- `tests/ground_rays.rs`: what rays meet on grounds, beside the function of the hills that they are aimed at.
- `tests/grounds.rs`: what slides, falls, rolls and piles on grounds, beside a slab where they are level, and by how deep it is in them where they are not.
- `tests/copies.rs`: a world put back as it was.
- `tests/threads.rs`: the same bits on 1, 2, 4, 8 and 16 threads, on the scenes that Jolt runs too.
- `tests/bounds.rs`: what is refused, and the worst that is taken.
- `tests/golden.rs`: hashes kept, the same on every system, in debug and in release.

The long ones run in a release build alone: `cargo test --release -p slime-physics`.

## Beside Jolt

`reference/`, a workspace apart, runs the same scenes on this crate and on Jolt, the library that it is judged against, which no crate nor program of the engine's sees. Jolt's source comes
through Nix; CMake and a C++ compiler build it. No check of the project builds this workspace. From its folder, inside `nix develop`:

```sh
./build-jolt.sh double single usual
for variant in double single usual; do JOLT_VARIANT=$variant cargo build --release --locked --target-dir target/$variant; done
./measure.py                                              # the times of both, on a quiet machine, as a table
target/double/release/slime-physics-reference standing ours  # how many heaps of five fall after they were made; `jolt` too
target/double/release/slime-physics-reference rays           # the times of the same rays in both, and whether they meet the same
```

`slime-physics-reference grounds` tells what a million triangles take to be built and kept. `src/scenes.rs` says what each scene is. The figures are in the measurements: [boxes](../../docs/measurements.md#m75a2-slime-physics-beside-jolt-ryzen-7-7800x3d), then [balls and capsules](../../docs/measurements.md#m75a3-balls-and-capsules-beside-jolt-ryzen-7-7800x3d), then [furniture](../../docs/measurements.md#m75a3b-bodies-of-several-shapes-beside-jolt-ryzen-7-7800x3d), then [rays](../../docs/measurements.md#m75a4-rays-beside-jolt-ryzen-7-7800x3d), then [grounds](../../docs/measurements.md#m75a5-grounds-beside-jolt-ryzen-7-7800x3d), then [hulls](../../docs/measurements.md#m75a6-hulls-beside-jolt-ryzen-7-7800x3d).

## Dependencies

`slime-math`, whose functions give the same bits everywhere, and `slime-tasks`, the engine's threads.

## Must not

- Read in a step what another left in its scratch, or anything but the state and the walls: a world put back would run on otherwise.
- Follow the order of a tree, of a thread or of a hash map: contacts are taken in the order of their bodies' slots, then of their parts', and answers in that of where things are.
- Call the system's functions of mathematics, or hold `unsafe` code.
