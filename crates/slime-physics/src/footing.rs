//! What holds bodies on grounds.
//!
//! A body touches a ground by many triangles at once, and by others at each step: no pair of a body and of a triangle lasts, as that of two shapes does. So where a body stands is
//! found again at each step, from its shapes and from the ground alone. What it is held by along one direction, whatever the triangles and the parts of
//! the body, is one *footing*, solved as one contact, or as two where four points do not hold it. A footing takes over what the last step's pushed, by its direction and by where its points are.
//!
//! Two triangles that go on one from the other are then one floor for what slides from the first to the second.

use slime_math::{DVec3, Mat3, Vec3};
use slime_tasks::Team;

use crate::bearing::{Pressing, Struck};
use crate::body::Surface;
use crate::bounds::Bounds;
use crate::collide::{
    Chosen, Flat, HOLD_SEVERAL, PREFERENCE, Point, Turned, Whole, holding_on_ground,
};
use crate::contact::{Contact, Hold, Kind, Link, WALL};
use crate::facet::{Facet, Hulled, Laying, Mover, Touching};
use crate::faceted::{Faceted, Shown};
use crate::hash::Hash;
use crate::joined::{SAME_WAY, pushed};
use crate::near::{NOWHERE, Placed, REACH};
use crate::round::half_of;
use crate::state::State;
use crate::step::{BLOCK, Met, farther, reach_of};
use crate::triangles::{Corners, around};
use crate::walls::Walls;

/// How many footings a part has at most: those that it is the nearest to. A shape has six faces, and is wedged by a few edges more.
const MOST: usize = 16;

/// The cosine of the angle, some 25 degrees, that the ground under a body may turn by within a step and still be the one that held it.
const STILL: f32 = 0.9;

/// What holds a body on grounds along one direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Footing {
    /// The part that its points are told from, and the rank of a ground that it is on, as [`Contact::other`] tells a wall.
    pub contact: Contact,
    /// Out of the ground.
    pub normal: Vec3,
}

impl Footing {
    pub fn write(&self, hash: &mut Hash) {
        let Self { contact, normal } = self;
        contact.write(hash);
        hash.vector(*normal);
    }
}

/// The footings of some bodies, in the order of the ranks of these, each with what is met there and what it is between.
#[derive(Debug, Default)]
pub(crate) struct Found {
    pub footings: Vec<Footing>,
    pub met: Vec<Option<Met>>,
    pub links: Vec<Link>,
    /// For each of the bodies, how far the centre of any of its parts may go, in metres, and be in no ground.
    pub clear: Vec<f32>,
}

/// What finds the footings, made again at each step.
#[derive(Debug, Default)]
pub(crate) struct Footings {
    /// By rank of body, where its footings of the last step begin and end.
    before: Vec<(u32, u32)>,
}

impl Footings {
    /// Finds where the bodies stand on the grounds of these walls, by blocks of them.
    pub fn find(
        &mut self,
        team: &Team,
        state: &State,
        walls: &Walls,
        placed: &[Placed],
        inverse_inertias: &[Mat3],
    ) -> Vec<Found> {
        self.before.clear();
        self.before.resize(state.poses.len(), (0, 0));
        for (rank, footing) in (0..).zip(&state.footings) {
            let part = state.parts.rank(footing.contact.part);
            let body = placed[part].body as usize;
            // Those of a body follow each other.
            let (begin, end) = &mut self.before[body];
            if *begin == *end {
                *begin = rank;
            }
            *end = rank + 1;
        }
        team.map(self.before.chunks(BLOCK).enumerate(), |(block, before)| {
            let mut standing = Standing::default();
            for (body, &(begin, end)) in (block * BLOCK..).zip(before) {
                let before = &state.footings[begin as usize..end as usize];
                standing.stand(body, before, state, walls, (placed, inverse_inertias));
            }
            standing.found
        })
    }
}

/// Where a body is held along one direction, by any count of points.
#[derive(Clone, Copy, Debug)]
struct Along {
    /// The rank of the first part that is.
    part: usize,
    ground: u32,
    kind: Kind,
    surface: Surface,
    normal: Vec3,
    /// The least of its gaps, without end if it has no point.
    gap: f32,
}

/// A point of an [`Along`], which it names by its rank.
#[derive(Clone, Copy, Debug)]
struct Held {
    along: usize,
    /// From the centre of that one's part.
    point: Point,
    /// Where it is along a capsule, from −1 to 1.
    on_core: f32,
}

