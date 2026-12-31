//! The tangents of a mesh, as MikkTSpace computes them: the method that tools bake normal textures with, so that a texture baked in one
//! of them is lit in the engine as it was there.
//!
//! A *tangent* is the direction along which a texture's `u` grows on the surface, across the normal. Each corner of each triangle gets one:
//! the average of those of the triangles around its vertex, weighted by their angle there. Which triangles count together, the *group*, is
//! what MikkTSpace settles: those that follow one another around the vertex through shared edges, whose texture is not mirrored from
//! one to the next.
//!
//! The results are, bit for bit, those of Morten S. Mikkelsen's code in C, `mikktspace.c`, on triangles, with its default angle: what its
//! order of work decides included, and an error in how it sorts edges (`scramble_last`), since the tools' tangents hold both. So the sums
//! below are written as there, each product rounded before it is added: [`Vec3::dot`], which rounds once, would give other bits.
//! `crates/slime-cook/reference` compares the two.
//!
//! What is written otherwise gives the same bits, and takes less time or memory: a group is computed as soon as it is found, each of its
//! triangles measured once; triangles without a surface find their tangent in a table; nothing recurses as deep as a mesh is large. The time
//! grows with the count of triangles, but with the square of those around one vertex, as there.
//!
//! # Where the method comes from
//!
//! This is not the original software: it was written for SlimeEngine, in Rust and for triangles alone, after `mikktspace.c`
//! (<https://github.com/mmikk/MikkTSpace>), whose notice follows.
//!
//! > Copyright (C) 2011 by Morten S. Mikkelsen
//! >
//! > This software is provided 'as-is', without any express or implied warranty. In no event will the authors be held liable for any
//! > damages arising from the use of this software.
//! >
//! > Permission is granted to anyone to use this software for any purpose, including commercial applications, and to alter it and
//! > redistribute it freely, subject to the following restrictions:
//! >
//! > 1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this
//! >    software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
//! > 2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
//! > 3. This notice may not be removed or altered from any source distribution.

use slime_math::{Vec3, acos};

/// No triangle, or no corner.
const NONE: u32 = u32::MAX;

/// The triangles that tangents are computed for. A *corner* is a place in `indices`: corner `3 t + i` is the corner `i` of triangle `t`.
#[derive(Clone, Copy, Debug)]
pub struct Surface<'a> {
    /// The place of each vertex.
    pub positions: &'a [[f32; 3]],
    /// The normal of each vertex, of length one.
    pub normals: &'a [[f32; 3]],
    /// The texture coordinates of each vertex, `v` growing *up* the image, as MikkTSpace counts it and glTF does not.
    pub uvs: &'a [[f32; 2]],
    /// The vertices of each triangle, three by three.
    pub indices: &'a [u32],
}

impl Surface<'_> {
    fn position(&self, corner: u32) -> [f32; 3] {
        self.positions[self.indices[corner as usize] as usize]
    }

    fn normal(&self, corner: u32) -> [f32; 3] {
        self.normals[self.indices[corner as usize] as usize]
    }

    fn uv(&self, corner: u32) -> [f32; 2] {
        self.uvs[self.indices[corner as usize] as usize]
    }

    /// Whether two corners hold the same values, a zero of either sign being the same.
    fn same(&self, a: u32, b: u32) -> bool {
        self.position(a) == self.position(b)
            && self.normal(a) == self.normal(b)
            && self.uv(a) == self.uv(b)
    }
}

