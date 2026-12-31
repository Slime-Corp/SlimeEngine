//! What the tests of the crate build their worlds with.
#![allow(dead_code, reason = "each test file uses its own part")]

use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Body, Settings, Shape, Surface, Wall, Walls, World};

/// The Earth's pull, in m/s².
pub const G: f64 = 9.81;

/// A step, in seconds.
pub const STEP: f64 = 1.0 / 60.0;

/// A box of this half-size.
pub fn boxed(half_size: Vec3) -> Shape {
    Shape::Box { half_size }
}

/// The half-size of a body that is a box.
pub fn half_size(body: &Body) -> Vec3 {
    match body.shape {
        Shape::Box { half_size } => half_size,
        shape => panic!("not a box: {shape:?}"),
    }
}

/// A world under the Earth's pull, 60 steps a second.
pub fn world() -> World {
    World::new(Settings::default()).unwrap()
}

/// A world that nothing pulls.
pub fn weightless() -> World {
    let settings = Settings {
        pull: Vec3::ZERO,
        ..Settings::default()
    };
    World::new(settings).unwrap()
}

/// A floor of 100 m, whose top is at the height 0, turned around the origin.
pub fn floor(rotation: Quat, surface: Surface) -> Walls {
    let wall = Wall {
        position: rotation.as_dquat() * DVec3::new(0.0, -0.5, 0.0),
        rotation,
        shape: boxed(Vec3::new(50.0, 0.5, 50.0)),
        surface,
    };
    Walls::new([wall]).unwrap()
}

/// A level floor of the usual surface.
pub fn ground() -> Walls {
    floor(Quat::IDENTITY, Surface::default())
}

/// No wall at all.
pub fn nothing() -> Walls {
    Walls::new([]).unwrap()
}

/// A crate of a metre, its centre there.
pub fn at(x: f64, y: f64, z: f64) -> Body {
    Body {
        position: DVec3::new(x, y, z),
        ..Body::default()
    }
}

/// Steps a world this many times.
pub fn run(world: &mut World, walls: &Walls, steps: usize) {
    for _ in 0..steps {
        world.step(walls);
    }
}

/// A heap that falls: crates of many sizes, turned any way, above each other.
pub fn heap(count: usize) -> Vec<Body> {
    let mut random = Random(count as u64);
    (0..count)
        .map(|rank| {
            let mut vector = |most: f64| {
                DVec3::new(
                    random.within(most),
                    random.within(most),
                    random.within(most),
                )
            };
            let (place, turn, size) = (vector(1.0), vector(3.0), vector(0.2));
            Body {
                position: place + DVec3::new(0.0, 1.5 + 0.35 * rank as f64, 0.0),
                rotation: Quat::from_scaled_axis(turn.as_vec3()),
                shape: boxed(Vec3::splat(0.3) + size.as_vec3()),
                mass: 20.0 + 10.0 * (rank % 7) as f32,
                linear_velocity: vector(1.0),
                angular_velocity: vector(2.0).as_vec3(),
                surface: Surface {
                    friction: 0.5,
                    restitution: 0.1 * (rank % 4) as f32,
                    ..Surface::default()
                },
            }
        })
        .collect()
}

/// The same heap, a third of whose bodies are balls and a third capsules.
pub fn mixed(count: usize) -> Vec<Body> {
    let mut bodies = heap(count);
    for (rank, body) in bodies.iter_mut().enumerate() {
        let Vec3 { x, y, .. } = half_size(body);
        body.shape = match rank % 3 {
            0 => body.shape,
            1 => Shape::Ball { radius: x },
            _ => Shape::Capsule {
                half_length: y,
                radius: 0.5 * x,
            },
        };
    }
    bodies
}

/// SplitMix64, whose numbers are those of its seed on every system.
pub struct Random(pub u64);

impl Random {
    /// The next number, any of them.
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number between −`most` and `most`.
    pub fn within(&mut self, most: f64) -> f64 {
        ((self.next() >> 11) as f64 / (1_u64 << 52) as f64 - 1.0) * most
    }
}
