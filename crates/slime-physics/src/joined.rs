//! The parts of two bodies that touch by the same two flat faces, joined in one contact.
//!
//! A crate cut in eight lies on the ground by four boxes. Were each held apart, by what presses it alone, a pile of such crates would never be still, and
//! one that slides would go farther than the crate whole. So those that are level are solved as one contact, of up to four points among all of theirs, as
//! Jolt does ("manifold reduction"), or as two where four points do not hold them. Each keeps its share of what held them all, from which they are joined
//! again at the next step.

use slime_math::Vec3;

use crate::bearing::Pressing;
use crate::body::Surface;
use crate::collide::{Chosen, Flat, HOLD_SEVERAL, Point, Whole, holding_several};
use crate::contact::{Contact, Hold, Link, Touch};
use crate::near::{Other, Placed};
use crate::step::{Met, SAME_POINT};

/// How far from each other, in metres, two faces of a body may be and be level.
const LEVEL: f32 = 0.001;

/// The cosine of the angle, half a degree, between two directions that are the same.
pub(crate) const SAME_WAY: f32 = 0.999_96;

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
    /// If one of the two is a hull.
    pressing: Option<Pressing>,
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
    /// That of a flat shape, whose centre is `arm` from its body's, which looks the most `towards` there.
    fn of(shape: Whole, arm: Vec3, towards: Vec3) -> Self {
        let Whole {
            turned: shape,
            solid,
        } = shape;
        let along = shape.axes.transpose() * towards;
        if let Some(solid) = solid {
            let face = &solid.faces[solid.facing(along)];
            let normal = shape.axes * face.normal;
            return Self {
                normal,
                height: normal.dot(arm) + face.height,
            };
        }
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
    /// The contacts being joined, and how many points each is given to keep.
    members: Vec<(u32, usize)>,
    /// Their points, from the centre of the first's part, and the rank of each one's own among the members.
    together: Vec<Point>,
    owners: Vec<usize>,
    /// Where they touched at the last step, from there too, and what pushed at each.
    before: Vec<Vec3>,
    pushes: Vec<f32>,
    /// The ranks of the points that hold them.
    kept: Vec<usize>,
}

/// A block of contacts, and what is met at each.
pub(crate) struct Block<'a> {
    pub contacts: &'a mut [Contact],
    pub met: &'a mut [Option<Met>],
    /// By rank of part.
    pub placed: &'a [Placed],
}

/// Several contacts solved as one, or as two. All are of one block, and known by their ranks in it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Patch {
    /// Those in whose places it is solved, the first's then another's, or [`NONE`].
    solved: [u32; 2],
    /// By point of each, the contact that keeps it, or [`NONE`].
    keepers: [[u32; 4]; 2],
}

impl Several {
    /// Whether there are some, and they are between others than this contact is.
    pub fn are_others(&self, link: &Link, wall: Option<u32>) -> bool {
        !self.alongside.is_empty() && (self.link, self.wall) != (*link, wall)
    }

