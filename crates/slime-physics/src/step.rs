//! One step of a world.
//!
//! Each part of it is cut in blocks, which the threads take as they are free. The blocks' size never follows the count of threads, a block writes
//! what no other of its time reads or writes, and what several found is put together in the blocks' order: the result is that
//! of one thread, to the last bit.

use std::ops::Range;
use std::sync::Mutex;

use slime_math::{DQuat, DVec3, Mat3, Quat, Quaternion, Real, Vec3, Vector3};
use slime_tasks::{Priority, Team};

use crate::body::{Surface, bounded_position, bounded_spin, bounded_velocity, on_grid};
use crate::collide::{Manifold, Point, Turned, boxes};
use crate::colours::{Colours, NO_CONTACT};
use crate::contact::{Contact, Kind, Link, Touch};
use crate::near::{Other, REACH, Search, turn_reach};
use crate::round::round;
use crate::solve::{
    BOUNCE_PASSES, Batch, Meeting, Moved, Moving, Pair, Prepared, SUB_STEPS, Side, Softness,
};
use crate::state::{Matter, Pose, State, Velocity};
use crate::walls::Walls;
use crate::wide::LANES;

/// How far, in metres, a point where two boxes touch may be from where they touched at the last step and be the same one.
const SAME_POINT: f32 = 0.02;

/// In how many parts a body makes its turn of a step, at most, and how far its axis wanders in each, in radians. One that wanders less than
/// `TURN_WHOLE` makes it at once; the others, in two parts at least.
const TURN_PARTS: f64 = 32.0;
const TURN_PART: f64 = 0.5;
const TURN_WHOLE: f64 = 0.05;

/// How many bodies, and how many contacts, a thread takes at once: some microseconds of work. They never follow the count of threads.
pub(crate) const BODIES: usize = 64;
const CONTACTS: usize = 32;

/// How many bodies are worth one more thread: with fewer, the threads would wait for each other longer than they work.
const BODIES_A_THREAD: usize = 64;

/// On how many threads a step of so many bodies runs, `most` at most.
fn threads_for(bodies: usize, most: usize) -> usize {
    bodies.div_ceil(BODIES_A_THREAD).min(most).max(1)
}

/// What a step works out and no other reads: kept only so that its memory is.
#[derive(Debug, Default)]
pub(crate) struct Scratch {
    search: Search,
    /// By rank, the axes of the bodies as the step begins, and the inverse of their inertia along the world's.
    axes: Vec<Mat3>,
    inverse_inertias: Vec<Mat3>,
    /// By contact of the state's, what is there if its shapes touch or are about to.
    met: Vec<Option<Met>>,
    /// The contacts that are there: the rank of each in `met`.
    touching: Vec<u32>,
    /// By block of the state's contacts, how many of those before it are there.
    touching_before: Vec<usize>,
    /// What each is between.
    links: Vec<Link>,
    colours: Colours,
    batches: Vec<Batch>,
    moving: Moving,
    /// By rank, whether something touches the body or is about to.
    met_something: Vec<bool>,
}

/// A contact whose shapes touch or are about to.
#[derive(Clone, Debug)]
struct Met {
    /// From the body to the other.
    normal: Vec3,
    /// Where they touch, and the push that begins each point.
    points: [Option<(Point, f32)>; 4],
    /// From the centre of the body to that of the other, as they touch.
    offset: Vec3,
    kind: Kind,
    /// Of the two surfaces together.
    surface: Surface,
    /// The radius of what rolls, the smaller of two, 0 for boxes.
    radius: f32,
}

/// What the threads do at once in the sub-steps, one stage after the other. Each is cut in blocks that share no body.
#[derive(Clone, Debug)]
enum Stage {
    /// Moves the bodies by their speeds, or pulls them, or both in that order.
    Bodies { moves: bool, pulls: bool },
    /// Goes through these blocks of [`Colours`].
    Contacts(Work, Range<usize>),
}

/// What is done with a batch.
#[derive(Clone, Copy, Debug)]
enum Work {
    Repeat,
    Press,
    Bounce,
    EndBounce,
}

