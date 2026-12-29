//! slime-math's times beside glam's and the system's, as a Markdown table: `cargo run --release`, on a quiet machine.
//!
//! Each figure is the best of many series, the two libraries in turns, so that what disturbs one disturbs the other.

use std::hint::black_box;
use std::time::Instant;

use slime_math as ours;

mod with_glam {
    pub mod math {
        pub use glam::{DVec3, Mat3, Quat, Vec3};

        // The system's functions, which a game that uses glam calls.
        pub fn sin(x: f32) -> f32 {
            x.sin()
        }
        pub fn cos(x: f32) -> f32 {
            x.cos()
        }
        pub fn atan2(y: f32, x: f32) -> f32 {
            y.atan2(x)
        }
        pub fn exp(x: f32) -> f32 {
            x.exp()
        }
        pub fn pow(x: f32, y: f32) -> f32 {
            x.powf(y)
        }
    }
    pub mod step {
        include!("step.rs");
    }
}

mod with_ours {
    pub mod math {
        pub use slime_math::*;
    }
    pub mod step {
        include!("step.rs");
    }
}

const SERIES: usize = 60;

/// The nanoseconds that each of the two takes for one of the `count` things that a call does, the best of the series.
fn compare(count: usize, mut theirs: impl FnMut(), mut own: impl FnMut()) -> (f64, f64) {
    let (mut best_theirs, mut best_own) = (f64::INFINITY, f64::INFINITY);
    let time = |work: &mut dyn FnMut()| {
        let start = Instant::now();
        work();
        start.elapsed().as_nanos() as f64 / count as f64
    };
    for _ in 0..SERIES {
        best_theirs = best_theirs.min(time(&mut theirs));
        best_own = best_own.min(time(&mut own));
    }
    (best_theirs, best_own)
}

fn row(what: &str, unit: &str, (theirs, own): (f64, f64)) {
    println!(
        "| {what} | {theirs:.2} {unit} | {own:.2} {unit} | {:.2} |",
        own / theirs
    );
}

const COUNT: usize = 4_096;

/// Numbers spread evenly from `from` to `to`, in an order without a pattern.
fn numbers(from: f64, to: f64) -> Vec<f64> {
    (0..COUNT)
        .map(|n| from + (to - from) * ((n * 2_654_435_761) % 65_536) as f64 / 65_536.0)
        .collect()
}

/// A function in both types, on numbers from a range, the second argument, if any, made from the first or fixed.
macro_rules! function {
    ($name:literal, $from:literal .. $to:literal, $theirs:expr, $own:expr, $theirs_wide:expr, $own_wide:expr) => {
        let wide = numbers($from, $to);
        let narrow: Vec<f32> = wide.iter().map(|&x| x as f32).collect();
        function!(@one concat!("`", $name, "`, `f32`"), narrow, $theirs, $own);
        function!(@one concat!("`", $name, "`, `f64`"), wide, $theirs_wide, $own_wide);
    };
    (@one $what:expr, $numbers:ident, $theirs:expr, $own:expr) => {
        row($what, "ns", compare(
            COUNT,
            || for &x in black_box(&$numbers) { black_box($theirs(x)); },
            || for &x in black_box(&$numbers) { black_box($own(x)); },
        ));
    };
}

/// The same work written once, on the vectors of each library, whose types have the same names.
macro_rules! vectors {
    ($what:literal, $count:expr, |$library:ident| $made:expr, |$data:ident| $work:expr) => {
        let theirs = {
            use glam as $library;
            $made
        };
        let own = {
            use slime_math as $library;
            $made
        };
        row(
            $what,
            "ns",
            compare(
                $count,
                || {
                    let $data = black_box(&theirs);
                    $work
                },
                || {
                    let $data = black_box(&own);
                    $work
                },
            ),
        );
    };
}

