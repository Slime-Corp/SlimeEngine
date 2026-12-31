//! slime-physics beside Jolt, on the same scenes: `slime-physics-reference <ours|jolt> <threads> [<scene> ...]`, on a quiet machine.
//!
//! Each line gives the scene, the library, its threads, what was timed, then in microseconds the median, the 99th percentile and the worst.
//! A frame is lost by its worst step: the 99th percentile judges.
//!
//! `slime-physics-reference standing <ours|jolt>` counts the heaps that fall instead, `slime-physics-reference rays` times the rays of both, and
//! `slime-physics-reference grounds` what a ground of a million triangles takes to be made and to be kept: the memory is to be read with `MALLOC_MMAP_THRESHOLD_=65536`,
//! with which what is freed leaves the program at once, and the times without it.

mod grounds;
#[expect(unsafe_code, reason = "Jolt is C++, called through a thin layer in C")]
mod jolt;
mod rays;
mod scenes;

use std::time::Instant;

use jolt::Jolt;
use scenes::Scene;
use slime_math::DVec3;
use slime_physics::{Settings, Snapshot, Walls, World};

/// How many steps go before those that are timed as settled: the heaps fall and rest, but for the balls, which roll on.
const SETTLING: usize = 90;
const TIMED: usize = 600;
const COPIES: usize = 200;

/// A world of one of the libraries, with a copy of it.
trait Library {
    fn step(&mut self);
    fn copy(&mut self);
    /// The bytes of the last copy, where they are known.
    fn copy_size(&self) -> Option<usize>;
    fn restore(&mut self);
    fn positions(&self) -> Vec<DVec3>;
}

struct Ours {
    world: World,
    walls: Walls,
    copy: Snapshot,
    threads: usize,
}

impl Ours {
    fn new(scene: &Scene, threads: usize) -> Self {
        let walls = scene.walls();
        let mut world = World::new(Settings::default()).expect("the usual settings");
        for (body, parts) in &scene.bodies {
            world.add(*body, parts).expect("a body well made");
        }
        let copy = world.snapshot();
        Self {
            world,
            walls,
            copy,
            threads,
        }
    }
}

impl Library for Ours {
    fn step(&mut self) {
        self.world.step_on(self.threads, &self.walls);
    }
    fn copy(&mut self) {
        self.world.snapshot_into(&mut self.copy);
    }
    fn copy_size(&self) -> Option<usize> {
        None
    }
    fn restore(&mut self) {
        self.world.restore(&self.copy);
    }
    fn positions(&self) -> Vec<DVec3> {
        self.world.bodies().map(|(_, body)| body.position).collect()
    }
}

impl Library for Jolt {
    fn step(&mut self) {
        Jolt::step(self);
    }
    fn copy(&mut self) {
        Jolt::copy(self);
    }
    fn copy_size(&self) -> Option<usize> {
        Some(Jolt::copy_size(self))
    }
    fn restore(&mut self) {
        Jolt::restore(self);
    }
    fn positions(&self) -> Vec<DVec3> {
        Jolt::positions(self)
    }
}

/// Times in microseconds.
#[derive(Default)]
struct Times(Vec<f64>);

impl Times {
    fn take(&mut self, work: impl FnOnce()) {
        let start = Instant::now();
        work();
        self.0.push(start.elapsed().as_secs_f64() * 1e6);
    }

    fn tell(mut self, of: &str, what: &str) {
        self.0.sort_by(f64::total_cmp);
        let at = |share: f64| self.0[((self.0.len() - 1) as f64 * share).round() as usize];
        println!(
            "{of}\t{what}\t{:.1}\t{:.1}\t{:.1}",
            at(0.5),
            at(0.99),
            at(1.0)
        );
    }
}

fn run(of: &str, world: &mut dyn Library) {
    let mut falling = Times::default();
    for _ in 0..SETTLING {
        falling.take(|| world.step());
    }
    falling.tell(of, "falling");
    let mut steps = Times::default();
    let before = world.positions();
    for _ in 0..TIMED {
        steps.take(|| world.step());
    }
    steps.tell(of, "step");
    let (mut copies, mut restores) = (Times::default(), Times::default());
    // The first makes the room.
    world.copy();
    for _ in 0..COPIES {
        world.step();
        copies.take(|| world.copy());
        world.step();
        restores.take(|| world.restore());
    }
    copies.tell(of, "copy");
    restores.tell(of, "put back");
    let moved = before
        .iter()
        .zip(world.positions())
        .map(|(a, b)| a.distance(b));
    let most = moved.fold(0.0, f64::max);
    println!("{of}\tthe most that a body moved while timed, in metres\t{most:.4}");
    if let Some(size) = world.copy_size() {
        println!("{of}\tbytes of a copy\t{size}");
    }
}

fn main() {
    let mut arguments = std::env::args().skip(1).peekable();
    if arguments.next_if_eq("standing").is_some() {
        let library = arguments.next().unwrap_or_default();
        if !["ours", "jolt"].contains(&library.as_str()) {
            eprintln!("usage: slime-physics-reference standing <ours|jolt>");
            std::process::exit(2);
        }
        return standing(&library, 8, 10);
    }
    if arguments.next_if_eq("rays").is_some() {
        return rays::run();
    }
    if arguments.next_if_eq("grounds").is_some() {
        return grounds::run();
    }
    let library = arguments.next().unwrap_or_default();
    let threads = arguments.next().and_then(|count| count.parse().ok());
    let (Some(threads), true) = (threads, ["ours", "jolt"].contains(&library.as_str())) else {
        eprintln!("usage: slime-physics-reference <ours|jolt> <threads> [<scene> ...]");
        std::process::exit(2);
    };
    let mut names: Vec<_> = arguments.collect();
    if names.is_empty() {
        names = scenes::NAMES.map(String::from).to_vec();
    }
    for name in names {
        let Some(scene) = scenes::named(&name) else {
            eprintln!("no scene is named {name}: {:?}", scenes::NAMES);
            std::process::exit(2);
        };
        if library == "ours" {
            let of = format!("{name}\tours\t{threads}");
            run(&of, &mut Ours::new(&scene, threads));
        } else {
            let of = format!("{name}\tjolt {}\t{threads}", env!("JOLT_VARIANT"));
            run(&of, &mut Jolt::new(&scene, threads));
        }
    }
}

/// How many of the 400 heaps of five of the large world lose their top within so many seconds, for several draws of where their boxes are.
fn standing(library: &str, draws: u64, seconds: usize) {
    let fallen = (0..draws).map(|draw| {
        let mut scene = scenes::named("large").expect("a scene of this name");
        scene.bodies = scenes::heaps(2_000, draw);
        let start: Vec<_> = scene
            .bodies
            .iter()
            .map(|(body, _)| body.position.y)
            .collect();
        let threads = cores();
        let mut world: Box<dyn Library> = if library == "ours" {
            Box::new(Ours::new(&scene, threads))
        } else {
            Box::new(Jolt::new(&scene, threads))
        };
        for _ in 0..seconds * 60 {
            world.step();
        }
        let now = world.positions();
        // The top of a heap that stands comes down by less, as the gaps between its boxes close.
        let fallen = |top: &usize| now[*top].y < start[*top] - 0.8;
        (4..now.len()).step_by(5).filter(fallen).count()
    });
    let fallen: Vec<_> = fallen.collect();
    println!("{library}: heaps fallen after {seconds} s, of 400, for each draw: {fallen:?}");
}

fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}
