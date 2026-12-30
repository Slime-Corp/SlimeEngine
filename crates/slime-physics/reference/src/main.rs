//! slime-physics beside Jolt, on the same scenes: `slime-physics-reference <ours|jolt> <threads> [<scene> ...]`, on a quiet machine.
//!
//! Each line gives the scene, the library, its threads, what was timed, then in microseconds the median, the 99th percentile and the worst.
//! A frame is lost by its worst step: the 99th percentile judges.

mod jolt;
mod scenes;

use std::time::Instant;

use jolt::Jolt;
use scenes::Scene;
use slime_math::DVec3;
use slime_physics::{Settings, Snapshot, Walls, World};

/// How many steps go first, untimed: the heaps fall and rest.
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
        let walls = Walls::new(scene.walls.iter().copied()).expect("walls well made");
        let mut world = World::new(Settings::default()).expect("the usual settings");
        for &body in &scene.bodies {
            world.add(body).expect("a body well made");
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
        println!("{of}\t{what}\t{:.1}\t{:.1}\t{:.1}", at(0.5), at(0.99), at(1.0));
    }
}

fn run(of: &str, world: &mut dyn Library) {
    if std::env::var("STANDING").is_ok() {
        return standing(of, world);
    }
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
    let moved = before.iter().zip(world.positions()).map(|(a, b)| a.distance(b));
    let most = moved.fold(0.0, f64::max);
    println!("{of}\tthe most that a body moved while timed, in metres\t{most:.4}");
    if let Some(size) = world.copy_size() {
        println!("{of}\tbytes of a copy\t{size}");
    }
}

fn main() {
    let mut arguments = std::env::args().skip(1);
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

/// How many heaps of five have lost their top, second by second: a pile that stood falls late, or not at all.
fn standing(of: &str, world: &mut dyn Library) {
    let start = world.positions();
    let mut told = String::new();
    for _ in 0..12 {
        for _ in 0..60 {
            world.step();
        }
        let now = world.positions();
        let fallen = (0..start.len() / 5)
            .filter(|heap| now[heap * 5 + 4].y < start[heap * 5 + 4].y - 0.8)
            .count();
        told += &format!("{fallen} ");
    }
    println!("{of}\theaps fallen at each second\t{told}");
    let now = world.positions();
    for heap in 0..start.len() / 5 {
        if now[heap * 5 + 4].y < start[heap * 5 + 4].y - 0.8 {
            println!("{heap}: {:?}", &now[heap * 5..heap * 5 + 5].iter().map(|p| (p.y * 1000.0).round() / 1000.0).collect::<Vec<_>>());
        }
    }
}