    /// Adds the contact of this rank in its block, whose part is of that one: two flat shapes that touch so.
    pub fn add(
        &mut self,
        (rank, part): (usize, usize),
        (link, wall): (Link, Option<u32>),
        (here, whole): (&Placed, Whole),
        other: &Other,
        flat: &Flat,
        (surface, pressing): (Surface, Option<Pressing>),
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
                Face::of(whole, arms[0], flat.normal),
                Face::of(other.whole(), arms[1], -flat.normal),
            ],
            surface,
            pressing,
            offset: other.offset,
            arms,
        });
    }

    /// Writes in the block what is met at each, those that are one joined: the first of them, or two, have what they all have, and the others are not there.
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
            if joined {
                let patch = self.gather(first, block);
                let solved = patch.solved.into_iter().filter(|&rank| rank != NONE);
                links.extend(solved.map(|rank| (rank, self.link)));
                patches.push(patch);
            } else {
                let its = &self.alongside[first];
                let (begin, end) = its.points;
                let points = &self.points[begin as usize..end as usize];
                let met = Met::flat(
                    &block.contacts[its.contact as usize],
                    &block.placed[its.part as usize].shape.axes,
                    (its.normal, points, its.pressing.as_ref()),
                    its.offset,
                    its.arms,
                    its.surface,
                );
                if met.is_some() {
                    block.met[its.contact as usize] = met;
                    links.push((its.contact, self.link));
                }
            }
        }
        self.alongside.clear();
        self.points.clear();
    }

    /// Joins the contacts that are one with that of this rank.
    fn gather(&mut self, rank: usize, block: &mut Block) -> Patch {
        let first = self.alongside[rank].clone();
        self.members.clear();
        self.together.clear();
        self.owners.clear();
        self.before.clear();
        self.pushes.clear();
        // All that they have, from the centre of the first's part.
        let (mut hold, mut usual) = (Hold::default(), Hold::default());
        for member in &self.alongside[rank..] {
            if member.first != rank as u32 {
                continue;
            }
            let from_first = member.arms[0] - first.arms[0];
            let axes = block.placed[member.part as usize].shape.axes;
            let contact = &mut block.contacts[member.contact as usize];
            for touch in contact.touches.iter().filter(|touch| touch.touched) {
                self.before.push(axes * touch.at + from_first);
                self.pushes.push(touch.push);
            }
            hold = hold.and(contact.hold);
            usual = usual.and(contact.usual);
            // Those that they are solved as have it all until they are.
            *contact = Contact::new(contact.part, contact.other);
            let (begin, end) = member.points;
            for &Point { at, gap } in &self.points[begin as usize..end as usize] {
                self.together.push(Point {
                    at: at + from_first,
                    gap,
                });
                self.owners.push(self.members.len());
            }
            self.members.push((member.contact, 0));
        }
        let axes = &block.placed[first.part as usize].shape.axes;
        if let Some(pressing) = &first.pressing {
            let before = self.before.iter().copied();
            let held: Chosen<HOLD_SEVERAL> =
                pressing.hold(&self.together, before, first.normal, axes);
            self.kept.clear();
            self.kept.extend(held.ranks());
        } else {
            holding_several(
                &self.together,
                &self.before,
                first.normal,
                axes,
                &mut self.kept,
            );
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
        let mut patch = Patch {
            solved: [NONE; 2],
            keepers: [[NONE; 4]; 2],
        };
        for solved in 0..count {
            let mut its = [None; 4];
            for (place, rank) in (solved..self.kept.len()).step_by(count).enumerate() {
                its[place] = points[rank];
                // A contact keeps four at most: another has room for what is more.
                let own = self.owners[self.kept[rank]];
                let has_room = |&member: &usize| self.members[member].1 < 4;
                let keeper = Some(own)
                    .filter(has_room)
                    .or_else(|| (0..self.members.len()).find(has_room))
                    .expect("two contacts at least, for eight points at most");
                self.members[keeper].1 += 1;
                patch.keepers[solved][place] = self.members[keeper].0;
            }
            let pushes: f32 = its.iter().flatten().map(|(_, push)| push).sum();
            let share = if all > 0.0 {
                pushes / all
            } else {
                f32::from(u8::from(solved == 0))
            };
            let contact = self.members[solved].0;
            patch.solved[solved] = contact;
            block.contacts[contact as usize].hold = hold.share(share);
            block.contacts[contact as usize].usual = usual.share(share);
            block.met[contact as usize] = Some(Met {
                normal: first.normal,
                points: its,
                offset: first.offset,
                arms: first.arms,
                surface: first.surface,
                radius: 0.0,
            });
        }
        patch
    }
}

