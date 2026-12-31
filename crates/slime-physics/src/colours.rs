//! Which contacts can be solved at the same time.
//!
//! Two contacts of one body change its speed one after the other. The contacts are given *colours* such that no two of one colour share a
//! body: those of a colour are solved at once, eight in a batch, and in any order, colour after colour. The colours follow the
//! contacts' order alone, so that the result does too.
//!
//! The contacts of a colour are solved by their [kinds](Kind), each in groups of its own.
//!
//! The contacts with walls come last: a pile then ends each pass held by the ground, not sunk into it by what it bears.

use std::ops::Range;

use crate::contact::{Kind, Link};
use crate::wide::LANES;

/// The place of a batch that no contact takes.
pub(crate) const NO_CONTACT: u32 = u32::MAX;

/// Up to eight contacts that share no body, by their ranks.
pub(crate) type Group = [u32; LANES];

/// How many groups a thread takes at once: some microseconds of work in all that a sub-step does with them.
const BLOCK: usize = 4;

/// What the colouring uses and gives, made again at each step.
#[derive(Debug, Default)]
pub(crate) struct Colours {
    /// By body, a bit for each of the first 64 colours that it has among bodies.
    taken: Vec<u64>,
    /// By body, how many walls it touches.
    walls: Vec<u32>,
    /// By contact given, its colour.
    colour_of: Vec<u32>,
    /// By colour, then by kind, where the next contact goes among `groups`.
    next: Vec<[usize; Kind::ALL.len()]>,
    pub groups: Vec<Group>,
    /// By group, the kind of its contacts.
    pub kinds: Vec<Kind>,
    /// By contact given, its place among the groups' lanes, the one after the other.
    pub places: Vec<u32>,
    /// Blocks of the groups, which hold them all, in order.
    pub blocks: Vec<Range<usize>>,
    /// Which blocks may be solved at once: those of one of these ranges share no body, the ranges go one after the other. The groups
    /// of one block go one after the other too.
    pub rounds: Vec<Range<usize>>,
    /// How many groups, the first ones, are of two bodies.
    pub between_bodies: usize,
}

impl Colours {
    /// Groups these contacts of `bodies` bodies.
    pub fn group(&mut self, contacts: &[Link], bodies: usize) {
        self.colour_of.clear();
        self.taken.clear();
        self.taken.resize(bodies, 0);
        self.walls.clear();
        self.walls.resize(bodies, 0);
        // Those of two bodies take the first colour that neither has. Past 64, which a body under a great heap may need, each takes
        // one of its own, solved alone.
        let mut alone = 0;
        let mut colours = 0;
        for &Link { body, other, .. } in contacts {
            let Some(other) = other else {
                self.colour_of.push(0);
                continue;
            };
            let free = !(self.taken[body as usize] | self.taken[other as usize]);
            let colour = free.trailing_zeros();
            if colour < 64 {
                self.taken[body as usize] |= 1 << colour;
                self.taken[other as usize] |= 1 << colour;
                colours = colours.max(colour + 1);
                self.colour_of.push(colour);
            } else {
                self.colour_of.push(64 + alone);
                alone += 1;
            }
        }
        let first_wall = if alone > 0 { 64 + alone } else { colours };
        // A body's walls take one colour each, in turn: a wall is not moved, and may be in any count of contacts at once.
        for (rank, &Link { body, other, .. }) in contacts.iter().enumerate() {
            if other.is_none() {
                let walls = &mut self.walls[body as usize];
                self.colour_of[rank] = first_wall + *walls;
                *walls += 1;
            }
        }
        self.fill(contacts, first_wall as usize);
    }

