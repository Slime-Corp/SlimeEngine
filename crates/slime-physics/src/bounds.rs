//! Boxes along the axes of the world, and the tree that finds those that overlap one.

use slime_math::DVec3;

use crate::collide::Whole;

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
    pub fn around(position: DVec3, shape: Whole) -> Self {
        let Whole { turned, solid } = shape;
        if let Some(solid) = solid {
            let (least, most) = solid.still.ends(&turned.axes);
            return Self {
                min: position + least.as_dvec3(),
                max: position + most.as_dvec3(),
            };
        }
        let core = (turned.axes.abs() * turned.half_size).as_dvec3();
        let half = core + DVec3::splat(f64::from(turned.radius));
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

/// How many children a node of the tree has at most: as many `f64` as a register of AVX2 holds.
const WIDE: usize = 4;

/// What a child is: the index of a node, or with this bit that of a box. No tree holds as many of either: a world refuses more than 2³¹ parts.
const BOX: u32 = 1 << 31;

/// One coordinate of a side of each child of a node, beside each other: what is done to the four at once is one instruction.
type Sides<T = f64> = [T; WIDE];

/// How a tree keeps a coordinate: in an `f64`, or in half the room, in an `f32`, for boxes whose coordinates all are one.
pub(crate) trait Kept: Copy + Into<f64> {
    fn keep(coordinate: f64) -> Self;
}

impl Kept for f64 {
    fn keep(coordinate: f64) -> Self {
        coordinate
    }
}

impl Kept for f32 {
    fn keep(coordinate: f64) -> Self {
        let kept = coordinate as Self;
        debug_assert_eq!(
            f64::from(kept),
            coordinate,
            "a box would be smaller than told"
        );
        kept
    }
}

/// A part of the tree: the bounds of each of its children, which hold all that is below them.
#[derive(Clone, Copy, Debug)]
#[repr(C, align(64))]
struct Node<T> {
    /// For each axis, the least coordinates of the children, then the greatest. Those of a child that is not there are of [`Bounds::EMPTY`].
    sides: [[Sides<T>; 3]; 2],
    children: [u32; WIDE],
}

impl<T: Kept> Node<T> {
    fn empty() -> Self {
        let sides = |of: f64| [[T::keep(of); WIDE]; 3];
        Self {
            sides: [sides(f64::INFINITY), sides(f64::NEG_INFINITY)],
            children: [0; WIDE],
        }
    }

    fn put(&mut self, place: usize, child: u32, bounds: &Bounds) {
        self.children[place] = child;
        for (side, corner) in [bounds.min, bounds.max].into_iter().enumerate() {
            for axis in 0..3 {
                self.sides[side][axis][place] = T::keep(corner[axis]);
            }
        }
    }

    /// Which children overlap `bounds`.
    #[inline]
    fn overlapping(&self, bounds: &Bounds) -> [bool; WIDE] {
        let mut overlap = [true; WIDE];
        for axis in 0..3 {
            let (min, max) = (bounds.min[axis], bounds.max[axis]);
            for (child, overlap) in overlap.iter_mut().enumerate() {
                *overlap &= self.sides[0][axis][child].into() <= max;
                *overlap &= min <= self.sides[1][axis][child].into();
            }
        }
        overlap
    }
}

/// Boxes in a tree: what overlaps a box, or is on the way of a line, is found without looking at them all.
///
/// They are put in the order of a curve that goes through all of space, on which what is near is most often near too (G. M. Morton, "A
/// Computer Oriented Geodetic Data Base", 1966; for a tree of boxes, C. Lauterbach and others, "Fast BVH Construction on GPUs", 2009), and
/// each four that follow each other make a node, then each four of these: one sort, or a few where one box is very far from the others, where to look for the best cut of each node takes several times as long.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tree<T = f64> {
    /// Those that hold the boxes, then those that hold these, up to the last, which holds all.
    nodes: Vec<Node<T>>,
    /// The bounds of the nodes of the level being put together, kept only so that their memory is.
    level: Vec<Bounds>,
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
        if together.len() > WIDE {
            arrange(together, boxes);
        }
    }
}

