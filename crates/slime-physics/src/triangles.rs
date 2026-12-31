//! What a ground is made of: triangles that share their corners, or heights on a grid, whose triangles are worked out as they are looked at.
//!
//! Either is seen the same way: triangles known by an *index*, the corners of each, and what is beside it across each of its sides. The rest of the
//! crate knows no other kind of ground.

use std::sync::Arc;

use slime_math::{DVec3, Vec3};

use crate::body::Refused;
use crate::bounds::{Bounds, Tree, order_to_last};
use crate::hash::Hash;

/// The farthest a corner may be from the origin of its triangles, along an axis, in metres.
const FARTHEST_CORNER: f32 = 1e6;

/// The least that a triangle may measure across its longest side, in metres. A narrower one has no direction to trust: an `f32` puts its corners aside by as much.
const NARROWEST: f64 = 1e-6;

/// The sizes that a cell of a grid may have, in metres.
const SPACINGS: std::ops::RangeInclusive<f32> = 0.001..=1000.0;

/// How many triangles there may be at most: three sides of each are numbered in 32 bits.
const MOST: usize = 1 << 28;

/// How many triangles that were listed the tree holds in one box.
const TOGETHER: usize = 4;

/// How many cells of a grid, along each of its sides, the tree holds in one box.
const CELLS: u32 = 2;

/// The index of no triangle.
const NONE: u32 = u32::MAX;

/// Triangles that never move, whose corners are where sides meet: what a [`Ground`](crate::Ground) is made of.
///
/// They are built once, which takes some time for a million, and held once: a clone is the same ones, whatever the count of grounds and of [`Walls`](crate::Walls)
/// that have them.
///
/// # Which side is held
///
/// A triangle has one side, from which its corners turn against the hands of a clock. What comes to it from there is stopped; what comes from behind goes
/// through, and a ray does not see it. There is nothing under it: what is closed, a rock, has triangles all around, seen from outside.
#[derive(Clone, Debug)]
pub struct Triangles(Arc<Built>);

/// As [`Triangles`], which share it.
#[derive(Debug)]
pub(crate) struct Built {
    kind: Kind,
    /// Of boxes that hold some triangles each.
    tree: Tree<f32>,
    /// Around them all.
    pub bounds: Bounds,
    pub hash: u64,
}

#[derive(Debug)]
enum Kind {
    Listed(Listed),
    Grid(Grid),
}

/// Triangles given one by one, put in the order of the tree: those of a box follow each other.
#[derive(Debug, Default)]
struct Listed {
    /// Each place once.
    corners: Vec<Vec3>,
    /// The first of each is the least of its three, whichever was given first.
    triangles: Vec<[u32; 3]>,
    /// The rank at which each was given.
    names: Vec<u32>,
    /// Beside each, across the side from each corner to the next, or [`NONE`].
    beside: Vec<[u32; 3]>,
}

/// Heights at the corners of square cells, each cut in two triangles.
#[derive(Debug)]
struct Grid {
    /// How many corners a row has, and how many rows there are.
    columns: u32,
    rows: u32,
    spacing: f32,
    heights: Vec<f32>,
}

/// A triangle, with its corners as they turn.
pub(crate) type Corners = [Vec3; 3];

/// The direction of its side, of any length: across it, towards who sees its corners turn against the hands of a clock. Twice its area long.
pub(crate) fn across(corners: &Corners) -> DVec3 {
    let [a, b, c] = corners.map(Vec3::as_dvec3);
    (b - a).cross(c - a)
}

/// Whether a triangle has a direction to trust, and its corners are not too far.
fn check(corners: &Corners) -> Result<(), Refused> {
    let is_near = |corner: &Vec3| corner.abs().cmple(Vec3::splat(FARTHEST_CORNER)).all();
    if !corners.iter().all(is_near) {
        return Err(Refused::Position);
    }
    let [a, b, c] = corners.map(Vec3::as_dvec3);
    let sides = [b - a, c - b, a - c].map(DVec3::length_squared);
    let longest = sides.into_iter().fold(0.0, f64::max).sqrt();
    if across(corners).length() > NARROWEST * longest {
        Ok(())
    } else {
        Err(Refused::Flat)
    }
}

