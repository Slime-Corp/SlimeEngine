//! The golden hashes: those of the bits of the crate's results, the same on every system and in every build.
//!
//! A hash that changes means that a result moved. Version 1's never do once something kept rests on them (`slime_math::v1`); until
//! then, whoever moves one on purpose writes the hash that the failure gives here, and says why in the commit.

use slime_math::{
    self as math, Affine, EulerRot, Matrix3, Matrix4, Quaternion, Real, Vector2, Vector3, Vector4,
};

/// FNV-1a, on the bits of numbers.
struct Hash(u64);

/// A number whose bits are hashed. Any that is not a number counts as one same: their bits differ between processors.
trait Bits: Real {
    fn bits(self) -> u64;
    /// The number of this type nearest to `x`.
    fn near(x: f64) -> Self;
    /// The number that these random bits are, of any size.
    fn any(bits: u64) -> Self;
}

impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(if self.is_nan() {
            u32::MAX
        } else {
            self.to_bits()
        })
    }
    fn near(x: f64) -> Self {
        x as Self
    }
    fn any(bits: u64) -> Self {
        Self::from_bits((bits >> 32) as u32)
    }
}

impl Bits for f64 {
    fn bits(self) -> u64 {
        if self.is_nan() {
            u64::MAX
        } else {
            self.to_bits()
        }
    }
    fn near(x: f64) -> Self {
        x
    }
    fn any(bits: u64) -> Self {
        Self::from_bits(bits)
    }
}

