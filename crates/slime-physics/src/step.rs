//! One step of a world.

use slime_math::{DQuat, DVec3, Mat3, Quat, Quaternion, Real, Vec3, Vector3};

use crate::body::{bounded_position, bounded_spin, bounded_velocity, on_grid};
use crate::collide::{Manifold, Point, Turned, boxes};
use crate::colours::{Colours, NO_CONTACT};
use crate::contact::{Contact, Touch};
use crate::near::{Other, REACH, Search, turn_reach};
use crate::solve::{
    Batch, Meeting, Moving, Prepared, SUB_STEPS, Side, Softness, bounce, pair, vectors,
};
use crate::state::{Matter, Pose, State};
use crate::walls::Walls;

/// How far, in metres, a point where two boxes touch may be from where they touched at the last step and be the same one.
const SAME_POINT: f32 = 0.02;

/// In how many parts a body makes its turn of a step, at least and at most, and between the two how far its axis wanders in each, in
/// radians.
const TURN_PARTS: std::ops::RangeInclusive<f64> = 2.0..=32.0;
const TURN_PART: f64 = 0.5;

/// What a step works out and no other reads: kept only so that its memory is.
#[derive(Debug, Default)]
pub(crate) struct Scratch {
    search: Search,
    /// By rank, the axes of the bodies as the step begins, and the inverse of their inertia along the world's.
    axes: Vec<Mat3>,
    inverse_inertias: Vec<Mat3>,
    met: Vec<Met>,
    /// The contacts of `met`: the rank there, that of the body and that of the other.
    touching: Vec<(u32, u32, Option<u32>)>,
    colours: Colours,
    batches: Vec<Batch>,
    moving: Moving,
    /// By rank, whether something touches the body or is about to.
    met_something: Vec<bool>,
}

/// A contact whose boxes touch or are about to.
#[derive(Debug)]
struct Met {
    /// Its rank among the state's.
    contact: u32,
    /// From the body to the other.
    normal: Vec3,
    /// Where they touch, and the push that begins each point.
    points: [Option<(Point, f32)>; 4],
    /// From the centre of the body to that of the other.
    offset: Vec3,
    friction: f32,
    restitution: f32,
}

impl Scratch {
    /// Runs one step of `state` among these walls. What it does depends on these two alone.
    pub fn step(&mut self, state: &mut State, walls: &Walls) {
        self.axes.clear();
        self.axes.extend(
            state
                .poses
                .iter()
                .map(|pose| Mat3::from_quat(pose.rotation)),
        );
        self.search.update(state, walls, &self.axes);
        self.meet(state, walls);
        self.solve(state);
        self.move_bodies(state);
    }

    /// Finds where the boxes near each other touch.
    fn meet(&mut self, state: &mut State, walls: &Walls) {
        self.met.clear();
        self.touching.clear();
        self.met_something.clear();
        self.met_something.resize(state.poses.len(), false);
        let mut contacts = std::mem::take(&mut state.contacts);
        for (rank, contact) in contacts.iter_mut().enumerate() {
            let body = state.rank(contact.body);
            let other = Other::of(contact, body, state, walls, &self.axes);
            let first = Turned {
                axes: self.axes[body],
                half_size: state.matters[body].half_size,
            };
            let reach = reach(state, body, &other);
            let before = contact
                .touches
                .map(|touch| touch.touched.then(|| first.axes * touch.at));
            let manifold = boxes(&first, &other.shape, other.offset, reach, &before);
            if manifold.points().is_empty() {
                // What pressed them is over.
                *contact = Contact::new(contact.body, contact.other);
                continue;
            }
            self.met_something[body] = true;
            if let Some(other) = other.rank {
                self.met_something[other] = true;
            }
            self.touching.push((
                self.met.len() as u32,
                body as u32,
                other.rank.map(|rank| rank as u32),
            ));
            let (one, two) = (state.matters[body].surface, other.surface);
            self.met.push(Met {
                contact: rank as u32,
                normal: manifold.normal,
                points: again(contact, &manifold, &first.axes),
                offset: other.offset,
                friction: (one.friction * two.friction).sqrt(),
                restitution: if one.restitution > two.restitution {
                    one.restitution
                } else {
                    two.restitution
                },
            });
        }
        state.contacts = contacts;
    }

