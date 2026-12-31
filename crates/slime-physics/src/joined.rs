//! The parts of two bodies that touch by the same two flat faces, joined in one contact.
//!
//! A crate cut in eight lies on the ground by four boxes. Were each held apart, by what presses it alone, a pile of such crates would never be still, and
//! one that slides would go farther than the crate whole. So those that are level are solved as one contact, of up to four points among all of theirs, as
//! Jolt does ("manifold reduction"). Each keeps its share of what held them all, from which they are joined again at the next step.

use slime_math::Vec3;

use crate::body::Surface;
use crate::collide::{Flat, Point, Turned, four_of, widest_of_several};
use crate::contact::{Contact, Link, Touch};
use crate::near::{Other, Placed};
use crate::step::{Met, again, pushed};

/// How far from each other, in metres, two faces of a body may be and be level.
const LEVEL: f32 = 0.001;

/// The cosine of the angle, half a degree, between two directions that are the same.
const SAME_WAY: f32 = 0.999_96;

/// The rank of no contact.
const NONE: u32 = u32::MAX;

/// A contact of two boxes, one of which is not alone in its body: others may touch by the same faces.
#[derive(Clone, Debug)]
struct Alongside {
    /// The rank of the contact in its block.
    contact: u32,
    /// The rank of its part.
    part: u32,
    /// The rank, among the [`Alongside`], of the first that it is one contact with: its own if there is none before it.
    first: u32,
    normal: Vec3,
    /// Where its points begin and end among all of theirs.
    points: (u32, u32),
    /// The face of each that looks at the other.
    faces: [Face; 2],
    surface: Surface,
    /// As [`Met`]'s.
    offset: Vec3,
    arms: [Vec3; 2],
}

/// A flat face of a body: its direction, and how far along it from the body's centre of mass.
#[derive(Clone, Copy, Debug)]
struct Face {
    normal: Vec3,
    height: f32,
}

impl Face {
    /// That of a box, whose centre is `arm` from its body's, which looks the most `towards` there.
    fn of(shape: &Turned, arm: Vec3, towards: Vec3) -> Self {
        let along = shape.axes.transpose() * towards;
        let axis = along.abs().max_position();
        let normal = shape.axis(axis) * along[axis].signum();
        Self {
            normal,
            height: normal.dot(arm) + shape.half_size[axis],
        }
    }

    fn is_level_with(&self, other: &Self) -> bool {
        self.normal.dot(other.normal) > SAME_WAY && (self.height - other.height).abs() < LEVEL
    }
}

impl Alongside {
    /// Whether it is one contact with `other`, of the same two bodies.
    fn joins(&self, other: &Self) -> bool {
        self.surface == other.surface
            && self.normal.dot(other.normal) > SAME_WAY
            && self.faces[0].is_level_with(&other.faces[0])
            && self.faces[1].is_level_with(&other.faces[1])
    }
}

/// The contacts between the same two bodies, found one after the other, which may be one.
#[derive(Debug, Default)]
pub(crate) struct Several {
    link: Link,
    /// The rank of the wall, if the other is one: a link does not say which.
    wall: Option<u32>,
    alongside: Vec<Alongside>,
    /// Those of each, from the centre of its own part.
    points: Vec<Point>,
    /// Those of the ones being joined, from the centre of the first's part, and the contact of each.
    together: Vec<Point>,
    owners: Vec<u32>,
}

/// A block of contacts, and what is met at each.
pub(crate) struct Block<'a> {
    pub contacts: &'a mut [Contact],
    pub met: &'a mut [Option<Met>],
    /// By rank of part.
    pub placed: &'a [Placed],
}

/// Several contacts solved as one, that of the first. All are of one block, and known by their ranks in it.
#[derive(Clone, Debug)]
pub(crate) struct Patch {
    first: u32,
    /// By point of the first's, the contact that has it, or [`NONE`].
    of: [u32; 4],
}

impl Several {
    /// Whether there are some, and they are between others than this contact is.
    pub fn are_others(&self, link: &Link, wall: Option<u32>) -> bool {
        !self.alongside.is_empty() && (self.link, self.wall) != (*link, wall)
    }

    /// Adds the contact of this rank in its block, whose part is of that one: two boxes that touch so.
    pub fn add(
        &mut self,
        (rank, part): (usize, usize),
        (link, wall): (Link, Option<u32>),
        here: &Placed,
        other: &Other,
        flat: &Flat,
        surface: Surface,
    ) {
        let arms = [here.arm, other.arm()];
        let begin = self.points.len() as u32;
        self.points.extend_from_slice(flat.points());
        (self.link, self.wall) = (link, wall);
        self.alongside.push(Alongside {
            contact: rank as u32,
            part: part as u32,
            first: NONE,
            normal: flat.normal,
            points: (begin, self.points.len() as u32),
            faces: [
                Face::of(&here.shape, arms[0], flat.normal),
                Face::of(&other.shape, arms[1], -flat.normal),
            ],
            surface,
            offset: other.offset,
            arms,
        });
    }

    /// Writes in the block what is met at each, those that are one joined: the first of them has what they all have, and the others are not there.
    /// Adds the contacts that are there to `links`, in no order, and those joined to `patches`. None is left here.
    pub fn join(
        &mut self,
        block: &mut Block,
        links: &mut Vec<(u32, Link)>,
        patches: &mut Vec<Patch>,
    ) {
        for first in 0..self.alongside.len() {
            if self.alongside[first].first != NONE {
                continue;
            }
            let (before, after) = self.alongside.split_at_mut(first + 1);
            let its = &before[first];
            let mut joined = false;
            for other in after {
                if other.first == NONE && its.joins(other) {
                    other.first = first as u32;
                    joined = true;
                }
            }
            self.alongside[first].first = first as u32;
            let patch = if joined {
                let patch = self.gather(first, block);
                patches.push(patch.clone());
                patch.first
            } else {
                let its = &self.alongside[first];
                let (begin, end) = its.points;
                let points = &self.points[begin as usize..end as usize];
                block.met[its.contact as usize] = Some(Met::flat(
                    &block.contacts[its.contact as usize],
                    &block.placed[its.part as usize].shape.axes,
                    (its.normal, points),
                    its.offset,
                    its.arms,
                    its.surface,
                ));
                its.contact
            };
            links.push((patch, self.link));
        }
        self.alongside.clear();
        self.points.clear();
    }

