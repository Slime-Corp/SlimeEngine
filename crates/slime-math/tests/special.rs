//! What the functions give at the edges: zeros, infinities, what is not a number, the smallest and the largest numbers.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use slime_math as math;

const INF: f64 = f64::INFINITY;
const NAN: f64 = f64::NAN;

/// The same bits, or neither a number.
fn same(found: f64, expected: f64) -> bool {
    found.to_bits() == expected.to_bits() || (found.is_nan() && expected.is_nan())
}

type OfOne = (
    &'static str,
    fn(f64) -> f64,
    fn(f32) -> f32,
    &'static [(f64, f64)],
);
type OfTwo = (
    &'static str,
    fn(f64, f64) -> f64,
    fn(f32, f32) -> f32,
    &'static [(f64, f64, f64)],
);

#[test]
fn functions_of_one_number_hold_their_edges() {
    let cases: &[OfOne] = &[
        (
            "sin",
            math::sin,
            math::sin,
            &[
                (0.0, 0.0),
                (-0.0, -0.0),
                (INF, NAN),
                (-INF, NAN),
                (NAN, NAN),
            ],
        ),
        (
            "cos",
            math::cos,
            math::cos,
            &[(0.0, 1.0), (-0.0, 1.0), (INF, NAN), (-INF, NAN), (NAN, NAN)],
        ),
        (
            "tan",
            math::tan,
            math::tan,
            &[
                (0.0, 0.0),
                (-0.0, -0.0),
                (INF, NAN),
                (-INF, NAN),
                (NAN, NAN),
            ],
        ),
        (
            "asin",
            math::asin,
            math::asin,
            &[
                (0.0, 0.0),
                (-0.0, -0.0),
                (1.0, FRAC_PI_2),
                (-1.0, -FRAC_PI_2),
                (1.5, NAN),
                (-INF, NAN),
                (NAN, NAN),
            ],
        ),
        (
            "acos",
            math::acos,
            math::acos,
            &[
                (1.0, 0.0),
                (-1.0, PI),
                (0.0, FRAC_PI_2),
                (-0.0, FRAC_PI_2),
                (1.5, NAN),
                (-1.5, NAN),
                (INF, NAN),
                (NAN, NAN),
            ],
        ),
        (
            "atan",
            math::atan,
            math::atan,
            &[
                (0.0, 0.0),
                (-0.0, -0.0),
                (1.0, FRAC_PI_4),
                (INF, FRAC_PI_2),
                (-INF, -FRAC_PI_2),
                (NAN, NAN),
            ],
        ),
        (
            "exp",
            math::exp,
            math::exp,
            &[
                (0.0, 1.0),
                (-0.0, 1.0),
                (INF, INF),
                (-INF, 0.0),
                (1e30, INF),
                (-1e30, 0.0),
                (NAN, NAN),
            ],
        ),
        (
            "exp2",
            math::exp2,
            math::exp2,
            &[
                (0.0, 1.0),
                (3.0, 8.0),
                (-2.0, 0.25),
                (INF, INF),
                (-INF, 0.0),
                (1e30, INF),
                (-1e30, 0.0),
                (NAN, NAN),
            ],
        ),
        (
            "ln",
            math::ln,
            math::ln,
            &[
                (1.0, 0.0),
                (0.0, -INF),
                (-0.0, -INF),
                (-1.0, NAN),
                (-INF, NAN),
                (INF, INF),
                (NAN, NAN),
            ],
        ),
        (
            "log2",
            math::log2,
            math::log2,
            &[
                (1.0, 0.0),
                (8.0, 3.0),
                (0.25, -2.0),
                (0.0, -INF),
                (-1.0, NAN),
                (INF, INF),
                (NAN, NAN),
            ],
        ),
        (
            "log10",
            math::log10,
            math::log10,
            &[
                (1.0, 0.0),
                (1000.0, 3.0),
                (0.0, -INF),
                (-1.0, NAN),
                (INF, INF),
                (NAN, NAN),
            ],
        ),
    ];
    for (name, wide, narrow, edges) in cases {
        for &(x, expected) in *edges {
            assert!(same(wide(x), expected), "{name}({x}) gives {}", wide(x));
            let found = f64::from(narrow(x as f32));
            assert!(
                same(found, f64::from(expected as f32)),
                "{name}({x}_f32) gives {found}"
            );
        }
    }
}

