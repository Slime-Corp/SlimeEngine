//! What the types compute, judged by the laws of geometry and by examples worked out by hand.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use slime_math::{
    Affine3, DAffine3, DMat3, DMat4, DQuat, DVec2, DVec3, DVec4, EulerRot, Mat4, Quat, Real, Vec2,
    Vec3, Vec4, tan,
};

const NEAR: f64 = 1e-12;

/// Numbers from −1 to 1, the same at each run.
struct Random(u64);

impl Random {
    fn number(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1_u64 << 52) as f64 - 1.0
    }

    fn vector(&mut self) -> DVec3 {
        DVec3::new(self.number(), self.number(), self.number())
    }

    fn rotation(&mut self) -> DQuat {
        DQuat::from_axis_angle(self.vector().normalize(), self.number() * PI)
    }

    fn affine(&mut self) -> DAffine3 {
        let scale = self.vector().abs() + DVec3::splat(0.5);
        DAffine3::from_scale_rotation_translation(scale, self.rotation(), self.vector() * 10.0)
    }
}

fn many(mut check: impl FnMut(&mut Random)) {
    let mut random = Random(7);
    for _ in 0..500 {
        check(&mut random);
    }
}

#[test]
fn axes_turn_the_right_way() {
    let quarter = FRAC_PI_2;
    for (rotation, from, to) in [
        (DQuat::from_rotation_x(quarter), DVec3::Y, DVec3::Z),
        (DQuat::from_rotation_y(quarter), DVec3::Z, DVec3::X),
        (DQuat::from_rotation_z(quarter), DVec3::X, DVec3::Y),
    ] {
        assert!((rotation * from).abs_diff_eq(to, NEAR));
        assert!((DMat3::from_quat(rotation) * from).abs_diff_eq(to, NEAR));
        assert!((DMat4::from_quat(rotation) * from.extend(0.0)).abs_diff_eq(to.extend(0.0), NEAR));
    }
    assert_eq!(DVec3::X.cross(DVec3::Y), DVec3::Z);
    assert!(DVec2::from_angle(quarter).abs_diff_eq(DVec2::Y, NEAR));
    assert!(
        DVec2::from_angle(0.3)
            .rotate(DVec2::from_angle(0.4))
            .abs_diff_eq(DVec2::from_angle(0.7), NEAR)
    );
}

#[test]
fn a_product_does_the_right_side_first() {
    many(|random| {
        let (a, b, point) = (random.affine(), random.affine(), random.vector());
        let expected = a.transform_point3(b.transform_point3(point));
        assert!(
            (a * b)
                .transform_point3(point)
                .abs_diff_eq(expected, NEAR * 100.0)
        );
        let (m, n) = (DMat4::from(a), DMat4::from(b));
        assert!(
            (m * n)
                .transform_point3(point)
                .abs_diff_eq(expected, NEAR * 100.0)
        );
        let (p, q) = (random.rotation(), random.rotation());
        assert!((p * q * point).abs_diff_eq(p * (q * point), NEAR));
        assert!(
            ((DMat3::from_quat(p) * DMat3::from_quat(q)) * point)
                .abs_diff_eq(p * (q * point), NEAR)
        );
    });
}

/// Exactly, for a turn around x, y or z: an editor tells by it that a thing is straight.
#[test]
fn a_turn_and_its_inverse_leave_no_rotation() {
    for degrees in 1..360 {
        let angle = (degrees as f32).to_radians();
        for turn in [
            Quat::from_rotation_x(angle),
            Quat::from_rotation_y(angle),
            Quat::from_rotation_z(angle),
        ] {
            assert_eq!((turn * turn.inverse()).normalize(), Quat::IDENTITY);
            assert_eq!((turn.inverse() * turn).normalize(), Quat::IDENTITY);
        }
    }
}