/// The tangent of each corner of `surface`: its direction, of length one, then the side of the *bitangent*, along which `v` grows: 1 if it
/// is the cross product of the normal and the tangent, −1 if it is the opposite.
///
/// `None` for a corner that no triangle with both a surface and a texture that spans it reaches, from edge to edge around the vertex.
///
/// # Panics
///
/// If an index names no vertex, or if there are 2³² corners or more.
#[must_use]
pub fn corner_tangents(surface: Surface<'_>) -> Vec<Option<[f32; 4]>> {
    assert!(
        u32::try_from(surface.indices.len()).is_ok_and(|corners| corners < NONE),
        "a corner's number is a u32"
    );
    let welded = weld(&surface);
    let mut triangles: Vec<Triangle> = welded
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&corners| Triangle::new(&surface, corners))
        .collect();
    pair_neighbors(&mut triangles);

    let mut tangents = vec![None; triangles.len() * 3];
    let mut group = Group::default();
    for triangle in 0..triangles.len() {
        for corner in 0..3 {
            let start = &triangles[triangle];
            if start.sound && start.mapped && !start.grouped[corner] {
                group.gather(&mut triangles, triangle, corner);
                group.write_tangents(&surface, &triangles, &mut tangents);
            }
        }
    }
    give_to_unsound(&triangles, &mut tangents);
    tangents
}

/// `a · b`, each product rounded, then each sum.
fn dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn length(v: Vec3) -> f32 {
    dot(v, v).sqrt()
}

/// Whether `x` is neither zero nor too small to divide by.
fn is_some_size(x: f32) -> bool {
    x.abs() > f32::MIN_POSITIVE
}

/// `v` made of length one, or as it is if it is null.
fn normalized(v: Vec3) -> Vec3 {
    if is_some_size(v.x) || is_some_size(v.y) || is_some_size(v.z) {
        v * (1.0 / length(v))
    } else {
        v
    }
}

/// The direction of `v` along the plane across the normal `n`.
fn flattened(v: Vec3, n: Vec3) -> Vec3 {
    normalized(v - n * dot(n, v))
}

/// A triangle, and what is known of it as the groups are made.
struct Triangle {
    /// The corner that stands for each of its own ([`weld`]).
    corners: [u32; 3],
    /// Whether its three corners are at three places. One that is not has no surface: it is in no group.
    sound: bool,
    /// Whether the texture spans it, along `u` and `v`. One that is not has no tangent of its own and joins the groups that reach it.
    mapped: bool,
    /// Whether the texture shows on it as it is, not mirrored. One that is not `mapped` takes it from the first group that reaches it.
    upright: bool,
    /// The direction along which `u` grows, then `v`.
    along_u: Vec3,
    along_v: Vec3,
    /// The triangle across each edge, `i` being that from corner `i` to the next, or [`NONE`].
    neighbors: [u32; 3],
    /// Whether a group holds each corner.
    grouped: [bool; 3],
}

impl Triangle {
    fn new(surface: &Surface<'_>, corners: [u32; 3]) -> Self {
        let places = corners.map(|corner| surface.position(corner));
        let mut triangle = Self {
            corners,
            sound: places[0] != places[1] && places[0] != places[2] && places[1] != places[2],
            mapped: false,
            upright: false,
            along_u: Vec3::ZERO,
            along_v: Vec3::ZERO,
            neighbors: [NONE; 3],
            grouped: [false; 3],
        };
        let [a, b, c] = places.map(Vec3::from);
        let [uv_a, uv_b, uv_c] = corners.map(|corner| surface.uv(corner));
        let (ab, ac) = (b - a, c - a);
        let (ab_u, ab_v) = (uv_b[0] - uv_a[0], uv_b[1] - uv_a[1]);
        let (ac_u, ac_v) = (uv_c[0] - uv_a[0], uv_c[1] - uv_a[1]);
        // Twice the area that the triangle takes in the texture, below zero if it is mirrored there.
        let area = ab_u * ac_v - ab_v * ac_u;
        triangle.upright = area > 0.0;
        if is_some_size(area) {
            let along_u = ab * ac_v - ac * ab_v;
            let along_v = ab * -ac_u + ac * ab_u;
            let (length_u, length_v) = (length(along_u), length(along_v));
            let sign = if triangle.upright { 1.0 } else { -1.0 };
            if is_some_size(length_u) {
                triangle.along_u = along_u * (sign / length_u);
            }
            if is_some_size(length_v) {
                triangle.along_v = along_v * (sign / length_v);
            }
            triangle.mapped =
                is_some_size(length_u / area.abs()) && is_some_size(length_v / area.abs());
        }
        triangle
    }
}

