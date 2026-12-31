//! Boxes along the axes of the world, and the tree that finds those that overlap one.

use slime_math::DVec3;

use crate::collide::Turned;

/// How many boxes a leaf holds at most.
const LEAF: usize = 4;

/// What lies between two corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub min: DVec3,
    pub max: DVec3,
}

impl Bounds {
    /// What holds nothing, and overlaps nothing.
    pub const EMPTY: Self = Self {
        min: DVec3::splat(f64::INFINITY),
        max: DVec3::splat(f64::NEG_INFINITY),
    };

    /// Around a turned shape, whose centre is there.
    pub fn around(position: DVec3, shape: &Turned) -> Self {
        let core = (shape.axes.abs() * shape.half_size).as_dvec3();
        let half = core + DVec3::splat(f64::from(shape.radius));
        Self {
            min: position - half,
            max: position + half,
        }
    }

    pub fn grown(self, by: f64) -> Self {
        Self {
            min: self.min - DVec3::splat(by),
            max: self.max + DVec3::splat(by),
        }
    }

    /// With all that it passes over when it moves by `way`.
    pub fn swept(self, way: DVec3) -> Self {
        Self {
            min: self.min + way.min(DVec3::ZERO),
            max: self.max + way.max(DVec3::ZERO),
        }
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    #[inline]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.min.cmple(other.max).all() && other.min.cmple(self.max).all()
    }

    pub fn contains(&self, other: &Self) -> bool {
        self.min.cmple(other.min).all() && other.max.cmple(self.max).all()
    }

    /// Twice the centre, which orders as the centre does.
    fn middle(&self) -> DVec3 {
        self.min + self.max
    }
}

/// A part of the tree: what holds all that is below it.
#[derive(Clone, Copy, Debug)]
struct Node {
    bounds: Bounds,
    /// A leaf's first item, or the second child of a node whose first child follows it.
    next: u32,
    /// How many items a leaf holds, 0 for a node with children.
    count: u32,
}

/// Boxes in a tree of halves: what overlaps a box is found without looking at them all.
///
/// They are put in the order of a curve that goes through all of space, on which what is near is most often near too (G. M. Morton, "A
/// Computer Oriented Geodetic Data Base", 1966; for a tree of boxes, C. Lauterbach and others, "Fast BVH Construction on GPUs", 2009), and
/// each node holds half of its parent's: one sort, or a few where one box is very far from the others, where to look for the best cut of each node takes several times as long.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tree {
    nodes: Vec<Node>,
    /// The index and the bounds of each box, leaf after leaf.
    items: Vec<(u32, Bounds)>,
    /// Where each box is on the curve, then its index in the last 32 bits: one number, which sorts faster than two.
    order: Vec<u128>,
}

/// How many parts the curve cuts each axis in: as many as three times fit in a `u64`.
const PARTS: f64 = (1 << 21) as f64;

/// The bits of a number below 2²¹, each followed by two zeros.
fn spread(number: u64) -> u64 {
    let mut bits = number;
    for (shift, mask) in [
        (32, 0x001f_0000_0000_ffff),
        (16, 0x001f_0000_ff00_00ff),
        (8, 0x100f_00f0_0f00_f00f),
        (4, 0x10c3_0c30_c30c_30c3),
        (2, 0x1249_2492_4924_9249),
    ] {
        bits = (bits | bits << shift) & mask;
    }
    bits
}

/// Puts these boxes, whose indices are the last 32 bits of `order`, in the order of the curve.
fn arrange(order: &mut [u128], boxes: &[Bounds]) {
    let middle = |place: u128| boxes[place as u32 as usize].middle();
    let mut middles = Bounds::EMPTY;
    for &place in order.iter() {
        let middle = middle(place);
        middles = middles.union(Bounds {
            min: middle,
            max: middle,
        });
    }
    // One scale for the three axes, along which boxes are as large.
    let widest = (middles.max - middles.min).max_element();
    if widest <= 0.0 {
        // All in one place: any order is as good.
        return;
    }
    let scale = (PARTS - 1.0) / widest;
    for place in order.iter_mut() {
        let [x, y, z] = ((middle(*place) - middles.min) * scale)
            .to_array()
            .map(|along| spread(along as u64));
        *place = u128::from(x | y << 1 | z << 2) << 32 | u128::from(*place as u32);
    }
    order.sort_unstable();
    // One box very far away makes the parts so large that many boxes share one. Those are put in order among themselves: they never are all of
    // them, since the two farthest apart are not in the same part, and what is in one part is two million times less wide than the whole.
    for together in order.chunk_by_mut(|a, b| a >> 32 == b >> 32) {
        if together.len() > LEAF {
            arrange(together, boxes);
        }
    }
}

impl Tree {
    /// Holds these boxes in the place of what it held.
    pub fn build(&mut self, boxes: &[Bounds]) {
        self.order.clear();
        self.order.extend(0..boxes.len() as u128);
        arrange(&mut self.order, boxes);
        self.items.clear();
        let ordered = self.order.iter();
        self.items
            .extend(ordered.map(|&place| (place as u32, boxes[place as u32 as usize])));
        self.nodes.clear();
        if !self.items.is_empty() {
            self.split(0, self.items.len());
        }
    }