fn main() {
    println!("| What | glam, and the system's functions | slime-math | Ratio |");
    println!("|---|---|---|---|");

    let mut theirs = with_glam::step::Scene::new();
    let mut own = with_ours::step::Scene::new();
    let (theirs, own) = compare(
        1,
        || {
            black_box(theirs.run());
        },
        || {
            black_box(own.run());
        },
    );
    row(
        "**A large step, 2,000 bodies**",
        "µs",
        (theirs / 1e3, own / 1e3),
    );

    trigonometry();
    exponentials();
    vectors_and_turns();
    matrices();
}

fn trigonometry() {
    function!(
        "sin",
        -10.0..10.0,
        f32::sin,
        ours::sin::<f32>,
        f64::sin,
        ours::sin::<f64>
    );
    function!(
        "sin_cos",
        -10.0..10.0,
        f32::sin_cos,
        ours::sin_cos::<f32>,
        f64::sin_cos,
        ours::sin_cos::<f64>
    );
    function!(
        "tan",
        -10.0..10.0,
        f32::tan,
        ours::tan::<f32>,
        f64::tan,
        ours::tan::<f64>
    );
    function!(
        "asin",
        -1.0..1.0,
        f32::asin,
        ours::asin::<f32>,
        f64::asin,
        ours::asin::<f64>
    );
    function!(
        "acos",
        -1.0..1.0,
        f32::acos,
        ours::acos::<f32>,
        f64::acos,
        ours::acos::<f64>
    );
    function!(
        "atan",
        -5.0..5.0,
        f32::atan,
        ours::atan::<f32>,
        f64::atan,
        ours::atan::<f64>
    );
    function!(
        "atan2",
        -5.0..5.0,
        |x: f32| x.atan2(x + 1.0),
        |x: f32| ours::atan2(x, x + 1.0),
        |x: f64| x.atan2(x + 1.0),
        |x: f64| ours::atan2(x, x + 1.0)
    );
}

fn exponentials() {
    function!(
        "exp",
        -20.0..20.0,
        f32::exp,
        ours::exp::<f32>,
        f64::exp,
        ours::exp::<f64>
    );
    function!(
        "exp2",
        -20.0..20.0,
        f32::exp2,
        ours::exp2::<f32>,
        f64::exp2,
        ours::exp2::<f64>
    );
    function!(
        "ln",
        0.01..100.0,
        f32::ln,
        ours::ln::<f32>,
        f64::ln,
        ours::ln::<f64>
    );
    function!(
        "log2",
        0.01..100.0,
        f32::log2,
        ours::log2::<f32>,
        f64::log2,
        ours::log2::<f64>
    );
    function!(
        "log10",
        0.01..100.0,
        f32::log10,
        ours::log10::<f32>,
        f64::log10,
        ours::log10::<f64>
    );
    function!(
        "pow",
        0.01..10.0,
        |x: f32| x.powf(2.4),
        |x: f32| ours::pow(x, 2.4),
        |x: f64| x.powf(2.4),
        |x: f64| ours::pow(x, 2.4)
    );
    function!(
        "hypot",
        -5.0..5.0,
        |x: f32| x.hypot(x + 1.0),
        |x: f32| ours::hypot(x, x + 1.0),
        |x: f64| x.hypot(x + 1.0),
        |x: f64| ours::hypot(x, x + 1.0)
    );
}

/// An angle for each of the things measured.
fn angle(n: usize) -> f32 {
    n as f32 * 0.37
}

