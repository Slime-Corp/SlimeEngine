//! Meshes drawn from a seed, whose tangents `tests/tangents.rs` holds to the bit, and `reference/` has MikkTSpace's own code judge: the same
//! file, so that both see the same meshes.

use slime_cook::tangents::Surface;

/// The number whose square is the least that the method divides by: 2⁻⁶³.
const LEAST_ROOT: f32 = f32::from_bits(0x2000_0000);

/// A mesh to compute the tangents of, `v` up the image.
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn surface(&self) -> Surface<'_> {
        Surface {
            positions: &self.positions,
            normals: &self.normals,
            uvs: &self.uvs,
            indices: &self.indices,
        }
    }

    /// A mesh drawn from `seed`, small, whose vertices share few values: triangles without a surface or a texture, edges of more than two triangles,
    /// textures mirrored, zeros of both signs.
    pub fn drawn(seed: u64) -> Self {
        let mut random = Random(seed);
        // How large its numbers are: usual ones, then so small or so large that products leave the range, or come near the least that the
        // method divides by.
        let size =
            [1.0, 0.1, 1e-20, 1e19, 3e38, f32::MIN_POSITIVE][random.below(20).saturating_sub(14)];
        let uv_size = [1.0, LEAST_ROOT, f32::MIN_POSITIVE][random.below(20).saturating_sub(17)];
        let vertices = 3 + random.below(if seed.is_multiple_of(10) { 200 } else { 12 });
        let triangles = 1 + random.below(3 * vertices);
        let steps = 2 + random.below(4);
        let smooth = random.below(3) == 0;
        let mut number = |random: &mut Random| {
            let step = random.below(2 * steps + 1) as f32 - steps as f32;
            let sign = if random.below(2) == 0 { 1.0 } else { -1.0 };
            let part = if smooth {
                random.below(1 << 20) as f32 / (1 << 20) as f32
            } else {
                0.0
            };
            sign * (step + part) / steps as f32
        };
        let numbers = |random: &mut Random, number: &mut dyn FnMut(&mut Random) -> f32| {
            [number(random), number(random), number(random)]
        };
        let mut mesh = Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
        };
        for _ in 0..vertices {
            let position = numbers(&mut random, &mut number);
            mesh.positions.push(position.map(|x| x * size));
            let [x, y, z] = numbers(&mut random, &mut number);
            let length = (x * x + y * y + z * z).sqrt();
            mesh.normals.push(if length == 0.0 || random.below(4) != 0 {
                [0.0, 0.0, 1.0]
            } else {
                [x / length, y / length, z / length]
            });
            mesh.uvs
                .push([number(&mut random), number(&mut random)].map(|x| x * uv_size));
        }
        for _ in 0..triangles * 3 {
            mesh.indices.push(random.below(vertices) as u32);
        }
        mesh
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    /// A whole number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) % bound as u64) as usize
    }
}
