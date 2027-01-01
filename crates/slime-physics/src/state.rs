//! All that the next steps of a world depend on, and nothing else.

use slime_math::{DVec3, Quat, Vec3};

use crate::body::{
    Body, BodyId, Part, PartId, Refused, bounded_position, bounded_velocity, in_bounds, on_grid,
};
use crate::bounds::Bounds;
use crate::contact::{Contact, WALL};
use crate::footing::Footing;
use crate::hash::Hash;
use crate::matter::Matter;
use crate::slots::Slots;

/// All that the next steps of a world depend on: what a copy holds, whole. What a step can work out again is not here, but in
/// [`Scratch`](crate::step::Scratch), of which no step reads what another left.
///
/// The bodies are in tight arrays, one for each use, and so are the parts of them all: a step goes through them in blocks, and reads of each only
/// what it needs. The *rank* of a body or of a part, its place in them, changes when another is removed; its *slot* does not, and the contacts name parts by it.
#[derive(Debug)]
pub(crate) struct State {
    /// What pulls every body, in m/s².
    pub pull: Vec3,
    /// How long a step lasts, in seconds.
    pub duration: f64,
    pub bodies: Slots,
    /// By rank of body, as the two that follow.
    pub poses: Vec<Pose>,
    pub velocities: Vec<Velocity>,
    pub matters: Vec<Matter>,
    /// By rank of body, the slot of its first part.
    pub firsts: Vec<u32>,
    pub parts: Slots,
    /// By rank of part.
    pub pieces: Vec<Piece>,
    /// By rank of part, what it cannot leave without its neighbours being looked for again. Empty for one just given; one put elsewhere is found out of its own.
    pub ranges: Vec<Bounds>,
    /// The shapes near each other, in the order of their [`Name`]s: those of the same two bodies follow each other.
    pub contacts: Vec<Contact>,
    /// What held the bodies on grounds at the last step: those of a body follow each other.
    pub footings: Vec<Footing>,
    /// The hash of the walls of the last step.
    pub walls: u64,
}

/// A part, and whose it is.
#[derive(Clone, Debug)]
pub(crate) struct Piece {
    pub part: Part,
    /// The slot of its body.
    pub body: u32,
    /// The slot of the next part of the same body, or [`NO_PART`].
    next: u32,
}

/// What orders the contacts, and names one: the slots of the two bodies, the wall as [`Contact::other`] tells it if one is a wall, then those of the
/// two parts. One number, which sorts faster than four.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Name(u128);

impl Name {
    pub fn new(bodies: [u32; 2], parts: [u32; 2]) -> Self {
        debug_assert!(bodies[0] < bodies[1], "two bodies have one name");
        let pair = |[first, second]: [u32; 2]| u64::from(first) << 32 | u64::from(second);
        Self(u128::from(pair(bodies)) << 64 | u128::from(pair(parts)))
    }

    /// The contact of this name, of two shapes that have not touched yet.
    pub fn contact(self) -> Contact {
        Contact::new((self.0 >> 32) as u32, self.0 as u32)
    }

    /// Whether the other is of the same two bodies.
    pub fn is_beside(self, other: Self) -> bool {
        self.0 >> 64 == other.0 >> 64
    }
}

/// The slot after the last part of a body.
const NO_PART: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    /// Of its centre of mass, on the grid.
    pub position: DVec3,
    /// How much farther it is, less than a grain, which nothing but its next move reads.
    pub rest: Vec3,
    pub rotation: Quat,
}