fn vectors_and_turns() {
    vectors!(
        "`Vec3`, a sum of cross products",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::Vec3::new(n as f32, 1.0, -0.5))
            .collect::<Vec<_>>(),
        |data| {
            black_box(
                data.windows(2)
                    .map(|two| two[0].cross(two[1]))
                    .fold(data[0], |a, b| a + b),
            );
        }
    );
    vectors!(
        "`Vec3::normalize`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::Vec3::new(n as f32, 1.0, -0.5))
            .collect::<Vec<_>>(),
        |data| for &vector in data {
            black_box(vector.normalize());
        }
    );
    vectors!(
        "`Quat` by `Quat`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::Quat::from_rotation_y(angle(n)))
            .collect::<Vec<_>>(),
        |data| for two in data.windows(2) {
            black_box(two[0] * two[1]);
        }
    );
    vectors!(
        "`Quat` by `Vec3`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| (
                math::Quat::from_rotation_y(angle(n)),
                math::Vec3::new(n as f32, 1.0, 2.0)
            ))
            .collect::<Vec<_>>(),
        |data| for &(rotation, vector) in data {
            black_box(rotation * vector);
        }
    );
    vectors!(
        "`Quat::slerp`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::Quat::from_rotation_y(angle(n)))
            .collect::<Vec<_>>(),
        |data| for two in data.windows(2) {
            black_box(two[0].slerp(two[1], 0.3));
        }
    );
}

fn matrices() {
    vectors!(
        "`Mat4` by `Mat4`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::Mat4::from_rotation_y(angle(n)))
            .collect::<Vec<_>>(),
        |data| for two in data.windows(2) {
            black_box(two[0] * two[1]);
        }
    );
    vectors!(
        "`Mat4` by `Vec4`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| (math::Mat4::from_rotation_y(angle(n)), math::Vec4::ONE))
            .collect::<Vec<_>>(),
        |data| for &(matrix, vector) in data {
            black_box(matrix * vector);
        }
    );
    vectors!(
        "`Mat4::inverse`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::Mat4::from_rotation_y(angle(n)))
            .collect::<Vec<_>>(),
        |data| for matrix in data {
            black_box(matrix.inverse());
        }
    );
    vectors!(
        "`Mat3::from_quat`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::Quat::from_rotation_y(angle(n)))
            .collect::<Vec<_>>(),
        |data| for &rotation in data {
            black_box(math_of(rotation));
        }
    );
    vectors!(
        "`DAffine3` by `DAffine3`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::DAffine3::from_rotation_y(f64::from(angle(n))))
            .collect::<Vec<_>>(),
        |data| for two in data.windows(2) {
            black_box(two[0] * two[1]);
        }
    );
    vectors!(
        "`DAffine3::inverse`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::DAffine3::from_rotation_y(f64::from(angle(n))))
            .collect::<Vec<_>>(),
        |data| for affine in data {
            black_box(affine.inverse());
        }
    );
    vectors!(
        "`DAffine3` as a `Mat4`",
        COUNT,
        |math| (0..COUNT)
            .map(|n| math::DAffine3::from_rotation_y(f64::from(angle(n))))
            .collect::<Vec<_>>(),
        |data| for &affine in data {
            black_box(as_matrix(affine));
        }
    );
}

/// The matrix of a rotation, by the library of the rotation's type.
trait Turned {
    type Matrix;
    fn matrix(self) -> Self::Matrix;
}

impl Turned for glam::Quat {
    type Matrix = glam::Mat3;
    #[inline]
    fn matrix(self) -> glam::Mat3 {
        glam::Mat3::from_quat(self)
    }
}

impl Turned for ours::Quat {
    type Matrix = ours::Mat3;
    #[inline]
    fn matrix(self) -> ours::Mat3 {
        ours::Mat3::from_quat(self)
    }
}

#[inline]
fn math_of<T: Turned>(rotation: T) -> T::Matrix {
    rotation.matrix()
}

/// As the renderer hands a place to the GPU: a matrix in `f64`, then in `f32`.
trait Placed {
    type Matrix;
    fn matrix(self) -> Self::Matrix;
}

impl Placed for glam::DAffine3 {
    type Matrix = glam::Mat4;
    #[inline]
    fn matrix(self) -> glam::Mat4 {
        glam::DMat4::from(self).as_mat4()
    }
}

impl Placed for ours::DAffine3 {
    type Matrix = ours::Mat4;
    #[inline]
    fn matrix(self) -> ours::Mat4 {
        ours::DMat4::from(self).as_mat4()
    }
}

#[inline]
fn as_matrix<T: Placed>(affine: T) -> T::Matrix {
    affine.matrix()
}