#[test]
fn functions_of_two_numbers_hold_their_edges() {
    let cases: &[OfTwo] = &[
        (
            "atan2",
            math::atan2,
            math::atan2,
            &[
                (0.0, 0.0, 0.0),
                (-0.0, 0.0, -0.0),
                (0.0, -0.0, PI),
                (-0.0, -0.0, -PI),
                (0.0, 2.0, 0.0),
                (0.0, -2.0, PI),
                (-0.0, -2.0, -PI),
                (2.0, 0.0, FRAC_PI_2),
                (-2.0, -0.0, -FRAC_PI_2),
                (INF, INF, FRAC_PI_4),
                (INF, -INF, 3.0 * FRAC_PI_4),
                (-INF, 1.0, -FRAC_PI_2),
                (1.0, INF, 0.0),
                (-1.0, -INF, -PI),
                (NAN, 1.0, NAN),
                (1.0, NAN, NAN),
            ],
        ),
        (
            "pow",
            math::pow,
            math::pow,
            &[
                (NAN, 0.0, 1.0),
                (1.0, NAN, 1.0),
                (NAN, 1.0, NAN),
                (2.0, NAN, NAN),
                (0.0, 3.0, 0.0),
                (-0.0, 3.0, -0.0),
                (-0.0, 2.0, 0.0),
                (0.0, -1.0, INF),
                (-0.0, -1.0, -INF),
                (-0.0, -2.0, INF),
                (0.0, INF, 0.0),
                (0.0, -INF, INF),
                (2.0, INF, INF),
                (2.0, -INF, 0.0),
                (0.5, INF, 0.0),
                (0.5, -INF, INF),
                (-1.0, INF, 1.0),
                (INF, 2.0, INF),
                (INF, -2.0, 0.0),
                (-INF, 3.0, -INF),
                (-INF, -3.0, -0.0),
                (-INF, 2.0, INF),
                (-8.0, 1.5, NAN),
                (-2.0, 3.0, -8.0),
                (-2.0, 4.0, 16.0),
                (10.0, 3.0, 1000.0),
                (2.0, 1e30, INF),
                (2.0, -1e30, 0.0),
                (0.5, 1e30, 0.0),
                (3.0, 1e-30, 1.0),
            ],
        ),
        (
            "hypot",
            math::hypot,
            math::hypot,
            &[
                (3.0, -4.0, 5.0),
                (0.0, -0.0, 0.0),
                (INF, NAN, INF),
                (NAN, -INF, INF),
                (NAN, 1.0, NAN),
                (0.0, NAN, NAN),
                (NAN, 0.0, NAN),
                (3e30, 4e30, 5e30),
            ],
        ),
    ];
    for (name, wide, narrow, edges) in cases {
        for &(x, y, expected) in *edges {
            assert!(
                same(wide(x, y), expected),
                "{name}({x}, {y}) gives {}",
                wide(x, y)
            );
            let found = f64::from(narrow(x as f32, y as f32));
            assert!(
                same(found, f64::from(expected as f32)),
                "{name}({x}_f32, {y}_f32) gives {found}"
            );
        }
    }
}

