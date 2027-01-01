//! The scenes, made once for both libraries.

use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Body, Ground, Hull, Part, Shape, Surface, Triangles, Wall, Walls};

/// What a world is made of.
pub struct Scene {
    pub walls: Vec<Wall>,
    /// After the walls.
    pub grounds: Vec<Heights>,
    /// Each with its parts.
    pub bodies: Vec<(Body, Vec<Part>)>,
}

pub const NAMES: [&str; 16] = [
    "large", "level", "hills", "mesh", "balls", "stools", "stones", "modest", "handheld", "loose",
    "hill", "shapes", "quarry", "scree", "fall", "small",
];

pub const SURFACE: Surface = Surface {
    friction: 0.6,
    restitution: 0.0,
    // Jolt holds nothing from rolling: its bodies are slowed everywhere, or, as here, not at all.
    rolling: 0.0,
};

impl Scene {
    pub fn walls(&self) -> Walls {
        let grounds = self.grounds.iter().map(Heights::ground);
        let walls = Walls::new(self.walls.iter().cloned()).expect("walls well made");
        walls.with_grounds(grounds).expect("grounds well made")
    }
}

/// Heights at the corners of a square grid of cells, whose middle is above or under the origin.
#[derive(Clone)]
pub struct Heights {
    pub columns: usize,
    pub spacing: f32,
    pub heights: Vec<f32>,
    /// Given as triangles in a list, not as heights.
    pub is_listed: bool,
}

impl Heights {
    /// A million triangles, less a few hundred, under the whole street; the highest of its corners that much over the lowest.
    pub fn million(high: f64) -> Self {
        let columns = 708;
        let height = |rank| (high * random(9, 0, rank)) as f32;
        Self {
            columns,
            spacing: 1.7,
            heights: (0..columns * columns).map(height).collect(),
            is_listed: false,
        }
    }

    pub fn corner(&self) -> DVec3 {
        let half = 0.5 * f64::from(self.spacing) * (self.columns - 1) as f64;
        DVec3::new(-half, 0.0, -half)
    }

    /// How high it is there.
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let from = (DVec3::new(x, 0.0, z) - self.corner()) / f64::from(self.spacing);
        let (column, row) = (from.x.floor(), from.z.floor());
        let (x, z) = (from.x - column, from.z - row);
        let of = |right: usize, down: usize| {
            let rank = (row as usize + down) * self.columns + column as usize + right;
            f64::from(self.heights[rank])
        };
        let (first, last) = (of(0, 0), of(1, 1));
        if z >= x {
            first + z * (of(0, 1) - first) + x * (last - of(0, 1))
        } else {
            first + x * (of(1, 0) - first) + z * (last - of(1, 0))
        }
    }

    /// Its corners, and the triangles between them, by their ranks.
    pub fn listed(&self) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let place = |rank: usize| {
            let along = |cell: usize| cell as f32 * self.spacing;
            let (column, row) = (rank % self.columns, rank / self.columns);
            Vec3::new(along(column), self.heights[rank], along(row))
        };
        let cells = (0..self.heights.len()).filter(|rank| {
            rank % self.columns + 1 < self.columns && rank / self.columns + 1 < self.columns
        });
        let triangles = cells.flat_map(|rank| {
            let of = |right: usize, down: usize| (rank + right + down * self.columns) as u32;
            [
                [of(0, 0), of(0, 1), of(1, 1)],
                [of(0, 0), of(1, 1), of(1, 0)],
            ]
        });
        (
            (0..self.heights.len()).map(place).collect(),
            triangles.collect(),
        )
    }

    pub fn triangles(&self) -> Triangles {
        if self.is_listed {
            let (corners, triangles) = self.listed();
            Triangles::new(&corners, &triangles).expect("triangles well made")
        } else {
            Triangles::from_heights(self.columns, self.spacing, &self.heights)
                .expect("heights well made")
        }
    }

    fn ground(&self) -> Ground {
        Ground {
            position: self.corner(),
            surface: SURFACE,
            ..self.triangles().into()
        }
    }
}

/// A number between −0.5 and 0.5, always the same for the same three, the kind below 4.
pub fn random(draw: u64, kind: u64, rank: usize) -> f64 {
    // SplitMix64.
    let z = (((draw << 32) + rank as u64) * 4 + kind).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64 - 0.5
}

fn boxed(half_size: Vec3) -> Shape {
    Shape::Box { half_size }
}

/// What each body of the scenes is made of, in one piece: 5 kg.
fn part(shape: Shape) -> Part {
    Part {
        shape,
        mass: 5.0,
        surface: SURFACE,
        ..Part::default()
    }
}

fn wall(position: DVec3, half_size: Vec3) -> Wall {
    Wall {
        position,
        rotation: Quat::IDENTITY,
        shape: boxed(half_size),
        surface: SURFACE,
        ..Wall::default()
    }
}