/// Puts these boxes, whose indices are the last 32 bits of `order`, so that each half of them that a [`Tree`] makes a part of is on one side of the other: along
/// the axis on which their centres are the farthest apart.
fn cut(order: &mut [u128], boxes: &[Bounds]) {
    if order.len() <= WIDE {
        return;
    }
    let middle = |place: u128| boxes[place as u32 as usize].middle();
    let middles = order.iter().fold(Bounds::EMPTY, |all, &place| {
        let middle = middle(place);
        all.union(Bounds {
            min: middle,
            max: middle,
        })
    });
    let axis = (middles.max - middles.min).max_position();
    // Where the parts of the tree end: the first is whole, of 4, 8, 16 boxes and so on.
    let half = order.len().next_power_of_two() / 2;
    order.select_nth_unstable_by(half, |&one, &two| {
        middle(one)[axis].total_cmp(&middle(two)[axis])
    });
    let (one, two) = order.split_at_mut(half);
    cut(one, boxes);
    cut(two, boxes);
}

/// The ranks of these boxes in the order in which a tree that is made to last holds them: each four, each sixteen and so on that follow each other are near.
pub(crate) fn order_to_last(boxes: &[Bounds]) -> Vec<u32> {
    let mut order: Vec<_> = (0..boxes.len() as u128).collect();
    cut(&mut order, boxes);
    order.into_iter().map(|rank| rank as u32).collect()
}

impl<T: Kept> Tree<T> {
    /// Holds these boxes in the place of what it held.
    pub fn build(&mut self, boxes: &[Bounds]) {
        self.order.clear();
        self.order.extend(0..boxes.len() as u128);
        arrange(&mut self.order, boxes);
        self.join(boxes);
    }

    /// As [`build`](Self::build), in twice the time, for boxes that are then looked at many times: a line goes through a fifth less of the tree.
    pub fn build_to_last(&mut self, boxes: &[Bounds]) {
        self.order.clear();
        self.order.extend(0..boxes.len() as u128);
        cut(&mut self.order, boxes);
        self.join(boxes);
    }

    /// As [`build_to_last`](Self::build_to_last), for boxes that are in order already, as [`order_to_last`] puts them.
    pub fn build_in_order(&mut self, boxes: &[Bounds]) {
        self.order.clear();
        self.order.extend(0..boxes.len() as u128);
        self.join(boxes);
    }

    /// Gives back the memory that only another build would use.
    pub fn close(&mut self) {
        self.nodes.shrink_to_fit();
        self.level = Vec::new();
        self.order = Vec::new();
    }

    /// Makes the nodes, once the boxes are in order.
    fn join(&mut self, boxes: &[Bounds]) {
        self.nodes.clear();
        self.level.clear();
        for four in self.order.chunks(WIDE) {
            let (mut node, mut all) = (Node::empty(), Bounds::EMPTY);
            for (place, &rank) in four.iter().enumerate() {
                let bounds = &boxes[rank as u32 as usize];
                node.put(place, rank as u32 | BOX, bounds);
                all = all.union(*bounds);
            }
            self.nodes.push(node);
            self.level.push(all);
        }
        // Level after level: each has a fourth of the nodes of the one before, whose bounds are read ahead of where its own are written.
        let mut first = 0;
        while self.level.len() > 1 {
            let count = self.level.len();
            for (place, start) in (0..count).step_by(WIDE).enumerate() {
                let (mut node, mut all) = (Node::empty(), Bounds::EMPTY);
                let four = &self.level[start..(start + WIDE).min(count)];
                for (child, bounds) in four.iter().enumerate() {
                    node.put(child, (first + start + child) as u32, bounds);
                    all = all.union(*bounds);
                }
                self.nodes.push(node);
                self.level[place] = all;
            }
            self.level.truncate(count.div_ceil(WIDE));
            first += count;
        }
    }

