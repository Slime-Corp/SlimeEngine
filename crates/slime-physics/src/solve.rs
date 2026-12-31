//! What contacts do to the speeds of bodies.
//!
//! By sequential impulses: a pass over the contacts gives each the push that it lacks, one after the other, and the pushes are kept from one
//! pass to the next, and from one step to the next (Erin Catto, "Iterative Dynamics with Temporal Coherence", 2005). A step is cut in
//! small sub-steps of a single pass, which holds better than as many passes over the whole step (Macklin and others, "Small Steps in
//! Physics Simulation", 2019). In each sub-step:
//!
//! 1. the pull, and the pushes of the last sub-step again;
//! 2. [`Batch::press`]: at each point, what is missing for its gap not to close by more than it has;
//! 3. the bodies move;
//! 4. [`Batch::bounce`]: what was struck fast is sent back.
//!
//! Where two boxes overlap, the contact is a damped spring ("soft constraints", Erin Catto, 2011): it opens the overlap, and loses a little of
//! its push at each sub-step. That loss is what stills a pile: the pushes that bear ten crates need many sub-steps to follow the pile,
//! and what follows late swings. Hard contacts, whose overlaps are opened apart, never still a pile of five; and a second pass in each
//! sub-step, which takes the speed of the opening away, as Box2D does, costs twice as much for less. The price is that a pile sinks a little: a
//! crate by 0.04 mm for each crate that it bears, at 60 steps a second, and twice that between two that move.
//!
//! A contact holds against sliding, and against turning around its normal, at one place, in the middle of its points, by at most what its
//! pushes and its friction allow. That of a ball or of a capsule holds against rolling too, or neither would ever stop.

use std::sync::atomic::{AtomicU32, Ordering};

use slime_math::{Mat3, Vec3};

use crate::contact::{Hold, Kind};
use crate::wide::{LANES, Wide, WideVec3};

/// How many sub-steps a step has.
pub(crate) const SUB_STEPS: usize = 8;

/// How fast an overlap opens at most, in metres a second.
const OPENING: f32 = 3.0;

/// How stiff a contact is: the frequency of its spring, as a share of the rate of the sub-steps. Stiffer, a pile sinks less under its
/// weight, and past a quarter it shakes.
const STIFFNESS: f32 = 1.0 / 6.0;

/// How much a contact's spring is damped: ten times what keeps it from swinging.
const DAMPING: f32 = 10.0;

/// The share of what holds a contact from sliding that goes back, at each sub-step, to what usually does: this calms the sway of a pile.
const CALMED: f32 = 0.1;

/// The share of the way that what usually holds a contact goes, at each step, to what held it then.
const USUAL: f32 = 0.05;

/// The speed of a blow, in metres a second, below which nothing is given back.
const BOUNCE_FROM: f32 = 1.0;

/// How many times over the points of a contact struck fast are pushed: the four corners of a crate that lands flat each need the others',
/// and nothing corrects a blow afterwards.
const STRUCK_PASSES: usize = 8;

/// How many times the contacts of a blow send back what they received, one after the other.
pub(crate) const BOUNCE_PASSES: usize = 2;

/// The linear and the angular part of each side of a batch.
type Touched = [[WideVec3; 2]; 2];

/// `yes` in the lanes where `where_above` is above zero, `no` in the others: to add nothing would still turn a −0 into a 0.
#[inline(always)]
fn chosen(where_above: Wide, yes: &Touched, no: &Touched) -> Touched {
    [0, 1].map(|side| {
        [0, 1].map(|part| {
            let (yes, no) = (yes[side][part], no[side][part]);
            WideVec3 {
                x: where_above.above_zero(yes.x, no.x),
                y: where_above.above_zero(yes.y, no.y),
                z: where_above.above_zero(yes.z, no.z),
            }
        })
    })
}

/// Numbers of a body, on one line of the cache: a linear part, then an angular one.
///
/// Several threads change those of several bodies at once, a contact at a time, and which bodies follows the contacts: no borrow says that
/// they are not the same. The [colours](crate::colours) do, and each number is atomic: a fault there would give a wrong speed, never
/// undefined behaviour. The processor reads and writes them as any other number, and in no order: the end of a round gives it.
#[derive(Debug, Default)]
#[repr(align(32))]
pub(crate) struct Pair([AtomicU32; 6]);