/// What looks for the footings of bodies, one after the other.
#[derive(Default)]
struct Standing {
    found: Found,
    grounds: Vec<u32>,
    near: Vec<(u32, Corners)>,
    flat: Flat,
    /// Of a hull, along the axes of the ground being looked at.
    seen: Faceted,
    laying: Laying,
    alongs: Vec<Along>,
    points: Vec<Held>,
    /// Of the footing being made, as [`holding_on_ground`] and [`pushed`] take them.
    together: Vec<Point>,
    before: Vec<Vec3>,
    pushes: Vec<f32>,
    kept: Vec<usize>,
    /// Of the body being looked at, as [`Found::clear`].
    clear: f32,
}

impl Standing {
    /// Adds the footings of the body of this rank, which had those `before`.
    fn stand(
        &mut self,
        body: usize,
        before: &[Footing],
        state: &State,
        walls: &Walls,
        (placed, inverse_inertias): (&[Placed], &[Mat3]),
    ) {
        self.alongs.clear();
        self.points.clear();
        self.clear = f32::INFINITY;
        for part in state.parts_of(body) {
            let first = self.alongs.len();
            // What is not near the shape is farther from its centre than it is thin.
            let solid = state.pieces[part].part.shape.solid();
            let thinnest = solid.map_or(placed[part].shape.thinnest(), |solid| solid.thinnest);
            self.clear = self.clear.min(thinnest);
            self.touch(part, state, walls, &placed[part]);
            self.leave_least(first);
        }
        self.found.clear.push(self.clear);
        if self.alongs.is_empty() {
            return;
        }
        self.join(placed);
        self.points.sort_by_key(|held| held.along);
        // Each of the last step goes on in the one whose direction is the nearest to its own.
        let mut goes_on = Vec::with_capacity(before.len());
        for footing in before {
            let part = state.parts.rank(footing.contact.part);
            let kind = Kind::on_ground(&placed[part].shape);
            let mut best = (STILL, None);
            for (rank, along) in self.alongs.iter().enumerate() {
                let is_same = along.gap < f32::INFINITY
                    && along.kind == kind
                    && (kind == Kind::Flat || along.part == part);
                let cosine = along.normal.dot(footing.normal);
                if is_same && cosine > best.0 {
                    best = (cosine, Some(rank));
                }
            }
            goes_on.push(best.1);
        }
        let mut begin = 0;
        for rank in 0..self.alongs.len() {
            let count = self.points[begin..]
                .iter()
                .take_while(|held| held.along == rank)
                .count();
            let those = begin..begin + count;
            begin += count;
            let before = before
                .iter()
                .zip(&goes_on)
                .filter(|(_, on)| **on == Some(rank))
                .map(|(footing, _)| &footing.contact);
            if self.alongs[rank].kind == Kind::Flat {
                self.lay(rank, those, before, state, (placed, inverse_inertias));
            } else {
                self.roll(rank, those, before, state, placed);
            }
        }
    }