    /// Calls `found` with the index of each box that overlaps `bounds`.
    pub fn overlapping(&self, bounds: &Bounds, mut found: impl FnMut(u32)) {
        let mut waiting = [0_u32; WAITING];
        let mut count = 0;
        if let Some(last) = self.nodes.len().checked_sub(1) {
            waiting[0] = last as u32;
            count = 1;
        }
        while count > 0 {
            count -= 1;
            let node = &self.nodes[waiting[count] as usize];
            for (overlaps, child) in node.overlapping(bounds).into_iter().zip(node.children) {
                if !overlaps {
                    continue;
                }
                if child & BOX != 0 {
                    found(child & !BOX);
                } else {
                    waiting[count] = child;
                    count += 1;
                }
            }
        }
    }

    /// Calls `found` with the index of each box that the line goes through within `reach`, the nearest first of those that it knows of. It gives
    /// how far is still to be looked at, below zero to stop. Gives what it gave last, or `reach`.
    pub fn along(&self, line: &Through, reach: f64, mut found: impl FnMut(u32) -> f64) -> f64 {
        let mut reach = reach;
        // Nodes and boxes, with how far the line goes before it is in each.
        let mut waiting = [(0_u32, 0.0_f64); WAITING];
        let mut count = 0;
        if let Some(last) = self.nodes.len().checked_sub(1) {
            waiting[0].0 = last as u32;
            count = 1;
        }
        while count > 0 {
            count -= 1;
            let (child, enters) = waiting[count];
            if enters > reach {
                continue;
            }
            if child & BOX != 0 {
                reach = found(child & !BOX);
                continue;
            }
            let node = &self.nodes[child as usize];
            let (enters, mut met) = line.enters(node, reach);
            let before = count;
            while met != 0 {
                let place = met.trailing_zeros() as usize;
                met &= met - 1;
                let enters = enters[place];
                // The nearest last, which is taken first.
                let mut at = count;
                while at > before && waiting[at - 1].1 < enters {
                    waiting[at] = waiting[at - 1];
                    at -= 1;
                }
                waiting[at] = (node.children[place], enters);
                count += 1;
            }
        }
        reach
    }
}

/// How many nodes and boxes may wait to be looked at: a level of the tree leaves three at most, but for the last, and a tree of 2³¹ boxes has 16.
const WAITING: usize = 3 * 16 + 1;

/// A line, as the tree is asked what it goes through.
pub(crate) struct Through {
    /// For each axis, which of the two sides of a box the line comes to first.
    first: [usize; 3],
    /// Where it begins, brought back from the first side and forth from the other by how much larger than told each box is taken to be.
    from: [DVec3; 2],
    /// How far it goes to advance by a metre along each axis, without end where it does not advance: it is then between the two sides of a box from always to
    /// always, or never. Right on a side, which gives no number, it may be found or not: with the margin, nothing that is in the box is there.
    per_metre: DVec3,
}

impl Through {
    /// Beginning there, in this direction, each box being larger by `margin` on every side.
    pub fn new(from: DVec3, direction: DVec3, margin: f64) -> Self {
        let per_metre = direction.map(f64::recip);
        let margin = DVec3::splat(margin) * per_metre.signum();
        Self {
            first: per_metre.to_array().map(|along| usize::from(along < 0.0)),
            from: [from + margin, from - margin],
            per_metre,
        }
    }