impl Pair {
    pub fn new(linear: Vec3, angular: Vec3) -> Self {
        let ([a, b, c], [d, e, f]) = (linear.to_array(), angular.to_array());
        Self([a, b, c, d, e, f].map(|number| AtomicU32::new(number.to_bits())))
    }

    #[inline(always)]
    pub fn get(&self) -> [f32; 6] {
        let [a, b, c, d, e, f] = &self.0;
        [a, b, c, d, e, f].map(|number| f32::from_bits(number.load(Ordering::Relaxed)))
    }

    #[inline(always)]
    pub fn set(&self, numbers: [f32; 6]) {
        for (place, number) in self.0.iter().zip(numbers) {
            place.store(number.to_bits(), Ordering::Relaxed);
        }
    }

    /// The linear part, and the angular one.
    pub fn vectors(&self) -> (Vec3, Vec3) {
        let [a, b, c, d, e, f] = self.get();
        (Vec3::new(a, b, c), Vec3::new(d, e, f))
    }
}

/// What the sub-steps change: by rank, then once more for the walls, which nothing moves.
#[derive(Debug, Default)]
pub(crate) struct Moving {
    /// Linear and angular velocities.
    pub speeds: Vec<Pair>,
    /// How far each body moved and turned since the step began.
    pub ways: Vec<Pair>,
}

/// How a body moves, once the sub-steps are done.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Moved {
    pub linear: Vec3,
    pub angular: Vec3,
    /// How far it went and turned since the step began.
    pub way: Vec3,
    pub turn: Vec3,
}

impl Moved {
    pub fn is_finite(&self) -> bool {
        [self.linear, self.angular, self.way, self.turn]
            .iter()
            .all(|part| part.is_finite())
    }
}

impl Moving {
    /// Moves a body for these seconds, then adds `pull` to its speed.
    #[inline(always)]
    pub fn advance(&self, rank: usize, seconds: Option<f32>, pull: Option<Vec3>) {
        let mut speed = self.speeds[rank].get();
        if let Some(seconds) = seconds {
            let mut way = self.ways[rank].get();
            for (way, speed) in way.iter_mut().zip(speed) {
                *way = speed.mul_add(seconds, *way);
            }
            self.ways[rank].set(way);
        }
        if let Some(pull) = pull {
            for (speed, pull) in speed.iter_mut().zip(pull.to_array()) {
                *speed += pull;
            }
            self.speeds[rank].set(speed);
        }
    }

    pub fn of(&self, rank: usize) -> Moved {
        let (linear, angular) = self.speeds[rank].vectors();
        let (way, turn) = self.ways[rank].vectors();
        Moved {
            linear,
            angular,
            way,
            turn,
        }
    }
}

/// How a contact opens an overlap: as a damped spring would, whatever the masses that it parts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Softness {
    /// The speed asked for each metre of overlap.
    rate: f32,
    /// The share of the push that a hard contact would give; the rest is what a push loses at each sub-step.
    share: f32,
}

impl Softness {
    /// For sub-steps that last so.
    pub fn new(seconds: f32) -> Self {
        // The turn that the spring makes in a sub-step, which does not depend on how long that lasts.
        let turn = std::f32::consts::TAU * STIFFNESS;
        let damped = 2.0 * DAMPING + turn;
        let hard = turn * damped;
        Self {
            rate: turn / (seconds * damped),
            share: hard / (1.0 + hard),
        }
    }
}

/// How two bodies meet along one direction: what a push along it does to their spins.
#[derive(Clone, Copy, Debug, Default)]
struct Lever {
    /// The arm of the push around each centre, `r × direction`.
    arm: [WideVec3; 2],
    /// What a push of 1 N·s adds to each spin.
    turn: [WideVec3; 2],
}