/// The triangles that one tangent, or several near ones, are averaged over: those around a vertex.
#[derive(Default)]
struct Group {
    /// The corner that stands for the vertex.
    vertex: u32,
    /// Whether the texture shows on its triangles as it is.
    upright: bool,
    members: Vec<Member>,
    /// The triangles still to look at, as it is gathered.
    to_visit: Vec<u32>,
}

/// A triangle of a group.
struct Member {
    triangle: u32,
    /// Its corner that the group's vertex is, from 0 to 2.
    corner: usize,
    mapped: bool,
    /// Its directions along the plane across the vertex's normal.
    along_u: Vec3,
    along_v: Vec3,
    /// What it adds to the sum of the tangents: its direction by its angle.
    weighted: Vec3,
}

impl Group {
    /// Fills the group with `triangle` and all that its corner `corner` reaches from edge to edge: those that no group holds there yet, and
    /// whose texture is mirrored if its own is.
    fn gather(&mut self, triangles: &mut [Triangle], triangle: usize, corner: usize) {
        self.vertex = triangles[triangle].corners[corner];
        self.upright = triangles[triangle].upright;
        self.members.clear();
        self.to_visit.push(triangle as u32);
        while let Some(visited) = self.to_visit.pop() {
            let triangle = &mut triangles[visited as usize];
            // Its neighbors share the edge that leads to it, and so the vertex, which one corner alone of a sound triangle is.
            let corner = triangle
                .corners
                .iter()
                .position(|&corner| corner == self.vertex)
                .expect("a neighbor around a vertex has it");
            if triangle.grouped[corner] {
                continue;
            }
            if !triangle.mapped && triangle.grouped == [false; 3] {
                triangle.upright = self.upright;
            }
            if triangle.upright != self.upright {
                continue;
            }
            triangle.grouped[corner] = true;
            self.members.push(Member {
                triangle: visited,
                corner,
                mapped: triangle.mapped,
                along_u: Vec3::ZERO,
                along_v: Vec3::ZERO,
                weighted: Vec3::ZERO,
            });
            let beside = [
                triangle.neighbors[corner],
                triangle.neighbors[(corner + 2) % 3],
            ];
            self.to_visit
                .extend(beside.into_iter().filter(|&neighbor| neighbor != NONE));
        }
        // The order in which they are summed.
        self.members.sort_unstable_by_key(|member| member.triangle);
    }

    /// Writes the tangent of each member's corner: the average over the group, less the triangles whose directions are opposite to the
    /// member's.
    fn write_tangents(
        &mut self,
        surface: &Surface<'_>,
        triangles: &[Triangle],
        tangents: &mut [Option<[f32; 4]>],
    ) {
        let normal = Vec3::from(surface.normal(self.vertex));
        let center = Vec3::from(surface.position(self.vertex));
        for member in &mut self.members {
            let triangle = &triangles[member.triangle as usize];
            member.along_u = flattened(triangle.along_u, normal);
            member.along_v = flattened(triangle.along_v, normal);
            if member.mapped {
                let edge = |corner: usize| {
                    let end = Vec3::from(surface.position(triangle.corners[corner % 3]));
                    flattened(end - center, normal)
                };
                let cosine = dot(edge(member.corner + 2), edge(member.corner + 1)).clamp(-1.0, 1.0);
                let angle = acos(f64::from(cosine)) as f32;
                member.weighted = member.along_u * angle;
            }
        }
        let side = if self.upright { 1.0 } else { -1.0 };
        for member in &self.members {
            let mut sum = Vec3::ZERO;
            for other in &self.members {
                let together = !member.mapped
                    || !other.mapped
                    || member.triangle == other.triangle
                    || (dot(member.along_u, other.along_u) > -1.0
                        && dot(member.along_v, other.along_v) > -1.0);
                if together && other.mapped {
                    sum += other.weighted;
                }
            }
            let tangent = normalized(sum);
            tangents[member.triangle as usize * 3 + member.corner] =
                Some([tangent.x, tangent.y, tangent.z, side]);
        }
    }
}

