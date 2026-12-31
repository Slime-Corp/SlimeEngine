//! The tangents that `slime_cook::tangents` computes: the same bits on every system, those of MikkTSpace's own code.

mod drawn;

use drawn::Mesh;
use slime_cook::tangents::{Surface, corner_tangents};

/// The hash of the tangents of the first drawn meshes. `crates/slime-cook/reference` compares those, and many more, with what MikkTSpace's own
/// code gives: run it before this hash is changed.
#[test]
fn drawn_meshes_keep_the_bits_of_their_tangents() {
    // The first mesh whose corners are welded otherwise once the grid that finds them has half its slices.
    const NEEDS_EVERY_SLICE: u64 = 9_940;
    let mut hasher = blake3::Hasher::new();
    for seed in (0..5_000).chain([NEEDS_EVERY_SLICE]) {
        for tangent in corner_tangents(Mesh::drawn(seed).surface()) {
            match tangent {
                // What is not a number has bits that differ between processors.
                Some(tangent) => tangent.map(|x| {
                    let bits = if x.is_nan() { u32::MAX } else { x.to_bits() };
                    hasher.update(&bits.to_le_bytes());
                }),
                None => [(); 4].map(|()| {
                    hasher.update(b"none");
                }),
            };
        }
    }
    assert_eq!(
        hasher.finalize().to_hex().as_str(),
        "5e1286f61a9cbb68b46ac2bebb8595f340253d2e7edc78be6ecd2548718867b5"
    );
}

#[test]
fn a_corner_that_no_mapped_triangle_reaches_has_no_tangent() {
    let positions = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let tangents = |uvs: [[f32; 2]; 4], indices: &[u32]| {
        corner_tangents(Surface {
            positions: &positions,
            normals: &normals,
            uvs: &uvs,
            indices,
        })
    };
    // The texture's `u` along x, then a texture of one point.
    let mapped = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let along_x = Some([1.0, 0.0, 0.0, 1.0]);
    assert_eq!(tangents(mapped, &[0, 1, 2]), [along_x; 3]);
    assert_eq!(tangents([[0.0; 2]; 4], &[0, 1, 2]), [None; 3]);
    assert_eq!(tangents(mapped, &[]), []);
    // A triangle without a surface takes those of the corners it shares; the last vertex is its own.
    assert_eq!(
        tangents(mapped, &[1, 1, 3, 0, 1, 2]),
        [along_x, along_x, None, along_x, along_x, along_x]
    );
    assert_eq!(tangents(mapped, &[1, 1, 3]), [None; 3]);
}

/// Triangles around one vertex, so many that they would overflow the thread's stack if each called the next.
#[test]
fn a_large_fan_of_triangles_is_one_group() {
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(large_fan)
        .expect("a thread")
        .join()
        .expect("the fan's tangents");
}

fn large_fan() {
    let count = 6_000;
    let mut positions = vec![[0.0, 0.0, 0.0]];
    for step in 0..=count {
        let along = step as f32 / count as f32;
        positions.push([along, 1.0, 0.0]);
    }
    let uvs: Vec<[f32; 2]> = positions.iter().map(|&[x, y, _]| [x, y]).collect();
    let indices: Vec<u32> = (1..=count).flat_map(|edge| [0, edge + 1, edge]).collect();
    let tangents = corner_tangents(Surface {
        positions: &positions,
        normals: &vec![[0.0, 0.0, 1.0]; positions.len()],
        uvs: &uvs,
        indices: &indices,
    });
    for tangent in tangents {
        let [x, _, _, side] = tangent.expect("a tangent");
        assert!((x - 1.0).abs() < 1e-3 && side == 1.0, "{tangent:?}");
    }
}
