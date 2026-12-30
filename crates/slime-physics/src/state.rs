//! All that the next steps of a world depend on, and nothing else.

use slime_math::{DVec3, Mat3, Quat, Vec3};

use crate::body::{Body, BodyId, Refused, Surface};
use crate::bounds::Bounds;
use crate::contact::{Contact, WALL};
use crate::hash::Hash;

/// All that the next steps of a world depend on: what a copy holds, whole. What a step can work out again is not here, but in
/// [`Scratch`](crate::step::Scratch), of which no step reads what another left.
///
/// The bodies are in tight arrays, one for each use: a step goes through them in blocks, and reads of each only what it needs. A
/// body's *rank*, its place in them, changes when another is removed; its *slot* does not, and the contacts name bodies by it.
#[derive(Debug)]
pub(crate) struct State {
    /// What pulls every body, in m/s².
    pub pull: Vec3,
    /// How long a step lasts, in seconds.
    pub duration: f64,
    /// Where each body given is, by the slot of its identity.
    pub slots: Vec<Slot>,
    /// The slots without a body, the last freed at the end, taken first.
    pub free: Vec<u32>,
    /// By rank, as all that follows: the slot of the body.
    pub slot_of: Vec<u32>,
    pub poses: Vec<Pose>,
    pub velocities: Vec<Velocity>,
    pub matters: Vec<Matter>,
    /// What each body cannot leave without its neighbours being looked for again. Empty for a body just given; one put elsewhere is found out of its own.
    pub ranges: Vec<Bounds>,
    /// The boxes near each other, in the order of [`Contact::pair`].
    pub contacts: Vec<Contact>,
    /// The hash of the walls of the last step.
    pub walls: u64,
}

/// A place that a body has, had, or may have.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Slot {
    /// How many bodies had it before.
    pub generation: u32,
    /// The rank of the body, or [`NOBODY`].
    pub rank: u32,
}

/// The rank of a slot without a body.
pub(crate) const NOBODY: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    /// On the grid.
    pub position: DVec3,
    /// How much farther it is, less than a grain, which nothing but its next move reads.
    pub rest: Vec3,
    pub rotation: Quat,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Velocity {
    /// In `f64`: a ship at 3,000 m/s gains what a weak pull gives it at each step, which an `f32` would round away.
    pub linear: DVec3,
    pub angular: Vec3,
}

/// What a body is, which no step changes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Matter {
    pub half_size: Vec3,
    pub mass: f32,
    pub inverse_mass: f32,
    /// How hard it is to turn around each of its own axes, in kg·m².
    pub inertia: Vec3,
    pub surface: Surface,
}

impl Matter {
    fn new(half_size: Vec3, mass: f32, surface: Surface) -> Self {
        let squares = half_size * half_size;
        let sums = Vec3::new(
            squares.y + squares.z,
            squares.z + squares.x,
            squares.x + squares.y,
        );
        Self {
            half_size,
            mass,
            inverse_mass: 1.0 / mass,
            inertia: sums * (mass / 3.0),
            surface,
        }
    }

    /// Whether it is as hard to turn around any axis: its spin then never changes by itself.
    pub fn turns_alike(&self) -> bool {
        self.inertia.x == self.inertia.y && self.inertia.y == self.inertia.z
    }

    /// The inverse of its inertia along the world's axes, for a body turned so.
    pub fn inverse_inertia(&self, axes: &Mat3) -> Mat3 {
        let scaled = Mat3::from_cols(
            axes.x_axis / self.inertia.x,
            axes.y_axis / self.inertia.y,
            axes.z_axis / self.inertia.z,
        );
        scaled * axes.transpose()
    }
}

impl State {
    pub fn new(pull: Vec3, duration: f64) -> Self {
        Self {
            pull,
            duration,
            slots: Vec::new(),
            free: Vec::new(),
            slot_of: Vec::new(),
            poses: Vec::new(),
            velocities: Vec::new(),
            matters: Vec::new(),
            ranges: Vec::new(),
            contacts: Vec::new(),
            walls: 0,
        }
    }

    /// The rank of the body in this slot, which holds one.
    pub fn rank(&self, slot: u32) -> usize {
        self.slots[slot as usize].rank as usize
    }

    /// The rank of this body, unless it was removed.
    pub fn find(&self, id: BodyId) -> Option<usize> {
        let slot = self.slots.get(id.slot as usize)?;
        (slot.generation == id.generation && slot.rank != NOBODY).then_some(slot.rank as usize)
    }

    pub fn id(&self, rank: usize) -> BodyId {
        let slot = self.slot_of[rank];
        BodyId {
            slot,
            generation: self.slots[slot as usize].generation,
        }
    }

    pub fn body(&self, rank: usize) -> Body {
        let (pose, velocity, matter) =
            (self.poses[rank], self.velocities[rank], self.matters[rank]);
        Body {
            position: pose.position,
            rotation: pose.rotation,
            half_size: matter.half_size,
            mass: matter.mass,
            linear_velocity: velocity.linear,
            angular_velocity: velocity.angular,
            surface: matter.surface,
        }
    }

