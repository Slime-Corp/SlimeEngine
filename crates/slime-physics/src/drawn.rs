//! What the tests of hulls draw at random, the same at each run.

use slime_math::{Quat, Vec3};

/// How many of `count` cases are looked at: fewer in a debug build, which is some twenty times slower.
pub(crate) const fn cases(count: usize) -> usize {
    if cfg!(debug_assertions) {
        count / 20
    } else {
        count
    }
}

/// Numbers that look drawn at random, from 0 to 1, the same at each run.
pub(crate) struct Drawn(pub u64);

impl Drawn {
    pub fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 40) as f32 / (1 << 24) as f32
    }

    pub fn among(&mut self, count: usize) -> usize {
        (self.next() * count as f32) as usize
    }

    /// In a cube two metres wide.
    pub fn place(&mut self) -> Vec3 {
        Vec3::new(self.next(), self.next(), self.next()) * 2.0 - Vec3::ONE
    }

    /// Points of every kind: rocks, balls, boxes, slabs, grids, prisms, rods, lenses, each more or less worn.
    pub fn points(&mut self) -> Vec<Vec3> {
        let count = 4 + self.among(60);
        let kind = self.among(9);
        let worn = [0.0, 1e-7, 1e-5, 1e-4, 1e-3, 1e-2][self.among(6)];
        let mut points: Vec<Vec3> = Vec::new();
        for rank in 0..count {
            let place = self.place();
            points.push(match kind {
                0 => place,
                1 => place.normalize_or(Vec3::X),
                2 => place.map(f32::signum),
                3 => place * Vec3::new(1.0, 0.01, 1.0),
                4 => (place * 2.0).map(f32::round),
                5 => {
                    let turn = (rank / 2 % 12) as f32 / 12.0;
                    let round = Quat::from_rotation_y(turn * std::f32::consts::TAU) * Vec3::X;
                    round + Vec3::Y * (rank % 2) as f32
                }
                6 => place * Vec3::new(0.02, 1.0, 0.03),
                // A lens, sharp all around.
                7 if rank < 2 => Vec3::Y * (rank as f32 - 0.5) * 0.02,
                7 => (place * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::X),
                _ => place.normalize_or(Vec3::X) * place.x.abs(),
            });
        }
        let turn = Quat::from_scaled_axis(self.place() * 3.0);
        let size = [0.01, 0.1, 1.0, 1.0, 10.0, 150.0][self.among(6)];
        let away = self.place() * [0.0, 0.0, 1.0, 400.0][self.among(4)];
        for point in &mut points {
            let worn = self.place() * worn;
            *point = turn * (*point + worn) * size + away;
        }
        points
    }
}

impl Drawn {
    /// A turn of any kind: none, by a hair, by a quarter, or any.
    pub fn turn(&mut self) -> Quat {
        let any = self.place() * 4.0;
        match self.among(5) {
            0 => Quat::IDENTITY,
            1 => Quat::from_scaled_axis(any * 1e-4),
            2 => Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 * self.among(4) as f32),
            _ => Quat::from_scaled_axis(any),
        }
    }

    /// A rock, a crate, a wedge, a slab or a rod around its origin, some decimetres to some metres wide.
    pub fn rock(&mut self) -> Vec<Vec3> {
        let size = Vec3::new(self.next(), self.next(), self.next()) * 0.9 + Vec3::splat(0.1);
        let kind = self.among(4);
        let count = [8, 6, 12, 40][kind];
        let corner = |rank: usize, bit: usize| if rank >> bit & 1 == 0 { -1.0 } else { 1.0 };
        (0..count)
            .map(|rank| match kind {
                0 => Vec3::new(corner(rank, 0), corner(rank, 1), corner(rank, 2)) * size,
                1 => {
                    let high = if rank % 3 == 2 { 1.0 } else { -1.0 };
                    let side = [-1.0, 1.0, 0.0][rank % 3];
                    Vec3::new(side, high, corner(rank / 3, 0)) * size
                }
                _ => self.place().normalize_or(Vec3::X) * size,
            })
            .collect()
    }
}