impl Hash {
    const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn write<T: Bits>(&mut self, numbers: &[T]) {
        for number in numbers {
            for byte in number.bits().to_le_bytes() {
                self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
}

/// SplitMix64, whose numbers are those of its seed on every system.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number between −`size` and `size`.
    fn within<T: Bits>(&mut self, size: f64) -> T {
        T::near(((self.next() >> 11) as f64 / (1_u64 << 52) as f64 - 1.0) * size)
    }

    /// A number as the functions may meet: any bits at all, or one near 1, or one of a few units.
    fn argument<T: Bits>(&mut self) -> T {
        match self.next() % 4 {
            0 => T::any(self.next()),
            1 => self.within(1.0),
            2 => T::ONE + self.within(0.01),
            _ => self.within(40.0),
        }
    }

    fn vector<T: Bits>(&mut self) -> Vector3<T> {
        Vector3::new(self.within(10.0), self.within(10.0), self.within(10.0))
    }

    fn rotation<T: Bits>(&mut self) -> Quaternion<T> {
        Quaternion::from_axis_angle(self.vector().normalize_or(Vector3::Y), self.within(6.0))
    }
}

const COUNT: usize = 20_000;

fn of_function<T: Bits>(function: impl Fn(T, T) -> T) -> u64 {
    let (mut random, mut hash) = (Random(1), Hash::new());
    for _ in 0..COUNT {
        let (x, y) = (random.argument(), random.argument());
        hash.write(&[function(x, y)]);
    }
    hash.0
}

/// Compares every hash at once, so that one run says all those that moved.
fn compare(found: &[(&str, u64, u64)], expected: &[(&str, u64, u64)]) {
    let lines = |hashes: &[(&str, u64, u64)]| {
        hashes
            .iter()
            .map(|(name, narrow, wide)| format!("(\"{name}\", {narrow:#018x}, {wide:#018x}),\n"))
            .collect::<String>()
    };
    assert!(
        found == expected,
        "the results moved; found:\n{}",
        lines(found)
    );
}

/// The two hashes of a function of one number, or of two, `y` the second.
macro_rules! hashed {
    ($name:ident of one) => {
        (
            stringify!($name),
            of_function::<f32>(|x, _| math::$name(x)),
            of_function::<f64>(|x, _| math::$name(x)),
        )
    };
    ($name:ident of two) => {
        (
            stringify!($name),
            of_function::<f32>(|x, y| math::$name(x, y)),
            of_function::<f64>(|x, y| math::$name(x, y)),
        )
    };
}

#[test]
fn the_functions_give_the_same_bits() {
    let found = [
        hashed!(sin of one),
        hashed!(cos of one),
        hashed!(tan of one),
        hashed!(asin of one),
        hashed!(acos of one),
        hashed!(atan of one),
        hashed!(atan2 of two),
        hashed!(exp of one),
        hashed!(exp2 of one),
        hashed!(ln of one),
        hashed!(log2 of one),
        hashed!(log10 of one),
        hashed!(pow of two),
        hashed!(hypot of two),
        (
            "powi",
            of_function::<f32>(|x, y| math::powi(x, y as i32)),
            of_function::<f64>(|x, y| math::powi(x, y as i32)),
        ),
    ];
    compare(&found, FUNCTIONS);
}

fn of_vectors<T: Bits>() -> u64 {
    let (mut random, mut hash) = (Random(2), Hash::new());
    for _ in 0..COUNT / 10 {
        let (a, b) = (random.vector::<T>(), random.vector::<T>());
        let share = random.within(1.0);
        for vector in [
            a + b,
            a - b,
            a * b,
            a / b,
            a * share,
            a / share,
            -a,
            a.cross(b),
            a.normalize(),
            a.lerp(b, share),
            a.min(b),
            a.max(b),
            a.abs(),
            a.floor(),
            a.round(),
            a.fract(),
            a.clamp_length_max(T::TWO),
            a.any_orthogonal_vector(),
            a.normalize().any_orthonormal_vector(),
        ] {
            hash.write(&vector.to_array());
        }
        hash.write(&[
            a.dot(b),
            a.length(),
            a.distance(b),
            a.max_element(),
            a.element_sum(),
            a.angle_between(b),
        ]);
        let (a, b) = (a.truncate(), b.extend(share));
        hash.write(&(Vector2::from_angle(share).rotate(a) + a.perp()).to_array());
        hash.write(&(b.normalize() * b.dot(Vector4::ONE)).to_array());
    }
    hash.0
}

fn of_rotations<T: Bits>() -> u64 {
    let (mut random, mut hash) = (Random(3), Hash::new());
    for _ in 0..COUNT / 10 {
        let (a, b) = (random.rotation::<T>(), random.rotation::<T>());
        let (vector, share) = (random.vector::<T>(), random.within(1.0));
        for rotation in [
            a,
            a * b,
            a.inverse(),
            a.lerp(b, share),
            a.slerp(b, share),
            (a * b).normalize(),
            Quaternion::from_scaled_axis(vector),
            Quaternion::from_mat3(&Matrix3::from_quat(a)),
            Quaternion::from_rotation_arc(vector.normalize(), a * Vector3::X),
        ] {
            hash.write(&rotation.to_array());
        }
        hash.write(&(a * vector).to_array());
        hash.write(&a.to_scaled_axis().to_array());
        hash.write(&[a.angle_between(b), a.dot(b)]);
        for order in [EulerRot::XYZ, EulerRot::YXZ] {
            let (first, second, third) = a.to_euler(order);
            hash.write(&[first, second, third]);
            hash.write(&Quaternion::from_euler(order, first, second, third).to_array());
        }
    }
    hash.0
}

fn of_transforms<T: Bits>() -> u64 {
    let (mut random, mut hash) = (Random(4), Hash::new());
    for _ in 0..COUNT / 10 {
        let mut affine = || {
            let scale = random.vector::<T>().abs() + Vector3::ONE;
            Affine::from_scale_rotation_translation(scale, random.rotation(), random.vector())
        };
        let (a, b) = (affine(), affine());
        let point = b.translation;
        let (scale, rotation, _) = (a * b).to_scale_rotation_translation();
        hash.write(&scale.to_array());
        hash.write(&rotation.to_array());
        let (m, n) = (Matrix4::from(a), Matrix4::from(b));
        let projection = Matrix4::perspective_infinite_reverse(T::ONE, T::TWO, T::HALF);
        for matrix in [
            Matrix4::from(a * b),
            Matrix4::from(a.inverse()),
            m * n,
            m.inverse(),
            m.transpose(),
            projection * m,
            (projection * m).inverse(),
            Matrix4::look_at(a.translation, point, Vector3::Y),
        ] {
            hash.write(&matrix.to_cols_array());
        }
        hash.write(&[m.determinant(), a.matrix3.determinant()]);
        hash.write(
            &(a.transform_point3(point) + a.transform_vector3(point) + m.transform_point3(point))
                .to_array(),
        );
        hash.write(&(projection * m).project_point3(point).to_array());
    }
    hash.0
}

#[test]
fn vectors_rotations_and_transforms_give_the_same_bits() {
    let found = [
        ("vectors", of_vectors::<f32>(), of_vectors::<f64>()),
        ("rotations", of_rotations::<f32>(), of_rotations::<f64>()),
        ("transforms", of_transforms::<f32>(), of_transforms::<f64>()),
    ];
    compare(&found, TYPES);
}

/// For each function, the hash of its results in `f32`, then in `f64`.
const FUNCTIONS: &[(&str, u64, u64)] = &[
    ("sin", 0x7f97_39a3_c981_0831, 0x99e7_ea8e_626b_9ffc),
    ("cos", 0x83f7_ec5a_f5c6_c52a, 0x32a5_5fb3_ef1f_2f57),
    ("tan", 0x87c7_ff9b_4245_f7de, 0xf8c8_0a23_3a88_ca40),
    ("asin", 0x1b32_4879_d2c6_d317, 0x137e_aecf_0646_7186),
    ("acos", 0x53b3_016b_9226_642e, 0x802c_dd41_436e_b781),
    ("atan", 0x414f_0b08_7f66_10ad, 0xadfb_95d6_e737_442c),
    ("atan2", 0xbad5_ebd2_637c_b249, 0x5186_4a80_441f_5cda),
    ("exp", 0xb0ed_98f4_ed35_5388, 0x412a_1452_4478_8430),
    ("exp2", 0xf22d_02fc_58e7_a75a, 0x59b9_05d6_9f73_6a15),
    ("ln", 0x4618_c3af_0bb3_cabd, 0x2c3a_6afa_1803_59c5),
    ("log2", 0xb17b_e373_3de8_da3e, 0xd39d_50fa_c3fb_0336),
    ("log10", 0xa642_9256_5acb_b964, 0xc0c4_3afb_9ec1_bd5c),
    ("pow", 0xda10_5959_5fe2_958b, 0x3718_a46e_f8b8_ff74),
    ("hypot", 0xd498_8d6b_622e_4bf2, 0x81f7_0be1_2170_7565),
    ("powi", 0xd7a2_ff55_8657_48a5, 0x8192_3459_b742_9c22),
];

/// The same for what the types compute.
const TYPES: &[(&str, u64, u64)] = &[
    ("vectors", 0x240d_205b_a81c_b1ce, 0x4b37_1884_54b2_d9cd),
    ("rotations", 0x4df7_7965_eb48_d566, 0x6b67_0781_e06f_b3e4),
    ("transforms", 0x5d26_8283_0362_b711, 0x47a6_0ef5_c13c_71ae),
];