impl Triangles {
    /// Triangles given by the ranks of their corners in a list.
    ///
    /// Two of them share a side if it goes from one place to another in the one and back in the other, whether the list names these places once or several
    /// times: what a model holds twice, for the sake of its colours, is one corner here. Where more than two meet at a side, they are taken two by two. A side that nothing
    /// shares is a rim. What rays meet does not depend on the order of the list nor of the triangles, nor on which corner of each comes first.
    ///
    /// # Errors
    ///
    /// The rank of the first triangle that is not well made, and what is wrong: [`Refused::Corner`], it names a corner that is not in the list;
    /// [`Refused::Position`], a corner that is not a number, or farther than 10⁶ m along an axis; [`Refused::Flat`], it measures less than a thousandth of a millimetre
    /// across its longest side. Of a corner that no triangle names, nothing is asked. [`Refused::Empty`] without a triangle, [`Refused::Count`] for more than
    /// 2²⁸.
    pub fn new(corners: &[Vec3], triangles: &[[u32; 3]]) -> Result<Self, (usize, Refused)> {
        if triangles.is_empty() {
            return Err((0, Refused::Empty));
        }
        if triangles.len() > MOST {
            return Err((MOST, Refused::Count));
        }
        for (rank, triangle) in triangles.iter().enumerate() {
            let [Some(&a), Some(&b), Some(&c)] =
                triangle.map(|corner| corners.get(corner as usize))
            else {
                return Err((rank, Refused::Corner));
            };
            check(&[a, b, c]).map_err(|why| (rank, why))?;
        }
        Ok(Self::build(Kind::Listed(Listed::new(corners, triangles))))
    }

    /// Heights along y at the corners of a grid of square cells: row after row, `columns` in each, those of a row along x and the rows along z, `spacing`
    /// metres apart. The first is at x = 0 and z = 0.
    ///
    /// Each cell is cut from its corner of the least x and z to that of the greatest. Its two triangles, seen from above, are numbered two by two, cell after cell as the
    /// heights are: that on the side of the greater z is first. They take less than a fifth of the memory of the same ones listed.
    ///
    /// # Errors
    ///
    /// [`Refused::Size`] for a cell that is not between 1 mm and 1 km; [`Refused::Empty`] for less than two rows of two heights; [`Refused::Row`] if the
    /// last row is not full; [`Refused::Count`] for more than 2²⁸ triangles: each with the count of the heights. Else the rank of the first height that is not a number or
    /// that puts a corner farther than 10⁶ m along an axis, with [`Refused::Position`]; or [`Refused::Flat`] with that of the first corner of a cell so
    /// small and so far that an `f32` does not tell its corners apart: 1 mm, past 16 km.
    pub fn from_heights(
        columns: usize,
        spacing: f32,
        heights: &[f32],
    ) -> Result<Self, (usize, Refused)> {
        let refused = |why| Err((heights.len(), why));
        if !SPACINGS.contains(&spacing) {
            return refused(Refused::Size);
        }
        if columns < 2 || heights.len() / 2 < columns {
            return refused(Refused::Empty);
        }
        if !heights.len().is_multiple_of(columns) {
            return refused(Refused::Row);
        }
        let rows = heights.len() / columns;
        if (columns - 1).saturating_mul(rows - 1) > MOST / 2 {
            return refused(Refused::Count);
        }
        let grid = Grid {
            columns: columns as u32,
            rows: rows as u32,
            spacing,
            heights: heights.to_vec(),
        };
        for (rank, &height) in heights.iter().enumerate() {
            let corner = grid.corner((rank % columns) as u32, (rank / columns) as u32);
            if !height.is_finite() || corner.abs().max_element() > FARTHEST_CORNER {
                return Err((rank, Refused::Position));
            }
        }
        for triangle in 0..grid.count() {
            if let Err(why) = check(&grid.corners(triangle)) {
                let (column, row) = grid.cell(triangle);
                return Err((row as usize * columns + column as usize, why));
            }
        }
        Ok(Self::build(Kind::Grid(grid)))
    }