/// Gives the corners of the triangles without a surface the tangent of the first corner of the others that is the same vertex.
fn give_to_unsound(triangles: &[Triangle], tangents: &mut [Option<[f32; 4]>]) {
    if triangles.iter().all(|triangle| triangle.sound) {
        return;
    }
    let mut first = vec![None; tangents.len()];
    for (index, triangle) in triangles.iter().enumerate() {
        if triangle.sound {
            for (i, &corner) in triangle.corners.iter().enumerate() {
                first[corner as usize].get_or_insert(index * 3 + i);
            }
        }
    }
    for (index, triangle) in triangles.iter().enumerate() {
        if !triangle.sound {
            for (i, &corner) in triangle.corners.iter().enumerate() {
                if let Some(same) = first[corner as usize] {
                    tangents[index * 3 + i] = tangents[same];
                }
            }
        }
    }
}

/// An edge of a sound triangle, ordered by the two corners that stand for its ends, then by its own place.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Edge {
    low: u32,
    high: u32,
    /// The corner that it starts from.
    start: u32,
}

/// Finds the triangle across each edge of the sound ones: the next, in the order of the edges, that takes the edge the other way and has no
/// neighbor there yet.
fn pair_neighbors(triangles: &mut [Triangle]) {
    let mut edges = Vec::with_capacity(triangles.len() * 3);
    for (index, triangle) in triangles.iter().enumerate() {
        if triangle.sound {
            for i in 0..3 {
                let (from, to) = (triangle.corners[i], triangle.corners[(i + 1) % 3]);
                edges.push(Edge {
                    low: from.min(to),
                    high: from.max(to),
                    start: (index * 3 + i) as u32,
                });
            }
        }
    }
    sort_edges(&mut edges);

    for (index, edge) in edges.iter().enumerate() {
        let (triangle, side) = (edge.start as usize / 3, edge.start as usize % 3);
        if triangles[triangle].neighbors[side] != NONE {
            continue;
        }
        let from = triangles[triangle].corners[side];
        let across = edges[index + 1..]
            .iter()
            .take_while(|other| (other.low, other.high) == (edge.low, edge.high))
            .map(|other| (other.start as usize / 3, other.start as usize % 3))
            .find(|&(other, side)| {
                triangles[other].corners[side] != from && triangles[other].neighbors[side] == NONE
            });
        if let Some((other, other_side)) = across {
            triangles[triangle].neighbors[side] = other as u32;
            triangles[other].neighbors[other_side] = triangle as u32;
        }
    }
}

/// Sorts `edges` as the code in C does: by their ends, then their triangle, but for those of the greatest `low`, which it leaves half
/// sorted. Which triangles are neighbors around that one vertex depends on it.
fn sort_edges(edges: &mut [Edge]) {
    let Some(greatest) = edges.iter().map(|edge| edge.low).max() else {
        return;
    };
    scramble_last(edges, greatest);
    let last = edges.iter().filter(|edge| edge.low == greatest).count();
    let (sorted, last) = edges.split_at_mut(edges.len() - last);
    sorted.sort_unstable();
    // Edges side by side that have the same ends are sorted, but for the last of them.
    let mut same: Vec<&mut [Edge]> = last.chunk_by_mut(|a, b| a.high == b.high).collect();
    same.pop();
    for edges in same {
        edges.sort_unstable();
    }
}

/// Puts the edges of the `greatest` `low` last, in the order that the code in C leaves them in.
///
/// It sorts all edges by `low`, then those of each `low` by `high`, but forgets the last `low`: an error
/// (<https://github.com/mmikk/MikkTSpace/issues/5>) that tools have had since. The edges forgotten stay where its first sort, a quicksort
/// that picks its pivots by a fixed draw, put them. This is that sort, without the parts that hold none of them, which are sorted after.
fn scramble_last(edges: &mut [Edge], greatest: u32) {
    const SEED: u32 = 39_871_946;
    let mut parts = vec![(edges, SEED)];
    while let Some((part, seed)) = parts.pop() {
        match part {
            [] | [_] => continue,
            [a, b] => {
                if a.low > b.low {
                    std::mem::swap(a, b);
                }
                continue;
            }
            _ => {}
        }
        let seed = seed
            .wrapping_add(seed.rotate_left(seed & 31))
            .wrapping_add(3);
        let pivot = part[seed as usize % part.len()].low;
        // Those before `left` are at most the pivot; those from `right` on, at least.
        let (mut left, mut right) = (0, part.len());
        loop {
            while part[left].low < pivot {
                left += 1;
            }
            while part[right - 1].low > pivot {
                right -= 1;
            }
            if left < right {
                part.swap(left, right - 1);
                left += 1;
                right -= 1;
            }
            if left >= right {
                break;
            }
        }
        let (rest, above) = part.split_at_mut(left);
        parts.push((above, seed));
        if pivot == greatest {
            parts.push((&mut rest[..right], seed));
        }
    }
}