/// Eight points, one of each contact of a batch.
#[derive(Clone, Copy, Debug, Default)]
struct Points {
    lever: Lever,
    /// What a push gives for each metre a second, 0 where there is no point.
    mass: Wide,
    /// The gap when the step began.
    gap: Wide,
    push: Wide,
    /// The speed to be sent back at, 0 for none.
    bounce: Wide,
    /// From the middle of the points.
    from_middle: Wide,
}

/// What holds eight contacts from rolling, and from spinning around their normals, whichever the way.
#[derive(Clone, Copy, Debug, Default)]
struct Rolling {
    /// The inverse of each side's inertia, by columns.
    inverse_inertia: [[WideVec3; 3]; 2],
    /// What a radian a second between the two sides gives: as if each turned around every axis as easily as around its easiest one. That
    /// is right for a ball, and for a capsule that rolls; around its other axes, it takes some sub-steps more.
    mass: Wide,
    /// How much each push allows, in metres.
    arm: Wide,
    held: WideVec3,
}

impl Rolling {
    /// Gives a twist to the second side, and its opposite to the first.
    #[inline(always)]
    fn turn(&self, touched: &mut Touched, twist: WideVec3) {
        for (side, inverse) in self.inverse_inertia.iter().enumerate() {
            let sign = Wide::splat(if side == 0 { -1.0 } else { 1.0 });
            let angular = &mut touched[side][1];
            for (column, twist) in inverse.iter().zip([twist.x, twist.y, twist.z]) {
                *angular = angular.plus(*column, sign * twist);
            }
        }
    }

    /// Holds from turning on each other, as much as `pressed` allows.
    #[inline(always)]
    fn hold(&mut self, touched: &mut Touched, pressed: Wide) {
        let turning = touched[1][1] - touched[0][1];
        let wanted = self.held.plus(turning, -self.mass);
        let most = pressed * self.arm;
        let length = wanted.dot(wanted).sqrt();
        let share = (length - most).above_zero(most / length, Wide::splat(1.0));
        let held = WideVec3::default().plus(wanted, share);
        self.turn(touched, held - self.held);
        self.held = held;
    }
}

/// Up to eight contacts of one kind that share no body, solved at once.
#[derive(Clone, Debug, Default)]
pub(crate) struct Batch {
    /// The ranks of the bodies on each side, that of the walls where there is none.
    sides: [[u32; LANES]; 2],
    /// Each side as this contact feels it: 0 for what it does not move.
    inverse_mass: [Wide; 2],
    /// From the first side to the second.
    normal: WideVec3,
    points: [Points; 4],
    /// Two directions across the normal, and what holds along them.
    across: [WideVec3; 2],
    levers: [Lever; 2],
    /// The inverse of the two directions' matrix of masses: its diagonal, then its corner.
    holding_mass: [Wide; 3],
    holding: [Wide; 2],
    /// What usually holds, which `holding` goes back to.
    usual: [Wide; 2],
    /// What a twist around the normal adds to each spin, and what it gives for each radian a second.
    twist_turn: [WideVec3; 2],
    twist_mass: Wide,
    twist: Wide,
    usual_twist: Wide,
    friction: Wide,
    kind: Kind,
    /// Of what is round: nothing between boxes.
    rolling: Rolling,
    pub bounces: bool,
    /// Above zero for the contacts whose bodies come fast to each other.
    struck: Wide,
}

/// One side of a contact, as it is prepared.
pub(crate) struct Side {
    pub rank: u32,
    pub inverse_mass: f32,
    pub inverse_inertia: Mat3,
    /// As [`Matter::turns_most`](crate::matter::Matter::turns_most).
    pub turns_most: f32,
    pub linear: Vec3,
    pub angular: Vec3,
}

/// A point of a contact, as it is prepared.
pub(crate) struct Meeting {
    /// From the centre of each side.
    pub arms: [Vec3; 2],
    pub gap: f32,
    pub push: f32,
}

