//! Where a shape touches a triangle of a ground, or is about to.
//!
//! A triangle is held on one side, and only by what the whole ground is there. Seen alone, each has three sides that would stop what slides over them, though the ground goes on
//! beyond, flat. So a direction that is not across a triangle itself, but goes out of one of its sides or corners, is kept only if nothing of the ground beside rises
//! above the plane across it: it is then one of those by which the ground, a crest or a rim there, does push. If something does, the shape touches that first, and
//! is held by it. (Jolt and Box3D tell by the angle of each side whether it may push; here the triangles beside say it at once, whichever the direction.)
//!
//! All is along the axes of the ground, and from the centre of the shape: places are brought there in `f64`, so that a triangle may be a kilometre wide.

use slime_math::{DVec3, Vec3};

use crate::collide::{Flat, PARALLEL, PREFERENCE, Point, Polygon, STEP, Turned};
use crate::joined::SAME_WAY;
use crate::round::{ALONG, CROSSED, end, foreseen, half_of, nearest, touching};
use crate::triangles::{Built, Corners, across};

/// The sine of the angle, some 0.3 degrees, by which something beside may rise above a plane and count as in it.
const LEVEL: f64 = 0.005;

/// How far past a triangle's side, in metres, what lies on it still does: two that share the side both have what is right on it, whatever is rounded.
const SHARED: f32 = 1e-4;

/// A triangle, seen from the centre of a shape near it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facet {
    index: u32,
    /// From the centre of the shape. In `f64`: a hair's turn of a box is centimetres at the end of a triangle a thousand kilometres wide.
    corners: Corners64,
    /// Across it, out of the ground.
    normal: Vec3,
    /// How far over its plane the centre of the shape is.
    height: f32,
    sides: [Side; 3],
}

type Corners64 = [DVec3; 3];

/// A side of a triangle, from one corner to the next.
#[derive(Clone, Copy, Debug)]
struct Side {
    /// The place of its line that is the nearest to the centre of the shape.
    foot: Vec3,
    /// Along it, of length one.
    along: Vec3,
    /// How far along it from there its two ends are.
    ends: [f32; 2],
    /// Out of the triangle, in its plane.
    out: Vec3,
    /// How far that way the line is.
    beyond: f32,
}

/// Where a shape touches a facet, all along one direction.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Touching {
    /// Out of the ground.
    pub normal: Vec3,
    /// Whether that is across the triangle.
    pub is_across: bool,
    /// Whether the middle of the shape is behind the triangle.
    pub is_behind: bool,
}

impl Touching {
    /// Of what is over it, and did not come to it yet.
    fn over(facet: &Facet) -> Self {
        Self {
            normal: facet.normal,
            is_across: true,
            is_behind: false,
        }
    }
}

/// Where a round shape touches: as [`Round::points`](crate::round::Round::points), each with where it is along the core, from −1 to 1.
pub(crate) type OnCore = [Option<(f32, Point)>; 2];

/// A shape near a ground, and how it goes within the step.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mover<'a> {
    pub built: &'a Built,
    /// Along the axes of the ground.
    pub shape: Turned,
    pub way: Vec3,
    /// How far from it something may be and touch it within the step.
    pub reach: f32,
    /// How far any place of it may go within the step, however it is stopped by another and turned.
    pub turns: f32,
}

impl Facet {
    /// The triangle of this index, seen from there.
    pub fn new(index: u32, corners: &Corners, centre: DVec3) -> Self {
        let normal = across(corners).normalize();
        let corners = corners.map(|corner| corner.as_dvec3() - centre);
        let side = |rank: usize| {
            let (one, next) = (corners[rank], corners[(rank + 1) % 3]);
            let (along, length) = (next - one).direction_and_length();
            let from = along.dot(one);
            let out = along.cross(normal);
            Side {
                foot: (one - along * from).as_vec3(),
                along: along.as_vec3(),
                ends: [from as f32, (from + length) as f32],
                out: out.as_vec3(),
                beyond: out.dot(one) as f32,
            }
        };
        Self {
            index,
            corners,
            normal: normal.as_vec3(),
            height: -normal.dot(corners[0]) as f32,
            sides: [side(0), side(1), side(2)],
        }
    }