    fn build(kind: Kind) -> Self {
        let mut hash = Hash::new();
        let mut tree = Tree::default();
        let boxes = match &kind {
            Kind::Listed(listed) => {
                let boxes: Vec<_> = listed.boxes().collect();
                tree.build_in_order(&boxes);
                listed.write(&mut hash);
                boxes
            }
            Kind::Grid(grid) => {
                let boxes: Vec<_> = grid.boxes().collect();
                tree.build_to_last(&boxes);
                grid.write(&mut hash);
                boxes
            }
        };
        tree.close();
        Self(Arc::new(Built {
            kind,
            tree,
            bounds: boxes.into_iter().fold(Bounds::EMPTY, Bounds::union),
            hash: hash.finish(),
        }))
    }

    pub(crate) fn built(&self) -> &Built {
        &self.0
    }
}

impl Built {
    pub fn tree(&self) -> &Tree<f32> {
        &self.tree
    }

    /// Calls `found` with each triangle of a box of the tree.
    #[inline]
    pub fn each_in(&self, held: u32, mut found: impl FnMut(u32, Corners)) {
        match &self.kind {
            Kind::Listed(listed) => {
                let first = held as usize * TOGETHER;
                let last = (first + TOGETHER).min(listed.triangles.len());
                for index in first..last {
                    found(index as u32, listed.corners(index as u32));
                }
            }
            Kind::Grid(grid) => {
                for cell in grid.cells_of(held) {
                    for index in [2 * cell, 2 * cell + 1] {
                        found(index, grid.corners(index));
                    }
                }
            }
        }
    }

    pub fn corners(&self, index: u32) -> Corners {
        match &self.kind {
            Kind::Listed(listed) => listed.corners(index),
            Kind::Grid(grid) => grid.corners(index),
        }
    }

    /// The rank at which this triangle was given.
    pub fn name(&self, index: u32) -> u32 {
        match &self.kind {
            Kind::Listed(listed) => listed.names[index as usize],
            Kind::Grid(_) => index,
        }
    }

    /// The triangle beside this one across its side from this corner to the next, unless that is a rim.
    pub fn beside(&self, index: u32, side: usize) -> Option<u32> {
        let beside = match &self.kind {
            Kind::Listed(listed) => listed.beside[index as usize][side],
            Kind::Grid(grid) => grid.beside(index, side),
        };
        (beside != NONE).then_some(beside)
    }

    /// How many there are.
    #[cfg(test)]
    pub fn count(&self) -> u32 {
        match &self.kind {
            Kind::Listed(listed) => listed.triangles.len() as u32,
            Kind::Grid(grid) => grid.count(),
        }
    }
}

/// A box around these corners.
pub(crate) fn around(corners: &Corners) -> Bounds {
    let [a, b, c] = *corners;
    Bounds {
        min: a.min(b).min(c).as_dvec3(),
        max: a.max(b).max(c).as_dvec3(),
    }
}

impl Listed {
    /// Of triangles that were all checked.
    fn new(corners: &[Vec3], triangles: &[[u32; 3]]) -> Self {
        let (corners, places) = joined(corners, triangles);
        let mut given: Vec<[u32; 3]> = triangles
            .iter()
            .map(|triangle| {
                let mut triangle = triangle.map(|corner| places[corner as usize]);
                // The places are numbered in their own order.
                let least = (0..3).min_by_key(|&rank| triangle[rank]).unwrap_or(0);
                triangle.rotate_left(least);
                triangle
            })
            .collect();
        drop(places);
        let of = |triangle: &[u32; 3]| triangle.map(|corner| corners[corner as usize]);
        let boxes: Vec<_> = given.iter().map(|triangle| around(&of(triangle))).collect();
        let names = order_to_last(&boxes);
        drop(boxes);
        given = names.iter().map(|&name| given[name as usize]).collect();
        let beside = shared_sides(&given);
        Self {
            corners,
            triangles: given,
            names,
            beside,
        }
    }

    fn corners(&self, index: u32) -> Corners {
        self.triangles[index as usize].map(|corner| self.corners[corner as usize])
    }

    fn boxes(&self) -> impl Iterator<Item = Bounds> {
        self.triangles.chunks(TOGETHER).map(|together| {
            let corners = together.iter().flatten();
            let places = corners.map(|&corner| self.corners[corner as usize].as_dvec3());
            places.fold(Bounds::EMPTY, |all, place| {
                all.union(Bounds {
                    min: place,
                    max: place,
                })
            })
        })
    }