#[test]
fn an_inverse_undoes() {
    many(|random| {
        let affine = random.affine();
        assert!((affine * affine.inverse()).abs_diff_eq(DAffine3::IDENTITY, 1e-10));
        assert!((affine.inverse() * affine).abs_diff_eq(DAffine3::IDENTITY, 1e-10));
        assert!((affine.matrix3 * affine.matrix3.inverse()).abs_diff_eq(DMat3::IDENTITY, NEAR));

        let any = DMat4::from_cols(
            random.vector().extend(random.number() + 3.0),
            (random.vector() + DVec3::X * 3.0).extend(random.number()),
            (random.vector() + DVec3::Y * 3.0).extend(random.number()),
            (random.vector() + DVec3::Z * 3.0).extend(random.number()),
        );
        assert!((any * any.inverse()).abs_diff_eq(DMat4::IDENTITY, NEAR));
        assert!((any.inverse() * any).abs_diff_eq(DMat4::IDENTITY, NEAR));
        assert!((any.determinant() * any.inverse().determinant() - 1.0).abs() < NEAR);
        assert_eq!(any.transpose().transpose(), any);

        let rotation = random.rotation();
        assert!((rotation * rotation.inverse()).abs_diff_eq(DQuat::IDENTITY, NEAR));
    });
    assert!(
        !DMat3::from_diagonal(DVec3::new(1.0, 0.0, 1.0))
            .inverse()
            .is_finite()
    );
}

#[test]
fn a_determinant_is_a_volume_with_its_side() {
    let scale = DVec3::new(2.0, -3.0, 4.0);
    assert_eq!(DMat3::from_diagonal(scale).determinant(), -24.0);
    assert_eq!(DMat4::from_scale(scale).determinant(), -24.0);
}

#[test]
fn a_transform_comes_apart_and_together() {
    many(|random| {
        let affine = random.affine();
        for mirror in [1.0, -1.0] {
            let affine = affine * DAffine3::from_scale(DVec3::new(mirror, 1.0, 1.0));
            let (scale, rotation, translation) = affine.to_scale_rotation_translation();
            assert_eq!(scale.x.signum(), mirror);
            let again = DAffine3::from_scale_rotation_translation(scale, rotation, translation);
            assert!(again.abs_diff_eq(affine, NEAR * 10.0));
        }
    });
}

#[test]
fn a_rotation_comes_back_from_its_other_forms() {
    many(|random| {
        let rotation = random.rotation();
        let same = |other: DQuat| other.angle_between(rotation) < 1e-14;
        assert!(same(DQuat::from_mat3(&DMat3::from_quat(rotation))));
        let (axis, angle) = (random.vector().normalize(), random.number().abs() * PI);
        assert!(
            DQuat::from_scaled_axis(axis * angle)
                .angle_between(DQuat::from_axis_angle(axis, angle))
                < 1e-14
        );
        for order in [EulerRot::XYZ, EulerRot::YXZ] {
            let (first, second, third) = rotation.to_euler(order);
            assert!(DQuat::from_euler(order, first, second, third).angle_between(rotation) < 1e-13);
        }
        let to = random.vector().normalize();
        let from = random.vector().normalize();
        assert!((DQuat::from_rotation_arc(from, to) * from).abs_diff_eq(to, NEAR));
    });
    // Half turns, whose w is zero, and the smallest turns.
    for axis in [DVec3::X, DVec3::Y, DVec3::Z, DVec3::ONE.normalize()] {
        for angle in [PI, 1e-12, 1e-200, 0.0] {
            let rotation = DQuat::from_axis_angle(axis, angle);
            assert!(DQuat::from_mat3(&DMat3::from_quat(rotation)).angle_between(rotation) < 1e-14);
            assert!(
                DQuat::from_scaled_axis(axis * angle).abs_diff_eq(rotation, 1e-15),
                "{axis:?} {angle}"
            );
        }
        assert!((DQuat::from_rotation_arc(axis, -axis) * axis).abs_diff_eq(-axis, NEAR));
        assert_eq!(DQuat::from_rotation_arc(axis, axis), DQuat::IDENTITY);
    }
}

#[test]
fn angles_are_told_where_two_of_them_turn_around_one_axis() {
    for order in [EulerRot::XYZ, EulerRot::YXZ] {
        for second in [FRAC_PI_2, -FRAC_PI_2] {
            let rotation = DQuat::from_euler(order, 0.4, second, 0.3);
            let (first, middle, third) = rotation.to_euler(order);
            assert!((middle - second).abs() < 1e-7);
            assert!(DQuat::from_euler(order, first, middle, third).angle_between(rotation) < 1e-7);
        }
    }
    let (heading, tilt, roll) =
        DQuat::from_euler(EulerRot::YXZ, 0.4, -1.1, 0.3).to_euler(EulerRot::YXZ);
    assert!((heading - 0.4).abs() < NEAR && (tilt + 1.1).abs() < NEAR && (roll - 0.3).abs() < NEAR);
}