    /// Finds how a part touches the triangles near it: an [`Along`] for each direction.
    fn touch(&mut self, part: usize, state: &State, walls: &Walls, here: &Placed) {
        let body = here.body as usize;
        let velocity = state.velocities[body].linear;
        let centre = state.poses[body].position + here.arm.as_dvec3();
        let way = velocity * state.duration;
        let fall = state.pull.as_dvec3() * (0.5 * state.duration * state.duration);
        let solid = state.pieces[part].part.shape.solid();
        let near = |centre: DVec3, turned: &Turned, way: DVec3, fall: DVec3| {
            Bounds::around(centre, Whole { turned, solid })
                .swept(way)
                .swept(fall)
                .grown(f64::from(REACH + here.turn))
        };
        self.grounds.clear();
        let grounds = &mut self.grounds;
        walls
            .ground_tree()
            .overlapping(&near(centre, &here.shape, way, fall), |ground| {
                grounds.push(ground);
            });
        // In their order, not in that of the tree.
        self.grounds.sort_unstable();
        let reach = reach_of(state, velocity, here.turn);
        let first = self.alongs.len();
        for place in 0..self.grounds.len() {
            let ground = self.grounds[place];
            let laid = &walls.grounds()[ground as usize];
            let own = laid.axes.transpose();
            let centre = own * (centre - laid.position);
            let shape = Turned {
                axes: (own * here.shape.axes.as_dmat3()).as_mat3(),
                ..here.shape
            };
            let bounds = near(centre, &shape, own * way, own * fall);
            self.near.clear();
            let built = laid.built();
            built.tree().overlapping(&bounds, |held| {
                built.each_in(held, |index, corners| {
                    if around(&corners).overlaps(&bounds) {
                        self.near.push((index, corners));
                    }
                });
            });
            self.near.sort_unstable_by_key(|(index, _)| *index);
            let whole = Whole {
                turned: &shape,
                solid,
            };
            // Taken out while the rest is written in.
            let mut seen = std::mem::take(&mut self.seen);
            let hull = whole.solid.map(|solid| {
                seen.see(Shown::new(whole), &shape.axes, Vec3::ZERO);
                Hulled { solid, seen: &seen }
            });
            let mover = Mover {
                built,
                shape,
                hull,
                way: (own * farther(way.as_vec3(), here.way).as_dvec3()).as_vec3(),
                reach,
                turns: 2.0 * (reach - REACH),
            };
            let any = Along {
                part,
                ground,
                kind: Kind::on_ground(&here.shape),
                surface: state.pieces[part].part.surface.meet(&laid.surface),
                normal: Vec3::ZERO,
                gap: f32::INFINITY,
            };
            self.meet(&mover, centre, &laid.axes.as_mat3(), any, first);
            self.seen = seen;
        }
    }

    /// Finds how a shape touches the triangles that are near, of one ground turned along `axes`, from which its centre is there. What it is along each
    /// direction is as `any` says, and one with those of the same part, from `first` on.
    fn meet(&mut self, mover: &Mover, centre: DVec3, axes: &Mat3, any: Along, first: usize) {
        for (index, corners) in &self.near {
            let facet = Facet::new(*index, corners, centre);
            self.clear = self.clear.min(facet.height().abs());
            let of = |touching: Touching| Along {
                normal: *axes * touching.normal,
                ..any
            };
            let mut hold = |touching: Touching, points: &mut dyn Iterator<Item = (f32, Point)>| {
                let along = same_way(&mut self.alongs, first, of(touching));
                for (on_core, Point { at, gap }) in points {
                    let at = *axes * at;
                    self.points.push(Held {
                        along,
                        point: Point { at, gap },
                        on_core,
                    });
                    let least = &mut self.alongs[along].gap;
                    *least = least.min(gap);
                }
            };
            if any.kind == Kind::Flat {
                let Some(lies) = mover.lies(&facet) else {
                    continue;
                };
                let on = mover.flat_on(&facet, lies, &mut self.laying, &mut self.flat);
                if let Some(on) = on {
                    hold(
                        on,
                        &mut self.flat.points().iter().map(|&point| (0.0, point)),
                    );
                }
                if on.is_none_or(|on| !on.is_across)
                    && let Some(over) =
                        mover.flat_over(&facet, lies, &mut self.laying, &mut self.flat)
                {
                    hold(
                        over,
                        &mut self.flat.points().iter().map(|&point| (0.0, point)),
                    );
                }
            } else {
                let on = mover.round_on(&facet);
                if let Some((on, points)) = on {
                    hold(on, &mut points.into_iter().flatten());
                }
                if (on.is_none() || any.kind == Kind::Long)
                    && let Some((over, points)) = mover.round_over(&facet)
                {
                    hold(over, &mut points.into_iter().flatten());
                }
            }
        }
    }

    /// Of what was found from `first` on, all of one part, keeps the [`MOST`] that it is the deepest in.
    fn leave_least(&mut self, first: usize) {
        let its = &self.alongs[first..];
        if its.len() <= MOST {
            return;
        }
        let mut order: Vec<usize> = (0..its.len()).collect();
        order.sort_by(|&one, &other| its[one].gap.total_cmp(&its[other].gap));
        let mut stays = vec![true; its.len()];
        for &rank in &order[MOST..] {
            stays[rank] = false;
        }
        let mut left = first;
        let places: Vec<Option<usize>> = stays
            .iter()
            .map(|&stays| {
                left += usize::from(stays);
                stays.then(|| left - 1)
            })
            .collect();
        let mut rank = 0..;
        self.alongs.retain(|_| {
            let rank = rank.next().unwrap_or(0);
            rank < first || stays[rank - first]
        });
        self.points.retain_mut(|held| {
            if held.along < first {
                return true;
            }
            let place = places[held.along - first];
            held.along = place.unwrap_or(held.along);
            place.is_some()
        });
    }

