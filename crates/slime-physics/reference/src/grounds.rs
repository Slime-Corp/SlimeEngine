//! What a ground of a million triangles takes to be made, and to be kept.

use std::hint::black_box;
use std::time::Instant;

use slime_physics::Triangles;

use crate::jolt::Laid;
use crate::scenes::Heights;

const ROUNDS: usize = 5;

/// How many are kept at once to tell the memory of one: what the program freed while it made the first, and kept for itself, serves to make the others.
const KEPT: usize = 8;

/// The memory that this program holds, in bytes.
fn held() -> u64 {
    let told = std::fs::read_to_string("/proc/self/statm").expect("a system that tells it");
    let pages: u64 = told
        .split(' ')
        .nth(1)
        .and_then(|pages| pages.parse().ok())
        .expect("a count of pages");
    pages * 4096
}

/// Tells the median time to make one, in milliseconds, and the bytes of one: those told, or else what the program holds more with each, once one is made.
fn tell<T>(what: &str, library: &str, make: impl Fn() -> T, size: impl Fn(&T) -> Option<u64>) {
    let first = black_box(make());
    let bytes = size(&first).unwrap_or_else(|| {
        let before = held();
        let kept: [T; KEPT] = std::array::from_fn(|_| black_box(make()));
        let more = held().saturating_sub(before);
        drop(kept);
        more / KEPT as u64
    });
    let mut times: Vec<f64> = (0..ROUNDS)
        .map(|_| {
            let start = Instant::now();
            let made = black_box(make());
            let taken = start.elapsed().as_secs_f64() * 1e3;
            drop(made);
            taken
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!(
        "{what}\t{library}\t{:.1} ms\t{:.1} MB",
        times[ROUNDS / 2],
        bytes as f64 / 1e6
    );
}

pub fn run() {
    let hills = Heights::million(0.3);
    let (corners, triangles) = hills.listed();
    println!("{} triangles", triangles.len());
    let listed = || Triangles::new(&corners, &triangles).expect("triangles well made");
    tell("heights", "ours", || hills.triangles(), |_| None);
    tell("list", "ours", listed, |_| None);
    let size = |laid: &Laid| Some(laid.size());
    tell("heights", "jolt", || Laid::of_heights(&hills), size);
    tell("list", "jolt", || Laid::of_list(&corners, &triangles), size);
}