#[test]
fn the_way_between_two_rotations_is_even_and_the_shorter() {
    many(|random| {
        let (a, b) = (random.rotation(), random.rotation());
        let whole = a.angle_between(b);
        for share in [0.0, 0.25, 0.5, 1.0] {
            let between = a.slerp(b, share);
            assert!(between.is_normalized());
            assert!((a.angle_between(between) - whole * share).abs() < 1e-7);
            assert!((a.angle_between(between) + between.angle_between(b) - whole).abs() < 1e-7);
            assert!(a.slerp(-b, share).angle_between(between) < 1e-7);
        }
        assert!(a.lerp(b, 0.5).angle_between(a.slerp(b, 0.5)) < 1e-7);
        assert!(a.slerp(a, 0.3).angle_between(a) < 1e-14);
    });
    // The angle of two rotations so close that the cosine of their angle is 1.
    let little = 1e-9;
    assert!((DQuat::IDENTITY.angle_between(DQuat::from_rotation_x(little)) - little).abs() < 1e-20);
}

#[test]
fn axes_made_from_one_are_square_and_turn_the_right_way() {
    many(|random| {
        let axis = random.vector().normalize();
        let (a, b) = axis.any_orthonormal_pair();
        assert!(a.is_normalized() && b.is_normalized());
        assert!(a.cross(b).abs_diff_eq(axis, NEAR));
        assert!(axis.any_orthogonal_vector().dot(axis).abs() < NEAR);
        assert!(axis.any_orthogonal_vector().length() > 0.5);
    });
    for axis in [DVec3::Z, DVec3::NEG_Z] {
        let (a, b) = axis.any_orthonormal_pair();
        assert_eq!(a.cross(b), axis);
    }
}

#[test]
fn a_length_is_found_or_said_to_be_missing() {
    assert_eq!(DVec3::new(2.0, 3.0, 6.0).length(), 7.0);
    assert_eq!(DVec3::ZERO.try_normalize(), None);
    assert_eq!(DVec3::INFINITY.try_normalize(), None);
    assert_eq!(DVec3::splat(f64::NAN).try_normalize(), None);
    assert_eq!(DVec3::ZERO.normalize_or(DVec3::Z), DVec3::Z);
    assert_eq!(DVec3::ZERO.normalize_or_zero(), DVec3::ZERO);
    assert_eq!((DVec3::X * 5.0).clamp_length_max(2.0), DVec3::X * 2.0);
    assert_eq!(DVec3::X.clamp_length_max(2.0), DVec3::X);
    assert_eq!(DVec3::X.angle_between(DVec3::Y * 3.0), FRAC_PI_2);
    assert!(!DVec3::ZERO.is_normalized() && !(DVec3::X * 1.001).is_normalized());
    assert!((Vec3::X * 1.00001).is_normalized() && !(Vec3::X * 1.001).is_normalized());
    assert_eq!(
        DVec3::new(1.0, 5.0, 2.0).distance_squared(DVec3::new(1.0, 2.0, 6.0)),
        25.0
    );
}

/// Where the square of a length is out of the type's range, and the length is not.
#[test]
fn very_long_and_very_short_vectors_keep_their_direction() {
    for size in [1e-37, 4e-23, 1e-21, 1e-12, 1.0, 1e10, 1e20, 1e37_f32] {
        let (x, y) = (Vec3::X * size, Vec3::Y * size);
        assert!(
            (x.angle_between(y) - FRAC_PI_2 as f32).abs() < 1e-6,
            "{size}"
        );
        assert!(
            (x.angle_between(x + y) - FRAC_PI_4 as f32).abs() < 1e-6,
            "{size}"
        );
        let turned = Quat::from_scaled_axis(x);
        assert!(
            turned.abs_diff_eq(Quat::from_rotation_x(size), 1e-6),
            "{size}"
        );
        let shortened = (x + y).clamp_length_max(size) / size;
        assert!((shortened.length() - 1.0).abs() < 1e-6, "{size}");
        assert!(x.clamp_length_max(size * 2.0) == x, "{size}");
    }
    assert_eq!((Vec3::X * 1e20).clamp_length_max(5.0), Vec3::X * 5.0);
    for size in [1e-23, 1e-20, 1e20_f32] {
        assert_eq!((Vec3::X * size).try_normalize(), None, "{size}");
    }
    assert_eq!((Vec3::X * 1e-18).try_normalize(), Some(Vec3::X));

    // A spin that dies away.
    let mut spin = Vec3::new(1.0, 2.0, 3.0);
    for _ in 0..12_000 {
        spin *= 0.99;
        assert!(Quat::from_scaled_axis(spin).is_normalized());
    }
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "no direction")]
fn a_vector_without_a_direction_stops_a_debug_build() {
    let _ = DVec3::ZERO.normalize();
}