    /// Adds the node of the items from `start` to `end`, and those below it, and gives its bounds. Each level halves the items: its depth is
    /// that of their count's logarithm.
    fn split(&mut self, start: usize, end: usize) -> Bounds {
        let node = self.nodes.len();
        let count = end - start;
        if count <= LEAF {
            let items = self.items[start..end].iter();
            let bounds = items.fold(Bounds::EMPTY, |all, (_, item)| all.union(*item));
            self.nodes.push(Node {
                bounds,
                next: start as u32,
                count: count as u32,
            });
            return bounds;
        }
        self.nodes.push(Node {
            bounds: Bounds::EMPTY,
            next: 0,
            count: 0,
        });
        let half = start + count / 2;
        let first = self.split(start, half);
        self.nodes[node].next = self.nodes.len() as u32;
        let bounds = first.union(self.split(half, end));
        self.nodes[node].bounds = bounds;
        bounds
    }

    /// Calls `found` with the index of each box that overlaps `bounds`.
    pub fn overlapping(&self, bounds: &Bounds, mut found: impl FnMut(u32)) {
        // A level of the tree leaves one node here at most, and a tree of 2³² boxes has 32 levels.
        let mut waiting = [0_u32; 33];
        let mut count = usize::from(!self.nodes.is_empty());
        while count > 0 {
            count -= 1;
            let index = waiting[count] as usize;
            let node = &self.nodes[index];
            if !node.bounds.overlaps(bounds) {
                continue;
            }
            if node.count == 0 {
                waiting[count] = node.next;
                waiting[count + 1] = index as u32 + 1;
                count += 2;
                continue;
            }
            let first = node.next as usize;
            for (item, item_bounds) in &self.items[first..first + node.count as usize] {
                if item_bounds.overlaps(bounds) {
                    found(*item);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Boxes of up to 2 m scattered over 20, some of them level.
    fn scattered(count: usize) -> Vec<Bounds> {
        let mut seed = 7_u64;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 60) as f64
        };
        (0..count)
            .map(|_| {
                let min = DVec3::new(next(), next(), next()) * 1.25;
                let size = DVec3::new(next(), next(), next()) * 0.125;
                Bounds {
                    min,
                    max: min + size,
                }
            })
            .collect()
    }

    #[test]
    fn the_tree_finds_what_looking_at_every_box_finds() {
        for count in [0, 1, 4, 5, 9, 700] {
            let boxes = scattered(count);
            let mut tree = Tree::default();
            tree.build(&boxes);
            for asked in scattered(50).iter().chain(&[Bounds::EMPTY]) {
                let mut found = Vec::new();
                tree.overlapping(asked, |index| found.push(index));
                found.sort_unstable();
                let expected: Vec<_> = (0..count as u32)
                    .filter(|&index| boxes[index as usize].overlaps(asked))
                    .collect();
                assert_eq!(found, expected, "{count} boxes, asked {asked:?}");
            }
        }
    }

    #[test]
    fn a_box_far_away_does_not_slow_the_search_of_the_others() {
        // 4,096 boxes in a cube of 16 m, evenly but in no order: M. Roberts' sequence, "The Unreasonable Effectiveness of Quasirandom
        // Sequences", 2018.
        let boxes = (0..4096_u32).map(|rank| {
            let steps = DVec3::new(0.819_172_513_4, 0.671_043_606_7, 0.549_700_478);
            let min = (steps * f64::from(rank)).to_array().map(f64::fract);
            let min = DVec3::from_array(min) * 16.0;
            Bounds {
                min,
                max: min + DVec3::splat(0.5),
            }
        });
        let mut boxes: Vec<_> = boxes.collect();
        // How many nodes are gone through to look around each of them.
        let looked = |boxes: &[Bounds]| {
            let mut tree = Tree::default();
            tree.build(boxes);
            let through = |asked: &Bounds| {
                let nodes = tree.nodes.iter();
                nodes.filter(|node| node.bounds.overlaps(asked)).count()
            };
            boxes[..4096].iter().map(through).sum::<usize>()
        };
        let near = looked(&boxes);
        for away in [1e6, 1e8, 1e12] {
            let far = DVec3::new(0.0, -away, 0.0);
            boxes.push(Bounds { min: far, max: far });
            let with_far = looked(&boxes);
            assert!(
                with_far < near * 3 / 2,
                "{away} m away: {with_far} nodes, for {near}"
            );
        }
    }

    #[test]
    fn boxes_all_in_one_place_are_all_found() {
        let mut tree = Tree::default();
        let one = Bounds {
            min: DVec3::ZERO,
            max: DVec3::ONE,
        };
        tree.build(&[one; 1000]);
        let mut found = 0;
        tree.overlapping(&one, |_| found += 1);
        assert_eq!(found, 1000);
    }
}