    fn write(&self, hash: &mut Hash) {
        // What is beside each follows from the rest.
        for corner in &self.corners {
            hash.vector(*corner);
        }
        for ([a, b, c], name) in self.triangles.iter().zip(&self.names) {
            hash.word(u64::from(*a) << 32 | u64::from(*b));
            hash.word(u64::from(*c) << 32 | u64::from(*name));
        }
    }
}

/// The places of the corners that these triangles name, each once and in order, along x, then y, then z; and for each corner given, the number of its place.
fn joined(corners: &[Vec3], triangles: &[[u32; 3]]) -> (Vec<Vec3>, Vec<u32>) {
    // To add 0 to −0 gives 0: the two are one place.
    let place = |corner: u32| corners[corner as usize] + Vec3::ZERO;
    let mut named = vec![false; corners.len()];
    for &corner in triangles.iter().flatten() {
        named[corner as usize] = true;
    }
    let mut order: Vec<u32> = (0..corners.len() as u32)
        .filter(|&corner| named[corner as usize])
        .collect();
    order.sort_unstable_by(|&one, &other| {
        let pairs = place(one)
            .to_array()
            .into_iter()
            .zip(place(other).to_array());
        let mut orders = pairs.map(|(one, other)| one.total_cmp(&other));
        orders
            .find(|order| order.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut places = Vec::new();
    let mut numbers = vec![NONE; corners.len()];
    for corner in order {
        let here = place(corner);
        if places.last() != Some(&here) {
            places.push(here);
        }
        numbers[corner as usize] = places.len() as u32 - 1;
    }
    places.shrink_to_fit();
    (places, numbers)
}

/// For each triangle, what is beside it across each of its sides, or [`NONE`].
fn shared_sides(triangles: &[[u32; 3]]) -> Vec<[u32; 3]> {
    // Each side by its two corners, the lower first; then whether it goes that way, its triangle and its place there.
    let mut sides = Vec::with_capacity(3 * triangles.len());
    for (index, triangle) in triangles.iter().enumerate() {
        for side in 0..3 {
            let (from, to) = (triangle[side], triangle[(side + 1) % 3]);
            let (low, high) = if from < to { (from, to) } else { (to, from) };
            let ends = u64::from(low) << 32 | u64::from(high);
            let whose = (index * 3 + side) as u32;
            sides.push((ends, whose, from < to));
        }
    }
    sides.sort_unstable();
    let mut beside = vec![[NONE; 3]; triangles.len()];
    for together in sides.chunk_by(|one, other| one.0 == other.0) {
        let going = |up: bool| {
            let those = together.iter().filter(move |side| side.2 == up);
            those.map(|&(_, whose, _)| (whose / 3, whose as usize % 3))
        };
        for ((one, its), (other, others)) in going(true).zip(going(false)) {
            beside[one as usize][its] = other;
            beside[other as usize][others] = one;
        }
    }
    beside
}

impl Grid {
    fn corner(&self, column: u32, row: u32) -> Vec3 {
        let height = self.heights[row as usize * self.columns as usize + column as usize];
        Vec3::new(
            column as f32 * self.spacing,
            height + 0.0,
            row as f32 * self.spacing,
        )
    }

    fn count(&self) -> u32 {
        2 * (self.columns - 1) * (self.rows - 1)
    }

    /// The column and the row of the cell of this triangle.
    fn cell(&self, index: u32) -> (u32, u32) {
        let (cell, across) = (index / 2, self.columns - 1);
        (cell % across, cell / across)
    }

    fn corners(&self, index: u32) -> Corners {
        let (column, row) = self.cell(index);
        let (first, last) = (self.corner(column, row), self.corner(column + 1, row + 1));
        if index % 2 == 0 {
            [first, self.corner(column, row + 1), last]
        } else {
            [first, last, self.corner(column + 1, row)]
        }
    }

    fn beside(&self, index: u32, side: usize) -> u32 {
        let across = self.columns - 1;
        let (column, row) = self.cell(index);
        match (index % 2, side) {
            (0, 0) if column > 0 => index - 1,
            (0, 1) if row + 2 < self.rows => index + 2 * across + 1,
            (0, 2) => index + 1,
            (1, 0) => index - 1,
            (1, 1) if column + 1 < across => index + 1,
            (1, 2) if row > 0 => index - 2 * across - 1,
            _ => NONE,
        }
    }

    /// How many boxes of the tree are across the grid.
    fn boxes_across(&self) -> u32 {
        (self.columns - 1).div_ceil(CELLS)
    }

    /// The cells of a box of the tree, by their numbers.
    fn cells_of(&self, held: u32) -> impl Iterator<Item = u32> {
        let boxes = self.boxes_across();
        let (first, top) = (held % boxes * CELLS, held / boxes * CELLS);
        let across = self.columns - 1;
        let columns = first..(first + CELLS).min(across);
        let rows = top..(top + CELLS).min(self.rows - 1);
        rows.flat_map(move |row| columns.clone().map(move |column| row * across + column))
    }

    fn boxes(&self) -> impl Iterator<Item = Bounds> {
        let count = self.boxes_across() * (self.rows - 1).div_ceil(CELLS);
        (0..count).map(|held| {
            let triangles = self
                .cells_of(held)
                .flat_map(|cell| [2 * cell, 2 * cell + 1]);
            triangles.fold(Bounds::EMPTY, |all, index| {
                all.union(around(&self.corners(index)))
            })
        })
    }

    fn write(&self, hash: &mut Hash) {
        hash.word(u64::from(self.columns));
        hash.number(self.spacing);
        for height in &self.heights {
            hash.number(*height);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

    use std::collections::{BTreeMap, BTreeSet};

    use super::*;

    /// A grid whose heights go up and down, of an odd count of cells.
    fn grid(columns: usize, rows: usize) -> Triangles {
        let heights: Vec<_> = (0..columns * rows)
            .map(|rank| ((rank * 7919) % 13) as f32 * 0.1)
            .collect();
        Triangles::from_heights(columns, 0.5, &heights).unwrap()
    }

    /// The same triangles, listed, each with three corners of its own.
    fn listed(grid: &Triangles) -> Triangles {
        let built = grid.built();
        let corners: Vec<_> = (0..built.count())
            .flat_map(|index| built.corners(index))
            .collect();
        let triangles: Vec<_> = (0..built.count())
            .map(|index| [3 * index, 3 * index + 1, 3 * index + 2])
            .collect();
        Triangles::new(&corners, &triangles).unwrap()
    }

    /// The ranks of the triangles beside each, and which corners they share.
    fn beside(triangles: &Triangles) -> BTreeMap<u32, BTreeSet<u32>> {
        let built = triangles.built();
        let of = |index: u32| {
            let beside = (0..3).filter_map(|side| {
                let other = built.beside(index, side)?;
                let (ours, theirs) = (built.corners(index), built.corners(other));
                let back = (0..3).find(|&back| built.beside(other, back) == Some(index));
                let back = back.expect("beside each other");
                assert_eq!(ours[side], theirs[(back + 1) % 3]);
                assert_eq!(ours[(side + 1) % 3], theirs[back]);
                Some(built.name(other))
            });
            (built.name(index), beside.collect())
        };
        (0..built.count()).map(of).collect()
    }

    #[test]
    fn a_grid_and_the_same_triangles_listed_are_beside_the_same_ones() {
        for (columns, rows) in [(2, 2), (2, 5), (5, 2), (4, 4), (7, 6)] {
            let grid = grid(columns, rows);
            let cells = ((columns - 1) * (rows - 1)) as u32;
            assert_eq!(grid.built().count(), 2 * cells);
            let found = beside(&grid);
            assert_eq!(found, beside(&listed(&grid)));
            // Each cell has a side of its own, and each that is not on the rim is shared by two.
            let shared: usize = found.values().map(BTreeSet::len).sum();
            let inner = (columns - 2) * (rows - 1) + (rows - 2) * (columns - 1);
            assert_eq!(shared, 2 * (cells as usize + inner));
        }
    }

    #[test]
    fn a_tree_holds_each_triangle_once_and_whole() {
        for triangles in [grid(8, 5), listed(&grid(8, 5)), grid(2, 2)] {
            let built = triangles.built();
            let mut seen = Vec::new();
            built.tree().overlapping(&built.bounds, |held| {
                built.each_in(held, |index, corners| {
                    assert_eq!(corners, built.corners(index));
                    let mut found = false;
                    built
                        .tree()
                        .overlapping(&around(&corners), |other| found |= other == held);
                    assert!(found, "out of its box");
                    seen.push(built.name(index));
                });
            });
            seen.sort_unstable();
            assert_eq!(seen, (0..built.count()).collect::<Vec<_>>());
        }
    }

    #[test]
    fn a_triangle_looks_the_way_its_corners_turn() {
        for index in 0..2 {
            let flat = Triangles::from_heights(2, 1.0, &[0.0; 4]).unwrap();
            let up = across(&flat.built().corners(index));
            assert_eq!(up, DVec3::Y);
        }
    }

    #[test]
    fn a_side_of_three_triangles_is_shared_by_two() {
        // Two walls that rise from the middle of a floor, the second drawn the wrong way round.
        let corners = [
            Vec3::ZERO,
            Vec3::X,
            Vec3::Z,
            Vec3::Y,
            Vec3::NEG_Z,
            Vec3::new(0.5, 1.0, 0.0),
        ];
        let triangles = [[0, 2, 1], [0, 1, 4], [0, 1, 3], [0, 1, 5]];
        let made = Triangles::new(&corners, &triangles).unwrap();
        let built = made.built();
        let shared = (0..4).flat_map(|index| (0..3).map(move |side| (index, side)));
        let shared: Vec<_> = shared
            .filter_map(|(index, side)| {
                Some((built.name(index), built.name(built.beside(index, side)?)))
            })
            .collect();
        assert_eq!(shared.len(), 2, "{shared:?}");
        assert_eq!(shared[0], (shared[1].1, shared[1].0));
    }

    #[test]
    fn what_is_not_well_made_is_refused_by_its_rank() {
        let good = [Vec3::ZERO, Vec3::Z, Vec3::X];
        let of = |last: Vec3| {
            let corners = [good[0], good[1], good[2], last, Vec3::splat(f32::NAN)];
            let made = Triangles::new(&corners, &[[0, 1, 2], [1, 2, 3]]);
            made.map(|_| ())
        };
        assert_eq!(of(Vec3::ONE), Ok(()));
        for far in [f32::NAN, f32::INFINITY, -1.1e6] {
            assert_eq!(of(Vec3::Y * far), Err((1, Refused::Position)));
        }
        for flat in [Vec3::X, Vec3::new(0.5, 0.0, 0.5), Vec3::new(0.5, 1e-7, 0.5)] {
            assert_eq!(of(flat), Err((1, Refused::Flat)));
        }
        let made = |triangles: &[[u32; 3]]| Triangles::new(&good, triangles).map(|_| ());
        assert_eq!(made(&[]), Err((0, Refused::Empty)));
        assert_eq!(made(&[[0, 1, 2], [0, 1, 3]]), Err((1, Refused::Corner)));
        assert_eq!(made(&[[0, 1, u32::MAX]]), Err((0, Refused::Corner)));
        assert_eq!(made(&[[0, 1, 1]]), Err((0, Refused::Flat)));

        let heights = |columns: usize, spacing: f32, heights: &[f32]| {
            Triangles::from_heights(columns, spacing, heights).map(|_| ())
        };
        assert_eq!(heights(2, 1.0, &[0.0; 6]), Ok(()));
        for spacing in [0.0, -1.0, f32::NAN, 1e4] {
            assert_eq!(heights(2, spacing, &[0.0; 4]), Err((4, Refused::Size)));
        }
        for (columns, count) in [(0, 0), (0, 4), (1, 4), (2, 2), (4, 4), (usize::MAX, 4)] {
            let found = heights(columns, 1.0, &vec![0.0; count]);
            assert_eq!(found, Err((count, Refused::Empty)), "{columns}");
        }
        assert_eq!(heights(2, 1.0, &[0.0; 5]), Err((5, Refused::Row)));
        assert_eq!(
            heights(2, 1.0, &[0.0, 0.0, 0.0, f32::NAN]),
            Err((3, Refused::Position))
        );
        assert_eq!(
            heights(2, 1000.0, &[0.0; 4000]),
            Err((2002, Refused::Position))
        );
    }
}