impl Scratch {
    /// Moves the bodies of `state` by one step, on so many threads at most.
    pub fn step(&mut self, state: &mut State, walls: &Walls, threads: usize) {
        let threads = threads_for(state.poses.len(), threads);
        slime_tasks::team(Priority::Frame, threads, |team| {
            self.begin(team, state);
            self.search.update(team, state, walls, &self.axes);
            self.meet(team, state, walls);
            self.prepare(team, state);
            self.solve(team, state);
            self.keep(team, state);
            self.move_bodies(team, state);
        });
    }

    /// Works out what a step reads of each body.
    fn begin(&mut self, team: &Team, state: &State) {
        let count = state.poses.len();
        self.axes.resize(count, Mat3::IDENTITY);
        self.inverse_inertias.resize(count, Mat3::IDENTITY);
        self.moving.speeds.resize_with(count + 1, Pair::default);
        self.moving.ways.resize_with(count + 1, Pair::default);
        // The walls' own, which nothing writes afterwards.
        self.moving.speeds[count] = Pair::default();
        self.moving.ways[count] = Pair::default();
        let axes = self.axes.chunks_mut(BODIES);
        let inertias = self.inverse_inertias.chunks_mut(BODIES);
        let speeds = self.moving.speeds[..count].chunks_mut(BODIES);
        let ways = self.moving.ways[..count].chunks_mut(BODIES);
        let blocks = axes.zip(inertias).zip(speeds.zip(ways)).enumerate();
        team.map(blocks, |(block, ((axes, inertias), (speeds, ways)))| {
            for (place, rank) in (block * BODIES..).take(axes.len()).enumerate() {
                let velocity = &state.velocities[rank];
                axes[place] = Mat3::from_quat(state.poses[rank].rotation);
                inertias[place] = state.matters[rank].inverse_inertia(&axes[place]);
                speeds[place] = Pair::new(velocity.linear.as_vec3(), velocity.angular);
                ways[place] = Pair::default();
            }
        });
    }

    /// Finds where the shapes near each other touch.
    fn meet(&mut self, team: &Team, state: &mut State, walls: &Walls) {
        let mut contacts = std::mem::take(&mut state.contacts);
        self.met.resize(contacts.len(), None);
        let blocks = contacts
            .chunks_mut(CONTACTS)
            .zip(self.met.chunks_mut(CONTACTS));
        let (state_now, axes) = (&*state, &self.axes);
        let links = team.map(blocks, |(contacts, met)| {
            let mut links = Vec::with_capacity(contacts.len());
            for (rank, (contact, met)) in contacts.iter_mut().zip(met).enumerate() {
                let body = state_now.rank(contact.body);
                let other = Other::of(contact, body, state_now, walls, axes);
                *met = Met::of(contact, body, &other, state_now, axes);
                if let Some(met) = met {
                    let link = Link {
                        body: body as u32,
                        other: other.rank.map(|rank| rank as u32),
                        kind: met.kind,
                    };
                    links.push((rank as u32, link));
                } else {
                    // What pressed them is over.
                    *contact = Contact::new(contact.body, contact.other);
                }
            }
            links
        });
        state.contacts = contacts;

        self.touching.clear();
        self.touching_before.clear();
        self.links.clear();
        self.met_something.clear();
        self.met_something.resize(state.poses.len(), false);
        for (block, links) in links.into_iter().enumerate() {
            self.touching_before.push(self.touching.len());
            for (rank, link) in links {
                self.touching.push((block * CONTACTS) as u32 + rank);
                self.links.push(link);
                self.met_something[link.body as usize] = true;
                if let Some(other) = link.other {
                    self.met_something[other as usize] = true;
                }
            }
        }
        self.colours.group(&self.links, state.poses.len());
    }