    /// Makes one of the directions that are the same, of the boxes of a body.
    fn join(&mut self, placed: &[Placed]) {
        for rank in 1..self.alongs.len() {
            let its = self.alongs[rank];
            if its.kind != Kind::Flat {
                continue;
            }
            let Some(first) = self.alongs[..rank].iter().position(|other| {
                other.part != its.part && other.gap < f32::INFINITY && is_one(other, &its)
            }) else {
                continue;
            };
            let to_first = placed[its.part].arm - placed[self.alongs[first].part].arm;
            self.alongs[first].gap = self.alongs[first].gap.min(its.gap);
            self.alongs[rank].gap = f32::INFINITY;
            for held in &mut self.points {
                if held.along == rank {
                    held.along = first;
                    held.point.at += to_first;
                }
            }
        }
    }

    /// Adds the footing of boxes along this direction, by those of its points, or two.
    fn lay<'a>(
        &mut self,
        rank: usize,
        points: std::ops::Range<usize>,
        before: impl Iterator<Item = &'a Contact>,
        state: &State,
        (placed, inverse_inertias): (&[Placed], &[Mat3]),
    ) {
        if points.is_empty() {
            return;
        }
        let along = self.alongs[rank];
        let here = &placed[along.part];
        self.together.clear();
        let points = &self.points[points];
        self.together.extend(points.iter().map(|held| held.point));
        self.before.clear();
        self.pushes.clear();
        let (mut hold, mut usual) = (Hold::default(), Hold::default());
        for contact in before {
            let its = &placed[state.parts.rank(contact.part)];
            for touch in contact.touches.iter().filter(|touch| touch.touched) {
                self.before
                    .push(its.shape.axes * touch.at + (its.arm - here.arm));
                self.pushes.push(touch.push);
            }
            hold = hold.and(contact.hold);
            usual = usual.and(contact.usual);
        }
        let body = here.body as usize;
        let (up, axes) = (-along.normal, &here.shape.axes);
        if state.pieces[along.part].part.shape.solid().is_some() {
            let struck = Struck::body(state, body, inverse_inertias, here.arm);
            let pressing = Pressing {
                bodies: [struck, Struck::wall()],
                seconds: state.duration as f32,
                reach: reach_of(state, state.velocities[body].linear, here.turn),
            };
            let before = self.before.iter().copied();
            let held: Chosen<HOLD_SEVERAL> = pressing.hold(&self.together, before, up, axes);
            self.kept.clear();
            self.kept.extend(held.ranks());
        } else {
            holding_on_ground(&self.together, &self.before, up, axes, &mut self.kept);
        }
        let points = pushed(
            &self.together,
            &self.kept,
            &mut self.before,
            &mut self.pushes,
        );
        let all: f32 = points.iter().flatten().map(|(_, push)| push).sum();
        // If they are two, each has one point of two, so that both hold everywhere.
        let count = self.kept.len().div_ceil(4);
        for solved in 0..count {
            let mut its = [None; 4];
            for (place, rank) in (solved..HOLD_SEVERAL).step_by(count).take(4).enumerate() {
                its[place] = points[rank];
            }
            let pushes: f32 = its.iter().flatten().map(|(_, push)| push).sum();
            let share = if all > 0.0 {
                pushes / all
            } else {
                f32::from(u8::from(solved == 0))
            };
            let contact = Contact {
                hold: hold.share(share),
                usual: usual.share(share),
                ..Contact::new(state.parts.slot(along.part), along.ground | WALL)
            };
            self.add(&along, contact, its, here);
        }
    }

    /// Adds the footing of what is round along this direction, by those of its points.
    fn roll<'a>(
        &mut self,
        rank: usize,
        points: std::ops::Range<usize>,
        before: impl Iterator<Item = &'a Contact>,
        state: &State,
        placed: &[Placed],
    ) {
        let along = self.alongs[rank];
        let mut contact = Contact::new(state.parts.slot(along.part), along.ground | WALL);
        let mut pushes = [0.0; 2];
        for its in before {
            for (push, touch) in pushes.iter_mut().zip(&its.touches) {
                *push += touch.push;
            }
            contact.hold = contact.hold.and(its.hold);
            contact.usual = contact.usual.and(its.usual);
            contact.rolling += its.rolling;
        }
        let mut its = [None; 4];
        let bearing = rolling_on(&self.points[points], along.kind);
        for (place, point) in bearing.into_iter().enumerate() {
            its[place] = point.map(|point| (point, pushes[place]));
        }
        self.add(&along, contact, its, &placed[along.part]);
    }

    fn add(
        &mut self,
        along: &Along,
        contact: Contact,
        points: [Option<(Point, f32)>; 4],
        here: &Placed,
    ) {
        self.found.footings.push(Footing {
            contact,
            normal: along.normal,
        });
        self.found.met.push(Some(Met {
            normal: -along.normal,
            points,
            offset: Vec3::ZERO,
            arms: [here.arm, NOWHERE],
            surface: along.surface,
            radius: here.shape.radius,
        }));
        self.found.links.push(Link {
            body: here.body,
            other: None,
            kind: along.kind,
        });
    }
}