    /// Works out the speeds that the contacts leave to the bodies, and how far they move meanwhile.
    fn solve(&mut self, state: &mut State) {
        let bodies = state.poses.len();
        let seconds = state.duration as f32 / SUB_STEPS as f32;
        self.colours.group(&self.touching, bodies);
        self.inverse_inertias.clear();
        self.inverse_inertias.extend(
            self.axes
                .iter()
                .zip(&state.matters)
                .map(|(axes, matter)| matter.inverse_inertia(axes)),
        );
        self.moving.speeds.clear();
        self.moving.speeds.extend(
            state
                .velocities
                .iter()
                .map(|velocity| pair(velocity.linear.as_vec3(), velocity.angular)),
        );
        self.moving.speeds.push(pair(Vec3::ZERO, Vec3::ZERO));
        self.moving.ways.clear();
        self.moving
            .ways
            .resize(bodies + 1, pair(Vec3::ZERO, Vec3::ZERO));
        self.prepare(state);

        let softness = Softness::new(seconds);
        for _ in 0..SUB_STEPS {
            self.pull(state.pull * seconds);
            for batch in &self.batches {
                batch.repeat(&mut self.moving.speeds);
            }
            for batch in &mut self.batches {
                batch.press(&mut self.moving, softness, seconds);
            }
            for (way, speed) in self.moving.ways.iter_mut().zip(&self.moving.speeds) {
                for (way, speed) in way.iter_mut().zip(speed) {
                    *way = speed.mul_add(seconds, *way);
                }
            }
            bounce(&mut self.batches, &mut self.moving.speeds);
        }
        self.keep(state);
    }

