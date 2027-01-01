//! The same rays in both libraries, on one thread, in the large world and on hills of a million triangles, once the heaps rest.

use std::hint::black_box;
use std::time::Instant;

use slime_math::DVec3;
use slime_physics::{BodyId, Filter, Hit, Ray, Settings, Struck, Walls, World};

use crate::jolt::{Found, Jolt, Question, Rays};
use crate::scenes::{self, Heights, Scene, random};

/// How many rays of each kind, and how many times each is timed.
const COUNT: usize = 10_000;
const ROUNDS: usize = 31;
/// The steps after which the heaps rest.
const SETTLING: usize = 90;

/// Kinds of rays, among the heaps and the walls: a wheel's, from half a metre above the ground and a metre down; whether one sees another, 100 m, level,
/// a metre and a half high; from 100 m above, down to the ground and past it.
const KINDS: [&str; 3] = ["wheel", "level", "down"];

fn rays(kind: usize, ground: Option<&Heights>) -> Vec<Ray> {
    let ray = |rank: usize| {
        let number = |what: u64| random(1 + kind as u64, what, rank);
        let place = DVec3::new(number(0) * 110.0, 0.0, number(1) * 110.0);
        let under = ground.map_or(0.0, |ground| ground.at(place.x, place.z));
        let (height, way) = match kind {
            0 => (0.5, DVec3::NEG_Y),
            1 => {
                let way = DVec3::new(number(2), 0.0, number(3));
                (1.5, way.try_normalize().unwrap_or(DVec3::X) * 100.0)
            }
            _ => (100.0, DVec3::NEG_Y * 200.0),
        };
        Ray {
            from: place + DVec3::Y * (under + height),
            way,
        }
    };
    (0..COUNT).map(ray).collect()
}

/// The median and the worst of as many rounds, in nanoseconds for each of `count` things.
fn time(count: usize, mut work: impl FnMut()) -> (f64, f64) {
    let mut times: Vec<f64> = (0..ROUNDS)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed().as_secs_f64() * 1e9 / count as f64
        })
        .collect();
    times.sort_by(f64::total_cmp);
    (times[ROUNDS / 2], times[ROUNDS - 1])
}

fn tell(kind: &str, question: &str, library: &str, (median, worst): (f64, f64), met: u64) {
    println!("{kind}\t{question}\t{library}\t{median:.0}\t{worst:.0}\t{met}");
}

/// How far apart the first answers of the two are, when both met something, and how many rays only one of them had meet something.
fn compare(kind: &str, rays: &[Ray], ours: &[Option<Hit>], jolts: &[Found]) {
    let (mut alone, mut others, mut farthest) = (0, 0, 0.0_f64);
    for ((ray, ours), jolt) in rays.iter().zip(ours).zip(jolts) {
        match ours {
            Some(hit) if jolt.share <= 1.0 => {
                let apart = (hit.distance - jolt.share * ray.way.length()).abs();
                if apart > 0.02 {
                    others += 1;
                } else {
                    farthest = farthest.max(apart);
                }
            }
            None if jolt.share > 1.0 => {}
            _ => alone += 1,
        }
    }
    println!(
        "{kind}\tof {COUNT} rays, {alone} meet something in one library alone and {others} at more than 2 cm from the other; the rest, within {:.4} mm",
        farthest * 1e3
    );
}

pub fn run() {
    println!("rays\tquestion\tlibrary\tmedian, ns a ray\tworst\tmet");
    for name in ["large", "hills"] {
        println!("{name}:");
        run_in(scenes::named(name).expect("a scene of this name"));
    }
}

fn run_in(scene: Scene) {
    let walls = scene.walls();
    let mut world = World::new(Settings::default()).expect("the usual settings");
    for (body, parts) in &scene.bodies {
        world.add(*body, parts).expect("a body well made");
    }
    for _ in 0..SETTLING {
        world.step(&walls);
    }
    // Jolt's bodies are put where ours came to rest, so that both are asked the same.
    let mut rested = scene;
    let bodies: Vec<_> = world.bodies().map(|(_, body)| body).collect();
    for ((body, _), rest) in rested.bodies.iter_mut().zip(bodies) {
        *body = rest;
    }
    let jolt = Jolt::new(&rested, 1);
    let ground = rested.grounds.first();

    let mut sight = world.look();
    let looks = time(1, || world.look_into(&mut sight));
    tell("none", "look", "ours", looks, 0);
    let filter = Filter::default();
    for (kind, name) in KINDS.into_iter().enumerate() {
        let rays = rays(kind, ground);
        let mut firsts = vec![None; COUNT];
        let nearest = time(COUNT, || {
            for (ray, first) in rays.iter().zip(&mut firsts) {
                *first = sight.nearest(&walls, ray, &filter).expect("a good ray");
            }
        });
        let met = firsts.iter().flatten().count() as u64;
        tell(name, "nearest", "ours", nearest, met);
        let mut any = 0;
        let times = time(COUNT, || {
            let met = |ray: &&Ray| sight.any(&walls, ray, &filter).expect("a good ray");
            any = rays.iter().filter(met).count() as u64;
        });
        tell(name, "any", "ours", times, any);
        let mut met = 0;
        let times = time(COUNT, || {
            let all = |ray| black_box(sight.all(&walls, ray, &filter).expect("a good ray")).len();
            met = rays.iter().map(all).sum::<usize>() as u64;
        });
        tell(name, "all", "ours", times, met);

        let raw = Rays::new(&rays);
        let mut found = vec![Found::default(); COUNT];
        for (question, asked) in [
            ("any", Question::Any),
            ("all", Question::All),
            ("nearest", Question::Nearest),
        ] {
            let mut met = 0;
            let times = time(COUNT, || met = jolt.cast(&raw, asked, &mut found));
            tell(name, question, "jolt", times, met);
        }
        compare(name, &rays, &firsts, &found);
    }
    car(&world, &walls, ground);
}

/// The four rays of a car, which do not see it, at each of its sub-steps, 960 a second: the car alone moves between two of them.
fn car(world: &World, walls: &Walls, ground: Option<&Heights>) {
    let sight = world.look();
    let ids: Vec<BodyId> = world.bodies().map(|(id, _)| id).collect();
    let mut met = 0;
    let times = time(960, || {
        met = 0;
        for step in 0..960 {
            // At 30 m/s along a street, past the heaps.
            let middle = DVec3::new(-15.0 + 30.0 * f64::from(step) / 960.0, 0.45, 1.0);
            let filter = Filter {
                except: Some(ids[0]),
                ..Filter::default()
            };
            for (x, z) in [(-1.3, -0.8), (1.3, -0.8), (-1.3, 0.8), (1.3, 0.8)] {
                let wheel = middle + DVec3::new(x, 0.0, z);
                let under = ground.map_or(0.0, |ground| ground.at(wheel.x, wheel.z));
                let ray = Ray {
                    from: wheel + DVec3::Y * under,
                    way: DVec3::new(0.01, -0.8, 0.02),
                };
                let hit = sight.nearest(walls, &ray, &filter).expect("a good ray");
                let is_ground =
                    |hit: Hit| matches!(hit.what, Struck::Wall(0) | Struck::Ground { .. });
                met += u64::from(hit.is_some_and(is_ground));
            }
        }
    });
    tell("a car's four", "nearest", "ours", times, met);
}