/// A contact, as it is prepared.
pub(crate) struct Prepared {
    pub sides: [Side; 2],
    /// From the first side's centre to the second's, as they touch.
    pub offset: Vec3,
    pub normal: Vec3,
    /// One at least, and none past what its kind has.
    pub points: [Option<Meeting>; 4],
    pub friction: f32,
    pub restitution: f32,
    /// How far from the normal what holds from rolling is as if it pushed, in metres.
    pub rolling: f32,
    /// How much faster the pull alone makes the first come to the second along the normal, in m/s².
    pub closing: f32,
    /// What held it at the last step, and what usually does.
    pub hold: Hold,
    pub usual: Hold,
    /// What held it from rolling.
    pub held: Vec3,
}

/// What a contact ends the step with, to begin the next.
pub(crate) struct Kept {
    pub pushes: [f32; 4],
    pub hold: Hold,
    pub rolling: Vec3,
}

impl Lever {
    fn set(&mut self, lane: usize, direction: Vec3, arms: [Vec3; 2], sides: &[Side; 2]) {
        for (side, arm) in arms.into_iter().enumerate() {
            let arm = arm.cross(direction);
            self.arm[side].set(lane, arm);
            self.turn[side].set(lane, sides[side].inverse_inertia * arm);
        }
    }

    /// What a push along `direction` changes in this lane of the speed along `other`.
    fn answer(&self, other: &Self, lane: usize) -> f32 {
        self.arm[0].get(lane).dot(other.turn[0].get(lane))
            + self.arm[1].get(lane).dot(other.turn[1].get(lane))
    }
}

/// What holds, brought back a little to what usually does.
#[inline(always)]
fn calmed(holding: Wide, usual: Wide) -> Wide {
    holding + (usual - holding) * Wide::splat(CALMED)
}

/// The inverse of a number above zero; 0 for zero, which nothing answers.
fn inverse(number: f32) -> f32 {
    if number > 0.0 { 1.0 / number } else { 0.0 }
}

impl Batch {
    /// A batch of nothing, whose bodies are the walls, for contacts of this kind.
    pub fn new(walls: u32, kind: Kind) -> Self {
        Self {
            kind,
            sides: [[walls; LANES]; 2],
            ..Self::default()
        }
    }

    pub fn set(&mut self, lane: usize, contact: &Prepared) {
        let Prepared { sides, normal, .. } = contact;
        let inverse_mass = sides[0].inverse_mass + sides[1].inverse_mass;
        for (side, given) in sides.iter().enumerate() {
            self.sides[side][lane] = given.rank;
            self.inverse_mass[side].0[lane] = given.inverse_mass;
        }
        self.normal.set(lane, *normal);
        self.friction.0[lane] = contact.friction;
        let gained = contact.gained();
        for (points, meeting) in self.points.iter_mut().zip(&contact.points) {
            let Some(meeting) = meeting else { continue };
            points.lever.set(lane, *normal, meeting.arms, sides);
            let answer = points.lever.answer(&points.lever, lane);
            points.mass.0[lane] = inverse(inverse_mass + answer);
            points.gap.0[lane] = meeting.gap;
            points.push.0[lane] = meeting.push;
            let blow = contact.blow(meeting, gained);
            self.struck.0[lane] = self.struck.0[lane].max(blow);
            points.bounce.0[lane] = contact.restitution * blow;
            self.bounces |= points.bounce.0[lane] > 0.0;
        }
        self.set_holding(lane, contact, inverse_mass);
        if self.kind != Kind::Flat {
            for (inverse, side) in self.rolling.inverse_inertia.iter_mut().zip(sides) {
                let Mat3 {
                    x_axis,
                    y_axis,
                    z_axis,
                } = side.inverse_inertia;
                for (column, axis) in inverse.iter_mut().zip([x_axis, y_axis, z_axis]) {
                    column.set(lane, axis);
                }
            }
            self.rolling.mass.0[lane] = inverse(sides[0].turns_most + sides[1].turns_most);
            self.rolling.arm.0[lane] = contact.rolling;
            self.rolling.held.set(lane, contact.held);
        }
    }