    /// Lays out the groups, colour after colour, each colour's contacts in their order.
    fn fill(&mut self, contacts: &[Link], first_wall: usize) {
        let colours = self.colour_of.iter().max().map_or(0, |&last| last + 1) as usize;
        self.next.clear();
        self.next.resize(colours, [0; Kind::ALL.len()]);
        for (&colour, contact) in self.colour_of.iter().zip(contacts) {
            self.next[colour as usize][contact.kind as usize] += 1;
        }
        // From how many contacts each colour has to where its first goes: each begins a group.
        let mut groups = 0;
        self.between_bodies = 0;
        self.kinds.clear();
        self.blocks.clear();
        self.rounds.clear();
        // Whether the last round is a single block that more colours may join.
        let mut short = false;
        for (colour, next) in self.next.iter_mut().enumerate() {
            if colour == first_wall {
                self.between_bodies = groups;
            }
            let first = groups;
            for (next, kind) in next.iter_mut().zip(Kind::ALL) {
                let count = std::mem::replace(next, groups * LANES);
                groups += count.div_ceil(LANES);
                self.kinds.resize(groups, kind);
            }
            // Colours too short to be shared follow each other in one block: threads would wait for each other after each.
            let shared = groups - first > BLOCK;
            if let Some(last) = self.blocks.last_mut().filter(|_| short && !shared) {
                last.end = groups;
                continue;
            }
            let blocks = self.blocks.len();
            let starts = (first..groups).step_by(BLOCK);
            self.blocks
                .extend(starts.map(|start| start..groups.min(start + BLOCK)));
            self.rounds.push(blocks..self.blocks.len());
            short = !shared;
        }
        if first_wall >= colours {
            self.between_bodies = groups;
        }
        self.groups.clear();
        self.groups.resize(groups, [NO_CONTACT; LANES]);
        self.places.clear();
        for (rank, (&colour, contact)) in self.colour_of.iter().zip(contacts).enumerate() {
            let next = &mut self.next[colour as usize][contact.kind as usize];
            self.groups[*next / LANES][*next % LANES] = rank as u32;
            self.places.push(*next as u32);
            *next += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    /// Of two boxes, or of one and a wall.
    fn flat((body, other): (u32, Option<u32>)) -> Link {
        Link {
            body,
            other,
            kind: Kind::Flat,
        }
    }

    /// Checks these contacts as they are, then with one of three of each kind.
    fn check(contacts: &[(u32, Option<u32>)], bodies: usize) -> Colours {
        let mut links: Vec<_> = contacts.iter().copied().map(flat).collect();
        let colours = check_links(&links, bodies);
        for (rank, link) in links.iter_mut().enumerate() {
            link.kind = Kind::ALL[rank % 3];
        }
        check_links(&links, bodies);
        colours
    }

    /// Checks that each contact is in one group of its kind, that no group moves a body twice, and that walls come last.
    fn check_links(contacts: &[Link], bodies: usize) -> Colours {
        let mut colours = Colours::default();
        // Used before: nothing of it may stay.
        colours.group(&[flat((0, Some(1))), flat((0, None))], 2);
        colours.group(contacts, bodies);
        assert_eq!(colours.kinds.len(), colours.groups.len());
        let mut seen = vec![0; contacts.len()];
        for (rank, group) in colours.groups.iter().enumerate() {
            let mut moved = Vec::new();
            for &contact in group.iter().filter(|&&contact| contact != NO_CONTACT) {
                let Link { body, other, kind } = contacts[contact as usize];
                seen[contact as usize] += 1;
                assert_eq!(kind, colours.kinds[rank]);
                assert_eq!(other.is_none(), rank >= colours.between_bodies);
                moved.push(body);
                moved.extend(other);
            }
            let count = moved.len();
            assert!(count > 0, "an empty group");
            moved.sort_unstable();
            moved.dedup();
            assert_eq!(moved.len(), count, "a body twice in a group");
        }
        assert!(seen.iter().all(|&times| times == 1));
        for (contact, &place) in colours.places.iter().enumerate() {
            let place = place as usize;
            assert_eq!(colours.groups[place / LANES][place % LANES], contact as u32);
        }
        check_rounds(&colours, contacts);
        colours
    }

    /// Checks that the rounds go through all the groups in order, and that no two blocks of one share a body.
    fn check_rounds(colours: &Colours, contacts: &[Link]) {
        let (mut group, mut block) = (0, 0);
        for round in &colours.rounds {
            assert_eq!(round.start, block);
            block = round.end;
            let mut moved_by = HashMap::new();
            for (rank, groups) in colours.blocks[round.clone()].iter().enumerate() {
                assert_eq!(groups.start, group);
                group = groups.end;
                let held = colours.groups[groups.clone()].iter().flatten();
                for &contact in held.filter(|&&contact| contact != NO_CONTACT) {
                    let Link { body, other, .. } = contacts[contact as usize];
                    for body in std::iter::once(body).chain(other) {
                        let by = *moved_by.entry(body).or_insert(rank);
                        assert_eq!(by, rank, "a body moved by two blocks at once");
                    }
                }
            }
        }
        assert_eq!((group, block), (colours.groups.len(), colours.blocks.len()));
    }

    #[test]
    fn a_group_moves_no_body_twice() {
        let pile: Vec<_> = (0..40)
            .map(|rank| (rank, (rank > 0).then(|| rank - 1)))
            .collect();
        // 39 pairs in two colours, 20 and 19, and the ground.
        assert_eq!(check(&pile, 40).groups.len(), 3 + 3 + 1);
        check(&[], 3);
        check(&[(2, None), (2, None), (1, None)], 3);
    }

    #[test]
    fn a_body_under_more_than_64_others_is_moved_once_at_a_time() {
        let mut heap: Vec<_> = (1..200).map(|rank| (0, Some(rank))).collect();
        heap.push((0, None));
        heap.push((7, None));
        // Two hundred colours of one contact: one thread does them, rather than all wait two hundred times.
        assert_eq!(check(&heap, 200).rounds.len(), 1);
    }

    #[test]
    fn a_colour_of_many_contacts_is_cut_and_short_ones_are_joined() {
        // Pairs apart from each other, then a chain, whose links take three more colours.
        let mut contacts: Vec<_> = (0..500)
            .map(|rank| (2 * rank, Some(2 * rank + 1)))
            .collect();
        contacts.extend([(0, Some(2)), (1, Some(3)), (0, Some(3)), (1, Some(2))]);
        contacts.extend((0..100).map(|rank| (rank, None)));
        let colours = check(&contacts, 1000);
        let blocks: Vec<_> = colours.rounds.iter().map(ExactSizeIterator::len).collect();
        // 63 groups, then two short colours, then 13 groups of walls.
        assert_eq!(blocks, [16, 1, 4]);
    }
}