/// What a debug build refuses, each case alone.
#[test]
#[cfg(debug_assertions)]
fn a_precondition_not_kept_stops_a_debug_build() {
    type Case = (&'static str, fn(DVec3, DQuat, DQuat));
    let (long, twice) = (DVec3::X * 1.5, DQuat::IDENTITY * 2.0);
    let turn = DQuat::IDENTITY;
    let refused: [Case; 20] = [
        ("too long to have a square", |_, _, _| {
            _ = (Vec3::X * 1e30).normalize()
        }),
        ("a range the wrong way", |long, _, _| {
            _ = long.clamp(DVec3::ONE, DVec3::ZERO)
        }),
        ("a length below zero", |long, _, _| {
            _ = long.clamp_length_max(-1.0)
        }),
        ("axes from a long vector", |long, _, _| {
            _ = long.any_orthonormal_pair()
        }),
        ("a long axis", |long, _, _| {
            _ = DQuat::from_axis_angle(long, 1.0)
        }),
        ("a turn without end", |_, _, _| {
            _ = DQuat::from_scaled_axis(DVec3::INFINITY)
        }),
        ("a turn that is no number", |_, _, _| {
            _ = DQuat::from_scaled_axis(DVec3::new(f64::NAN, 0.0, 0.0))
        }),
        ("an arc from a long vector", |long, _, _| {
            _ = DQuat::from_rotation_arc(long, DVec3::Y)
        }),
        ("a stretched matrix as a turn", |_, _, _| {
            _ = DQuat::from_mat3(&DMat3::from_diagonal(DVec3::new(1.0, 2.0, 1.0)))
        }),
        ("a long turn's inverse", |_, twice, _| _ = twice.inverse()),
        ("a vector by a long turn", |long, twice, _| _ = twice * long),
        ("on the way from a long turn", |_, twice, turn| {
            _ = twice.lerp(turn, 0.5)
        }),
        ("on the way to a long turn", |_, twice, turn| {
            _ = turn.slerp(twice, 0.5)
        }),
        ("an angle from nothing", |long, _, _| {
            _ = long.angle_between(DVec3::ZERO)
        }),
        ("an angle from a long turn", |_, twice, turn| {
            _ = turn.angle_between(twice)
        }),
        ("a view as wide as half a turn", |_, _, _| {
            _ = DMat4::perspective_infinite_reverse(PI, 1.0, 0.1)
        }),
        ("a view on no width", |_, _, _| {
            _ = DMat4::perspective_infinite_reverse(1.0, 0.0, 0.1)
        }),
        ("a view from the eye itself", |_, _, _| {
            _ = DMat4::perspective_infinite_reverse(1.0, 1.0, 0.0)
        }),
        ("a box without depth", |_, _, _| {
            _ = DMat4::orthographic(-1.0, 1.0, -1.0, 1.0, 5.0, 5.0)
        }),
        ("a camera with a long direction", |long, _, _| {
            _ = DMat4::look_to(DVec3::ZERO, long, DVec3::Y)
        }),
    ];
    for (what, case) in refused {
        assert!(
            std::panic::catch_unwind(|| case(long, twice, turn)).is_err(),
            "{what}"
        );
    }
}

#[test]
fn coordinates_are_compared_and_chosen_one_by_one() {
    let (a, b) = (Vec3::new(1.0, 5.0, -3.0), Vec3::new(2.0, 4.0, -3.0));
    assert_eq!(a.min(b), Vec3::new(1.0, 4.0, -3.0));
    assert_eq!(a.max(b), Vec3::new(2.0, 5.0, -3.0));
    assert_eq!(
        a.clamp(Vec3::ZERO, Vec3::splat(3.0)),
        Vec3::new(1.0, 3.0, 0.0)
    );
    assert_eq!(
        (a.min_element(), a.max_element(), a.max_position()),
        (-3.0, 5.0, 1)
    );
    assert!(!a.cmplt(b).all() && a.cmplt(b).any() && a.cmple(b).0 == [true, false, true]);
    assert!((!a.cmple(b)).0 == [false, true, false] && a.cmpge(b).0 == [false, true, true]);
    assert_eq!(Vec3::select(a.cmplt(b), a, Vec3::ZERO), Vec3::X);
    assert_eq!(Vec3::new(1.5, -1.5, 2.0).fract(), Vec3::new(0.5, -0.5, 0.0));
    assert_eq!(Vec2::new(1.5, -1.5).floor(), Vec2::new(1.0, -2.0));
    assert_eq!(Vec2::new(1.5, -1.5).ceil(), Vec2::new(2.0, -1.0));
    assert_eq!(Vec2::new(2.0, -3.0).ceil(), Vec2::new(2.0, -3.0));
    assert_eq!(Vec2::new(2.5, -0.5).signum(), Vec2::new(1.0, -1.0));
    assert_eq!(Vec3::new(1.0, 5.0, 5.0).max_position(), 1);
    let mut vector = Vec4::new(1.0, 2.0, 3.0, 4.0);
    vector[3] += vector[0];
    vector *= 2.0;
    vector -= Vec4::ONE;
    assert_eq!(vector.to_array(), [1.0, 3.0, 5.0, 9.0]);
    assert_eq!(2.0 * Vec2::X + Vec2::from([0.0, 1.0]), Vec2::new(2.0, 1.0));
    assert_eq!([Vec2::X, Vec2::Y].into_iter().sum::<Vec2>(), Vec2::ONE);
}

/// `f32::min` may give either zero, and the standard library's gives the number beside what is not one.
#[test]
fn the_smaller_and_the_larger_are_the_same_everywhere() {
    for (a, b) in [(0.0_f64, -0.0_f64), (-0.0, 0.0)] {
        assert_eq!(Real::min(a, b).to_bits(), b.to_bits());
        assert_eq!(Real::max(a, b).to_bits(), b.to_bits());
    }
    for (a, b) in [(f64::NAN, 1.0), (1.0, f64::NAN)] {
        assert_eq!((Real::min(a, b), Real::max(a, b)), (1.0, 1.0));
    }
}

#[test]
fn what_is_the_same_at_both_ends_stays_the_same_at_them() {
    many(|random| {
        let (a, b) = (random.vector(), random.vector());
        assert_eq!((a.lerp(b, 0.0), a.lerp(b, 1.0)), (a, b));
    });
}

#[test]
fn a_camera_sees_what_is_before_it() {
    let (eye, target) = (DVec3::new(3.0, 2.0, 10.0), DVec3::new(3.0, 2.0, 0.0));
    let view = DMat4::look_at(eye, target, DVec3::Y);
    assert!(
        view.transform_point3(target)
            .abs_diff_eq(DVec3::new(0.0, 0.0, -10.0), NEAR)
    );
    assert!(
        view.transform_point3(eye + DVec3::X)
            .abs_diff_eq(DVec3::X, NEAR)
    );
    assert!(view.transform_vector3(DVec3::Y).abs_diff_eq(DVec3::Y, NEAR));

    let (fov, aspect, near) = (1.2, 1.5, 0.1);
    let projection = DMat4::perspective_infinite_reverse(fov, aspect, near);
    let depth = |distance: f64| projection.project_point3(DVec3::NEG_Z * distance).z;
    assert!((depth(near) - 1.0).abs() < NEAR && depth(1e12) < 1e-12 && depth(5.0) > depth(6.0));
    let corner = DVec3::new(tan(fov / 2.0) * aspect, tan(fov / 2.0), -1.0) * 7.0;
    assert!(
        projection
            .project_point3(corner)
            .truncate()
            .abs_diff_eq(DVec2::ONE, NEAR)
    );

    let box_ = DMat4::orthographic(-2.0, 4.0, -1.0, 3.0, 1.0, 9.0);
    assert!(
        box_.project_point3(DVec3::new(-2.0, -1.0, -1.0))
            .abs_diff_eq(DVec3::new(-1.0, -1.0, 0.0), NEAR)
    );
    assert!(
        box_.project_point3(DVec3::new(4.0, 3.0, -9.0))
            .abs_diff_eq(DVec3::ONE, NEAR)
    );
}

#[test]
fn numbers_keep_their_places_in_memory_and_between_types() {
    let numbers: [f32; 16] = std::array::from_fn(|n| n as f32);
    let matrix = Mat4::from_cols_array(&numbers);
    assert_eq!(matrix.to_cols_array(), numbers);
    assert_eq!(matrix.y_axis, Vec4::new(4.0, 5.0, 6.0, 7.0));
    assert_eq!(matrix.row(1), Vec4::new(1.0, 5.0, 9.0, 13.0));
    assert_eq!(matrix.as_dmat4().as_mat4(), matrix);
    assert_eq!(
        Affine3::from_mat4(matrix).to_cols_array(),
        [
            0.0, 1.0, 2.0, 4.0, 5.0, 6.0, 8.0, 9.0, 10.0, 12.0, 13.0, 14.0
        ]
    );
    assert_eq!(DVec4::W.as_vec4(), Vec4::W);
    assert_eq!(Vec3::from_slice(&numbers[1..]), Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(
        [Vec2::X, Vec2::ONE].iter().sum::<Vec2>(),
        Vec2::new(2.0, 1.0)
    );
    assert_eq!(Quat::from_array([0.0, 0.0, 0.0, 1.0]), Quat::default());
    assert_eq!(Quat::IDENTITY.as_dquat().as_quat(), Quat::IDENTITY);
    assert_eq!(size_of::<Vec3>(), 12);
    assert_eq!(size_of::<Quat>(), 16);
    assert_eq!(size_of::<Mat4>(), 64);
    assert_eq!(size_of::<Affine3>(), 48);
}

#[test]
fn numbers_are_written_as_a_person_reads_them() {
    assert_eq!(Vec2::new(0.1, -2.0).to_string(), "[0.1, -2]");
    assert_eq!(
        format!("{:.2}", DVec3::new(1.0, 2.346, -0.5)),
        "[1.00, 2.35, -0.50]"
    );
    assert_eq!(format!("{:.1}", Quat::IDENTITY), "[0.0, 0.0, 0.0, 1.0]");
    let columns: [f64; 9] = std::array::from_fn(|n| n as f64);
    let matrix = DMat3::from_cols(
        DVec3::from_slice(&columns),
        DVec3::from_slice(&columns[3..]),
        DVec3::from_slice(&columns[6..]),
    );
    assert_eq!(matrix.to_cols_array(), columns);
    assert_eq!(((matrix * 3.0) / 3.0).to_cols_array(), columns);
    assert_eq!(matrix.to_string(), "[[0, 1, 2], [3, 4, 5], [6, 7, 8]]");
    assert_eq!(
        DAffine3::from_translation(DVec3::new(4.0, 5.0, 6.0)).to_string(),
        "[[1, 0, 0], [0, 1, 0], [0, 0, 1], [4, 5, 6]]"
    );
    assert_eq!(
        Mat4::IDENTITY.to_string(),
        "[[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]"
    );
}

#[test]
fn a_box_turned_reaches_as_far_as_its_farthest_corner() {
    many(|random| {
        let turn = DMat3::from_quat(random.rotation());
        let half = random.vector().abs();
        let mut farthest = DVec3::ZERO;
        for corner in 0..8 {
            let side = |bit: i32| if corner & bit == 0 { 1.0 } else { -1.0 };
            let corner = half * DVec3::new(side(1), side(2), side(4));
            farthest = farthest.max(turn * corner);
        }
        assert!((turn.abs() * half).abs_diff_eq(farthest, NEAR));
    });
}

#[test]
fn a_rotation_made_wider_is_still_one() {
    many(|random| {
        let narrow = random.rotation().as_quat();
        let direction = random.vector().as_vec3().normalize();
        assert!(narrow.as_dquat().is_normalized() && direction.as_dvec3().is_normalized());
        let turned = narrow.as_dquat() * direction.as_dvec3();
        assert!(turned.as_vec3().abs_diff_eq(narrow * direction, 1e-6));
    });
}
