//! Which contacts can be solved at the same time.
//!
//! Two contacts of one body change its speed one after the other. The contacts are given *colours* such that no two of one colour share a
//! body: those of a colour are solved at once, eight in a batch, and in any order, colour after colour. The colours follow the
//! contacts' order alone, so that the result does too.
//!
//! The contacts with walls come last: a pile then ends each pass held by the ground, not sunk into it by what it bears.

use crate::wide::LANES;

/// The place of a batch that no contact takes.
pub(crate) const NO_CONTACT: u32 = u32::MAX;

/// Up to eight contacts that share no body, by their ranks.
pub(crate) type Group = [u32; LANES];

/// What the colouring uses and gives, made again at each step.
#[derive(Debug, Default)]
pub(crate) struct Colours {
    /// By body, a bit for each of the first 64 colours that it has among bodies.
    taken: Vec<u64>,
    /// By body, how many walls it touches.
    walls: Vec<u32>,
    /// By contact given, its colour.
    colour_of: Vec<u32>,
    /// By colour, where its next contact goes among `groups`.
    next: Vec<usize>,
    pub groups: Vec<Group>,
    /// How many groups, the first ones, are of two bodies.
    pub between_bodies: usize,
}

impl Colours {
    /// Groups these contacts, each the ranks of its body and of the other, none for a wall, among `bodies` of them.
    pub fn group(&mut self, contacts: &[(u32, u32, Option<u32>)], bodies: usize) {
        self.colour_of.clear();
        self.taken.clear();
        self.taken.resize(bodies, 0);
        self.walls.clear();
        self.walls.resize(bodies, 0);
        // Those of two bodies take the first colour that neither has. Past 64, which a body under a great heap may need, each takes
        // one of its own, solved alone.
        let mut alone = 0;
        let mut colours = 0;
        for &(_, body, other) in contacts {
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
        for (rank, &(_, body, other)) in contacts.iter().enumerate() {
            if other.is_none() {
                let walls = &mut self.walls[body as usize];
                self.colour_of[rank] = first_wall + *walls;
                *walls += 1;
            }
        }
        self.fill(contacts, first_wall as usize);
    }

    /// Lays out the groups, colour after colour, each colour's contacts in their order.
    fn fill(&mut self, contacts: &[(u32, u32, Option<u32>)], first_wall: usize) {
        let colours = self.colour_of.iter().max().map_or(0, |&last| last + 1) as usize;
        self.next.clear();
        self.next.resize(colours, 0);
        for &colour in &self.colour_of {
            self.next[colour as usize] += 1;
        }
        // From how many contacts each colour has to where its first goes: each begins a group.
        let mut groups = 0;
        self.between_bodies = 0;
        for (colour, next) in self.next.iter_mut().enumerate() {
            if colour == first_wall {
                self.between_bodies = groups;
            }
            let count = std::mem::replace(next, groups * LANES);
            groups += count.div_ceil(LANES);
        }
        if first_wall >= colours {
            self.between_bodies = groups;
        }
        self.groups.clear();
        self.groups.resize(groups, [NO_CONTACT; LANES]);
        for (&(contact, ..), &colour) in contacts.iter().zip(&self.colour_of) {
            let next = &mut self.next[colour as usize];
            self.groups[*next / LANES][*next % LANES] = contact;
            *next += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that each contact is in one group, that no group moves a body twice, and that walls come last.
    fn check(contacts: &[(u32, u32, Option<u32>)], bodies: usize) -> Colours {
        let mut colours = Colours::default();
        // Used before: nothing of it may stay.
        colours.group(&[(0, 0, Some(1)), (1, 0, None)], 2);
        colours.group(contacts, bodies);
        let mut seen = vec![0; contacts.len()];
        for (rank, group) in colours.groups.iter().enumerate() {
            let mut moved = Vec::new();
            for &contact in group.iter().filter(|&&contact| contact != NO_CONTACT) {
                let (_, body, other) = contacts[contact as usize];
                seen[contact as usize] += 1;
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
        colours
    }

    #[test]
    fn a_group_moves_no_body_twice() {
        let pile: Vec<_> = (0..40)
            .map(|rank| (rank, rank, (rank > 0).then(|| rank - 1)))
            .collect();
        // 39 pairs in two colours, 20 and 19, and the ground.
        assert_eq!(check(&pile, 40).groups.len(), 3 + 3 + 1);
        check(&[], 3);
        check(&[(0, 2, None), (1, 2, None), (2, 1, None)], 3);
    }

    #[test]
    fn a_body_under_more_than_64_others_is_moved_once_at_a_time() {
        let mut heap: Vec<_> = (1..200).map(|rank| (rank - 1, 0, Some(rank))).collect();
        heap.push((199, 0, None));
        heap.push((200, 7, None));
        check(&heap, 200);
    }
}