fn floor(half: f32) -> Wall {
    wall(DVec3::new(0.0, -1.0, 0.0), Vec3::new(half, 1.0, half))
}

/// Walls, steps and low blocks along streets 6 m apart, `count` in all with the floor: those of the trial of 2026-12-25, which put them where
/// the heaps are. Here they stand half-way between.
fn street(count: usize) -> Vec<Wall> {
    let kinds = [
        (Vec3::new(2.0, 1.5, 0.15), 1.5),
        (Vec3::new(0.15, 1.5, 2.0), 1.5),
        (Vec3::new(0.5, 0.1, 0.5), 0.1),
        (Vec3::new(1.0, 0.4, 0.3), 0.4),
    ];
    let side = (count as f64).sqrt().ceil() as usize;
    let half = (side / 2) as f64;
    let blocks = (0..count - 1).map(|rank| {
        let (half_size, height) = kinds[rank % 4];
        let along = |place: usize| (place as f64 - half) * 6.0 + 3.0;
        wall(
            DVec3::new(along(rank % side), height, along(rank / side)),
            half_size,
        )
    });
    std::iter::once(floor(600.0)).chain(blocks).collect()
}

const SIZES: [Vec3; 3] = [
    Vec3::splat(0.25),
    Vec3::new(0.3, 0.15, 0.2),
    Vec3::splat(0.22),
];

/// Heaps of five boxes, one every 6 m, between the walls of the street: the trial's, a third of which [were balls](with_balls). Each draw puts them a
/// little otherwise.
pub fn heaps(count: usize, draw: u64) -> Vec<(Body, Vec<Part>)> {
    let side = (count as f64 / 5.0).sqrt().ceil() as usize;
    let corner = -(side as f64 / 2.0).floor() * 6.0;
    (0..count)
        .map(|rank| {
            let (heap, level) = (rank / 5, rank % 5);
            let place =
                |along: usize, kind| corner + along as f64 * 6.0 + 0.12 * random(draw, kind, rank);
            let body = Body {
                position: DVec3::new(
                    place(heap % side, 0),
                    0.3 + 0.55 * level as f64,
                    place(heap / side, 1),
                ),
                rotation: Quat::from_rotation_y(random(draw, 2, rank) as f32),
                ..Body::default()
            };
            (body, vec![part(boxed(SIZES[rank % 3]))])
        })
        .collect()
}

/// The same bodies, one of three a ball: the trial's, of its radius.
fn with_balls(mut scene: Scene) -> Scene {
    for (_, parts) in scene.bodies.iter_mut().skip(2).step_by(3) {
        *parts = vec![part(Shape::Ball { radius: 0.22 })];
    }
    scene
}

/// The same bodies, one of three a stool of the size of a box: a seat on four legs, of 5 kg in all.
fn with_stools(mut scene: Scene) -> Scene {
    let of = |position: Vec3, half_size: Vec3, mass: f32| Part {
        position,
        mass,
        ..part(boxed(half_size))
    };
    let mut stool = vec![of(Vec3::Y * 0.22, Vec3::new(0.25, 0.03, 0.25), 3.0)];
    for (x, z) in [(-0.2, -0.2), (0.2, -0.2), (-0.2, 0.2), (0.2, 0.2)] {
        stool.push(of(Vec3::new(x, -0.03, z), Vec3::new(0.03, 0.22, 0.03), 0.5));
    }
    for (_, parts) in scene.bodies.iter_mut().skip(2).step_by(3) {
        parts.clone_from(&stool);
    }
    scene
}

/// The same bodies, one of so many a stone that fits in the box it was: of 24 models, as a game would have, each of 8 to 31 points on an egg.
fn with_stones(mut scene: Scene, one_of: usize) -> Scene {
    let model = |rank: usize| {
        let points = (0..8 + rank).map(|point| {
            let along = |kind| random(7, kind, 64 * rank + point);
            let way = DVec3::new(along(0), along(1), along(2)).normalize_or(DVec3::X);
            way.as_vec3() * SIZES[rank % 3] * 1.2
        });
        let hull = Hull::new(&points.collect::<Vec<_>>()).expect("points all around");
        part(Shape::Hull(hull))
    };
    let models: Vec<Part> = (0..24).map(model).collect();
    for (rank, (_, parts)) in scene.bodies.iter_mut().enumerate() {
        if rank % one_of == one_of - 1 {
            *parts = vec![models[rank / one_of % 24].clone()];
        }
    }
    scene
}

/// The same bodies, one of three a ball and one a capsule.
fn with_every_shape(scene: Scene) -> Scene {
    let mut scene = with_balls(scene);
    for (_, parts) in scene.bodies.iter_mut().skip(1).step_by(3) {
        *parts = vec![part(Shape::Capsule {
            half_length: 0.15,
            radius: 0.15,
        })];
    }
    scene
}