    /// What holds this contact from sliding and from turning on itself.
    fn set_holding(&mut self, lane: usize, contact: &Prepared, inverse_mass: f32) {
        let Prepared { sides, normal, .. } = contact;
        let middle = contact.middle();
        for (points, meeting) in self.points.iter_mut().zip(&contact.points) {
            let Some(meeting) = meeting else { continue };
            points.from_middle.0[lane] = meeting.arms[0].distance(middle);
        }
        let (first, second) = normal.any_orthonormal_pair();
        for (rank, across) in [first, second].into_iter().enumerate() {
            self.across[rank].set(lane, across);
            self.levers[rank].set(lane, across, [middle, middle - contact.offset], sides);
            self.holding[rank].0[lane] = contact.hold.friction.dot(across);
            self.usual[rank].0[lane] = contact.usual.friction.dot(across);
        }
        let [one, two] = &self.levers;
        let (a, b, corner) = (
            inverse_mass + one.answer(one, lane),
            inverse_mass + two.answer(two, lane),
            one.answer(two, lane),
        );
        let determinant = inverse(a * b - corner * corner);
        self.holding_mass[0].0[lane] = b * determinant;
        self.holding_mass[1].0[lane] = a * determinant;
        self.holding_mass[2].0[lane] = -corner * determinant;
        let turns = [0, 1].map(|side| sides[side].inverse_inertia * *normal);
        self.twist_turn[0].set(lane, turns[0]);
        self.twist_turn[1].set(lane, turns[1]);
        self.twist_mass.0[lane] = inverse(normal.dot(turns[0] + turns[1]));
        self.twist.0[lane] = contact.hold.twist;
        self.usual_twist.0[lane] = contact.usual.twist;
    }

    /// What this lane ends with: nothing where the numbers went past what an `f32` holds.
    pub fn kept(&self, lane: usize) -> Kept {
        let finite = |number: f32| if number.is_finite() { number } else { 0.0 };
        let holding =
            |rank: usize| self.across[rank].get(lane) * finite(self.holding[rank].0[lane]);
        Kept {
            pushes: self.points.map(|points| finite(points.push.0[lane])),
            hold: Hold {
                friction: holding(0) + holding(1),
                twist: finite(self.twist.0[lane]),
            },
            rolling: self.rolling.held.get(lane).map(finite),
        }
    }

    /// Gives the bodies again what held them at the end of the last sub-step.
    pub fn repeat(&self, speeds: &[Pair]) {
        let mut touched = self.gather(speeds);
        for points in &self.points[..self.kind.points()] {
            self.push(&mut touched, &self.normal, &points.lever, points.push);
        }
        for rank in 0..2 {
            let (across, lever) = (&self.across[rank], &self.levers[rank]);
            self.push(&mut touched, across, lever, self.holding[rank]);
        }
        self.turn(&mut touched, self.twist);
        if self.kind != Kind::Flat {
            self.rolling.turn(&mut touched, self.rolling.held);
        }
        self.scatter(&touched, speeds);
    }

    /// Pushes at each point so that its gap closes within the sub-step by no more than it has, and that an overlap opens softly; then
    /// holds, by what those pushes allow.
    pub fn press(&mut self, moving: &Moving, softness: Softness, seconds: f32) {
        let mut touched = self.gather(&moving.speeds);
        let ways = self.gather(&moving.ways);
        let hard = Wide::splat(1.0);
        self.press_once(&mut touched, &ways, softness, seconds, hard);
        if self.struck != Wide::ZERO {
            // Past the first pass, only what was struck: what a contact does never follows those that it shares a batch with.
            let once = touched;
            for _ in 1..STRUCK_PASSES {
                self.press_once(&mut touched, &ways, softness, seconds, self.struck);
            }
            touched = chosen(self.struck, &touched, &once);
        }
        self.hold(&mut touched);
        self.scatter(&touched, &moving.speeds);
    }

    /// Pushes once at each point, in the lanes where `pushed` is above zero.
    #[inline(always)]
    fn press_once(
        &mut self,
        touched: &mut Touched,
        ways: &Touched,
        softness: Softness,
        seconds: f32,
        pushed: Wide,
    ) {
        for rank in 0..self.kind.points() {
            let points = &self.points[rank];
            let gap = points.gap + points.lever.along(&self.normal, ways);
            let opening = (gap * Wide::splat(softness.rate)).max(Wide::splat(-OPENING));
            let asked = gap.above_zero(gap * Wide::splat(1.0 / seconds), opening);
            let share = gap.above_zero(Wide::splat(1.0), Wide::splat(softness.share));
            self.push_point(touched, rank, asked, share, pushed);
        }
    }