/// The points kept, by their ranks, each with the push that it begins with: that of the nearest point of the last step, given once and taken out of these.
pub(crate) fn pushed(
    points: &[Point],
    kept: &[usize],
    before: &mut Vec<Vec3>,
    pushes: &mut Vec<f32>,
) -> [Option<(Point, f32)>; HOLD_SEVERAL] {
    let mut held = [None; HOLD_SEVERAL];
    for (point, &kept) in held.iter_mut().zip(kept) {
        let kept = points[kept];
        let mut nearest = SAME_POINT * SAME_POINT;
        let mut found = None;
        for (rank, at) in before.iter().enumerate() {
            let distance = at.distance_squared(kept.at);
            if distance < nearest {
                nearest = distance;
                found = Some(rank);
            }
        }
        let push = found.map_or(0.0, |rank| {
            before.swap_remove(rank);
            pushes.swap_remove(rank)
        });
        *point = Some((kept, push));
    }
    held
}

impl Patch {
    /// Gives each of its contacts its share of what held them all: the points that it keeps, and as much of the hold as these pushed.
    pub fn share(
        &self,
        contacts: &mut [Contact],
        met: &[Option<Met>],
        placed: &[Placed],
        part_of: impl Fn(&Contact) -> usize,
    ) {
        let solved = self.solved.map(|rank| {
            let contact = contacts.get_mut(rank as usize)?;
            Some(std::mem::replace(
                contact,
                Contact::new(contact.part, contact.other),
            ))
        });
        for ((whole, &rank), keepers) in solved.iter().zip(&self.solved).zip(&self.keepers) {
            let Some(whole) = whole else {
                continue;
            };
            let met = met[rank as usize].as_ref().expect("it was solved");
            let all: f32 = whole.touches.iter().map(|touch| touch.push).sum();
            if all == 0.0 {
                // Nothing pressed them: what usually holds is not lost.
                contacts[rank as usize].take_share(whole, 1.0);
            }
            for ((&keeper, point), touch) in keepers.iter().zip(&met.points).zip(&whole.touches) {
                let Some((point, _)) = point else {
                    continue;
                };
                let contact = &mut contacts[keeper as usize];
                let here = &placed[part_of(contact)];
                let at = here.shape.axes.transpose() * (point.at + (met.arms[0] - here.arm));
                let free = contact.touches.iter_mut().find(|touch| !touch.touched);
                *free.expect("a contact keeps four at most") = Touch::new(at, touch.push);
                if all > 0.0 {
                    contact.take_share(whole, touch.push / all);
                }
            }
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
            pressing: None,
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
    #[test]
    fn each_keeps_as_much_of_the_hold_as_its_points_pushed() {
        let hold = Hold {
            friction: Vec3::X * 8.0,
            twist: 4.0,
        };
        let mut contacts = [0, 1, 2].map(|part| Contact::new(part, 3));
        // Two points in the first's place, the second of which is of the last.
        contacts[0].touches[0] = Touch::new(Vec3::X, 3.0);
        contacts[0].touches[1] = Touch::new(Vec3::Z, 1.0);
        (contacts[0].hold, contacts[0].usual) = (hold, hold);
        let point = |at: Vec3, push: f32| Some((Point { at, gap: 0.0 }, push));
        let met = Met {
            normal: Vec3::Y,
            points: [point(Vec3::X, 0.0), point(Vec3::Z, 0.0), None, None],
            offset: Vec3::ZERO,
            arms: [Vec3::ZERO; 2],
            surface: Surface::default(),
            radius: 0.0,
        };
        let patch = Patch {
            solved: [0, NONE],
            keepers: [[0, 2, NONE, NONE], [NONE; 4]],
        };
        let placed: [Placed; 3] = std::array::from_fn(|_| Placed::default());
        patch.share(
            &mut contacts,
            &[Some(met), None, None],
            &placed,
            |contact| contact.part as usize,
        );
        for (rank, share, push) in [(0, 0.75, 3.0), (2, 0.25, 1.0)] {
            assert_eq!(contacts[rank].hold, hold.share(share));
            assert_eq!(contacts[rank].usual, hold.share(share));
            assert_eq!(contacts[rank].touches[0].push, push);
            assert!(!contacts[rank].touches[1].touched);
        }
        assert_eq!(contacts[1], Contact::new(1, 3));
    }
}
