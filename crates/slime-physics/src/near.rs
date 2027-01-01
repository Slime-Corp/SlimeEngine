//! Which shapes are near enough to touch within the step.
//!
//! Each part of a body has a *range*, a box larger than it by [`MARGIN`]: as long as what it may reach within a step stays inside, its
//! neighbours are those of the last step. A part that leaves its range gets another, and its neighbours are looked for again. The parts of one body
//! are never neighbours.

use slime_math::{DVec3, Mat3, Quat, Vec3};
use slime_tasks::Team;

use crate::body::{Part, Surface};
use crate::bounds::{Bounds, Tree};
use crate::collide::{Turned, Whole};
use crate::contact::{Contact, WALL};
use crate::hull::Solid;
use crate::state::{Name, Piece, State};
use crate::step::BLOCK;
use crate::walls::Walls;

/// How far from each other, in metres, two still shapes are already looked at: their contact is then ready as they touch.
pub(crate) const REACH: f32 = 0.02;

/// How much larger than what a part may reach its range is, in metres. Larger, more shapes that do not touch are looked at; smaller,
/// neighbours are looked for more often.
const MARGIN: f64 = 0.05;

/// The arm of a part whose centre is that of its body. Added to any number, −0 gives it back to the last bit, where 0 would turn a −0 into 0.
pub(crate) const NOWHERE: Vec3 = Vec3::splat(-0.0);

/// What the search uses, made again at each step.
#[derive(Debug, Default)]
pub(crate) struct Search {
    /// By rank, whether the part left its range.
    left: Vec<bool>,
    tree: Tree,
    found: Vec<Name>,
    contacts: Vec<Contact>,
}

/// A part as a step begins, seen from its body.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placed {
    /// The rank of its body.
    pub body: u32,
    /// Whether its body has no other.
    pub alone: bool,
    pub shape: Turned,
    /// From the body's centre of mass to its own centre, along the world's axes.
    pub arm: Vec3,
    /// How far the spin of the body takes its centre within the step, if nothing holds it.
    pub way: Vec3,
    /// The most that this spin may bring any point of it closer to something within the step, in metres.
    pub turn: f32,
}

impl Default for Placed {
    fn default() -> Self {
        Self {
            body: 0,
            alone: true,
            shape: Turned::new(&crate::shape::Shape::Ball { radius: 0.0 }, Mat3::IDENTITY),
            arm: NOWHERE,
            way: NOWHERE,
            turn: 0.0,
        }
    }
}

/// Where a part is in a body turned along these axes, whose centre of mass is there from its origin: from this centre to its own, along the body's axes then
/// along the world's, and its shape as it is turned.
pub(crate) fn put(part: &Part, centre: Vec3, axes: &Mat3) -> (Vec3, Vec3, Turned) {
    let from_centre = part.centre() - centre;
    // What is right at its body's centre, and turned as it is, is most of what there is: it needs neither product nor turn.
    let arm = if from_centre == Vec3::ZERO {
        NOWHERE
    } else {
        *axes * from_centre
    };
    let turned = if part.rotation == Quat::IDENTITY {
        *axes
    } else {
        *axes * Mat3::from_quat(part.rotation)
    };
    (from_centre, arm, Turned::new(&part.shape, turned))
}

impl Placed {
    /// This part, whose body, turned along these axes, spins so for so many seconds.
    pub fn new(piece: &Piece, state: &State, axes: &[Mat3], seconds: f32) -> Self {
        let body = state.bodies.rank(piece.body);
        let spin = state.velocities[body].angular;
        let (from_centre, arm, shape) = put(&piece.part, state.matters[body].centre, &axes[body]);
        let way = if from_centre == Vec3::ZERO {
            NOWHERE
        } else {
            Quat::from_scaled_axis(spin * seconds) * arm - arm
        };
        // Half a turn or more brings a corner to the other side at the farthest. What is around the core turns with it, and is as large on every side.
        let farthest = from_centre.length() + shape.half_size.length();
        Self {
            body: body as u32,
            alone: state.matters[body].alone,
            shape,
            arm,
            way,
            turn: (spin.length() * seconds).min(2.0) * farthest,
        }
    }
}

impl Search {
    /// Brings the ranges and the contacts of `state` up to date, for a step among these walls.
    pub fn update(&mut self, team: &Team, state: &mut State, walls: &Walls, placed: &[Placed]) {
        if state.walls != walls.hash() {
            // Every part looks for its neighbours again. What held it on a wall of the same rank stays its first guess: a wall added
            // elsewhere moves no pile.
            state.walls = walls.hash();
            state.ranges.fill(Bounds::EMPTY);
        }
        if !self.leave_ranges(team, state, placed) {
            return;
        }
        self.tree.build(&state.ranges);
        let blocks = self.left.chunks(BLOCK).enumerate();
        let found = team.map(blocks, |(block, left)| {
            let mut found = Vec::new();
            for (rank, _) in (block * BLOCK..).zip(left).filter(|(_, left)| **left) {
                self.look_around(rank, state, walls, &mut found);
            }
            found
        });
        self.found.clear();
        self.found.extend(found.into_iter().flatten());
        // By their names, not in the order of the trees, which no copy holds.
        self.found.sort_unstable();
        self.merge(state);
    }