    /// Sends back what was struck fast. The points that nothing presses yet wait.
    pub fn bounce(&mut self, speeds: &[Pair]) {
        let before = self.gather(speeds);
        let mut touched = before;
        // The lanes where something is sent back: a blow elsewhere must leave the others as they are, to the sign of a zero.
        let mut sent = Wide::ZERO;
        for rank in (0..STRUCK_PASSES).flat_map(|_| 0..self.kind.points()) {
            let points = &self.points[rank];
            let struck = points.push.min(points.bounce);
            let speed = points.lever.along(&self.normal, &touched);
            let push = points.push - points.mass * (speed - points.bounce);
            let push = struck.above_zero(push.max(Wide::ZERO), points.push);
            let more = push - points.push;
            self.push(&mut touched, &self.normal, &points.lever, more);
            self.points[rank].push = push;
            sent = sent.max(struck);
        }
        self.scatter(&chosen(sent, &touched, &before), speeds);
    }

    /// Forgets the blows sent back: what they pushed is not to be given again, and each is sent back once.
    pub fn end_bounce(&mut self) {
        for points in &mut self.points {
            let struck = points.push.min(points.bounce);
            points.push = struck.above_zero(Wide::ZERO, points.push);
            points.bounce = struck.above_zero(Wide::ZERO, points.bounce);
        }
    }

    /// Brings the speed at which each of these points opens to `−asked` at least, by this share of the push that it takes. As much is
    /// kept of the push that the point has. Where `pushed` is not above zero, the point is left as it is.
    #[inline(always)]
    fn push_point(
        &mut self,
        touched: &mut Touched,
        rank: usize,
        asked: Wide,
        share: Wide,
        pushed: Wide,
    ) {
        let points = &self.points[rank];
        let speed = points.lever.along(&self.normal, touched);
        let push = share * (points.push - points.mass * (speed + asked));
        let push = pushed.above_zero(push.max(Wide::ZERO), points.push);
        let more = push - points.push;
        self.push(touched, &self.normal, &points.lever, more);
        self.points[rank].push = push;
    }

    /// Holds from sliding and from turning around the normal, as much as the pushes allow.
    #[inline(always)]
    fn hold(&mut self, touched: &mut Touched) {
        let (mut pressed, mut twisted) = (Wide::ZERO, Wide::ZERO);
        for points in &self.points[..self.kind.points()] {
            pressed = pressed + points.push;
            twisted = points.push.mul_add(points.from_middle, twisted);
        }
        let most = twisted * self.friction;
        let turning = self.normal.dot(touched[1][1] - touched[0][1]);
        let twist = calmed(self.twist, self.usual_twist) - self.twist_mass * turning;
        let twist = twist.max(-most).min(most);
        let more = twist - self.twist;
        self.twist = twist;
        self.turn(touched, more);
        if self.kind != Kind::Flat {
            self.rolling.hold(touched, pressed);
        }

        let most = pressed * self.friction;
        let sliding = [0, 1].map(|rank| self.levers[rank].along(&self.across[rank], touched));
        let [a, b, corner] = self.holding_mass;
        let one = calmed(self.holding[0], self.usual[0]) - (a * sliding[0] + corner * sliding[1]);
        let two = calmed(self.holding[1], self.usual[1]) - (corner * sliding[0] + b * sliding[1]);
        // On the circle of what friction allows, the same in every direction.
        let length = (one * one + two * two).sqrt();
        let kept = (length - most).above_zero(most / length, Wide::splat(1.0));
        for (rank, holding) in [one * kept, two * kept].into_iter().enumerate() {
            let more = holding - self.holding[rank];
            self.holding[rank] = holding;
            self.push(touched, &self.across[rank], &self.levers[rank], more);
        }
    }

