//! Matrices and transforms, number by number: each operation against the plain formula, on numbers that are all different, so that one
//! left out or put in another's place shows.

use slime_math::{
    Affine3, DAffine3, DMat3, DMat4, DQuat, DVec3, DVec4, EulerRot, Mat3, Mat4, Vec3,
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
