//! The functions on every `f32` there is, judged by their `f64` forms, which `reference.rs` judges: by hand, some minutes in all,
//! `cargo test --release -p slime-math --test exhaustive -- --ignored --nocapture`.

use slime_math as math;

/// Compares a function's two forms on every `f32`, on four threads, and says how many results are not the nearest `f32`.
fn compare(name: &str, narrow: fn(f32) -> f32, wide: fn(f64) -> f64) {
    const THREADS: u32 = 4;
    let compared = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS)
            .map(|thread| {
                scope.spawn(move || {
                    let (mut missed, mut worst) = (0_u64, (0.0_f64, 0.0_f32));
                    for bits in (thread..=u32::MAX).step_by(THREADS as usize) {
                        let x = f32::from_bits(bits);
                        let (found, exact) = (narrow(x), wide(f64::from(x)));
                        let nearest = exact as f32;
                        if found == nearest || (found.is_nan() && nearest.is_nan()) {
                            continue;
                        }
                        missed += 1;
                        if found.is_infinite() || nearest.is_infinite() {
                            worst = (f64::INFINITY, x);
                            continue;
                        }
                        let unit = f64::from(f32::from_bits((nearest.abs().to_bits()).max(1)))
                            - f64::from(f32::from_bits((nearest.abs().to_bits()).max(1) - 1));
                        let error = ((f64::from(found) - exact) / unit).abs();
                        if error.is_nan() || error > worst.0 {
                            worst = (error, x);
                        }
                    }
                    (missed, worst)
                })
            })
            .collect();
        threads
            .into_iter()
            .map(|thread| thread.join().expect("a thread that compared"))
            .collect::<Vec<_>>()
    });
    let missed: u64 = compared.iter().map(|(missed, _)| missed).sum();
    let worst = compared
        .iter()
        .map(|&(_, worst)| worst)
        .fold(
            (0.0, 0.0),
            |a, b| if b.0 > a.0 || b.0.is_nan() { b } else { a },
        );
    println!(
        "{name}: {missed} not the nearest, the worst {:.5} units off at {:?}",
        worst.0, worst.1
    );
    assert!(
        worst.0 <= 0.501,
        "{name}({:?}) is {} units off",
        worst.1,
        worst.0
    );
}

macro_rules! compared {
    ($($test:ident: $name:ident;)+) => {
        $(
            #[test]
            #[ignore = "every f32, by hand in a release build"]
            fn $test() {
                compare(stringify!($name), math::$name, math::$name);
            }
        )+
    };
}

compared! {
    sin_of_every_f32: sin;
    cos_of_every_f32: cos;
    tan_of_every_f32: tan;
    asin_of_every_f32: asin;
    acos_of_every_f32: acos;
    atan_of_every_f32: atan;
    exp_of_every_f32: exp;
    exp2_of_every_f32: exp2;
    ln_of_every_f32: ln;
    log2_of_every_f32: log2;
    log10_of_every_f32: log10;
}