/// Boxes that fall into one pit, `side` by `side` a layer: one heap, where each holds the next.
fn hill(count: usize, side: usize) -> Scene {
    let half = side as f64 * 0.35 + 0.5;
    let rim = |x: f64, z: f64| {
        let half_size = if x == 0.0 {
            Vec3::new(half as f32 + 1.0, 3.0, 0.5)
        } else {
            Vec3::new(0.5, 3.0, half as f32 + 1.0)
        };
        wall(DVec3::new(x, 3.0, z), half_size)
    };
    let away = half + 0.5;
    let walls = vec![
        floor(100.0),
        rim(away, 0.0),
        rim(-away, 0.0),
        rim(0.0, away),
        rim(0.0, -away),
    ];
    let bodies = (0..count)
        .map(|rank| {
            let (layer, place) = (rank / (side * side), rank % (side * side));
            let along = |place: usize| (place as f64 - (side - 1) as f64 / 2.0) * 0.7;
            let body = Body {
                position: DVec3::new(
                    along(place % side) + 0.1 * random(0, 0, rank),
                    0.4 + 0.65 * layer as f64,
                    along(place / side) + 0.1 * random(0, 1, rank),
                ),
                rotation: Quat::from_rotation_y(random(0, 2, rank) as f32),
                ..Body::default()
            };
            (body, vec![part(boxed(SIZES[rank % 3]))])
        })
        .collect();
    Scene {
        walls,
        grounds: Vec::new(),
        bodies,
    }
}

/// These heaps, their floor hills of a million triangles, a little lower than a stair from one corner to the next.
fn on_hills(count: usize) -> Scene {
    let hills = Heights::million(0.3);
    let mut bodies = heaps(count, 0);
    for heap in bodies.chunks_mut(5) {
        let foot = heap[0].0.position;
        let height = hills.at(foot.x, foot.z) + 0.05;
        for (body, _) in heap {
            body.position.y += height;
        }
    }
    Scene {
        walls: Vec::new(),
        grounds: vec![hills],
        bodies,
    }
}

/// The scene of this name.
pub fn named(name: &str) -> Option<Scene> {
    Some(match name {
        // A large open world: 20,000 bodies of which 2,000 move.
        "large" => Scene {
            walls: street(18_000),
            grounds: Vec::new(),
            bodies: heaps(2_000, 0),
        },
        // The same, whose floor is a million triangles, all level.
        "level" => {
            let mut scene = named("large")?;
            scene.walls.remove(0);
            scene.grounds = vec![Heights::million(0.0)];
            scene
        }
        // The same bodies on hills of a million triangles, given by their heights; then as a list.
        "hills" => on_hills(2_000),
        "mesh" => {
            let mut scene = on_hills(2_000);
            scene.grounds[0].is_listed = true;
            scene
        }
        // The same, a third of the bodies balls: what the trial of 2026-12-25 had.
        "balls" => with_balls(named("large")?),
        // The same, a third of the bodies stools, of five boxes each.
        "stools" => with_stools(named("large")?),
        // The same, a third of the bodies stones.
        "stones" => with_stones(named("large")?, 3),
        // The same world, with the bodies in motion of a game whose lowest tier is the modest one, then the handheld one.
        "modest" => Scene {
            walls: street(18_500),
            grounds: Vec::new(),
            bodies: heaps(1_500, 0),
        },
        "handheld" => Scene {
            walls: street(19_100),
            grounds: Vec::new(),
            bodies: heaps(900, 0),
        },
        // Rubble for the image alone, against the walls of the same world.
        "loose" => Scene {
            walls: street(18_000),
            grounds: Vec::new(),
            bodies: heaps(1_000, 0),
        },
        // The most that touches at once: 2,000 in one pit.
        "hill" => hill(2_000, 16),
        // The same pit, a third of the bodies balls and a third capsules.
        "shapes" => with_every_shape(hill(2_000, 16)),
        // The same pit, where all are stones; then these on hills.
        "quarry" => with_stones(hill(2_000, 16), 1),
        "scree" => with_stones(on_hills(2_000), 1),
        // All in the air at first, spinning, each leaving its place at every step.
        "fall" => {
            let mut scene = Scene {
                walls: street(18_000),
                grounds: Vec::new(),
                bodies: heaps(2_000, 0),
            };
            for (rank, (body, _)) in scene.bodies.iter_mut().enumerate() {
                body.position.y = body.position.y * 2.0 + 300.0;
                let spin = |kind| (random(0, kind, rank) * 8.0) as f32;
                body.angular_velocity = Vec3::new(spin(0), spin(1), spin(2));
            }
            scene
        }
        // Two fighters' worth of loose things.
        "small" => Scene {
            walls: vec![floor(30.0)],
            grounds: Vec::new(),
            bodies: heaps(20, 0),
        },
        _ => return None,
    })
}