    /// How far a place is over its plane.
    fn over(&self, place: Vec3) -> f32 {
        self.normal.dot(place) + self.height
    }

    /// How it pushes a core out of the ground, across its plane, moved so and at this place from −1 to 1.
    fn facing_across(&self, moved: Vec3, half: Vec3, along: f32) -> Facing {
        let at = moved + half * along;
        Facing {
            normal: self.normal,
            along,
            on: at - self.normal * self.over(at),
            against: On::Face,
        }
    }

    /// Its place that is the nearest to another, and whether that is not on a side.
    fn nearest(&self, place: Vec3) -> (Vec3, bool) {
        let (mut found, mut least) = (place - self.normal * self.over(place), f32::INFINITY);
        for side in &self.sides {
            if side.out.dot(place) <= side.beyond {
                continue;
            }
            let along = side.along.dot(place - side.foot);
            let on = side.at(along.clamp(side.ends[0], side.ends[1]));
            let distance = on.distance_squared(place);
            if distance < least {
                (found, least) = (on, distance);
            }
        }
        (found, least == f32::INFINITY)
    }
}

impl Side {
    fn at(&self, along: f32) -> Vec3 {
        self.foot + self.along * along
    }
}

/// What of a triangle something is against.
#[derive(Clone, Copy, Debug)]
enum On {
    Face,
    /// The side from this corner to the next.
    Side(usize),
    Corner(usize),
}

/// How many triangles that share a corner are looked at, each way round: a ground whose sides are shared in a strange way still ends.
const MOST_AROUND: usize = 1024;

/// Whether `to` is above the plane across `normal` that has `from`, by more than counts as in it.
fn rises(normal: DVec3, from: DVec3, to: DVec3) -> bool {
    normal.dot(to - from) > LEVEL * to.distance(from)
}

impl Built {
    /// What of this triangle is the farthest along `normal`.
    fn top(&self, index: u32, normal: DVec3) -> On {
        let corners = self.corners(index).map(Vec3::as_dvec3);
        let level = [0, 1, 2].map(|rank| {
            let (one, next) = (corners[rank], corners[(rank + 1) % 3]);
            !rises(normal, one, next) && !rises(normal, next, one)
        });
        if level.iter().filter(|&&level| level).count() > 1 {
            return On::Face;
        }
        let along = corners.map(|corner| normal.dot(corner));
        let mut top = 0;
        for rank in 1..3 {
            if along[rank] > along[top] {
                top = rank;
            }
        }
        let side = (0..3).find(|&rank| level[rank] && (rank == top || (rank + 1) % 3 == top));
        side.map_or(On::Corner(top), On::Side)
    }

    /// Whether the ground pushes along `normal` there: nothing that shares the side or the corner rises above the plane across it, and it goes out of the ground.
    fn pushes(&self, index: u32, on: On, normal: DVec3) -> bool {
        let own = across(&self.corners(index)).normalize();
        match on {
            On::Face => normal.dot(own) > 0.0,
            On::Side(side) => {
                let corners = self.corners(index);
                let from = corners[side].as_dvec3();
                let is_under = |corners: &Corners| {
                    !corners.iter().any(|to| rises(normal, from, to.as_dvec3()))
                };
                if !is_under(&corners) {
                    return false;
                }
                let Some(beside) = self.beside(index, side) else {
                    return normal.dot(own) > -LEVEL;
                };
                let others = self.corners(beside);
                let out = own + across(&others).normalize();
                normal.dot(out) > 0.0 && is_under(&others)
            }
            On::Corner(corner) => self.pushes_by_corner(index, corner, normal),
        }
    }