    /// Fills the batches with what the contacts are as the step begins.
    fn prepare(&mut self, state: &State) {
        let walls = state.poses.len() as u32;
        self.batches.clear();
        for (rank, group) in self.colours.groups.iter().enumerate() {
            let on_walls = rank >= self.colours.between_bodies;
            let mut batch = Batch::new(walls);
            for (lane, &met) in group.iter().enumerate() {
                if met == NO_CONTACT {
                    continue;
                }
                let (_, body, other) = self.touching[met as usize];
                let met = &self.met[met as usize];
                let contact = &state.contacts[met.contact as usize];
                let side = |rank: u32| {
                    let (linear, angular) = vectors(&self.moving.speeds[rank as usize]);
                    Side {
                        rank,
                        inverse_mass: state.matters[rank as usize].inverse_mass,
                        inverse_inertia: self.inverse_inertias[rank as usize],
                        linear,
                        angular,
                    }
                };
                let wall = Side {
                    rank: walls,
                    inverse_mass: 0.0,
                    inverse_inertia: Mat3::ZERO,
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
                        sides: [side(body), other.map_or(wall, side)],
                        offset: met.offset,
                        normal: met.normal,
                        points,
                        friction: met.friction,
                        restitution: met.restitution,
                        // Two bodies are pulled alike.
                        closing: if on_walls {
                            state.pull.dot(met.normal)
                        } else {
                            0.0
                        },
                        hold: contact.hold,
                        usual: contact.usual,
                    },
                );
            }
            self.batches.push(batch);
        }
    }

    /// Adds this to the speed of each body that meets something.
    fn pull(&mut self, speed: Vec3) {
        for (pair, met) in self.moving.speeds.iter_mut().zip(&self.met_something) {
            if *met {
                pair[0] += speed.x;
                pair[1] += speed.y;
                pair[2] += speed.z;
            }
        }
    }

    /// Writes in the contacts what held them.
    fn keep(&self, state: &mut State) {
        for (group, batch) in self.colours.groups.iter().zip(&self.batches) {
            for (lane, &met) in group.iter().enumerate() {
                if met == NO_CONTACT {
                    continue;
                }
                let met = &self.met[met as usize];
                let contact = &mut state.contacts[met.contact as usize];
                let to_body =
                    self.axes[state.slots[contact.body as usize].rank as usize].transpose();
                let kept = batch.kept(lane);
                contact.touches = [0, 1, 2, 3].map(|rank| {
                    met.points[rank].map_or(Touch::default(), |(point, _)| Touch {
                        at: to_body * point.at,
                        push: kept.pushes[rank],
                        touched: true,
                    })
                });
                contact.hold = kept.hold;
                contact.usual = contact.usual.after(kept.hold);
            }
        }
    }

    /// Moves the bodies: those that met something by what the contacts left them, the others along their parabola.
    fn move_bodies(&self, state: &mut State) {
        let seconds = state.duration;
        let pull = state.pull.as_dvec3();
        for (rank, pose) in state.poses.iter_mut().enumerate() {
            let (velocity, matter) = (&mut state.velocities[rank], &state.matters[rank]);
            let way = if self.met_something[rank] {
                let (mut way, mut turn) = vectors(&self.moving.ways[rank]);
                let (mut linear, mut angular) = vectors(&self.moving.speeds[rank]);
                if ![way, turn, linear, angular]
                    .iter()
                    .all(|part| part.is_finite())
                {
                    // A tonne thrown at 100 km/s on a speck: the pushes are past what an `f32` holds. The body stops where it is.
                    (way, turn, linear, angular) = Default::default();
                }
                velocity.linear = linear.as_dvec3();
                let before = pose.rotation;
                pose.rotation = turned(before, turn);
                velocity.angular = spin_held(before, pose.rotation, angular, matter, seconds);
                way.as_dvec3()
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
    }
}

/// How far apart two boxes may be and still touch within the step.
fn reach(state: &State, body: usize, other: &Other) -> f32 {
    let seconds = state.duration as f32;
    let turn = |rank: usize| {
        turn_reach(
            state.velocities[rank].angular,
            state.matters[rank].half_size,
            seconds,
        )
    };
    let velocity = state.velocities[body].linear;
    let (closing, turns) = match other.rank {
        Some(rank) => (
            velocity - state.velocities[rank].linear,
            turn(body) + turn(rank),
        ),
        None => (velocity, turn(body)),
    };
    let fall = state.pull.length() * seconds * seconds;
    REACH + closing.as_vec3().length() * seconds + fall + turns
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
        // The two axes other than the middle one.
        let (one, other, middle) = if (x - y) * (y - z) >= 0.0 {
            (DVec3::X, DVec3::Z, y)
        } else if (y - x) * (x - z) >= 0.0 {
            (DVec3::Y, DVec3::Z, x)
        } else {
            (DVec3::X, DVec3::Y, z)
        };
        let rate = |axis: DVec3| 1.0 / inertia.dot(axis) - 1.0 / middle;
        let (rate_one, rate_other) = (rate(one), rate(other));
        // How fast the axis leaves the middle one. It follows from the momentum, which stays: with a count of parts that changed from step to
        // step, the energy would drift.
        let wandering = momentum.length() * (rate_one * rate_other).abs().sqrt();
        let parts = (wandering * seconds / TURN_PART)
            .ceil()
            .clamp(*TURN_PARTS.start(), *TURN_PARTS.end());
        let part = seconds / parts;
        let mut own = DQuat::IDENTITY;
        for _ in 0..parts as usize {
            for (axis, by) in [
                (one, 0.5 * part * rate_one),
                (other, part * rate_other),
                (one, 0.5 * part * rate_one),
            ] {
                let along = (own.inverse() * momentum).dot(axis);
                own = own * DQuat::from_scaled_axis(axis * (along * by));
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
