//! Which boxes are near enough to touch within the step.
//!
//! Each body has a *range*, a box larger than it by [`MARGIN`]: as long as what it may reach within a step stays inside, its
//! neighbours are those of the last step. A body that leaves its range gets another, and its neighbours are looked for again.

use slime_math::{Mat3, Vec3};

use crate::body::Surface;
use crate::bounds::{Bounds, Tree};
use crate::collide::Turned;
use crate::contact::{Contact, WALL};
use crate::state::State;
use crate::walls::Walls;

/// How far from each other, in metres, two still boxes are already looked at: their contact is then ready as they touch.
pub(crate) const REACH: f32 = 0.02;

/// How much larger than what a body may reach its range is, in metres. Larger, more boxes that do not touch are looked at; smaller,
/// neighbours are looked for more often.
const MARGIN: f64 = 0.05;

/// What the search uses, made again at each step.
#[derive(Debug, Default)]
pub(crate) struct Search {
    /// By rank, whether the body left its range.
    left: Vec<bool>,
    tree: Tree,
    found: Vec<(u32, u32)>,
    contacts: Vec<Contact>,
}

/// The most that a turn may bring any point of a body closer to something within a step, in metres.
pub(crate) fn turn_reach(angular: Vec3, half_size: Vec3, seconds: f32) -> f32 {
    // Half a turn or more brings a corner to the other side at the farthest.
    (angular.length() * seconds).min(2.0) * half_size.length()
}

impl Search {
    /// Brings the ranges and the contacts of `state` up to date, for a step among these walls.
    pub fn update(&mut self, state: &mut State, walls: &Walls, axes: &[Mat3]) {
        if state.walls != walls.hash() {
            // Every body looks for its neighbours again. What held it on a wall of the same rank stays its first guess: a wall added
            // elsewhere moves no pile.
            state.walls = walls.hash();
            state.ranges.fill(Bounds::EMPTY);
        }
        if !self.leave_ranges(state, axes) {
            return;
        }
        self.tree.build(state.ranges.iter().copied());
        self.found.clear();
        for (rank, range) in state.ranges.iter().enumerate() {
            if !self.left[rank] {
                continue;
            }
            let slot = state.slot_of[rank];
            self.tree.overlapping(range, |other| {
                let (other_slot, other_left) =
                    (state.slot_of[other as usize], self.left[other as usize]);
                // Two that both left theirs find each other twice.
                if other_slot != slot && (!other_left || slot < other_slot) {
                    self.found
                        .push((slot.min(other_slot), slot.max(other_slot)));
                }
            });
            walls
                .tree()
                .overlapping(range, |wall| self.found.push((slot, wall | WALL)));
        }
        // By their names, not in the order of the trees, which no copy holds.
        self.found.sort_unstable();
        self.merge(state);
    }

    /// Gives a new range to each body that may leave its own within the step, and says whether there is one.
    fn leave_ranges(&mut self, state: &mut State, axes: &[Mat3]) -> bool {
        let seconds = state.duration;
        let fall = state.pull.as_dvec3() * (0.5 * seconds * seconds);
        self.left.clear();
        for (rank, range) in state.ranges.iter_mut().enumerate() {
            let (velocity, matter) = (state.velocities[rank], state.matters[rank]);
            let turn = turn_reach(velocity.angular, matter.half_size, seconds as f32);
            let reached = Bounds::of_box(state.poses[rank].position, &axes[rank], matter.half_size)
                .swept(velocity.linear * seconds)
                .swept(fall)
                .grown(f64::from(REACH + turn));
            let leaves = !range.contains(&reached);
            if leaves {
                *range = reached.grown(MARGIN);
            }
            self.left.push(leaves);
        }
        self.left.contains(&true)
    }

    /// Makes the contacts those found, and those of the last step between two that stayed in their ranges.
    fn merge(&mut self, state: &mut State) {
        let stayed = |slot: u32| slot & WALL != 0 || !self.left[state.rank(slot)];
        self.contacts.clear();
        let mut found = self.found.iter().copied().peekable();
        for contact in &state.contacts {
            while let Some((body, other)) = found.next_if(|&pair| pair < contact.pair()) {
                self.contacts.push(Contact::new(body, other));
            }
            let again = found.next_if_eq(&contact.pair()).is_some();
            if again || (stayed(contact.body) && stayed(contact.other)) {
                self.contacts.push(*contact);
            }
        }
        self.contacts
            .extend(found.map(|(body, other)| Contact::new(body, other)));
        std::mem::swap(&mut self.contacts, &mut state.contacts);
    }
}

/// The other side of a contact, as the body's own sees it.
pub(crate) struct Other {
    pub shape: Turned,
    /// From the centre of the body to that of the other.
    pub offset: Vec3,
    pub surface: Surface,
    /// The other's rank, or nothing for a wall.
    pub rank: Option<usize>,
}

impl Other {
    /// What `contact` is with, for the body of this rank.
    pub fn of(contact: &Contact, rank: usize, state: &State, walls: &Walls, axes: &[Mat3]) -> Self {
        let here = state.poses[rank].position;
        if let Some(wall) = contact.wall() {
            let wall = walls.get(wall);
            return Self {
                shape: Turned {
                    axes: wall.axes,
                    half_size: wall.half_size,
                },
                offset: (wall.position - here).as_vec3(),
                surface: wall.surface,
                rank: None,
            };
        }
        let other = state.rank(contact.other);
        Self {
            shape: Turned {
                axes: axes[other],
                half_size: state.matters[other].half_size,
            },
            offset: (state.poses[other].position - here).as_vec3(),
            surface: state.matters[other].surface,
            rank: Some(other),
        }
    }
}