    /// Gives a push along `direction` to the second side, and its opposite to the first.
    #[inline(always)]
    fn push(&self, touched: &mut Touched, direction: &WideVec3, lever: &Lever, push: Wide) {
        for (side, push) in [-push, push].into_iter().enumerate() {
            let [linear, angular] = &mut touched[side];
            *linear = linear.plus(*direction, self.inverse_mass[side] * push);
            *angular = angular.plus(lever.turn[side], push);
        }
    }

    /// Gives a twist around the normal to the second side, and its opposite to the first.
    #[inline(always)]
    fn turn(&self, touched: &mut Touched, twist: Wide) {
        for (side, twist) in [-twist, twist].into_iter().enumerate() {
            touched[side][1] = touched[side][1].plus(self.twist_turn[side], twist);
        }
    }

    /// The linear and the angular part of each side, in eight lanes.
    #[inline(always)]
    fn gather(&self, pairs: &[Pair]) -> Touched {
        self.sides.map(|ranks| {
            let mut parts = [Wide::ZERO; 6];
            for (lane, rank) in ranks.into_iter().enumerate() {
                for (part, number) in parts.iter_mut().zip(pairs[rank as usize].get()) {
                    part.0[lane] = number;
                }
            }
            let [a, b, c, d, e, f] = parts;
            [WideVec3 { x: a, y: b, z: c }, WideVec3 { x: d, y: e, z: f }]
        })
    }

    /// Gives the bodies back what [`gather`](Self::gather) took. The walls, the last of `pairs`, are left as
    /// they are: a push past what an `f32` holds, which their mass does not turn into 0, would otherwise reach all that touches them.
    #[inline(always)]
    fn scatter(&self, touched: &Touched, pairs: &[Pair]) {
        let walls = pairs.len() - 1;
        for (ranks, [linear, angular]) in self.sides.iter().zip(touched) {
            for (lane, &rank) in ranks.iter().enumerate() {
                if rank as usize != walls {
                    pairs[rank as usize].set([
                        linear.x.0[lane],
                        linear.y.0[lane],
                        linear.z.0[lane],
                        angular.x.0[lane],
                        angular.y.0[lane],
                        angular.z.0[lane],
                    ]);
                }
            }
        }
    }
}

impl Lever {
    /// How fast, or how far, the second side goes from the first along `direction`, at the lever's place.
    #[inline(always)]
    fn along(&self, direction: &WideVec3, touched: &Touched) -> Wide {
        let [[linear_a, angular_a], [linear_b, angular_b]] = *touched;
        direction.dot(linear_b - linear_a) + self.arm[1].dot(angular_b) - self.arm[0].dot(angular_a)
    }
}

impl Prepared {
    /// The speed at which the two come to each other at this point, as the step begins.
    fn coming(&self, meeting: &Meeting) -> f32 {
        let [a, b] = [0, 1].map(|side| {
            let side_of = &self.sides[side];
            side_of.linear + side_of.angular.cross(meeting.arms[side])
        });
        (a - b).dot(self.normal)
    }

    /// The speed that the pull adds until they touch: v² = v₀² + 2·a·d, at the nearest point. The same for all: to foresee each corner's blow
    /// at a time of its own would turn a crate that lands almost flat a little more at each bounce.
    fn gained(&self) -> f32 {
        let mut points = self.points.iter().flatten();
        let Some(mut nearest) = points.next() else {
            return 0.0;
        };
        for point in points {
            if point.gap < nearest.gap {
                nearest = point;
            }
        }
        let speed = self.coming(nearest).max(0.0);
        let square = speed * speed + 2.0 * self.closing * nearest.gap.max(0.0);
        square.max(0.0).sqrt() - speed
    }

    /// The speed at which the two will strike each other at this point, 0 for a blow too slow to give anything back.
    fn blow(&self, meeting: &Meeting, gained: f32) -> f32 {
        let speed = self.coming(meeting);
        if speed <= 0.0 || speed + gained < BOUNCE_FROM {
            0.0
        } else {
            speed + gained
        }
    }