    /// Fills the batches with what the contacts are as the step begins.
    fn prepare(&mut self, team: &Team, state: &State) {
        let walls = state.poses.len() as u32;
        self.batches
            .resize_with(self.colours.groups.len(), Batch::default);
        let on_walls = self.colours.between_bodies;
        let blocks = blocks(&mut self.batches, &self.colours.blocks);
        let groups = self.colours.blocks.iter().zip(blocks);
        let (touching, links, met) = (&self.touching, &self.links, &self.met);
        let (speeds, inverse_inertias) = (&self.moving.speeds, &self.inverse_inertias);
        let side = |rank: u32| {
            let (linear, angular) = speeds[rank as usize].vectors();
            Side {
                rank,
                inverse_mass: state.matters[rank as usize].inverse_mass,
                inverse_inertia: inverse_inertias[rank as usize],
                turns_most: state.matters[rank as usize].turns_most(),
                linear,
                angular,
            }
        };
        team.map(groups, |(ranks, batches)| {
            for (rank, batch) in ranks.clone().zip(batches) {
                *batch = Batch::new(walls, self.colours.kinds[rank]);
                for (lane, &place) in self.colours.groups[rank].iter().enumerate() {
                    if place == NO_CONTACT {
                        continue;
                    }
                    let contact = touching[place as usize] as usize;
                    let Link { body, other, .. } = links[place as usize];
                    let met = met[contact].as_ref().expect("a contact that is there");
                    let wall = || Side {
                        rank: walls,
                        inverse_mass: 0.0,
                        inverse_inertia: Mat3::ZERO,
                        turns_most: 0.0,
                        linear: Vec3::ZERO,
                        angular: Vec3::ZERO,
                    };
                    let points = met.points.map(|point| {
                        point.map(|(point, push)| Meeting {
                            arms: [point.at, point.at - met.offset],
                            gap: point.gap,
                            push,
                        })
                    });
                    batch.set(
                        lane,
                        &Prepared {
                            sides: [side(body), other.map_or_else(wall, side)],
                            offset: met.offset,
                            normal: met.normal,
                            points,
                            friction: met.surface.friction,
                            restitution: met.surface.restitution,
                            rolling: met.surface.rolling * met.radius,
                            // Two bodies are pulled alike.
                            closing: if rank >= on_walls {
                                state.pull.dot(met.normal)
                            } else {
                                0.0
                            },
                            hold: state.contacts[contact].hold,
                            usual: state.contacts[contact].usual,
                            held: state.contacts[contact].rolling,
                        },
                    );
                }
            }
        });
    }

    /// Works out the speeds that the contacts leave to the bodies, and how far they move meanwhile.
    fn solve(&mut self, team: &Team, state: &State) {
        if self.batches.is_empty() {
            return;
        }
        let seconds = state.duration as f32 / SUB_STEPS as f32;
        let (pull, softness) = (state.pull * seconds, Softness::new(seconds));
        let stages = self.stages();
        let bodies = state.poses.len();
        let counts: Vec<usize> = stages
            .iter()
            .map(|stage| match stage {
                Stage::Bodies { .. } => bodies.div_ceil(BODIES),
                Stage::Contacts(_, blocks) => blocks.len(),
            })
            .collect();
        // One thread at a time has a block: none waits for these locks.
        let blocks: Vec<_> = blocks(&mut self.batches, &self.colours.blocks)
            .into_iter()
            .map(Mutex::new)
            .collect();
        let (moving, met_something) = (&self.moving, &self.met_something);
        team.rounds(&counts, |stage, block| match &stages[stage] {
            &Stage::Bodies { moves, pulls } => {
                for rank in (block * BODIES..bodies).take(BODIES) {
                    if met_something[rank] {
                        moving.advance(rank, moves.then_some(seconds), pulls.then_some(pull));
                    }
                }
            }
            Stage::Contacts(work, range) => {
                let mut batches = blocks[range.start + block]
                    .lock()
                    .expect("no thread panicked with it");
                for batch in batches.iter_mut() {
                    match work {
                        Work::Repeat => batch.repeat(&moving.speeds),
                        Work::Press => batch.press(moving, softness, seconds),
                        Work::Bounce if batch.bounces => batch.bounce(&moving.speeds),
                        Work::EndBounce if batch.bounces => batch.end_bounce(),
                        Work::Bounce | Work::EndBounce => {}
                    }
                }
            }
        });
    }

    /// All that the sub-steps do, in order.
    fn stages(&self) -> Vec<Stage> {
        let bounces = self.batches.iter().any(|batch| batch.bounces);
        let rounds = &self.colours.rounds;
        let mut stages = vec![Stage::Bodies {
            moves: false,
            pulls: true,
        }];
        let all = |stages: &mut Vec<Stage>, work: Work| {
            stages.extend(
                rounds
                    .iter()
                    .map(|round| Stage::Contacts(work, round.clone())),
            );
        };
        for sub_step in 1..=SUB_STEPS {
            all(&mut stages, Work::Repeat);
            all(&mut stages, Work::Press);
            // The pull of the next sub-step, at once if nothing comes between.
            let pulls = sub_step < SUB_STEPS;
            stages.push(Stage::Bodies {
                moves: true,
                pulls: pulls && !bounces,
            });
            if bounces {
                for _ in 0..BOUNCE_PASSES {
                    all(&mut stages, Work::Bounce);
                }
                stages.push(Stage::Contacts(
                    Work::EndBounce,
                    0..self.colours.blocks.len(),
                ));
                if pulls {
                    stages.push(Stage::Bodies {
                        moves: false,
                        pulls,
                    });
                }
            }
        }
        stages
    }