#[test]
fn the_smallest_and_the_largest_numbers_are_not_lost() {
    let least = f64::from_bits(1);
    for function in [math::sin, math::tan, math::asin, math::atan] {
        assert_eq!(function(least), least);
        assert_eq!(function(-1e-300), -1e-300);
    }
    for function in [math::sin, math::tan, math::asin, math::atan] {
        assert_eq!(function(f32::from_bits(1)), f32::from_bits(1));
    }
    assert_eq!(math::hypot(least, 0.0), least);
    assert_eq!(math::hypot(f64::MAX, 0.0), f64::MAX);
    assert_eq!(math::hypot(f64::MAX, f64::MAX), INF);
    assert_eq!(math::exp2(-1074.0), least);
    assert_eq!(math::exp2(-1076.0), 0.0);
    assert_eq!(math::exp2(-1022.0), f64::MIN_POSITIVE);
    assert_eq!(math::exp2(1023.0), 2f64.powi(1023));
    assert_eq!(math::exp2(1024.0), INF);
    assert_eq!(math::log2(least), -1074.0);
    assert_eq!(math::log2(f32::from_bits(1)), -149.0);
    assert_eq!(math::atan2(least, f64::MAX), 0.0);
    assert_eq!(math::atan2(f64::MAX, least), FRAC_PI_2);
    assert_eq!(math::atan2(least, least), FRAC_PI_4);
    assert_eq!(math::pow(least, 1.0), least);
    // The number nearest to 1, 2⁻⁵³ below, to the power 2⁶³: e^-1024.
    assert_eq!(math::pow(1.0_f64.next_down(), 2f64.powi(63)), 0.0);
    assert_eq!(math::pow(f64::MAX, 1.0), f64::MAX);
    assert_eq!(math::pow(1.0 + f64::EPSILON, f64::MAX), INF);
    assert_eq!(math::pow(1.0 + f64::EPSILON, 1e-300), 1.0);
}

#[test]
fn powers_of_two_and_of_ten_have_exact_logarithms() {
    for exponent in -1074..1024 {
        let power = math::exp2(f64::from(exponent));
        assert_eq!(math::log2(power), f64::from(exponent));
        if (-149..128).contains(&exponent) {
            assert_eq!(math::exp2(exponent as f32), power as f32);
            assert_eq!(math::log2(power as f32), exponent as f32);
        }
    }
    let mut power = 1.0;
    for exponent in 0..=22 {
        assert_eq!(math::log10(power), f64::from(exponent));
        assert_eq!(math::pow(10.0, f64::from(exponent)), power);
        power *= 10.0;
    }
}

#[test]
fn whole_powers_are_products() {
    assert_eq!(math::powi(3.0, 4), 81.0);
    assert_eq!(math::powi(-2.0_f32, 3), -8.0);
    assert_eq!(math::powi(2.0, -2), 0.25);
    assert_eq!(math::powi(NAN, 0), 1.0);
    assert_eq!(math::powi(0.0, -1), INF);
    assert_eq!(math::powi(1.0, i32::MIN), 1.0);
    assert_eq!(math::powi(2.0, i32::MIN), 0.0);
}

/// Between functions that say the same thing two ways, the bits are the same.
#[test]
fn a_sine_and_a_cosine_asked_at_once_are_those_asked_apart() {
    for n in 0..20_000 {
        let x = f64::from(n - 10_000) * 0.37;
        assert_eq!(math::sin_cos(x), (math::sin(x), math::cos(x)));
        let x = x as f32;
        assert_eq!(math::sin_cos(x), (math::sin(x), math::cos(x)));
    }
    for x in [
        0.0,
        -0.0,
        1e-300,
        1e-9,
        1e7,
        -1e22,
        1e300,
        f64::MAX,
        INF,
        -INF,
        NAN,
    ] {
        let (sine, cosine) = math::sin_cos(x);
        assert!(
            same(sine, math::sin(x)) && same(cosine, math::cos(x)),
            "{x}"
        );
        let x = x as f32;
        let (sine, cosine) = math::sin_cos(x);
        assert!(
            same(sine.into(), math::sin(x).into()) && same(cosine.into(), math::cos(x).into()),
            "{x}"
        );
    }
}
