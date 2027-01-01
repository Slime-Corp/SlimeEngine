//! Jolt, through the C layer of `shim/jolt.cpp`.

use std::ffi::c_int;

use slime_math::{DVec3, Vec3};
use slime_physics::{Part, Ray, Settings, Shape};

use crate::scenes::{Heights, SURFACE, Scene};

#[repr(C)]
struct RawWorld([u8; 0]);

#[repr(C)]
struct RawBody {
    position: [f64; 3],
    rotation: [f32; 4],
    linear: [f32; 3],
    angular: [f32; 3],
    /// 0 for what never moves.
    moves: c_int,
}

#[repr(C)]
struct RawPart {
    position: [f32; 3],
    rotation: [f32; 4],
    /// Of a box; of a capsule, its half-length along y; nothing for a ball.
    half_size: [f32; 3],
    /// 0 for a box.
    radius: f32,
    /// Those of a hull, three numbers each, and how many they are; none for what is no hull.
    corners: *const f32,
    corner_count: u32,
    mass: f32,
    friction: f32,
    restitution: f32,
}

#[repr(C)]
struct RawRay {
    from: [f64; 3],
    way: [f64; 3],
}

/// What a ray of Jolt's met.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Found {
    /// How far along its way; past 1 if it met nothing.
    pub share: f64,
    pub normal: [f32; 3],
    /// The rank of the wall, or that of the body after them.
    pub id: u32,
}

/// What is asked of many rays.
#[derive(Clone, Copy, Debug)]
#[repr(i32)]
pub enum Question {
    Nearest = 0,
    Any = 1,
    All = 2,
}

/// Rays as the C layer takes them.
pub struct Rays(Vec<RawRay>);

impl Rays {
    pub fn new(rays: &[Ray]) -> Self {
        let raw = rays.iter().map(|ray| RawRay {
            from: ray.from.to_array(),
            way: ray.way.to_array(),
        });
        Self(raw.collect())
    }
}

unsafe extern "C" {
    fn jolt_new(bodies: u32, threads: u32, pull: *const f32) -> *mut RawWorld;
    fn jolt_free(world: *mut RawWorld);
    fn jolt_add(
        world: *mut RawWorld,
        id: u32,
        body: *const RawBody,
        parts: *const RawPart,
        count: u32,
    );
    fn jolt_heights(columns: u32, spacing: f32, heights: *const f32) -> *const RawGround;
    fn jolt_mesh(
        corners: *const f32,
        corner_count: u32,
        triangles: *const u32,
        triangle_count: u32,
    ) -> *const RawGround;
    fn jolt_ground_size(ground: *const RawGround) -> u64;
    fn jolt_ground_free(ground: *const RawGround);
    fn jolt_lay(
        world: *mut RawWorld,
        id: u32,
        ground: *const RawGround,
        position: *const f64,
        friction: f32,
    );
    fn jolt_settle(world: *mut RawWorld);
    fn jolt_step(world: *mut RawWorld, seconds: f32);
    fn jolt_position(world: *const RawWorld, id: u32, position: *mut f64);
    fn jolt_save(world: *mut RawWorld, to: *mut u8, room: u64) -> u64;
    fn jolt_restore(world: *mut RawWorld, from: *const u8, size: u64) -> c_int;
    fn jolt_rays(
        world: *const RawWorld,
        rays: *const RawRay,
        count: u32,
        question: c_int,
        hits: *mut Found,
    ) -> u64;
}

#[repr(C)]
struct RawGround([u8; 0]);

/// A ground of Jolt's, in no world yet.
pub struct Laid(*const RawGround);

impl Laid {
    pub fn of_heights(ground: &Heights) -> Self {
        assert_eq!(ground.heights.len(), ground.columns * ground.columns);
        let columns = ground.columns as u32;
        // SAFETY: there are `columns` times `columns` heights, which the call only reads.
        Self(unsafe { jolt_heights(columns, ground.spacing, ground.heights.as_ptr()) })
    }

    pub fn of_list(corners: &[Vec3], triangles: &[[u32; 3]]) -> Self {
        let places: Vec<f32> = corners.iter().flat_map(|at| at.to_array()).collect();
        assert!(
            triangles
                .as_flattened()
                .iter()
                .all(|&rank| (rank as usize) < corners.len())
        );
        // SAFETY: there are as many corners and triangles as told, of three numbers each, which the call only reads, and each rank is one of a corner.
        Self(unsafe {
            jolt_mesh(
                places.as_ptr(),
                corners.len() as u32,
                triangles.as_ptr().cast(),
                triangles.len() as u32,
            )
        })
    }

    pub fn new(ground: &Heights) -> Self {
        if ground.is_listed {
            let (corners, triangles) = ground.listed();
            Self::of_list(&corners, &triangles)
        } else {
            Self::of_heights(ground)
        }
    }

    /// Its bytes.
    pub fn size(&self) -> u64 {
        // SAFETY: the ground is alive.
        unsafe { jolt_ground_size(self.0) }
    }
}

impl Drop for Laid {
    fn drop(&mut self) {
        // SAFETY: made by the C layer, and given back once; a world that has it holds it too.
        unsafe { jolt_ground_free(self.0) }
    }
}

/// The corners of a part that is a hull, which its [`RawPart`] points to.
fn corners(part: &Part) -> Vec<[f32; 3]> {
    match &part.shape {
        Shape::Hull(hull) => hull.corners().map(Vec3::to_array).collect(),
        _ => Vec::new(),
    }
}