    /// Adds a body that [`Body::checked`] gave.
    pub fn add(&mut self, body: &Body) -> Result<BodyId, Refused> {
        let slot = match self.free.last() {
            Some(&slot) => slot,
            None if self.slots.len() < WALL as usize => self.slots.len() as u32,
            None => return Err(Refused::Count),
        };
        if self.free.pop().is_none() {
            self.slots.push(Slot {
                generation: 0,
                rank: NOBODY,
            });
        }
        let rank = self.slot_of.len();
        self.slots[slot as usize].rank = rank as u32;
        self.slot_of.push(slot);
        self.poses.push(Pose {
            position: body.position,
            rest: Vec3::ZERO,
            rotation: body.rotation,
        });
        self.velocities.push(Velocity {
            linear: body.linear_velocity,
            angular: body.angular_velocity,
        });
        self.matters
            .push(Matter::new(body.half_size, body.mass, body.surface));
        self.ranges.push(Bounds::EMPTY);
        Ok(self.id(rank))
    }

    /// Makes the body of this rank the one that [`Body::checked`] gave.
    pub fn set(&mut self, rank: usize, body: &Body) {
        let pose = &mut self.poses[rank];
        if pose.position != body.position {
            pose.position = body.position;
            pose.rest = Vec3::ZERO;
        }
        pose.rotation = body.rotation;
        self.velocities[rank] = Velocity {
            linear: body.linear_velocity,
            angular: body.angular_velocity,
        };
        let lighter = body.mass / self.matters[rank].mass;
        self.matters[rank] = Matter::new(body.half_size, body.mass, body.surface);
        if lighter < 1.0 {
            // What pushed a body of ten tonnes would throw one of a kilogram away. In proportion: a tank that empties stays where it is.
            let slot = self.slot_of[rank];
            for contact in &mut self.contacts {
                if contact.body == slot || contact.other == slot {
                    contact.weaken(lighter);
                }
            }
        }
    }

    pub fn remove(&mut self, rank: usize) {
        let slot = self.slot_of[rank];
        self.contacts
            .retain(|contact| contact.body != slot && contact.other != slot);
        // The last body takes its place.
        self.slot_of.swap_remove(rank);
        self.poses.swap_remove(rank);
        self.velocities.swap_remove(rank);
        self.matters.swap_remove(rank);
        self.ranges.swap_remove(rank);
        if let Some(&moved) = self.slot_of.get(rank) {
            self.slots[moved as usize].rank = rank as u32;
        }
        let freed = &mut self.slots[slot as usize];
        freed.rank = NOBODY;
        freed.generation = freed.generation.wrapping_add(1);
        self.free.push(slot);
    }

    /// Makes this state the same as `other`, in the memory that it has. A field added and forgotten here does not compile.
    pub fn copy(&mut self, other: &Self) {
        let Self {
            pull,
            duration,
            slots,
            free,
            slot_of,
            poses,
            velocities,
            matters,
            ranges,
            contacts,
            walls,
        } = self;
        *pull = other.pull;
        *duration = other.duration;
        slots.clone_from(&other.slots);
        free.clone_from(&other.free);
        slot_of.clone_from(&other.slot_of);
        poses.clone_from(&other.poses);
        velocities.clone_from(&other.velocities);
        matters.clone_from(&other.matters);
        ranges.clone_from(&other.ranges);
        contacts.clone_from(&other.contacts);
        *walls = other.walls;
    }

    /// The hash of every field. A field added and forgotten here does not compile.
    pub fn hash(&self) -> u64 {
        let Self {
            pull,
            duration,
            slots,
            free,
            slot_of,
            poses,
            velocities,
            matters,
            ranges,
            contacts,
            walls,
        } = self;
        let mut hash = Hash::new();
        hash.vector(*pull);
        hash.word(duration.to_bits());
        hash.word(*walls);
        // The counts too: a number may not pass from the end of a list to the start of the next.
        hash.word(slots.len() as u64);
        for Slot { generation, rank } in slots {
            hash.word(u64::from(*generation) << 32 | u64::from(*rank));
        }
        hash.word(free.len() as u64);
        for slot in free {
            hash.word(u64::from(*slot));
        }
        hash.word(slot_of.len() as u64);
        for slot in slot_of {
            hash.word(u64::from(*slot));
        }
        for Pose {
            position,
            rest,
            rotation,
        } in poses
        {
            hash.place(*position);
            hash.vector(*rest);
            hash.rotation(*rotation);
        }
        for Velocity { linear, angular } in velocities {
            hash.place(*linear);
            hash.vector(*angular);
        }
        for matter in matters {
            // The rest of a body's matter is worked out from these.
            hash.vector(matter.half_size);
            hash.number(matter.mass);
            hash.number(matter.surface.friction);
            hash.number(matter.surface.restitution);
        }
        for Bounds { min, max } in ranges {
            hash.place(*min);
            hash.place(*max);
        }
        hash.word(contacts.len() as u64);
        for contact in contacts {
            contact.write(&mut hash);
        }
        hash.finish()
    }
}