impl Pose {
    /// Goes this way. What the grid leaves of it is kept for the next: a slow body goes as far as its speed says, however short the steps.
    pub fn advance(&mut self, way: DVec3) {
        let way = way + self.rest.as_dvec3();
        let whole = on_grid(way);
        self.rest = (way - whole).as_vec3();
        self.position = bounded_position(self.position + whole);
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Velocity {
    /// In `f64`: a ship at 3,000 m/s gains what a weak pull gives it at each step, which an `f32` would round away.
    pub linear: DVec3,
    pub angular: Vec3,
}

impl State {
    pub fn new(pull: Vec3, duration: f64) -> Self {
        Self {
            pull,
            duration,
            bodies: Slots::default(),
            poses: Vec::new(),
            velocities: Vec::new(),
            matters: Vec::new(),
            firsts: Vec::new(),
            parts: Slots::default(),
            pieces: Vec::new(),
            ranges: Vec::new(),
            contacts: Vec::new(),
            footings: Vec::new(),
            walls: 0,
        }
    }

    /// The rank of this body, unless it was removed.
    pub fn find(&self, id: BodyId) -> Option<usize> {
        self.bodies.find(id.slot, id.generation)
    }

    /// The rank of this part, unless it was removed.
    pub fn find_part(&self, id: PartId) -> Option<usize> {
        self.parts.find(id.slot, id.generation)
    }

    pub fn id(&self, rank: usize) -> BodyId {
        let slot = self.bodies.slot(rank);
        let generation = self.bodies.generation(slot);
        BodyId { slot, generation }
    }

    pub fn body(&self, rank: usize) -> Body {
        let (pose, velocity) = (self.poses[rank], self.velocities[rank]);
        let centre = self.matters[rank].centre;
        Body {
            position: if centre == Vec3::ZERO {
                pose.position
            } else {
                in_bounds(pose.position - from_origin(centre, pose.rotation))
            },
            rotation: pose.rotation,
            linear_velocity: velocity.linear,
            angular_velocity: velocity.angular,
        }
    }

    pub fn name(&self, contact: &Contact) -> Name {
        let body = |part: u32| self.pieces[self.parts.rank(part)].body;
        let Contact { part, other, .. } = *contact;
        let other_body = if other & WALL != 0 {
            other
        } else {
            body(other)
        };
        Name::new([body(part), other_body], [part, other])
    }

    /// The ranks of the parts of this body, in the order in which they were given.
    pub fn parts_of(&self, body: usize) -> impl Iterator<Item = usize> + Clone {
        let rank = |slot: u32| (slot != NO_PART).then(|| self.parts.rank(slot));
        std::iter::successors(rank(self.firsts[body]), move |&part| {
            rank(self.pieces[part].next)
        })
    }

    pub fn part_id(&self, rank: usize) -> PartId {
        let slot = self.parts.slot(rank);
        let generation = self.parts.generation(slot);
        PartId { slot, generation }
    }

    fn matter_of(&self, body: usize) -> Matter {
        Matter::of(self.parts_of(body).map(|part| &self.pieces[part].part))
    }

    /// Adds a body that [`Body::checked`] gave, made of these parts that [`Part::checked`] did.
    pub fn add(&mut self, body: &Body, parts: &[Part]) -> Result<BodyId, Refused> {
        if parts.is_empty() {
            return Err(Refused::Empty);
        }
        // A body has a part at least: where there is room for the parts, there is for it.
        if !self.parts.has_room_for(parts.len()) {
            return Err(Refused::Count);
        }
        let matter = Matter::of(parts.iter());
        let slot = self.bodies.add();
        let mut before = None;
        for part in parts {
            before = Some(self.add_piece(part.clone(), slot, before));
        }
        self.poses.push(Pose {
            position: placed_centre(body.position, body.rotation, matter.centre),
            rest: Vec3::ZERO,
            rotation: body.rotation,
        });
        self.velocities.push(Velocity {
            linear: body.linear_velocity,
            angular: body.angular_velocity,
        });
        self.matters.push(matter);
        Ok(self.id(self.poses.len() - 1))
    }

    /// Adds a part to the body of this slot, after that of this rank, or as its first. Gives its rank.
    fn add_piece(&mut self, part: Part, body: u32, before: Option<usize>) -> usize {
        let slot = self.parts.add();
        match before {
            Some(before) => self.pieces[before].next = slot,
            None => self.firsts.push(slot),
        }
        self.pieces.push(Piece {
            part,
            body,
            next: NO_PART,
        });
        self.ranges.push(Bounds::EMPTY);
        self.pieces.len() - 1
    }

    /// Puts the body of this rank where `body` says, and gives it its speeds. It is what [`Body::checked`] gave for `given`.
    pub fn set(&mut self, rank: usize, body: &Body, given: &Body) {
        let now = self.body(rank);
        // Brought back to a length of one once more, the rotation that it has would turn by a rounding, and the centre be placed by another than is kept.
        let rotation = if given.rotation == now.rotation {
            now.rotation
        } else {
            body.rotation
        };
        let body = &Body { rotation, ..*body };
        // One given back where it was read stays there to the last bit, with what is left of its last move.
        if given.position != now.position || given.rotation != now.rotation {
            let centre = self.matters[rank].centre;
            let position = placed_centre(body.position, body.rotation, centre);
            let pose = &mut self.poses[rank];
            if pose.position != position {
                pose.position = position;
                pose.rest = Vec3::ZERO;
            }
        }
        self.poses[rank].rotation = body.rotation;
        self.velocities[rank] = Velocity {
            linear: body.linear_velocity,
            angular: body.angular_velocity,
        };
    }

    /// Adds a part that [`Part::checked`] gave to the body of this rank.
    pub fn add_part(&mut self, body: usize, part: Part) -> Result<PartId, Refused> {
        if !self.parts.has_room_for(1) {
            return Err(Refused::Count);
        }
        let last = self.parts_of(body).last();
        let rank = self.add_piece(part, self.bodies.slot(body), last);
        self.weigh_again(body);
        Ok(self.part_id(rank))
    }

    /// Makes the part of this rank the one that [`Part::checked`] gave for one that was turned as `given`.
    pub fn set_part(&mut self, rank: usize, part: Part, given: Quat) {
        let now = self.pieces[rank].part.rotation;
        // One given back as it was read stays as it is to the last bit, as a body does.
        let rotation = if given == now { now } else { part.rotation };
        self.pieces[rank].part = Part { rotation, ..part };
        self.weigh_again(self.bodies.rank(self.pieces[rank].body));
    }

    /// Removes a part of a body that has others.
    pub fn remove_part(&mut self, rank: usize) -> Result<(), Refused> {
        let (slot, &Piece { body, next, .. }) = (self.parts.slot(rank), &self.pieces[rank]);
        let body = self.bodies.rank(body);
        let before = self
            .parts_of(body)
            .find(|&part| self.pieces[part].next == slot);
        match before {
            Some(before) => self.pieces[before].next = next,
            None if next == NO_PART => return Err(Refused::Empty),
            None => self.firsts[body] = next,
        }
        self.contacts
            .retain(|contact| contact.part != slot && contact.other != slot);
        self.footings.retain(|footing| footing.contact.part != slot);
        self.take_piece(rank);
        self.weigh_again(body);
        Ok(())
    }

    /// Takes a part out of the arrays, whose last takes its place.
    fn take_piece(&mut self, rank: usize) {
        self.parts.remove(rank);
        self.pieces.swap_remove(rank);
        self.ranges.swap_remove(rank);
    }

    /// Works out again what a body weighs, once its parts changed. What is left of it goes on as it went: its origin stays where it is, and each of
    /// its points as fast.
    fn weigh_again(&mut self, rank: usize) {
        let before = self.matters[rank];
        let matter = self.matter_of(rank);
        self.matters[rank] = matter;
        if matter.centre != before.centre {
            let pose = &mut self.poses[rank];
            let velocity = &mut self.velocities[rank];
            let way = from_origin(matter.centre, pose.rotation)
                - from_origin(before.centre, pose.rotation);
            let turning = velocity.angular.as_dvec3().cross(way);
            velocity.linear = bounded_velocity(velocity.linear + turning);
            pose.advance(way);
        }
        let lighter = matter.mass / before.mass;
        if lighter < 1.0 {
            // What pushed a body of ten tonnes would throw one of a kilogram away. In proportion: a tank that empties stays where it is.
            let slot = self.bodies.slot(rank);
            let (parts, pieces) = (&self.parts, &self.pieces);
            let is_its = |part: u32| pieces[parts.rank(part)].body == slot;
            for contact in &mut self.contacts {
                if is_its(contact.part) || (contact.wall().is_none() && is_its(contact.other)) {
                    contact.weaken(lighter);
                }
            }
            for Footing { contact, .. } in &mut self.footings {
                if is_its(contact.part) {
                    contact.weaken(lighter);
                }
            }
        }
    }

    pub fn remove(&mut self, rank: usize) {
        let slot = self.bodies.slot(rank);
        let (parts, pieces) = (&self.parts, &self.pieces);
        let is_its = |part: u32| pieces[parts.rank(part)].body == slot;
        self.contacts.retain(|contact| {
            !is_its(contact.part) && (contact.wall().is_some() || !is_its(contact.other))
        });
        self.footings
            .retain(|footing| !is_its(footing.contact.part));
        let mut part = self.firsts[rank];
        while part != NO_PART {
            let rank = self.parts.rank(part);
            part = self.pieces[rank].next;
            self.take_piece(rank);
        }
        self.bodies.remove(rank);
        self.poses.swap_remove(rank);
        self.velocities.swap_remove(rank);
        self.matters.swap_remove(rank);
        self.firsts.swap_remove(rank);
    }

    /// Makes this state the same as `other`, in the memory that it has. A field added and forgotten here does not compile.
    pub fn copy(&mut self, other: &Self) {
        let Self {
            pull,
            duration,
            bodies,
            poses,
            velocities,
            matters,
            firsts,
            parts,
            pieces,
            ranges,
            contacts,
            footings,
            walls,
        } = self;
        *pull = other.pull;
        *duration = other.duration;
        bodies.copy(&other.bodies);
        poses.clone_from(&other.poses);
        velocities.clone_from(&other.velocities);
        matters.clone_from(&other.matters);
        firsts.clone_from(&other.firsts);
        parts.copy(&other.parts);
        pieces.clone_from(&other.pieces);
        ranges.clone_from(&other.ranges);
        contacts.clone_from(&other.contacts);
        footings.clone_from(&other.footings);
        *walls = other.walls;
    }

    /// The hash of every field. A field added and forgotten here does not compile.
    pub fn hash(&self) -> u64 {
        let Self {
            pull,
            duration,
            bodies,
            poses,
            velocities,
            // Worked out from the parts, and from nothing else.
            matters: _,
            firsts,
            parts,
            pieces,
            ranges,
            contacts,
            footings,
            walls,
        } = self;
        let mut hash = Hash::new();
        hash.vector(*pull);
        hash.word(duration.to_bits());
        hash.word(*walls);
        // Each says how many it has: a number may not pass from the end of a list to the start of the next.
        bodies.write(&mut hash);
        parts.write(&mut hash);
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
        for first in firsts {
            hash.word(u64::from(*first));
        }
        for Piece { part, body, next } in pieces {
            let Part {
                position,
                rotation,
                shape,
                mass,
                surface,
                layers,
            } = part;
            hash.vector(*position);
            hash.rotation(*rotation);
            hash.shape(shape);
            hash.number(*mass);
            hash.surface(surface);
            // No step reads them, but a game does, by its questions: two worlds that answer otherwise are not the same.
            hash.word(u64::from(layers.0));
            hash.word(u64::from(*body) << 32 | u64::from(*next));
        }
        for Bounds { min, max } in ranges {
            hash.place(*min);
            hash.place(*max);
        }
        hash.word(contacts.len() as u64);
        for contact in contacts {
            contact.write(&mut hash);
        }
        // A world without a ground is told as before there were any.
        if !footings.is_empty() {
            hash.word(footings.len() as u64);
            for footing in footings {
                footing.write(&mut hash);
            }
        }
        hash.finish()
    }
}

/// From the origin of a body turned so to its centre of mass, which is there along its axes.
fn from_origin(centre: Vec3, rotation: Quat) -> DVec3 {
    if centre == Vec3::ZERO {
        // Most bodies: nothing to round.
        return DVec3::ZERO;
    }
    rotation.as_dquat() * centre.as_dvec3()
}

/// Where the centre of mass is, on the grid, of what is there and turned so, from whose origin it is `centre`.
pub(crate) fn placed_centre(position: DVec3, rotation: Quat, centre: Vec3) -> DVec3 {
    if centre == Vec3::ZERO {
        return position;
    }
    bounded_position(position + from_origin(centre, rotation))
}