/// A part as the C layer takes it, to be used while these are alive, which are its [`corners`].
fn raw(part: &Part, corners: &[[f32; 3]]) -> RawPart {
    let (half_size, radius) = match part.shape {
        Shape::Box { half_size } => (half_size.to_array(), 0.0),
        Shape::Ball { radius } => ([0.0; 3], radius),
        Shape::Capsule {
            half_length,
            radius,
        } => ([0.0, half_length, 0.0], radius),
        Shape::Hull(_) => ([0.0; 3], 0.0),
    };
    RawPart {
        position: part.position.to_array(),
        rotation: part.rotation.to_array(),
        half_size,
        radius,
        corners: corners.as_flattened().as_ptr(),
        corner_count: corners.len() as u32,
        mass: part.mass,
        friction: part.surface.friction,
        restitution: part.surface.restitution,
    }
}

/// A world of Jolt's, and the last copy taken of it.
pub struct Jolt {
    raw: *mut RawWorld,
    seconds: f32,
    moving: std::ops::Range<u32>,
    copy: Vec<u8>,
    size: usize,
}

impl Jolt {
    pub fn new(scene: &Scene, threads: usize) -> Self {
        let settings = Settings::default();
        let pull = settings.pull.to_array();
        let walls = (scene.walls.len() + scene.grounds.len()) as u32;
        let count = walls + scene.bodies.len() as u32;
        // SAFETY: the pull is three numbers, which the call only reads.
        let world = unsafe { jolt_new(count, threads as u32, pull.as_ptr()) };
        let still = scene.walls.iter().map(|wall| {
            let body = RawBody {
                position: wall.position.to_array(),
                rotation: wall.rotation.to_array(),
                linear: [0.0; 3],
                angular: [0.0; 3],
                moves: 0,
            };
            let part = Part {
                shape: wall.shape.clone(),
                surface: wall.surface,
                ..Part::default()
            };
            (body, vec![part])
        });
        let moving = scene.bodies.iter().map(|(body, parts)| {
            let raw_body = RawBody {
                position: body.position.to_array(),
                rotation: body.rotation.to_array(),
                linear: body.linear_velocity.as_vec3().to_array(),
                angular: body.angular_velocity.to_array(),
                moves: 1,
            };
            (raw_body, parts.clone())
        });
        for (rank, ground) in scene.grounds.iter().enumerate() {
            let id = (scene.walls.len() + rank) as u32;
            let (laid, corner) = (Laid::new(ground), ground.corner().to_array());
            // SAFETY: the world and the ground are alive, the world has room for `count` bodies and is given each identity once; the place is three
            // numbers, which the call only reads.
            unsafe { jolt_lay(world, id, laid.0, corner.as_ptr(), SURFACE.friction) };
        }
        let still = (0..).zip(still);
        for (id, (body, parts)) in still.chain((walls..).zip(moving)) {
            let count = parts.len() as u32;
            let corners: Vec<_> = parts.iter().map(corners).collect();
            let of_each = parts.iter().zip(&corners);
            let parts: Vec<_> = of_each.map(|(part, corners)| raw(part, corners)).collect();
            // SAFETY: the world is alive, has room for `count` bodies, and is given each identity once; the parts are as many as told, and so are the
            // corners of each, alive until the call is over, which only reads them.
            unsafe { jolt_add(world, id, &body, parts.as_ptr(), count) };
        }
        // SAFETY: the world is alive.
        unsafe { jolt_settle(world) };
        Self {
            raw: world,
            seconds: settings.step.as_secs_f32(),
            moving: walls..count,
            copy: Vec::new(),
            size: 0,
        }
    }

    pub fn step(&mut self) {
        // SAFETY: the world is alive, and `&mut self` leaves it to this thread.
        unsafe { jolt_step(self.raw, self.seconds) }
    }

    pub fn copy(&mut self) {
        loop {
            let room = self.copy.len();
            // SAFETY: the world is alive, and the copy has the room told.
            let size = unsafe { jolt_save(self.raw, self.copy.as_mut_ptr(), room as u64) };
            self.size = size as usize;
            if self.size <= room {
                return;
            }
            // Room for the contacts to come, or each copy that grows would be made twice.
            self.copy.resize(self.size * 5 / 4, 0);
        }
    }

    pub fn copy_size(&self) -> usize {
        self.size
    }

    pub fn restore(&mut self) {
        // SAFETY: the world is alive, and the copy holds the `size` bytes that `jolt_save` wrote.
        let done = unsafe { jolt_restore(self.raw, self.copy.as_ptr(), self.size as u64) };
        assert_eq!(done, 1, "Jolt refused its own copy");
    }

    /// How many things the rays meet in all; the first of each is written in `found`, as long as them, unless it is only asked whether there is one.
    pub fn cast(&self, rays: &Rays, question: Question, found: &mut [Found]) -> u64 {
        assert_eq!(rays.0.len(), found.len());
        let count = rays.0.len() as u32;
        // SAFETY: the world is alive and only read; there are `count` rays, only read, and room for as many answers.
        unsafe {
            jolt_rays(
                self.raw,
                rays.0.as_ptr(),
                count,
                question as c_int,
                found.as_mut_ptr(),
            )
        }
    }

    pub fn positions(&self) -> Vec<DVec3> {
        let place = |id| {
            let mut place = [0.0; 3];
            // SAFETY: the world is alive and holds this body; the place has room for three numbers.
            unsafe { jolt_position(self.raw, id, place.as_mut_ptr()) };
            DVec3::from_array(place)
        };
        self.moving.clone().map(place).collect()
    }
}

impl Drop for Jolt {
    fn drop(&mut self) {
        // SAFETY: made by `jolt_new`, freed once.
        unsafe { jolt_free(self.raw) }
    }
}