    /// Joins the contacts that are one with that of this rank.
    fn gather(&mut self, rank: usize, block: &mut Block) -> Patch {
        let first = &self.alongside[rank];
        let axes = block.placed[first.part as usize].shape.axes;
        let to_first = axes.transpose();
        self.together.clear();
        self.owners.clear();
        // All that they have, from the centre of the first's part.
        let its = &block.contacts[first.contact as usize];
        let mut whole = Contact::new(its.part, its.other);
        for member in &self.alongside[rank..] {
            if member.first != rank as u32 {
                continue;
            }
            let from_first = member.arms[0] - first.arms[0];
            let own_axes = block.placed[member.part as usize].shape.axes;
            let contact = &mut block.contacts[member.contact as usize];
            for (place, touch) in contact.touches.iter().enumerate() {
                // Each keeps its place, unless two that were not joined before had the same.
                let free = |place: &usize| !whole.touches[*place].touched;
                let place = Some(place).filter(free).or_else(|| (0..4).find(free));
                if let Some(place) = place.filter(|_| touch.touched) {
                    let at = to_first * (own_axes * touch.at + from_first);
                    whole.touches[place] = Touch::new(at, touch.push);
                }
            }
            whole.hold = whole.hold.and(contact.hold);
            whole.usual = whole.usual.and(contact.usual);
            // The first has it all until they are solved.
            *contact = Contact::new(contact.part, contact.other);
            let (begin, end) = member.points;
            for &Point { at, gap } in &self.points[begin as usize..end as usize] {
                self.together.push(Point {
                    at: at + from_first,
                    gap,
                });
                self.owners.push(member.contact);
            }
        }
        let before = || {
            let place = |touch: Touch| touch.touched.then(|| axes * touch.at);
            whole.touches.map(place)
        };
        let points = &self.together;
        let chosen = four_of(points, before, || {
            widest_of_several(points, first.normal, &axes)
        });
        let again = again(&whole.touches, points, &chosen, &axes);
        block.contacts[first.contact as usize] = whole;
        block.met[first.contact as usize] = Some(Met {
            normal: first.normal,
            points: pushed(points, &again),
            offset: first.offset,
            arms: first.arms,
            surface: first.surface,
            radius: 0.0,
        });
        Patch {
            first: first.contact,
            of: again.map(|point| point.map_or(NONE, |(rank, _)| self.owners[rank])),
        }
    }
}

impl Patch {
    /// Gives each of its contacts its share of what held them all, which the first has: the points that it owns, and as much of the hold as these pushed.
    pub fn share(
        &self,
        contacts: &mut [Contact],
        met: &[Option<Met>],
        placed: &[Placed],
        part_of: impl Fn(&Contact) -> usize,
    ) {
        let first = self.first as usize;
        let whole = contacts[first];
        let met = met[first].as_ref().expect("the first is there");
        let all: f32 = whole.touches.iter().map(|touch| touch.push).sum();
        for place in 0..=4 {
            let owner = if place == 0 {
                self.first
            } else {
                self.of[place - 1]
            };
            if place > 0
                && (owner == NONE || owner == self.first || self.of[..place - 1].contains(&owner))
            {
                continue;
            }
            let contact = &mut contacts[owner as usize];
            let here = &placed[part_of(contact)];
            let (to_part, from_first) = (here.shape.axes.transpose(), met.arms[0] - here.arm);
            *contact = Contact::new(contact.part, contact.other);
            let mut its = 0.0;
            for (place, touch) in whole.touches.iter().enumerate() {
                if self.of[place] == owner
                    && let Some((point, _)) = met.points[place]
                {
                    its += touch.push;
                    contact.touches[place] =
                        Touch::new(to_part * (point.at + from_first), touch.push);
                }
            }
            let share = if all > 0.0 {
                its / all
            } else {
                // Nothing pressed them: what usually holds is not lost.
                f32::from(u8::from(owner == self.first))
            };
            contact.hold = whole.hold.share(share);
            contact.usual = whole.usual.share(share);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contacts_are_one_by_the_same_faces_pushed_the_same_way() {
        let of = |towards: Vec3, height: f32, friction: f32| Alongside {
            contact: 0,
            part: 0,
            first: NONE,
            normal: towards.normalize(),
            points: (0, 0),
            faces: [
                Face {
                    normal: Vec3::Y,
                    height,
                },
                Face {
                    normal: -Vec3::Y,
                    height: 0.5,
                },
            ],
            surface: Surface {
                friction,
                ..Surface::default()
            },
            offset: Vec3::ZERO,
            arms: [Vec3::ZERO; 2],
        };
        let one = of(Vec3::Y, 0.5, 0.6);
        assert!(one.joins(&of(Vec3::new(0.005, 1.0, 0.0), 0.5005, 0.6)));
        // Two edges that cross push another way than the faces that they are of.
        assert!(!one.joins(&of(Vec3::new(0.1, 1.0, 0.0), 0.5, 0.6)));
        assert!(!one.joins(&of(Vec3::Y, 0.502, 0.6)));
        assert!(!one.joins(&of(Vec3::Y, 0.5, 0.5)));
    }
}
