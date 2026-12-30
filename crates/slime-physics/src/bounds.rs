//! Boxes along the axes of the world, and the tree that finds those that overlap one.

use slime_math::{DVec3, Mat3, Vec3};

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

    /// Around a turned box.
    pub fn of_box(position: DVec3, axes: &Mat3, half_size: Vec3) -> Self {
        let half = (axes.abs() * half_size).as_dvec3();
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
#[derive(Clone, Debug, Default)]
pub(crate) struct Tree {
    nodes: Vec<Node>,
    /// The index and the bounds of each box, leaf after leaf.
    items: Vec<(u32, Bounds)>,
}

impl Tree {
    /// Holds these boxes in the place of what it held.
    pub fn build(&mut self, boxes: impl Iterator<Item = Bounds>) {
        self.nodes.clear();
        self.items.clear();
        self.items.extend(
            boxes
                .enumerate()
                .map(|(index, bounds)| (index as u32, bounds)),
        );
        if !self.items.is_empty() {
            self.split(0, self.items.len());
        }
    }

    /// Adds the node of the items from `start` to `end`, and those below it. Each level halves the items: its depth is that of their
    /// count's logarithm.
    fn split(&mut self, start: usize, end: usize) {
        let items = &mut self.items[start..end];
        let mut bounds = Bounds::EMPTY;
        let mut middles = Bounds::EMPTY;
        for (_, item) in items.iter() {
            bounds = bounds.union(*item);
            let middle = item.middle();
            middles = middles.union(Bounds {
                min: middle,
                max: middle,
            });
        }
        let node = self.nodes.len();
        if items.len() <= LEAF {
            self.nodes.push(Node {
                bounds,
                next: start as u32,
                count: items.len() as u32,
            });
            return;
        }
        let axis = (middles.max - middles.min).max_position();
        let half = items.len() / 2;
        // By the index where two are level: one order whatever the sort does.
        items.select_nth_unstable_by(half, |(i, a), (j, b)| {
            let along = a.middle()[axis].total_cmp(&b.middle()[axis]);
            along.then(i.cmp(j))
        });
        self.nodes.push(Node {
            bounds,
            next: 0,
            count: 0,
        });
        self.split(start, start + half);
        self.nodes[node].next = self.nodes.len() as u32;
        self.split(start + half, end);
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
            tree.build(boxes.iter().copied());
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
    fn boxes_all_in_one_place_are_all_found() {
        let mut tree = Tree::default();
        let one = Bounds {
            min: DVec3::ZERO,
            max: DVec3::ONE,
        };
        tree.build(std::iter::repeat_n(one, 1000));
        let mut found = 0;
        tree.overlapping(&one, |_| found += 1);
        assert_eq!(found, 1000);
    }
}