/// A corner being welded.
#[derive(Clone, Copy)]
struct Placed {
    position: [f32; 3],
    corner: u32,
}

/// The corner that stands for each: one that holds the same position, normal and texture coordinates.
///
/// Which one it is decides the order of the edges and, where a zero has two signs, the bits read: it is the one that the code in C picks,
/// which sorts the corners into slices of the mesh along its longest side, then cuts each slice in two until all in it are at one place.
fn weld(surface: &Surface<'_>) -> Vec<u32> {
    const SLICES: usize = 2048;
    let corners = surface.indices.len() as u32 / 3 * 3;
    let mut welded: Vec<u32> = (0..corners).collect();
    let mut placed: Vec<Placed> = welded
        .iter()
        .map(|&corner| Placed {
            position: surface.position(corner),
            corner,
        })
        .collect();
    let (axis, min, max) = longest_side(&placed);
    let slice = |placed: &Placed| {
        // Not a number for a mesh at one place, which is then in the first slice.
        let along = SLICES as f32 * ((placed.position[axis] - min) / (max - min));
        (along as usize).min(SLICES - 1)
    };
    placed.sort_by_cached_key(|placed| slice(placed) as u16);
    for same_slice in placed.chunk_by_mut(|a, b| slice(a) == slice(b)) {
        weld_places(surface, &mut welded, same_slice);
    }
    welded
}

/// The axis along which `placed` spreads the most, with its least and its greatest coordinate there.
fn longest_side(placed: &[Placed]) -> (usize, f32, f32) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for Placed { position, .. } in placed {
        for axis in 0..3 {
            min[axis] = min[axis].min(position[axis]);
            max[axis] = max[axis].max(position[axis]);
        }
    }
    let [x, y, z] = [0, 1, 2].map(|axis| max[axis] - min[axis]);
    let axis = if y > x && y > z {
        1
    } else if z > x {
        2
    } else {
        0
    };
    (axis, min[axis], max[axis])
}

/// Welds the corners of `placed`, which it puts in another order. It calls itself as many times, one in the other, as ranges of `f32` are
/// halved before each axis holds one number: several hundred at most.
fn weld_places(surface: &Surface<'_>, welded: &mut [u32], placed: &mut [Placed]) {
    if placed.len() < 2 {
        return;
    }
    let (axis, min, max) = longest_side(placed);
    let middle = 0.5 * (max + min);
    if !middle.is_finite() {
        // The code in C welds nothing there: a mesh as large as numbers go.
        return;
    }
    if middle >= max || middle <= min {
        // The corners kept, each unlike the others.
        let mut kept: Vec<u32> = Vec::new();
        for Placed { corner, .. } in placed {
            match kept.iter().find(|&&same| surface.same(same, *corner)) {
                Some(&same) => welded[*corner as usize] = same,
                None => kept.push(*corner),
            }
        }
        return;
    }
    let (mut left, mut right) = (0, placed.len());
    loop {
        while left < right && placed[left].position[axis] < middle {
            left += 1;
        }
        while left < right && placed[right - 1].position[axis] >= middle {
            right -= 1;
        }
        if left >= right {
            break;
        }
        placed.swap(left, right - 1);
        left += 1;
        right -= 1;
    }
    let (below, above) = placed.split_at_mut(left);
    weld_places(surface, welded, below);
    weld_places(surface, welded, above);
}