    /// Writes in the contacts what held them.
    fn keep(&self, team: &Team, state: &mut State) {
        let blocks = state
            .contacts
            .chunks_mut(CONTACTS)
            .zip(self.met.chunks(CONTACTS))
            .zip(&self.touching_before);
        let slots = &state.slots;
        team.map(blocks, |((contacts, met), &before)| {
            let there = contacts.iter_mut().zip(met);
            let there = there.filter_map(|(contact, met)| Some((contact, met.as_ref()?)));
            for ((contact, met), &place) in there.zip(&self.colours.places[before..]) {
                let place = place as usize;
                let kept = self.batches[place / LANES].kept(place % LANES);
                let to_body = self.axes[slots[contact.body as usize].rank as usize].transpose();
                contact.touches = [0, 1, 2, 3].map(|rank| {
                    met.points[rank].map_or(Touch::default(), |(point, _)| Touch {
                        at: to_body * point.at,
                        push: kept.pushes[rank],
                        touched: true,
                    })
                });
                contact.rolling = kept.rolling;
                contact.hold = kept.hold;
                contact.usual = contact.usual.after(kept.hold);
            }
        });
    }

    /// Moves the bodies: those that met something by what the contacts left them, the others along their parabola.
    fn move_bodies(&self, team: &Team, state: &mut State) {
        let (seconds, pull) = (state.duration, state.pull.as_dvec3());
        let matters = &state.matters;
        let blocks = state
            .poses
            .chunks_mut(BODIES)
            .zip(state.velocities.chunks_mut(BODIES))
            .enumerate();
        team.map(blocks, |(block, (poses, velocities))| {
            let bodies = poses.iter_mut().zip(velocities);
            for (rank, (pose, velocity)) in (block * BODIES..).zip(bodies) {
                let held = self.met_something[rank].then(|| self.moving.of(rank));
                move_body(pose, velocity, &matters[rank], held, pull, seconds);
            }
        });
    }
}

/// Cuts the batches in these blocks, which hold them all, in order.
fn blocks<'a>(mut batches: &'a mut [Batch], blocks: &[Range<usize>]) -> Vec<&'a mut [Batch]> {
    let cut = blocks.iter().map(|block| {
        batches
            .split_off_mut(..block.len())
            .expect("as many batches as the blocks hold")
    });
    cut.collect()
}

/// Moves a body by one step: by what the contacts left it, its speeds and its way, if it met something; along its parabola otherwise.
fn move_body(
    pose: &mut Pose,
    velocity: &mut Velocity,
    matter: &Matter,
    held: Option<Moved>,
    pull: DVec3,
    seconds: f64,
) {
    let way = if let Some(mut held) = held {
        if !held.is_finite() {
            // A tonne thrown at 100 km/s on a speck: the pushes are past what an `f32` holds. The body stops where it is.
            held = Moved::default();
        }
        velocity.linear = held.linear.as_dvec3();
        let before = pose.rotation;
        pose.rotation = turned(before, held.turn);
        velocity.angular = spin_held(before, pose.rotation, held.angular, matter, seconds);
        held.way.as_dvec3()
    } else {
        let way = velocity.linear * seconds + pull * (0.5 * seconds * seconds);
        velocity.linear += pull * seconds;
        spin_freely(pose, &mut velocity.angular, matter, seconds);
        way
    };
    // What the grid leaves of the way is kept for the next: a slow body goes as far as its speed says, however short the steps.
    let way = way + pose.rest.as_dvec3();
    let whole = on_grid(way);
    pose.rest = (way - whole).as_vec3();
    pose.position = bounded_position(pose.position + whole);
    velocity.linear = bounded_velocity(velocity.linear);
    velocity.angular = bounded_spin(velocity.angular);
}

