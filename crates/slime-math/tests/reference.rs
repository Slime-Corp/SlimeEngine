//! The functions against their exact results, which `tools/reference.py` computed.

use std::path::PathBuf;

use slime_math as math;

/// The arguments of a case, then its exact result: a double, and what is past it in units in the last place of the function's type.
struct Case {
    arguments: Vec<u64>,
    exact: (f64, f64),
}

/// The cases of a function for a type, from the folder that `SLIME_MATH_REFERENCE` names, or the tests' own.
fn cases(name: &str, of: &str) -> Vec<Case> {
    let folder = std::env::var_os("SLIME_MATH_REFERENCE").map_or_else(
        || PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/reference")),
        PathBuf::from,
    );
    let path = folder.join(format!("{name}_{of}.txt"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let cases: Vec<Case> = text
        .lines()
        .map(|line| {
            let mut bits: Vec<u64> = line
                .split(' ')
                .map(|word| u64::from_str_radix(word, 16).expect("a number of 16 digits"))
                .collect();
            let low = f64::from_bits(bits.pop().expect("a result"));
            let high = f64::from_bits(bits.pop().expect("a result in two parts"));
            Case {
                arguments: bits,
                exact: (high, low),
            }
        })
        .collect();
    assert!(!cases.is_empty(), "{} holds no case", path.display());
    cases
}

/// How far `found` is from the exact result, in units in the last place of a type with that many bits after the first,
/// whose smallest number is 2^`smallest`.
fn error(found: f64, exact: (f64, f64), digits: i32, smallest: i32) -> f64 {
    let size = exact.0.abs();
    let exponent = if size < f64::MIN_POSITIVE {
        -1074
    } else {
        ((size.to_bits() >> 52) as i32) - 1023
    };
    // A result a little below a power of two, which `exact.0` is rounded to, has the smaller unit of what is below.
    let below = size.to_bits() << 12 == 0 && exact.1 * exact.0 < 0.0;
    let exponent = exponent - i32::from(below);
    let unit = (exponent - digits).max(smallest);
    // In two steps, since the inverse of the smallest unit is out of range.
    let half = -unit / 2;
    let scale = |x: f64| x * 2f64.powi(half) * 2f64.powi(-unit - half);
    (scale(found - exact.0) - exact.1).abs()
}

/// Checks a function of one or two arguments in both types, each within its own bound, and says the worst case.
fn check(
    name: &str,
    (bound_f32, bound_f64): (f64, f64),
    narrow: impl Fn(&[f32]) -> f32,
    wide: impl Fn(&[f64]) -> f64,
) {
    let mut worst = (0.0, vec![]);
    for case in cases(name, "f32") {
        let arguments: Vec<f32> = case
            .arguments
            .iter()
            .map(|&bits| f32::from_bits(bits as u32))
            .collect();
        let error = error(f64::from(narrow(&arguments)), case.exact, 23, -149);
        assert!(!error.is_nan(), "{name}({arguments:?}) is not a number");
        if error > worst.0 {
            worst = (error, arguments);
        }
    }
    println!("{name} f32: {:.4} at {:?}", worst.0, worst.1);
    assert!(
        worst.0 <= bound_f32,
        "{name}({:?}) is {} units off",
        worst.1,
        worst.0
    );

    let mut worst = (0.0, vec![]);
    for case in cases(name, "f64") {
        let arguments: Vec<f64> = case
            .arguments
            .iter()
            .map(|&bits| f64::from_bits(bits))
            .collect();
        let error = error(wide(&arguments), case.exact, 52, -1074);
        assert!(!error.is_nan(), "{name}({arguments:?}) is not a number");
        if error > worst.0 {
            worst = (error, arguments);
        }
    }
    println!("{name} f64: {:.4} at {:?}", worst.0, worst.1);
    assert!(
        worst.0 <= bound_f64,
        "{name}({:?}) is {} units off",
        worst.1,
        worst.0
    );
}

/// The bounds that the documentation of the functions gives.
const BOUNDS: (f64, f64) = (0.501, 0.75);

macro_rules! judged {
    ($($test:ident: $name:ident($($at:tt),+), $bounds:expr;)+) => {
        $(
            #[test]
            fn $test() {
                check(stringify!($name), $bounds, |x| math::$name($(x[$at]),+), |x| math::$name($(x[$at]),+));
            }
        )+
    };
}

judged! {
    sin_is_near_the_exact: sin(0), BOUNDS;
    cos_is_near_the_exact: cos(0), BOUNDS;
    tan_is_near_the_exact: tan(0), BOUNDS;
    asin_is_near_the_exact: asin(0), BOUNDS;
    acos_is_near_the_exact: acos(0), BOUNDS;
    atan_is_near_the_exact: atan(0), BOUNDS;
    atan2_is_near_the_exact: atan2(0, 1), BOUNDS;
    exp_is_near_the_exact: exp(0), BOUNDS;
    exp2_is_near_the_exact: exp2(0), BOUNDS;
    ln_is_near_the_exact: ln(0), BOUNDS;
    log2_is_near_the_exact: log2(0), BOUNDS;
    log10_is_near_the_exact: log10(0), BOUNDS;
    pow_is_near_the_exact: pow(0, 1), BOUNDS;
    hypot_is_near_the_exact: hypot(0, 1), BOUNDS;
}

/// By products alone, whose error grows with the power, 16 at most in the cases.
#[test]
fn powi_is_near_the_exact() {
    check(
        "powi",
        (0.501, 16.0),
        |x| math::powi(x[0], x[1] as i32),
        |x| math::powi(x[0], x[1] as i32),
    );
}
