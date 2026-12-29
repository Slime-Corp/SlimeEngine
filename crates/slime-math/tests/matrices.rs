//! Matrices and transforms, number by number: each operation against the plain formula, on numbers that are all different, so that one
//! left out or put in another's place shows.

use slime_math::{
    Affine3, DAffine3, DMat3, DMat4, DQuat, DVec3, DVec4, EulerRot, Mat3, Mat4, Quat, Vec3, Vec4,
};

const NEAR: f64 = 1e-12;

/// The number of the column `column` and the row `row`, none twice, for `which` of two matrices.
fn number(which: usize, column: usize, row: usize) -> f64 {
    (which * 16 + column * 4 + row) as f64 * 1.25 + 0.5
}

fn three(number: impl Fn(usize, usize) -> f64) -> DMat3 {
    let column = |c| DVec3::new(number(c, 0), number(c, 1), number(c, 2));
    DMat3::from_cols(column(0), column(1), column(2))
}

fn four(number: impl Fn(usize, usize) -> f64) -> DMat4 {
    DMat4::from_cols_array(&std::array::from_fn(|n| number(n / 4, n % 4)))
}

#[test]
fn matrices_are_computed_number_by_number() {
    let (a, b) = (three(|c, r| number(0, c, r)), three(|c, r| number(1, c, r)));
    let of = |which: usize| move |c: usize, r: usize| number(which, c, r);
    assert_eq!(a + b, three(|c, r| of(0)(c, r) + of(1)(c, r)));
    assert_eq!(a - b, three(|c, r| of(0)(c, r) - of(1)(c, r)));
    assert_eq!(-a, three(|c, r| -of(0)(c, r)));
    assert_eq!(a * 3.0, three(|c, r| of(0)(c, r) * 3.0));
    assert_eq!(a / 4.0, three(|c, r| of(0)(c, r) / 4.0));
    assert_eq!((-a).abs(), a);
    assert_eq!(a.transpose(), three(|c, r| of(0)(r, c)));
    let product = |c, r| (0..3).map(|n| of(0)(n, r) * of(1)(c, n)).sum::<f64>();
    assert_eq!(a * b, three(product));
    assert_eq!(a.as_mat3().as_dmat3(), a);

    let (a, b) = (four(of(0)), four(of(1)));
    assert_eq!(a.transpose(), four(|c, r| of(0)(r, c)));
    let product = |c, r| (0..4).map(|n| of(0)(n, r) * of(1)(c, n)).sum::<f64>();
    assert_eq!(a * b, four(product));
    assert_eq!(a.as_mat4().as_dmat4(), a);
    assert_eq!(DMat3::from_mat4(a), three(of(0)));
}

#[test]
fn a_number_far_or_infinite_is_seen_wherever_it_is() {
    for place in 0..16 {
        let with = |value: f64| four(|c, r| if c * 4 + r == place { value } else { 1.0 });
        assert!(!with(1.5).abs_diff_eq(with(1.0), 0.25), "{place}");
        assert!(with(1.5).abs_diff_eq(with(1.0), 0.5), "{place}");
        assert!(!with(f64::INFINITY).is_finite(), "{place}");
    }
    for place in 0..12 {
        let with = |value: f64| {
            let number = |c: usize, r: usize| if c * 3 + r == place { value } else { 1.0 };
            DAffine3 {
                matrix3: three(number),
                translation: DVec3::new(number(3, 0), number(3, 1), number(3, 2)),
            }
        };
        assert!(!with(1.5).abs_diff_eq(with(1.0), 0.25), "{place}");
        assert!(with(1.5).abs_diff_eq(with(1.0), 0.5), "{place}");
        assert!(!with(f64::NAN).is_finite(), "{place}");
        if place < 9 {
            assert!(
                !with(1.5).matrix3.abs_diff_eq(with(1.0).matrix3, 0.25),
                "{place}"
            );
            assert!(!with(f64::NAN).matrix3.is_finite(), "{place}");
        }
    }
    assert!(DMat4::IDENTITY.is_finite() && DAffine3::IDENTITY.is_finite());
}