impl Met {
    /// Where the shapes of this contact touch or are about to, if they are.
    fn of(
        contact: &Contact,
        body: usize,
        other: &Other,
        state: &State,
        axes: &[Mat3],
    ) -> Option<Self> {
        let first = Turned::new(&state.matters[body].shape, axes[body]);
        let second = &other.shape;
        let kind = Kind::of(&first, second);
        let reach = reach(state, body, other);
        let (normal, offset, points) = if kind == Kind::Flat {
            let before = contact
                .touches
                .map(|touch| touch.touched.then(|| first.axes * touch.at));
            let manifold = boxes(&first, second, other.offset, reach, &before);
            if manifold.points().is_empty() {
                return None;
            }
            let points = again(contact, &manifold, &first.axes);
            (manifold.normal, other.offset, points)
        } else {
            let way = -(closing(state, body, other) * state.duration).as_vec3();
            let round = round(&first, second, other.offset, way, reach)?;
            let mut points = [None; 4];
            for (rank, point) in round.points.into_iter().enumerate() {
                points[rank] = point.map(|point| (point, contact.touches[rank].push));
            }
            (round.normal, round.offset, points)
        };
        let radius = if first.radius == 0.0 || (0.0 < second.radius && second.radius < first.radius)
        {
            second.radius
        } else {
            first.radius
        };
        Some(Self {
            normal,
            points,
            offset,
            kind,
            surface: state.matters[body].surface.meet(&other.surface),
            radius,
        })
    }
}

/// How fast a body comes to the other of its contacts.
fn closing(state: &State, body: usize, other: &Other) -> DVec3 {
    let velocity = state.velocities[body].linear;
    match other.rank {
        Some(rank) => velocity - state.velocities[rank].linear,
        None => velocity,
    }
}

/// How far apart two shapes may be and still touch within the step.
fn reach(state: &State, body: usize, other: &Other) -> f32 {
    let seconds = state.duration as f32;
    let turn = |rank: usize| {
        turn_reach(
            state.velocities[rank].angular,
            &state.matters[rank].shape,
            seconds,
        )
    };
    let turns = turn(body) + other.rank.map_or(0.0, turn);
    let fall = state.pull.length() * seconds * seconds;
    REACH + closing(state, body, other).as_vec3().length() * seconds + fall + turns
}

/// The points of `manifold`, each with the push that it begins with: that of the nearest point of the last step, given once.
///
/// Each also takes the place of the one that it was. The points are pushed one after the other, and a pile shakes when their order
/// changes from one step to the next.
fn again(contact: &Contact, manifold: &Manifold, axes: &Mat3) -> [Option<(Point, f32)>; 4] {
    let mut points = [None; 4];
    let mut others = [None; 4];
    let to_body = axes.transpose();
    for (other, point) in others.iter_mut().zip(manifold.points()) {
        let at = to_body * point.at;
        let mut nearest = SAME_POINT * SAME_POINT;
        let mut found = None;
        for (rank, touch) in contact.touches.iter().enumerate() {
            let distance = touch.at.distance_squared(at);
            if touch.touched && points[rank].is_none() && distance < nearest {
                nearest = distance;
                found = Some(rank);
            }
        }
        match found {
            Some(rank) => points[rank] = Some((*point, contact.touches[rank].push)),
            None => *other = Some((*point, 0.0)),
        }
    }
    let mut free = points.iter_mut().filter(|point| point.is_none());
    for other in others.into_iter().flatten() {
        // There are four places for four points at most.
        if let Some(free) = free.next() {
            *free = Some(other);
        }
    }
    points
}

/// `rotation`, then the turn around a vector by its length.
fn turned<T: Real>(rotation: Quaternion<T>, turn: Vector3<T>) -> Quaternion<T> {
    (Quaternion::from_scaled_axis(turn) * rotation).normalize()
}

/// How a body that no torque turns goes on turning, by itself.
struct Turning {
    /// The turn, along the body's own axes, that is not around its angular momentum.
    own: DQuat,
    /// Its angular momentum along its axes, as the time begins.
    momentum: DVec3,
    /// How hard it is to turn around its middle axis.
    middle: f64,
    inertia: DVec3,
}