    /// How far the line goes before it is in each child of this node, 0 if it begins there, and a bit for each in which it is within `reach`.
    #[inline]
    fn enters<T: Kept>(&self, node: &Node<T>, reach: f64) -> (Sides, u32) {
        let (mut enters, mut leaves) = ([0.0; WIDE], [reach; WIDE]);
        for axis in 0..3 {
            let (first, per_metre) = (self.first[axis], self.per_metre[axis]);
            let (near, far) = (&node.sides[first][axis], &node.sides[1 - first][axis]);
            let from = self.from.map(|from| from[axis]);
            for child in 0..WIDE {
                let one = (near[child].into() - from[0]) * per_metre;
                let other = (far[child].into() - from[1]) * per_metre;
                enters[child] = if one > enters[child] {
                    one
                } else {
                    enters[child]
                };
                leaves[child] = if other < leaves[child] {
                    other
                } else {
                    leaves[child]
                };
            }
        }
        let mut met = 0;
        for child in 0..WIDE {
            met |= u32::from(enters[child] <= leaves[child]) << child;
        }
        (enters, met)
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
        for (count, build) in [0, 1, 4, 5, 9, 16, 17, 700].into_iter().flat_map(|count| {
            [
                (count, Tree::build as fn(&mut Tree<f64>, &[Bounds])),
                (count, Tree::build_to_last),
            ]
        }) {
            let boxes = scattered(count);
            let mut tree = Tree::<f64>::default();
            build(&mut tree, &boxes);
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
    fn a_line_looks_at_what_is_near_first() {
        // A row of 4,096 boxes, a metre apart.
        let boxes: Vec<_> = (0..4096)
            .map(|rank| {
                let min = DVec3::X * f64::from(rank);
                Bounds {
                    min,
                    max: min + DVec3::splat(0.5),
                }
            })
            .collect();
        let mut tree = Tree::<f64>::default();
        tree.build(&boxes);
        let middle = DVec3::splat(0.25);
        for (from, way, first) in [(-10.0, 1.0, 0), (5000.0, -1.0, 4095)] {
            let line = Through::new(middle + DVec3::X * from, DVec3::X * way, 1e-6);
            let (mut looked, mut nearest) = (0, (f64::INFINITY, 0));
            tree.along(&line, 1e4, |rank| {
                looked += 1;
                let side = boxes[rank as usize].min.x + 0.25 - 0.25 * way;
                let distance = (side - middle.x - from) * way;
                nearest = if distance < nearest.0 {
                    (distance, rank)
                } else {
                    nearest
                };
                nearest.0
            });
            assert_eq!(nearest.1, first);
            assert!(looked <= WIDE, "{looked} looked at");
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
        let looked = |boxes: &[Bounds], build: fn(&mut Tree, &[Bounds])| {
            let mut tree = Tree::<f64>::default();
            build(&mut tree, boxes);
            let through = |asked: &Bounds| {
                let nodes = tree.nodes.iter();
                nodes
                    .map(|node| node.overlapping(asked).into_iter().filter(|&it| it).count())
                    .sum::<usize>()
            };
            boxes[..4096].iter().map(through).sum::<usize>()
        };
        let near = looked(&boxes, Tree::build);
        for away in [1e6, 1e8, 1e12] {
            let far = DVec3::new(0.0, -away, 0.0);
            boxes.push(Bounds { min: far, max: far });
            for build in [Tree::build, Tree::build_to_last] {
                let with_far = looked(&boxes, build);
                assert!(
                    with_far < near * 3 / 2,
                    "{away} m away: {with_far} nodes and boxes, for {near}"
                );
            }
        }
    }

    #[test]
    fn boxes_all_in_one_place_are_all_found() {
        let one = Bounds {
            min: DVec3::ZERO,
            max: DVec3::ONE,
        };
        // Nine levels, of which each leaves as many to be looked at as it can.
        for count in [1000, 70_000] {
            let mut tree = Tree::<f64>::default();
            tree.build(&vec![one; count]);
            let (mut found, mut met) = (0, 0);
            tree.overlapping(&one, |_| found += 1);
            let line = Through::new(DVec3::splat(-1.0), DVec3::ONE, 0.0);
            tree.along(&line, 9.0, |_| {
                met += 1;
                9.0
            });
            assert_eq!((found, met), (count, count));
        }
    }
}