    /// As [`pushes`](Self::pushes), at a corner: all that have it are looked at, one beside the other, one way round, then the other from the first if there is a rim.
    fn pushes_by_corner(&self, index: u32, corner: usize, normal: DVec3) -> bool {
        let place = self.corners(index)[corner];
        let mut out = DVec3::ZERO;
        for back in [false, true] {
            let mut here = Some(index);
            for turn in 0..MOST_AROUND {
                let Some(now) = here else {
                    break;
                };
                if turn > 0 && now == index {
                    return normal.dot(out) > 0.0;
                }
                let corners = self.corners(now);
                let from = place.as_dvec3();
                if corners.iter().any(|to| rises(normal, from, to.as_dvec3())) {
                    return false;
                }
                if turn > 0 || !back {
                    out += across(&corners).normalize();
                }
                let Some(rank) = corners.iter().position(|&corner| corner == place) else {
                    break;
                };
                here = self.beside(now, if back { rank } else { (rank + 2) % 3 });
            }
        }
        normal.dot(out) > 0.0
    }
}

/// A direction in which a box and a triangle may push each other.
#[derive(Clone, Copy)]
struct Try {
    /// How far apart they are along it, below zero where they overlap.
    gap: f32,
    /// How much of that the step takes away.
    closing: f32,
    /// As `gap`, on the other side of the triangle: always below zero.
    behind: f32,
    /// Out of the ground.
    normal: Vec3,
    feature: Feature,
}

#[derive(Clone, Copy)]
enum Feature {
    /// The triangle.
    Facet,
    /// The face of the box across this axis.
    Face(usize),
    /// An edge of the box along this axis, and this side of the triangle.
    Edges(usize, usize),
}

impl Try {
    /// At which share of the step the two are no longer apart along it: 0 if they are not, without end if they stay so.
    fn share(&self) -> f32 {
        if self.gap <= 0.0 {
            0.0
        } else if self.closing <= self.gap {
            f32::INFINITY
        } else {
            self.gap / self.closing
        }
    }

    /// At which share of the step they are apart again along it, once they were not.
    fn end(&self) -> f32 {
        if self.closing > 0.0 {
            -self.behind / self.closing
        } else if self.closing < 0.0 && self.gap <= 0.0 {
            self.gap / self.closing
        } else {
            f32::INFINITY
        }
    }
}