    /// Adds to `found` the pairs of this part, which left its range, with all that its new one overlaps.
    fn look_around(&self, rank: usize, state: &State, walls: &Walls, found: &mut Vec<Name>) {
        let (range, slot, body) = (
            &state.ranges[rank],
            state.parts.slot(rank),
            state.pieces[rank].body,
        );
        self.tree.overlapping(range, |other| {
            let other = other as usize;
            let (other_slot, other_body) = (state.parts.slot(other), state.pieces[other].body);
            // Two that both left theirs find each other twice.
            if other_body == body || (self.left[other] && other_slot < slot) {
                return;
            }
            found.push(if body < other_body {
                Name::new([body, other_body], [slot, other_slot])
            } else {
                Name::new([other_body, body], [other_slot, slot])
            });
        });
        walls.tree().overlapping(range, |wall| {
            found.push(Name::new([body, wall | WALL], [slot, wall | WALL]));
        });
    }

    /// Gives a new range to each part that may leave its own within the step, and says whether there is one.
    fn leave_ranges(&mut self, team: &Team, state: &mut State, placed: &[Placed]) -> bool {
        let seconds = state.duration;
        let fall = state.pull.as_dvec3() * (0.5 * seconds * seconds);
        let (poses, velocities) = (&state.poses, &state.velocities);
        self.left.resize(state.ranges.len(), false);
        let ranges = state.ranges.chunks_mut(BLOCK);
        let left = self.left.chunks_mut(BLOCK);
        let parts = placed.chunks(BLOCK).zip(state.pieces.chunks(BLOCK));
        let any_left = team.map(ranges.zip(left).zip(parts), |((ranges, left), parts)| {
            let parts = parts.0.iter().zip(parts.1);
            for ((range, left), (placed, piece)) in ranges.iter_mut().zip(&mut *left).zip(parts) {
                let body = placed.body as usize;
                let centre = poses[body].position + placed.arm.as_dvec3();
                let whole = Whole {
                    turned: &placed.shape,
                    solid: piece.part.shape.solid(),
                };
                let reached = Bounds::around(centre, whole)
                    .swept(velocities[body].linear * seconds)
                    .swept(fall)
                    .grown(f64::from(REACH + placed.turn));
                *left = !range.contains(&reached);
                if *left {
                    *range = reached.grown(MARGIN);
                }
            }
            left.contains(&true)
        });
        any_left.contains(&true)
    }

    /// Makes the contacts those found, and those of the last step between two that stayed in their ranges.
    fn merge(&mut self, state: &mut State) {
        let stayed = |slot: u32| slot & WALL != 0 || !self.left[state.parts.rank(slot)];
        self.contacts.clear();
        let mut found = self.found.iter().copied().peekable();
        for contact in &state.contacts {
            let mut again = false;
            if found.peek().is_some() {
                let name = state.name(contact);
                while let Some(new) = found.next_if(|&new| new < name) {
                    self.contacts.push(new.contact());
                }
                again = found.next_if_eq(&name).is_some();
            }
            if again || (stayed(contact.part) && stayed(contact.other)) {
                self.contacts.push(*contact);
            }
        }
        self.contacts.extend(found.map(Name::contact));
        std::mem::swap(&mut self.contacts, &mut state.contacts);
    }
}

/// The other side of a contact, as the part's own sees it.
pub(crate) struct Other<'a> {
    pub shape: Turned,
    /// From the centre of the part to that of the other.
    pub offset: Vec3,
    /// What it is made of, if it is a hull.
    pub solid: Option<&'a Solid>,
    pub surface: Surface,
    /// The other as the step begins, or nothing for a wall.
    pub placed: Option<&'a Placed>,
}

impl<'a> Other<'a> {
    pub fn whole(&self) -> Whole<'_> {
        Whole {
            turned: &self.shape,
            solid: self.solid,
        }
    }

    /// From the centre of mass of its body to its own centre.
    pub fn arm(&self) -> Vec3 {
        self.placed.map_or(NOWHERE, |other| other.arm)
    }

    /// What `contact` is with, for the part placed `here`.
    pub fn of(
        contact: &Contact,
        here: &Placed,
        state: &'a State,
        walls: &'a Walls,
        placed: &'a [Placed],
    ) -> Self {
        let centre = state.poses[here.body as usize].position;
        // The difference of two bodies' places is exact, however far they are. To add arms of nothing would turn a −0 into 0.
        let seen = |position: DVec3, arm: Vec3| {
            let way = position - centre;
            if arm == Vec3::ZERO && here.arm == Vec3::ZERO {
                way.as_vec3()
            } else {
                (way + arm.as_dvec3() - here.arm.as_dvec3()).as_vec3()
            }
        };
        if let Some(wall) = contact.wall() {
            let wall = walls.get(wall);
            return Self {
                shape: wall.shape,
                offset: seen(wall.position, Vec3::ZERO),
                solid: wall.whole().solid,
                surface: wall.surface,
                placed: None,
            };
        }
        let rank = state.parts.rank(contact.other);
        let other = &placed[rank];
        let part = &state.pieces[rank].part;
        Self {
            shape: other.shape,
            solid: part.shape.solid(),
            offset: seen(state.poses[other.body as usize].position, other.arm),
            surface: part.surface,
            placed: Some(other),
        }
    }
}