    /// The middle of the points, from the first side: of those that touch as well as the one that touches the most.
    fn middle(&self) -> Vec3 {
        let gaps = self.points.iter().flatten().map(|point| point.gap);
        let least = gaps.fold(f32::INFINITY, |a, b| if b < a { b } else { a });
        let (mut sum, mut count) = (Vec3::ZERO, 0.0);
        for point in self.points.iter().flatten() {
            if point.gap <= least + 0.002 {
                sum += point.arms[0];
                count += 1.0;
            }
        }
        sum / count
    }
}

impl Hold {
    /// What usually holds, once this held for a step.
    pub fn after(self, held: Self) -> Self {
        Self {
            friction: self.friction + (held.friction - self.friction) * USUAL,
            twist: self.twist + (held.twist - self.twist) * USUAL,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body of 1 kg that never turns, or a wall.
    fn side(rank: u32, inverse_mass: f32, linear: Vec3) -> Side {
        Side {
            rank,
            inverse_mass,
            inverse_inertia: Mat3::ZERO,
            turns_most: 0.0,
            linear,
            angular: Vec3::ZERO,
        }
    }

    /// Its four points at the body's middle, along an axis that holds a −0.
    fn on_the_wall(body: Side, gap: f32, push: f32, restitution: f32, closing: f32) -> Prepared {
        let point = |_| {
            Some(Meeting {
                arms: [Vec3::ZERO; 2],
                gap,
                push,
            })
        };
        Prepared {
            sides: [body, side(2, 0.0, Vec3::ZERO)],
            offset: Vec3::ZERO,
            normal: Vec3::new(-0.0, 1.0, 0.0),
            points: std::array::from_fn(point),
            friction: 0.0,
            restitution,
            rolling: 0.0,
            closing,
            hold: Hold::default(),
            usual: Hold::default(),
            held: Vec3::ZERO,
        }
    }

    /// The bits of the first body's speed once `work` is done, its contact alone in its batch, then beside another.
    fn alone_and_beside(
        slow: &Prepared,
        fast: &Prepared,
        work: impl Fn(&mut Batch, &Moving),
    ) -> [[u32; 6]; 2] {
        [false, true].map(|beside| {
            let mut batch = Batch::new(2, Kind::Flat);
            batch.set(0, slow);
            if beside {
                batch.set(1, fast);
            }
            let speeds = [slow, fast].map(|contact| contact.sides[0].linear);
            let moving = Moving {
                speeds: speeds
                    .into_iter()
                    .chain([Vec3::ZERO])
                    .map(|linear| Pair::new(linear, Vec3::ZERO))
                    .collect(),
                ways: (0..3).map(|_| Pair::default()).collect(),
            };
            work(&mut batch, &moving);
            moving.speeds[0].get().map(f32::to_bits)
        })
    }

    #[test]
    fn a_blow_leaves_the_sign_of_a_zero_to_the_contacts_of_its_batch() {
        let seconds = 1.0 / 480.0;
        let softness = Softness::new(seconds);
        // It goes away from the wall, sideways by −0: its push goes down to nothing.
        let slow = side(0, 1.0, Vec3::new(-0.0, -100.0, 0.0));
        let slow = on_the_wall(slow, -0.1, 10.0, 0.0, 0.0);
        let fast = side(1, 1.0, Vec3::new(0.0, 10.0, 0.0));
        let fast = on_the_wall(fast, 0.0, 0.0, 1.0, 10.0);
        let [alone, beside] = alone_and_beside(&slow, &fast, |batch, moving| {
            batch.press(moving, softness, seconds);
        });
        assert_eq!(alone, beside, "pressed");
        let still = side(0, 1.0, Vec3::new(-0.0, 0.0, 0.0));
        let still = on_the_wall(still, 0.0, 1.0, 0.0, 0.0);
        let [untouched, sent] = alone_and_beside(&still, &fast, |batch, moving| {
            batch.points[0].push.0[1] = 1.0;
            batch.bounce(&moving.speeds);
        });
        assert_eq!(untouched, sent, "sent back");
        assert_eq!(sent[0], (-0.0_f32).to_bits(), "left as it was");
    }
}
