//! What calculation gives exactly: a fall, a bounce, a slope, a blow, a body that spins.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use std::time::Duration;

use common::{Body, G, STEP, World, at, boxed, floor, half_size, nothing, run, weightless, world};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Settings, Surface, Wall, Walls};

fn surface(friction: f32, restitution: f32) -> Surface {
    Surface {
        friction,
        restitution,
        ..Surface::default()
    }
}

#[test]
fn a_thrown_body_follows_its_parabola() {
    let mut world = world();
    let velocity = DVec3::new(3_000.0, 20.0, -7.0);
    let start = DVec3::new(12.0, 5.0, 1.0);
    let id = world
        .add(Body {
            position: start,
            linear_velocity: velocity,
            ..Body::default()
        })
        .unwrap();
    for step in 1..=600 {
        world.step(&nothing());
        let time = f64::from(step) * STEP;
        let body = world.body(id).unwrap();
        let expected = start + velocity * time - DVec3::Y * (0.5 * G * time * time);
        // Half a grain a step along each axis, and the pull, which is an `f32`.
        let error = body.position.distance(expected);
        assert!(
            error < 2e-6 * f64::from(step + 1),
            "{error} m off after {time} s"
        );
        let speed = velocity - DVec3::Y * (G * time);
        assert!(body.linear_velocity.distance(speed) < 1e-5);
    }
}

/// The heights at which a crate dropped flat from `height` stops rising, bounce after bounce, and the times when it does.
fn tops(height: f64, restitution: f32, bounces: usize) -> Vec<(f64, f64)> {
    let mut world = world();
    let walls = floor(Quat::IDENTITY, surface(0.6, restitution));
    let id = world
        .add(Body {
            surface: surface(0.6, 0.0),
            ..at(0.0, 0.5 + height, 0.0)
        })
        .unwrap();
    let mut tops = Vec::new();
    let mut before = world.body(id).unwrap();
    for step in 1..6_000 {
        world.step(&walls);
        let body = world.body(id).unwrap();
        assert!(body.position.y > 0.499, "it entered the floor");
        let (rose, rises) = (before.linear_velocity.y, body.linear_velocity.y);
        if rose > 0.0 && rises <= 0.0 {
            // The top is between two steps: v²/2g above the first, v/g after it.
            let top = before.position.y - 0.5 + rose * rose / (2.0 * G);
            tops.push((top, f64::from(step - 1) * STEP + rose / G));
            if tops.len() == bounces {
                assert!(body.angular_velocity.length() < 1e-3, "it landed flat");
                let aside = body.position.x.hypot(body.position.z);
                assert!(aside < 5e-3, "{aside} m off to the side");
                return tops;
            }
        }
        before = body;
    }
    panic!("it bounced {} times", tops.len());
}

#[test]
fn a_bounce_gives_back_the_square_of_its_restitution() {
    for (height, restitution) in [(5.0, 0.5), (2.0, 0.8), (20.0, 0.3)] {
        let (top, time) = tops(height, restitution, 1)[0];
        let square = f64::from(restitution).powi(2);
        let share = top / height;
        assert!(
            (share / square - 1.0).abs() < 0.01,
            "from {height} m, {share} of the height for {square}"
        );
        let expected = (2.0 * height / G).sqrt() * (1.0 + f64::from(restitution));
        // A blow is felt at the end of its sub-step.
        assert!(
            (time - expected).abs() < STEP / 4.0,
            "{time} s for {expected}"
        );
    }
}

#[test]
fn a_body_that_gives_all_back_goes_on_bouncing_as_high() {
    for (rank, (top, _)) in tops(3.0, 1.0, 10).into_iter().enumerate() {
        assert!((top / 3.0 - 1.0).abs() < 0.01, "{top} m after {rank} more");
    }
}

/// How far a crate goes down a slope of `angle`, still at first, and the direction down it, the crate and the slope turned by `heading`.
fn slide(angle: f32, heading: f32, friction: f32, seconds: f64) -> (DVec3, DVec3) {
    let slope = Quat::from_rotation_y(heading) * Quat::from_rotation_z(-angle);
    let mut world = world();
    let start = slope.as_dquat() * DVec3::new(0.0, 0.5, 0.0);
    let id = world
        .add(Body {
            position: start,
            rotation: slope,
            surface: surface(friction, 0.0),
            ..Body::default()
        })
        .unwrap();
    let steps = (seconds / STEP).round() as usize;
    run(&mut world, &floor(slope, surface(friction, 0.0)), steps);
    let way = world.body(id).unwrap().position - start;
    (way, slope.as_dquat() * DVec3::X)
}

#[test]
fn a_crate_slides_down_a_slope_as_its_friction_says() {
    let angle = 0.5_f32;
    let (sine, cosine) = f64::from(angle).sin_cos();
    for heading in [0.0, 0.4, 2.0] {
        for friction in [0.0_f32, 0.2, 0.45] {
            let (way, down) = slide(angle, heading, friction, 2.0);
            let expected = 0.5 * G * (sine - f64::from(friction) * cosine) * 2.0 * 2.0;
            let far = way.dot(down);
            assert!(
                (far / expected - 1.0).abs() < 0.005,
                "{far} m for {expected}, friction {friction}, heading {heading}"
            );
            assert!((way - down * far).length() < 2e-3, "it went aside: {way:?}");
        }
    }
}