/// Each way to make a matrix or a transform, against the scale, the rotation and the move done one after the other.
#[test]
fn each_way_to_make_one_does_what_it_says() {
    let (scale, to) = (DVec3::new(2.0, 3.0, 5.0), DVec3::new(7.0, 11.0, 13.0));
    let point = DVec3::new(0.3, -0.7, 1.9);
    let turn = DQuat::from_euler(EulerRot::YXZ, 0.4, 0.5, 0.6);
    let check = |matrix: DMat4, affine: DAffine3, wanted: DVec3, what: &str| {
        assert!(
            matrix.transform_point3(point).abs_diff_eq(wanted, NEAR),
            "{what}"
        );
        assert!(
            affine.transform_point3(point).abs_diff_eq(wanted, NEAR),
            "{what}"
        );
        assert_eq!(DMat4::from(affine), matrix, "{what}");
        assert_eq!(DAffine3::from_mat4(matrix), affine, "{what}");
        assert_eq!(
            matrix * point.extend(1.0),
            matrix.transform_point3(point).extend(1.0),
            "{what}"
        );
    };
    check(
        DMat4::from_translation(to),
        DAffine3::from_translation(to),
        point + to,
        "a move",
    );
    check(
        DMat4::from_scale(scale),
        DAffine3::from_scale(scale),
        scale * point,
        "a scale",
    );
    check(
        DMat4::from_quat(turn),
        DAffine3::from_quat(turn),
        turn * point,
        "a rotation",
    );
    check(
        DMat4::from_rotation_translation(turn, to),
        DAffine3::from_rotation_translation(turn, to),
        turn * point + to,
        "a rotation and a move",
    );
    check(
        DMat4::from_scale_rotation_translation(scale, turn, to),
        DAffine3::from_scale_rotation_translation(scale, turn, to),
        turn * (scale * point) + to,
        "the three",
    );
    for (axis, matrix, affine) in [
        (
            DVec3::X,
            DMat4::from_rotation_x(0.4),
            DAffine3::from_rotation_x(0.4),
        ),
        (
            DVec3::Y,
            DMat4::from_rotation_y(0.4),
            DAffine3::from_rotation_y(0.4),
        ),
        (
            DVec3::Z,
            DMat4::from_rotation_z(0.4),
            DAffine3::from_rotation_z(0.4),
        ),
    ] {
        let turned = DQuat::from_axis_angle(axis, 0.4) * point;
        check(matrix, affine, turned, "a rotation around an axis");
    }
    for order in [EulerRot::XYZ, EulerRot::YXZ] {
        let turn = DQuat::from_euler(order, 0.4, 0.5, 0.6);
        assert_eq!(
            DMat4::from_euler(order, 0.4, 0.5, 0.6),
            DMat4::from_quat(turn)
        );
    }
    let direction = DMat4::from_rotation_translation(turn, to).transform_vector3(point);
    assert!(direction.abs_diff_eq(turn * point, NEAR));
    assert_eq!(
        DMat4::from_translation(to).row(1),
        DVec4::new(0.0, 1.0, 0.0, 11.0)
    );
}

/// The engine works in `f32` as well as in `f64`.
#[test]
fn both_types_do_the_same() {
    let (scale, to) = (Vec3::new(2.0, 3.0, 5.0), Vec3::new(7.0, 11.0, 13.0));
    let turn = DQuat::from_euler(EulerRot::XYZ, 0.4, 0.5, 0.6);
    let narrow = Affine3::from_scale_rotation_translation(scale, turn.as_quat(), to);
    let wide = DAffine3::from_scale_rotation_translation(scale.as_dvec3(), turn, to.as_dvec3());
    assert!(
        Mat4::from(narrow)
            .as_dmat4()
            .abs_diff_eq(DMat4::from(wide), 1e-6)
    );
    assert!((narrow.matrix3 * narrow.matrix3.inverse()).abs_diff_eq(Mat3::IDENTITY, 1e-6));
}