/// Whether two hold boxes of one body along the same direction, and alike.
fn is_one(one: &Along, other: &Along) -> bool {
    one.kind == other.kind
        && one.surface == other.surface
        && one.normal.dot(other.normal) > SAME_WAY
}

/// The rank of the one from `first` on, all of one part, that is one with this, which is added if there is none.
fn same_way(alongs: &mut Vec<Along>, first: usize, along: Along) -> usize {
    let found = alongs[first..].iter().position(|its| is_one(its, &along));
    found.map_or_else(
        || {
            alongs.push(along);
            alongs.len() - 1
        },
        |found| first + found,
    )
}

/// The points that hold what is round, of these: one for a ball, two at most for a capsule, each in the place of its half.
fn rolling_on(points: &[Held], kind: Kind) -> [Option<Point>; 2] {
    let by = |is_better: fn(&Held, &Held) -> bool| {
        points
            .iter()
            .reduce(|best, held| if is_better(held, best) { held } else { best })
    };
    let Some(deepest) = by(|one, other| one.point.gap < other.point.gap) else {
        return [None; 2];
    };
    if kind == Kind::Ball {
        return [Some(deepest.point), None];
    }
    let (Some(mut low), Some(mut high)) = (
        by(|one, other| one.on_core < other.on_core),
        by(|one, other| one.on_core > other.on_core),
    ) else {
        return [None; 2];
    };
    // A bump between the two may be what bears it.
    if deepest.point.gap < low.point.gap.min(high.point.gap) - PREFERENCE {
        if low.point.gap < high.point.gap {
            high = deepest;
        } else {
            low = deepest;
        }
    }
    if high.on_core - low.on_core > SAME_PLACE {
        return [Some(low.point), Some(high.point)];
    }
    let mut points = [None; 2];
    points[half_of(deepest.on_core)] = Some(deepest.point);
    points
}

/// How far apart, as a share of half a capsule, two places are that are not the same.
const SAME_PLACE: f32 = 1e-3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rod_is_borne_by_a_bump_that_is_nearer_than_its_ends() {
        let held = |(on_core, gap): (f32, f32)| Held {
            along: 0,
            point: Point {
                at: Vec3::X * on_core,
                gap,
            },
            on_core,
        };
        let borne = |points: &[(f32, f32)], kind| {
            let points: Vec<Held> = points.iter().copied().map(held).collect();
            rolling_on(&points, kind).map(|point| point.map(|point| point.at.x))
        };
        // The bump takes the place of the end that is the farthest.
        let bump = [(-1.0, 0.01), (0.2, -0.001), (1.0, 0.012)];
        assert_eq!(borne(&bump, Kind::Long), [Some(-1.0), Some(0.2)]);
        let level = [(-1.0, 0.0), (0.2, 0.0), (1.0, 0.0)];
        assert_eq!(borne(&level, Kind::Long), [Some(-1.0), Some(1.0)]);
        assert_eq!(borne(&bump, Kind::Ball), [Some(0.2), None]);
        // One place alone is in the half that it is on.
        assert_eq!(borne(&[(0.2, 0.0)], Kind::Long), [None, Some(0.2)]);
        assert_eq!(borne(&[], Kind::Long), [None; 2]);
    }
}