impl Mover<'_> {
    /// Whether a box touches this triangle, or is about to, and writes in `flat` where. What it held is lost.
    ///
    /// The two are looked at along the directions along which two boxes are, by the same method as in [`collide`](crate::collide). Where they are still apart, what tells is
    /// the direction along which they stop being so the last: it is that of the blow, where the widest gap may be that to a side that the box passes over.
    pub fn box_on(&self, facet: &Facet, flat: &mut Flat) -> Option<Touching> {
        let (axes, half) = (self.shape.axes_array(), self.shape.half_size);
        let to_box = self.shape.axes.transpose();
        let extent = |normal: Vec3| (to_box * normal).abs().dot(half);
        let tall = extent(facet.normal);
        let gap = facet.height - tall;
        if gap > self.reach || facet.height < -tall {
            return None;
        }
        let across = Try {
            gap,
            closing: -facet.normal.dot(self.way),
            behind: -facet.height - tall,
            normal: facet.normal,
            feature: Feature::Facet,
        };
        // Along a direction, one way or the other: that in which they are the least one in the other.
        let along = |normal: Vec3, extent: f32, feature: Feature| {
            let wide = normal.as_dvec3();
            let [a, b, c] = facet.corners.map(|corner| wide.dot(corner));
            let (least, most) = (a.min(b).min(c) as f32, a.max(b).max(c) as f32);
            let (under, over) = (-extent - most, least - extent);
            let (gap, behind, normal) = if under >= over {
                (under, over, normal)
            } else {
                (over, under, -normal)
            };
            Try {
                gap,
                closing: -normal.dot(self.way),
                behind,
                normal,
                feature,
            }
        };
        let mut tries = [across; 13];
        let mut count = 1;
        for (rank, &axis) in axes.iter().enumerate() {
            tries[count] = along(axis, half[rank], Feature::Face(rank));
            count += 1;
        }
        for (i, &axis) in axes.iter().enumerate() {
            for (j, side) in facet.sides.iter().enumerate() {
                let across = axis.cross(side.along);
                let sine = across.length();
                if sine > PARALLEL {
                    let normal = across / sine;
                    tries[count] = along(normal, extent(normal), Feature::Edges(i, j));
                    count += 1;
                }
            }
        }
        let tries = &tries[..count];
        if tries.iter().any(|one| one.gap > self.reach) {
            return None;
        }
        let (best, share) = self.best_of(tries, facet)?;
        // They are no deeper one in the other than along the direction by which they come apart the soonest, even where it is what is beside that pushes there: the box may
        // be right against a triangle that is far over it along the direction kept.
        let deepest = tries
            .iter()
            .map(|one| one.gap)
            .fold(f32::NEG_INFINITY, f32::max)
            .min(0.0);
        let normal = best.normal;
        flat.begin(normal);
        match best.feature {
            Feature::Facet => self.lay_on(facet, share, deepest, |_| true, flat),
            Feature::Face(rank) => self.lay_under(facet, rank, normal, share, deepest, flat),
            Feature::Edges(i, j) => {
                let at = self.cross(i, &facet.sides[j], normal, share);
                flat.add(at, best.gap.max(deepest), self.reach);
            }
        }
        (!flat.points().is_empty()).then_some(Touching {
            normal,
            is_across: matches!(best.feature, Feature::Facet),
            is_behind: facet.height < 0.0,
        })
    }

    /// By what a box that is over this triangle may come down on it within the step, where it does not touch it [across](Touching::is_across): something beside may stop the box
    /// first, which then turns.
    pub fn box_over(&self, facet: &Facet, flat: &mut Flat) -> Option<Touching> {
        flat.begin(facet.normal);
        self.lay_on(
            facet,
            0.0,
            f32::NEG_INFINITY,
            |corner| self.stays_over(facet, corner),
            flat,
        );
        (!flat.points().is_empty()).then_some(Touching::over(facet))
    }

    /// The direction in which a box and a triangle push each other, of these, the first of which is across the triangle; and at which share of the step they touch, 0 if
    /// they do already or stay apart.
    fn best_of(&self, tries: &[Try], facet: &Facet) -> Option<(Try, f32)> {
        let across = tries[0];
        let step = self.step();
        let pushes = |one: &Try| {
            let normal = one.normal.as_dvec3();
            let on = self.built.top(facet.index, normal);
            self.built.pushes(facet.index, on, normal)
        };
        // What stays on one side of a plane, or in it by no more than what rests on it, slides along it: nothing else of the triangle stops it.
        let is_clear = |one: &Try| one.gap > -step && one.gap - one.closing > -step;
        if is_clear(&across) {
            return Some((across, 0.0));
        }
        // A direction that is all but that across it is this one, which has more to push by than a side.
        let others = tries[1..]
            .iter()
            .filter(|one| one.normal.dot(facet.normal) < SAME_WAY);
        let mut widest: Option<Try> = None;
        let mut any_clear = false;
        for one in others.clone().filter(|one| is_clear(one)) {
            any_clear = true;
            if widest.is_none_or(|widest| one.gap > widest.gap + PREFERENCE) && pushes(one) {
                widest = Some(*one);
            }
        }
        if any_clear {
            // If none is kept, it does not touch this triangle but what is beside it.
            return widest.map(|widest| (widest, 0.0));
        }
        let mut last = across;
        for one in others.clone() {
            if one.share() > last.share() + 1e-3 {
                last = *one;
            }
        }
        let share = last.share();
        if share > 0.0 {
            let ends = tries.iter().map(Try::end).fold(f32::INFINITY, f32::min);
            if ends < share {
                // It passes by.
                return None;
            }
            if matches!(last.feature, Feature::Facet) || pushes(&last) {
                return Some((last, share));
            }
            // It comes to what is beside first, and over this one.
            return (across.gap > -step).then_some((across, share));
        }
        let mut best = across;
        for one in others {
            if one.gap > best.gap + PREFERENCE && pushes(one) {
                best = *one;
            }
        }
        Some((best, 0.0))
    }

    /// The part of the box's face that looks at the triangle which is over it, at this share of the way: those of its corners that are `kept`,
    /// none told deeper than `deepest`.
    fn lay_on(
        &self,
        facet: &Facet,
        share: f32,
        deepest: f32,
        kept: impl Fn(Vec3) -> bool,
        flat: &mut Flat,
    ) {
        let (axes, half) = (self.shape.axes_array(), self.shape.half_size);
        let facing = self.shape.axes.transpose() * facet.normal;
        let across = facing.abs().max_position();
        let (side, up) = ((across + 1) % 3, (across + 2) % 3);
        let outwards = if facing[across] > 0.0 { -1.0 } else { 1.0 };
        let middle = axes[across] * (outwards * half[across]);
        let (to_side, to_up) = (axes[side] * half[side], axes[up] * half[up]);
        let moved = self.way * share;
        let mut polygon = Polygon::of([
            middle - to_side - to_up,
            middle + to_side - to_up,
            middle + to_side + to_up,
            middle - to_side + to_up,
        ]);
        for Side { out, beyond, .. } in facet.sides {
            let beyond = beyond - out.dot(moved);
            polygon = polygon.cut(|corner| beyond - out.dot(corner));
        }
        for &corner in polygon.corners().iter().filter(|&&corner| kept(corner)) {
            let gap = facet.over(corner);
            flat.add(
                corner - facet.normal * (0.5 * gap),
                gap.max(deepest),
                self.reach,
            );
        }
    }

    /// The part of the triangle that is under the face of the box across this axis, at this share of the way, told no deeper than `deepest`.
    fn lay_under(
        &self,
        facet: &Facet,
        rank: usize,
        normal: Vec3,
        share: f32,
        deepest: f32,
        flat: &mut Flat,
    ) {
        let (axes, half) = (self.shape.axes_array(), self.shape.half_size);
        let moved = (self.way * share).as_dvec3();
        let mut polygon = Polygon::of(facet.corners.map(|corner| corner - moved));
        for other in (0..3).filter(|&other| other != rank) {
            let (axis, half) = (axes[other].as_dvec3(), f64::from(half[other]));
            polygon = polygon.cut(|corner| half - axis.dot(corner));
            polygon = polygon.cut(|corner| half + axis.dot(corner));
        }
        for &corner in polygon.corners() {
            let corner = (corner + moved).as_vec3();
            let gap = -half[rank] - normal.dot(corner);
            flat.add(corner + normal * (0.5 * gap), gap.max(deepest), self.reach);
        }
    }

    /// Halfway between the edge of the box along this axis and a side of a triangle, which look at each other along `normal`, at this share of the way.
    fn cross(&self, along: usize, side: &Side, normal: Vec3, share: f32) -> Vec3 {
        let (axes, half) = (self.shape.axes_array(), self.shape.half_size);
        let mut middle = Vec3::ZERO;
        for (rank, &axis) in axes.iter().enumerate() {
            if rank != along {
                let towards = if axis.dot(normal) > 0.0 { -1.0 } else { 1.0 };
                middle += axis * (towards * half[rank]);
            }
        }
        let edge = axes[along];
        let apart = side.foot - (middle + self.way * share);
        let cosine = edge.dot(side.along);
        let square_sine = (1.0 - cosine * cosine).max(PARALLEL * PARALLEL);
        let (a, b) = (apart.dot(edge), apart.dot(side.along));
        let on_edge = ((a - b * cosine) / square_sine).clamp(-half[along], half[along]);
        let on_side = (on_edge * cosine - b).clamp(side.ends[0], side.ends[1]);
        (middle + edge * on_edge + side.at(on_side) - self.way * share) * 0.5
    }

    /// From the centre of what is round to an end of its core.
    fn half(&self) -> Vec3 {
        self.shape.axes.y_axis * self.shape.half_size.y
    }

    fn core(&self) -> Core<'_> {
        let half = self.half();
        Core {
            built: self.built,
            half,
            window: half.length() + self.shape.radius + self.reach + self.way.length(),
        }
    }

    /// Where a ball or a capsule touches this triangle, or is about to.
    pub fn round_on(&self, facet: &Facet) -> Option<(Touching, OnCore)> {
        let (half, radius) = (self.half(), self.shape.radius);
        let tall = facet.normal.dot(half).abs();
        let highest = facet.height + tall;
        if facet.height - tall - radius > self.reach || highest < -radius {
            return None;
        }
        let core = self.core();
        let gap_of = |facing: &Facing, share: f32| {
            let centre = self.way * share - facing.on;
            facing.normal.dot(centre) - facing.normal.dot(half).abs() - radius
        };
        let facing = foreseen(
            |share| core.facing(facet, self.way * share, radius),
            gap_of,
            Facing::is_across,
            radius,
            self.way.length(),
            self.reach,
        )?;
        let normal = facing.normal;
        if !facing.is_across()
            && !self
                .built
                .pushes(facet.index, facing.against, normal.as_dvec3())
        {
            return None;
        }
        let share = touching(gap_of(&facing, 0.0), gap_of(&facing, 1.0));
        let moved = self.way * share;
        let mut points = [None; 2];
        let mut add = |place: usize, along: f32| {
            let gap = normal.dot(half * along - facing.on) - radius;
            let touch = gap + normal.dot(moved);
            points[place] = (gap <= self.reach).then(|| {
                let at = half * along - normal * (radius + 0.5 * touch);
                (along, Point { at, gap })
            });
        };
        let along = if self.shape.is_ball() || half.dot(normal).abs() > ALONG * half.length() {
            None
        } else if facing.is_across() {
            core.over(facet, moved)
        } else {
            core.beside(facet, &facing, moved)
        };
        if let Some((low, high)) = along {
            add(0, low);
            add(1, high);
        } else {
            let along = end(half, -normal, facing.along);
            let is_ball = self.shape.is_ball();
            add(if is_ball { 0 } else { half_of(along) }, along);
        }
        points.iter().any(Option::is_some).then_some((
            Touching {
                normal,
                is_across: facing.is_across(),
                is_behind: highest < 0.0,
            },
            points,
        ))
    }

    /// As [`box_over`](Self::box_over), for a ball or a capsule: this one may also touch it by an end, and come down on it by the other.
    pub fn round_over(&self, facet: &Facet) -> Option<(Touching, OnCore)> {
        let (half, radius) = (self.half(), self.shape.radius);
        let (low, high) = self.core().over(facet, Vec3::ZERO)?;
        let point = |along: f32| {
            let lowest = half * along - facet.normal * radius;
            self.stays_over(facet, lowest).then(|| {
                let gap = facet.over(lowest);
                let at = lowest - facet.normal * (0.5 * gap);
                (along, Point { at, gap })
            })
        };
        let points = [point(low), point(high)];
        let any = points.iter().any(Option::is_some);
        any.then_some((Touching::over(facet), points))
    }

    /// How deep, in metres, a shape is in what it slides over without stopping, as between two boxes.
    fn step(&self) -> f32 {
        let half = self.shape.half_size;
        let least = if self.shape.radius > 0.0 {
            self.shape.radius
        } else {
            half.min_element()
        };
        STEP.min(0.1 * least)
    }

    /// Whether this place of the shape, which is over a triangle, is one by which it holds the shape from turning into the ground. Not if its way takes it past a crest, and into a
    /// plane that is no longer the ground's.
    fn stays_over(&self, facet: &Facet, place: Vec3) -> bool {
        let (gap, step) = (facet.over(place), self.step());
        let is_clear = gap + facet.normal.dot(self.way) > -step;
        (-step..=self.turns).contains(&gap) && (is_clear || self.goes_on(facet, place + self.way))
    }

    /// Whether the ground is still at the height of the plane of this triangle, or over it, on the way from over it to that place: by what is beside it there.
    fn goes_on(&self, facet: &Facet, place: Vec3) -> bool {
        let past = facet.sides.map(|side| side.out.dot(place) - side.beyond);
        let mut side = 0;
        for rank in 1..3 {
            if past[rank] > past[side] {
                side = rank;
            }
        }
        if past[side] <= SHARED {
            return true;
        }
        let Some(beside) = self.built.beside(facet.index, side) else {
            return false;
        };
        let from = self.built.corners(facet.index)[side].as_dvec3();
        let under = -facet.normal.as_dvec3();
        let others = self.built.corners(beside);
        !others.iter().any(|to| rises(under, from, to.as_dvec3()))
    }
}