/// Products against the plain formulas, in the order that the crate promises, to the last bit: on numbers taken among zeros of both signs,
/// infinities, the smallest, the largest and plain ones, so that a sum begun or ordered otherwise shows.
macro_rules! products_to_the_last_bit {
    ($test:ident, $number:ident, $matrix3:ident, $matrix4:ident, $affine:ident, $rotation:ident, $three:ident, $four:ident) => {
        #[test]
        fn $test() {
            const NUMBERS: [$number; 16] = [
                0.0,
                -0.0,
                0.0,
                -0.0,
                1.0,
                -1.0,
                0.1,
                -0.7,
                3.3,
                -12.9,
                1.0 + $number::EPSILON,
                $number::MIN_POSITIVE,
                -$number::MIN_POSITIVE * $number::EPSILON,
                $number::MAX,
                $number::INFINITY,
                $number::NEG_INFINITY,
            ];
            let mut state = 1_u64;
            let mut next = || {
                state = state.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1);
                NUMBERS[(state >> 60) as usize]
            };
            // Bits, any two that are not numbers counting as the same.
            let same = |name: &str, found: &[$number], expected: &[$number]| {
                let same = |(a, b): (&$number, &$number)| {
                    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
                };
                assert_eq!(found.len(), expected.len(), "{name}");
                assert!(
                    found.iter().zip(expected).all(same),
                    "{name}: {found:?} for {expected:?}"
                );
            };
            // The sum of the columns of `size` numbers of `matrix`, each by a number of `vector`.
            let by = |matrix: &[$number], size: usize, vector: &[$number]| -> Vec<$number> {
                (0..size)
                    .map(|row| {
                        let first = matrix[row] * vector[0];
                        (1..vector.len()).fold(first, |sum, column| {
                            matrix[column * size + row].mul_add(vector[column], sum)
                        })
                    })
                    .collect()
            };
            let each = |matrix: &[$number], size: usize, others: &[$number]| -> Vec<$number> {
                (others.chunks(size))
                    .flat_map(|other| by(matrix, size, other))
                    .collect()
            };
            for _ in 0..20_000 {
                let (a, b): ([$number; 16], [$number; 16]) = (
                    std::array::from_fn(|_| next()),
                    std::array::from_fn(|_| next()),
                );
                let (m, n) = ($matrix4::from_cols_array(&a), $matrix4::from_cols_array(&b));
                same("Mat4 by Mat4", &(m * n).to_cols_array(), &each(&a, 4, &b));
                let v = $four::new(b[0], b[1], b[2], b[3]);
                same("Mat4 by Vec4", &(m * v).to_array(), &by(&a, 4, &b[..4]));

                let v = v.truncate();
                let turned = by(&a, 4, &b[..3]);
                same(
                    "Mat4, a direction",
                    &m.transform_vector3(v).to_array(),
                    &turned[..3],
                );
                let moved: Vec<_> = (0..3).map(|row| turned[row] + a[12 + row]).collect();
                same("Mat4, a point", &m.transform_point3(v).to_array(), &moved);

                let three = |a: &[$number]| {
                    let column = |n: usize| $three::new(a[n], a[n + 1], a[n + 2]);
                    (
                        $matrix3::from_cols(column(0), column(3), column(6)),
                        column(9),
                    )
                };
                let ((p, to), (q, from)) = (three(&a), three(&b));
                same(
                    "Mat3 by Vec3",
                    &(p * v).to_array(),
                    &by(&a[..9], 3, &b[..3]),
                );
                same(
                    "Mat3 by Mat3",
                    &(p * q).to_cols_array(),
                    &each(&a[..9], 3, &b[..9]),
                );

                let (first, second) = (
                    $affine {
                        matrix3: p,
                        translation: to,
                    },
                    $affine {
                        matrix3: q,
                        translation: from,
                    },
                );
                let mut expected = each(&a[..9], 3, &b[..12]);
                (0..3).for_each(|row| expected[9 + row] += a[9 + row]);
                same(
                    "Affine3 by Affine3",
                    &(first * second).to_cols_array(),
                    &expected,
                );

                let ([ax, ay, az, aw], [bx, by, bz, bw]) =
                    ([a[0], a[1], a[2], a[3]], [b[0], b[1], b[2], b[3]]);
                let turn =
                    $rotation::from_xyzw(ax, ay, az, aw) * $rotation::from_xyzw(bx, by, bz, bw);
                let expected = [
                    aw * bx + ax * bw + ay * bz - az * by,
                    aw * by - ax * bz + ay * bw + az * bx,
                    aw * bz + ax * by - ay * bx + az * bw,
                    aw * bw - ax * bx - ay * by - az * bz,
                ];
                same("Quat by Quat", &turn.to_array(), &expected);
            }
        }
    };
}

products_to_the_last_bit!(
    products_are_the_plain_formulas_to_the_last_bit_in_f32,
    f32,
    Mat3,
    Mat4,
    Affine3,
    Quat,
    Vec3,
    Vec4
);
products_to_the_last_bit!(
    products_are_the_plain_formulas_to_the_last_bit_in_f64,
    f64,
    DMat3,
    DMat4,
    DAffine3,
    DQuat,
    DVec3,
    DVec4
);