#[test]
fn a_crate_holds_on_a_slope_gentler_than_its_friction() {
    // The tangent of the slope is 0.546.
    for heading in [0.0, 0.4] {
        let (way, _) = slide(0.5, heading, 0.56, 10.0);
        assert!(way.length() < 1e-3, "it crept by {} m", way.length());
        let (way, down) = slide(0.5, heading, 0.53, 10.0);
        assert!(way.dot(down) > 5.0, "it should slide: {way:?}");
    }
}

#[test]
fn a_crate_that_turns_on_the_ground_is_stopped_by_its_corners() {
    let mut world = world();
    let id = world
        .add(Body {
            angular_velocity: Vec3::new(0.0, 6.0, 0.0),
            surface: surface(0.5, 0.0),
            ..at(0.0, 0.5, 0.0)
        })
        .unwrap();
    let walls = floor(Quat::IDENTITY, surface(0.5, 0.0));
    run(&mut world, &walls, 12);
    // A quarter of the weight on each corner, at √½ m: μ·m·g·r against m/6.
    let expected = 6.0 - 0.5 * G * 0.5_f64.sqrt() * 6.0 * 0.2;
    let spin = f64::from(world.body(id).unwrap().angular_velocity.y);
    assert!((spin - expected).abs() < 0.1, "{spin} for {expected}");
    run(&mut world, &walls, 60);
    let body = world.body(id).unwrap();
    assert!(body.angular_velocity.length() < 1e-3, "{body:?}");
    let aside = body.position.x.hypot(body.position.z);
    assert!(aside < 5e-3, "{aside} m off to the side");
}

/// The momentum, the angular momentum around the origin and the energy of bodies.
fn kept(bodies: &[Body]) -> (DVec3, DVec3, f64) {
    let (mut momentum, mut angular, mut energy) = (DVec3::ZERO, DVec3::ZERO, 0.0);
    for body in bodies {
        let mass = f64::from(body.mass);
        let half = half_size(body).as_dvec3();
        let inertia = DVec3::new(
            half.y * half.y + half.z * half.z,
            half.z * half.z + half.x * half.x,
            half.x * half.x + half.y * half.y,
        ) * (mass / 3.0);
        let rotation = body.rotation.as_dquat();
        let spin = rotation.inverse() * body.angular_velocity.as_dvec3();
        momentum += body.linear_velocity * mass;
        angular += body.position.cross(body.linear_velocity * mass) + rotation * (spin * inertia);
        energy += 0.5 * mass * body.linear_velocity.length_squared();
        energy += 0.5 * spin.dot(spin * inertia);
    }
    (momentum, angular, energy)
}

/// Two bodies that meet in empty space, before and after.
fn blow(restitution: f32, offset: DVec3) -> ([Body; 2], [Body; 2]) {
    let mut world = weightless();
    let light = Body {
        mass: 10.0,
        linear_velocity: DVec3::new(6.0, 0.0, 0.0),
        surface: surface(0.4, restitution),
        ..at(-2.0, 0.0, 0.0)
    };
    let heavy = Body {
        position: offset,
        mass: 30.0,
        surface: surface(0.4, 0.0),
        ..light.clone()
    };
    let heavy = Body {
        linear_velocity: DVec3::ZERO,
        ..heavy
    };
    let ids = [light.clone(), heavy.clone()].map(|body| world.add(body).unwrap());
    run(&mut world, &nothing(), 60);
    ([light, heavy], ids.map(|id| world.body(id).unwrap()))
}

#[test]
fn a_blow_in_line_gives_the_speeds_of_the_book() {
    // v₁ = (m₁ − e·m₂)·v / (m₁ + m₂), v₂ = (1 + e)·m₁·v / (m₁ + m₂).
    for (restitution, first, second) in [(1.0, -3.0, 3.0), (0.5, -0.75, 2.25), (0.0, 1.5, 1.5)] {
        let (_, after) = blow(restitution, DVec3::ZERO);
        for (body, expected) in after.iter().zip([first, second]) {
            let speed = body.linear_velocity;
            assert!(
                speed.distance(DVec3::X * expected) < 0.02,
                "{speed:?} for {expected}, restitution {restitution}"
            );
        }
    }
}

#[test]
fn a_blow_aside_keeps_momentum_and_gives_no_energy() {
    for restitution in [0.0, 0.5, 1.0] {
        let (before, after) = blow(restitution, DVec3::new(0.0, 0.6, 0.35));
        assert!(after[1].angular_velocity.length() > 0.5, "it should turn");
        let (momentum, angular, energy) = kept(&before);
        let (momentum_after, angular_after, energy_after) = kept(&after);
        let scale = momentum.length();
        assert!(momentum.distance(momentum_after) < 1e-5 * scale);
        // The arms are those of the step's start, while the bodies move on within it.
        let lost = angular.distance(angular_after);
        assert!(lost < 0.02 * scale, "{angular:?} then {angular_after:?}");
        assert!(
            energy_after < energy * 1.001,
            "{energy} then {energy_after}"
        );
    }
}