/// The middle of a round shape: a segment, or a point.
struct Core<'a> {
    built: &'a Built,
    /// From its centre to an end.
    half: Vec3,
    /// How far from the centre a place may be and matter within the step.
    window: f32,
}

/// The direction in which a triangle pushes a core.
#[derive(Clone, Copy, Debug)]
struct Facing {
    /// Out of the ground.
    normal: Vec3,
    /// Where on the core, from −1 to 1, it is pushed.
    along: f32,
    /// The place of the triangle that pushes it.
    on: Vec3,
    against: On,
}

impl Facing {
    fn is_across(&self) -> bool {
        matches!(self.against, On::Face)
    }
}

impl Core<'_> {
    /// How this triangle pushes the core out, `radius` around it, its centre being moved so.
    fn facing(&self, facet: &Facet, moved: Vec3, radius: f32) -> Facing {
        if self.half != Vec3::ZERO && self.goes_through(facet, moved) {
            return self.crossing(facet, moved);
        }
        let across = |along: f32| facet.facing_across(moved, self.half, along);
        // The nearest of the core and the triangle: an end of the core over the triangle, or one of its sides.
        let (mut least, mut best) = (f32::INFINITY, None);
        let ends: &[f32] = if self.half == Vec3::ZERO {
            &[0.0]
        } else {
            &[-1.0, 1.0]
        };
        for &along in ends {
            let at = moved + self.half * along;
            let (on, is_across) = facet.nearest(at);
            if is_across {
                let over = facet.over(at);
                if over <= 0.0 {
                    // One that began behind it, by more than a radius, is on another side of the ground.
                    if facet.over(self.half * along) > -radius {
                        return self.crossing(facet, moved);
                    }
                } else if over < least {
                    (least, best) = (over, Some((along, on, On::Face)));
                }
            }
        }
        for (rank, side) in facet.sides.iter().enumerate() {
            // One that is all past the window is seen at its end, farther than what is looked for.
            let [from, to] = side.ends.map(|end| end.clamp(-self.window, self.window));
            let (middle, half) = (side.at(0.5 * (from + to)), side.along * (0.5 * (to - from)));
            let (along, on) = nearest(self.half, half, middle - moved);
            let place = middle + half * on;
            let distance = (moved + self.half * along).distance(place);
            if distance < least {
                let against = if on <= -1.0 && from == side.ends[0] {
                    On::Corner(rank)
                } else if on >= 1.0 && to == side.ends[1] {
                    On::Corner((rank + 1) % 3)
                } else {
                    On::Side(rank)
                };
                (least, best) = (distance, Some((along, place, against)));
            }
        }
        let Some((along, on, against)) = best else {
            return self.crossing(facet, moved);
        };
        let apart = moved + self.half * along - on;
        // Right on a side, or leaning from it by a hair, it is on the triangle; not a rod whose other end is past the side, and under the plane.
        if matches!(against, On::Face) || least <= CROSSED * radius {
            return across(along);
        }
        let normal = apart / least;
        let lies = self.half.dot(facet.normal).abs() <= ALONG * self.half.length();
        if lies
            && normal.dot(facet.normal) > 0.0
            && normal.cross(facet.normal).length_squared() < ALONG * ALONG
        {
            return across(along);
        }
        Facing {
            normal,
            along,
            on,
            against,
        }
    }

    /// As [`facing`](Self::facing), for a core that goes through the triangle or is behind it: the direction in which it is the least deep, across it, or across one of its
    /// sides, a crest, and the core.
    fn crossing(&self, facet: &Facet, moved: Vec3) -> Facing {
        let mut best = facet.facing_across(moved, self.half, end(self.half, -facet.normal, 0.0));
        let mut widest = facet.over(moved) - facet.normal.dot(self.half).abs() + PREFERENCE;
        for (rank, side) in facet.sides.iter().enumerate() {
            let across = side.along.cross(self.half);
            let length = across.length();
            if length <= PARALLEL * self.half.length() {
                continue;
            }
            let normal = across * (facet.normal.dot(across).signum() / length);
            let gap = normal.dot(moved - side.foot);
            let against = On::Side(rank);
            if gap > widest && self.built.pushes(facet.index, against, normal.as_dvec3()) {
                widest = gap;
                let (along, on) = nearest(self.half, side.along * self.window, side.foot - moved);
                best = Facing {
                    normal,
                    along,
                    on: side.at(on * self.window),
                    against,
                };
            }
        }
        best
    }

    /// Whether the core, moved so, goes through the triangle.
    fn goes_through(&self, facet: &Facet, moved: Vec3) -> bool {
        let (one, other) = (facet.over(moved - self.half), facet.over(moved + self.half));
        if (one > 0.0) == (other > 0.0) {
            return false;
        }
        let at = moved + self.half * ((one + other) / (one - other));
        let is_within = |side: &Side| side.out.dot(at) <= side.beyond;
        facet.sides.iter().all(is_within)
    }

    /// The part of the core, moved so, from −1 to 1, that is over the triangle.
    fn over(&self, facet: &Facet, moved: Vec3) -> Option<(f32, f32)> {
        let past = facet.sides.map(|side| (side.out, side.beyond + SHARED));
        self.within(&past, moved)
    }

    /// The part of the core, moved so, that goes along the side that pushes it.
    fn beside(&self, facet: &Facet, facing: &Facing, moved: Vec3) -> Option<(f32, f32)> {
        let On::Side(rank) = facing.against else {
            return None;
        };
        let (side, half) = (&facet.sides[rank], self.half);
        if half.cross(side.along).length_squared() > ALONG * ALONG * half.length_squared() {
            return None;
        }
        let foot = side.along.dot(side.foot);
        let past = [
            (side.along, foot + side.ends[1]),
            (-side.along, -(foot + side.ends[0])),
        ];
        self.within(&past, moved)
    }

    /// The part of the core, moved so, that goes along none of these directions farther than that.
    fn within(&self, past: &[(Vec3, f32)], moved: Vec3) -> Option<(f32, f32)> {
        let (mut low, mut high) = (-1.0_f32, 1.0_f32);
        for (out, beyond) in past {
            let (slope, left) = (out.dot(self.half), beyond - out.dot(moved));
            if slope > 0.0 {
                high = high.min(left / slope);
            } else if slope < 0.0 {
                low = low.max(left / slope);
            } else if left < 0.0 {
                return None;
            }
        }
        (low <= high).then_some((low, high))
    }
}