impl Turning {
    /// For a body that spins so, along its own axes, during `seconds`.
    ///
    /// The energy is parted in three, whose motions are each known exactly: a turn around the angular momentum, as if the body were as hard to
    /// turn around every axis as around its middle one, and one around each of the two others for what these differ by. They are made one
    /// after the other, the first of the last two in two halves (Dullweber, Leimkuhler and McLachlan, "Symplectic splitting methods for
    /// rigid body molecular dynamics", 1997). The momentum is kept, and the energy does not run away, up to some 30 radians
    /// a step. A turn made with one
    /// spin for the whole step, and the spin worked out again from the momentum, throws a long beam away: its thin axis is hundreds of times
    /// easier to turn around, and multiplies the least error.
    fn new(matter: &Matter, spin: DVec3, seconds: f64) -> Self {
        let inertia = matter.inertia.as_dvec3();
        let momentum = spin * inertia;
        let [x, y, z] = inertia.to_array();
        // The two axes other than the middle one, each with the turn around it.
        type Around = fn(f64) -> DQuat;
        let along_x: (DVec3, Around) = (DVec3::X, DQuat::from_rotation_x);
        let along_y: (DVec3, Around) = (DVec3::Y, DQuat::from_rotation_y);
        let along_z: (DVec3, Around) = (DVec3::Z, DQuat::from_rotation_z);
        let (one, other, middle) = if (x - y) * (y - z) >= 0.0 {
            (along_x, along_z, y)
        } else if (y - x) * (x - z) >= 0.0 {
            (along_y, along_z, x)
        } else {
            (along_x, along_y, z)
        };
        let rate = |axis: DVec3| 1.0 / inertia.dot(axis) - 1.0 / middle;
        let (rate_one, rate_other) = (rate(one.0), rate(other.0));
        // How fast the axis leaves the middle one. It follows from the momentum, which stays: with a count of parts that changed from step to
        // step, the energy would drift.
        let wandering = momentum.length() * (rate_one * rate_other).abs().sqrt();
        let wandering = wandering * seconds;
        let parts = if wandering <= TURN_WHOLE {
            1.0
        } else {
            (wandering / TURN_PART).ceil().clamp(2.0, TURN_PARTS)
        };
        let part = seconds / parts;
        let mut own = DQuat::IDENTITY;
        for _ in 0..parts as usize {
            for ((axis, around), by) in [
                (one, 0.5 * part * rate_one),
                (other, part * rate_other),
                (one, 0.5 * part * rate_one),
            ] {
                let along = (own.inverse() * momentum).dot(axis);
                own = own * around(along * by);
            }
        }
        Self {
            own: own.normalize(),
            momentum,
            middle,
            inertia,
        }
    }

    /// The spin that it ends with, along its own axes.
    fn spin(&self) -> DVec3 {
        self.own.inverse() * self.momentum / self.inertia
    }
}

/// Turns a body that nothing touches: its angular momentum stays, and the axis of what is not a cube wanders around it. In `f64`: the
/// roundings of an `f32` go one way, and would take a thousandth of the momentum in a minute.
fn spin_freely(pose: &mut Pose, angular: &mut Vec3, matter: &Matter, seconds: f64) {
    if *angular == Vec3::ZERO {
        return;
    }
    let (rotation, spin) = (pose.rotation.as_dquat().normalize(), angular.as_dvec3());
    if matter.turns_alike() {
        pose.rotation = turned(rotation, spin * seconds).as_quat();
        return;
    }
    let turning = Turning::new(matter, rotation.inverse() * spin, seconds);
    let around = rotation * turning.momentum * (seconds / turning.middle);
    let rotation = (turned(rotation, around) * turning.own).normalize();
    pose.rotation = rotation.as_quat();
    *angular = (rotation * turning.spin()).as_vec3();
}

/// The spin of a body that something touches, once it turned from `before` to `after` spinning so: along its own axes, it changes as if
/// it were alone, which keeps its energy and how much angular momentum it has. What touches it already turned it otherwise, in the sub-steps.
fn spin_held(before: Quat, after: Quat, angular: Vec3, matter: &Matter, seconds: f64) -> Vec3 {
    if angular == Vec3::ZERO || matter.turns_alike() {
        return angular;
    }
    let spin = before.as_dquat().inverse() * angular.as_dvec3();
    (after.as_dquat() * Turning::new(matter, spin, seconds).spin()).as_vec3()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_world_takes_every_thread_and_a_small_one_the_callers_alone() {
        let threads = |bodies| threads_for(bodies, 8);
        assert_eq!([0, 1, 64, 65, 2_000].map(threads), [1, 1, 1, 2, 8]);
        assert_eq!(threads_for(2_000, 0), 1);
    }
}