/// A plank that spins mostly around the axis of its half-size `along`, alone.
fn spinning(half: Vec3, spin: Vec3) -> Body {
    Body {
        shape: boxed(half),
        mass: 12.0,
        angular_velocity: spin,
        ..Body::default()
    }
}

#[test]
fn the_axis_of_a_spinning_plate_goes_around_its_momentum() {
    // As hard to turn around x as around z: the axis y then goes evenly around the angular momentum, at |L| / I₁.
    let mut world = weightless();
    let plate = spinning(Vec3::new(0.5, 0.1, 0.5), Vec3::new(1.5, 8.0, 0.0));
    let id = world.add(plate).unwrap();
    let across = 12.0 / 3.0 * (0.25 + 0.01);
    let momentum = DVec3::new(1.5 * across, 8.0 * 12.0 / 3.0 * 0.5, 0.0);
    let rate = momentum.length() / across;
    for step in 1..=600 {
        world.step(&nothing());
        let turn = (momentum * (rate / momentum.length() * f64::from(step) * STEP)).as_vec3();
        let expected = Quat::from_scaled_axis(turn) * Vec3::Y;
        let body = world.body(id).unwrap();
        let off = (body.rotation * Vec3::Y).angle_between(expected);
        assert!(off < 0.02, "{off} radians off after {step} steps");
    }
}

#[test]
fn a_plank_that_tumbles_keeps_its_momentum_and_its_energy() {
    // Spun around its middle axis, a body turns over and over by itself; around the axis that is the hardest to turn, it never does.
    let plank = spinning(Vec3::new(0.6, 0.05, 0.25), Vec3::new(0.01, 0.0, 5.0));
    let mut wide = plank.clone();
    wide.angular_velocity = Vec3::new(0.02, 0.0, 6.0);
    wide.shape = boxed(Vec3::new(0.3, 0.5, 0.05));
    for body in [plank.clone(), wide] {
        let mut world = weightless();
        let id = world.add(body.clone()).unwrap();
        let (_, momentum, energy) = kept(std::slice::from_ref(&body));
        let mut turned_over = false;
        for _ in 0..3_600 {
            world.step(&nothing());
            let now = world.body(id).unwrap();
            let (_, momentum_now, energy_now) = kept(std::slice::from_ref(&now));
            let lost = momentum.distance(momentum_now) / momentum.length();
            assert!(lost < 1e-5, "{lost} of the momentum lost, for {now:?}");
            assert!(
                (energy_now / energy - 1.0).abs() < 1e-4,
                "{energy_now} for {energy}"
            );
            turned_over |= (now.rotation * Vec3::Z).z < -0.9;
        }
        assert_eq!(
            turned_over,
            body == plank,
            "only the middle axis turns over"
        );
    }
}

#[test]
fn a_slow_body_goes_as_far_as_its_speed_says_however_short_the_steps() {
    for (step, steps) in [(100, 10_000), (1_000, 1_000), (16_667, 60)] {
        for speed in [1e-5, 0.000_3, 0.005, 0.01, 1.0] {
            let settings = Settings {
                pull: Vec3::ZERO,
                step: Duration::from_micros(step),
            };
            let mut world = World::new(settings).unwrap();
            let id = world
                .add(Body {
                    linear_velocity: DVec3::X * speed,
                    ..Body::default()
                })
                .unwrap();
            run(&mut world, &nothing(), steps);
            let way = world.body(id).unwrap().position.x;
            let expected = speed * step as f64 * 1e-6 * steps as f64;
            assert!(
                (way - expected).abs() < 2e-6,
                "{way} m for {expected}, steps of {step} µs"
            );
        }
    }
}

#[test]
fn what_falls_far_away_changes_nothing_here() {
    // Three crates that slide and settle, alone, then with crates that strike the ground a hundred metres away, step after step.
    let here = |far: usize| {
        let mut world = world();
        let ids: Vec<_> = (0..3)
            .map(|rank| {
                let height = 0.52 + 1.03 * f64::from(rank);
                let body = Body {
                    linear_velocity: DVec3::new(0.7, 0.0, 0.2),
                    ..at(0.1 * f64::from(rank), height, 0.0)
                };
                world.add(body).unwrap()
            })
            .collect();
        for rank in 0..far {
            let place = 100.0 + 3.0 * rank as f64;
            world.add(at(place, 3.0 + 0.8 * rank as f64, 0.0)).unwrap();
        }
        let floor = Wall {
            position: DVec3::new(0.0, -0.5, 0.0),
            rotation: Quat::IDENTITY,
            shape: boxed(Vec3::new(500.0, 0.5, 500.0)),
            surface: Surface::default(),
            ..Wall::default()
        };
        let walls = Walls::new([floor]).unwrap();
        run(&mut world, &walls, 120);
        ids.iter()
            .map(|&id| world.body(id).unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(here(12), here(0));
}
