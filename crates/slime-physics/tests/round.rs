//! What balls and capsules do, as calculation says: they roll, stop, fall over, bounce and lie still.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use common::{G, Random, STEP, at, boxed, floor, ground, nothing, run, weightless, world};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Body, Shape, Surface, Wall, Walls};

const BALL: Shape = Shape::Ball { radius: 0.3 };

/// The usual surface, but for how it holds.
fn surface(friction: f32, rolling: f32) -> Surface {
    Surface {
        friction,
        rolling,
        ..Surface::default()
    }
}

/// How far a round thing rolls down a slope of `angle` in two seconds, and what it is like then. It lies across the slope, which is turned by `heading`.
fn roll_down(shape: Shape, angle: f32, heading: f32, held: Surface) -> (DVec3, DVec3, Body) {
    let radius = match shape {
        Shape::Ball { radius } | Shape::Capsule { radius, .. } => radius,
        Shape::Box { .. } => panic!("it does not roll"),
    };
    let slope = Quat::from_rotation_y(heading) * Quat::from_rotation_z(-angle);
    let start = slope.as_dquat() * DVec3::new(0.0, f64::from(radius), 0.0);
    let mut world = world();
    let id = world
        .add(Body {
            position: start,
            // The axis of a capsule is y: along the slope's own z.
            rotation: slope * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            shape,
            surface: held,
            ..Body::default()
        })
        .unwrap();
    run(&mut world, &floor(slope, held), 120);
    let body = world.body(id).unwrap();
    (body.position - start, slope.as_dquat() * DVec3::X, body)
}

/// The inertia of a capsule around its axis, for each kilogram and each square metre of its radius.
fn around_axis(half_length: f64, radius: f64) -> f64 {
    let (cylinder, ends) = (half_length, radius * 2.0 / 3.0);
    (0.5 * cylinder + 0.4 * ends) / (cylinder + ends)
}

#[test]
fn a_ball_and_a_capsule_roll_down_a_slope() {
    let capsule = Shape::Capsule {
        half_length: 0.5,
        radius: 0.2,
    };
    // The push along the slope turns it, and what holds from rolling turns it back.
    for (shape, inertia) in [(BALL, 0.4), (capsule, around_axis(0.5, 0.2))] {
        for heading in [0.0, 0.7, 2.0] {
            for (angle, rolling) in [(0.1_f32, 0.0_f32), (0.3, 0.0), (0.3, 0.05), (0.5, 0.2)] {
                let (sine, cosine) = f64::from(angle).sin_cos();
                let pull = G * (sine - f64::from(rolling) * cosine) / (1.0 + inertia);
                let (way, down, body) = roll_down(shape, angle, heading, surface(0.6, rolling));
                let (far, expected) = (way.dot(down), 2.0 * pull);
                assert!(
                    (far / expected - 1.0).abs() < 0.005,
                    "{shape:?}: {far} m for {expected}, {angle}, {rolling}, {heading}"
                );
                let aside = (way - down * far).length();
                assert!(aside < 2e-3, "{shape:?}: {aside} m aside, {heading}");
                let radius = if shape == BALL { 0.3 } else { 0.2 };
                let slip = f64::from(body.angular_velocity.length()) * radius
                    - body.linear_velocity.length();
                assert!(slip.abs() < 0.01, "{shape:?} slips by {slip} m/s");
            }
        }
    }
}

#[test]
fn a_ball_on_a_steep_slope_slips_and_turns() {
    // Steeper than 3.5 times the friction, it no longer rolls.
    let (friction, angle) = (0.1_f32, 0.6_f32);
    let (sine, cosine) = f64::from(angle).sin_cos();
    let held = f64::from(friction) * cosine * G;
    let (way, down, body) = roll_down(BALL, angle, 0.4, surface(friction, 0.0));
    let expected = 2.0 * (G * sine - held);
    let far = way.dot(down);
    assert!((far / expected - 1.0).abs() < 0.005, "{far} for {expected}");
    let spin = f64::from(body.angular_velocity.length());
    let expected = 2.5 * held / 0.3 * 2.0;
    assert!((spin / expected - 1.0).abs() < 0.01, "{spin}, {expected}");
}

#[test]
fn what_holds_from_rolling_stops_a_ball() {
    let speed = 2.0;
    for (radius, rolling) in [(0.3, 0.05_f32), (0.05, 0.05), (1.0, 0.2), (0.3, 0.02)] {
        let mut world = world();
        let id = world
            .add(Body {
                shape: Shape::Ball { radius },
                linear_velocity: DVec3::X * speed,
                angular_velocity: Vec3::Z * (-speed as f32 / radius),
                surface: surface(0.6, rolling),
                ..at(0.0, f64::from(radius), 0.0)
            })
            .unwrap();
        // The larger of the two surfaces' counts.
        let walls = floor(Quat::IDENTITY, surface(0.6, 0.0));
        let slowing = f64::from(rolling) * G * 5.0 / 7.0;
        let stops = speed / slowing;
        run(&mut world, &walls, (stops / STEP * 1.02) as usize + 10);
        let stopped = world.body(id).unwrap();
        let expected = speed * speed / (2.0 * slowing);
        let far = stopped.position.x;
        assert!((far / expected - 1.0).abs() < 0.01, "{far} for {expected}");
        run(&mut world, &walls, 600);
        let later = world.body(id).unwrap();
        let moved = later.position.distance(stopped.position);
        assert!(
            moved < 3e-4,
            "{moved} m once stopped, {radius}, {rolling}: {stopped:?}"
        );
        assert!(later.angular_velocity.length() < 1e-3, "{later:?}");
    }
}

#[test]
fn a_ball_that_nothing_holds_rolls_on() {
    let mut world = world();
    let id = world
        .add(Body {
            shape: BALL,
            linear_velocity: DVec3::X * 3.0,
            angular_velocity: Vec3::Z * -10.0,
            surface: surface(0.6, 0.0),
            ..at(-15.0, 0.3, 0.0)
        })
        .unwrap();
    run(&mut world, &floor(Quat::IDENTITY, surface(0.6, 0.0)), 600);
    let way = world.body(id).unwrap().position.x + 15.0;
    assert!((way - 30.0).abs() < 0.05, "{way} m in ten seconds");
}

#[test]
fn a_ball_stays_on_a_slope_that_does_not_overcome_its_hold() {
    // The tangent of the slope is 0.05.
    let angle = 0.05_f32.atan();
    let (way, ..) = roll_down(BALL, angle, 0.4, surface(0.6, 0.055));
    assert!(way.length() < 1e-3, "it crept by {} m", way.length());
    let (way, down, _) = roll_down(BALL, angle, 0.4, surface(0.6, 0.04));
    assert!(way.dot(down) > 0.1, "it should roll: {way:?}");
}

#[test]
fn a_ball_that_spins_on_the_spot_stops() {
    let mut world = world();
    let id = world
        .add(Body {
            shape: BALL,
            angular_velocity: Vec3::Y * 5.0,
            surface: surface(0.6, 0.1),
            ..at(0.0, 0.3, 0.0)
        })
        .unwrap();
    // Held by a tenth of its weight, a radius away: 2/5·r·ω' = 0.1·g.
    let slowing = 0.1 * G / (0.4 * 0.3);
    run(&mut world, &ground(), 20);
    let body = world.body(id).unwrap();
    let expected = 5.0 - slowing * 20.0 * STEP;
    let spin = f64::from(body.angular_velocity.y);
    assert!((spin - expected).abs() < 0.05, "{spin} for {expected}");
    run(&mut world, &ground(), 60);
    let body = world.body(id).unwrap();
    assert!(body.angular_velocity.length() < 1e-3, "{body:?}");
    assert!(body.position.distance(DVec3::Y * 0.3) < 1e-3, "{body:?}");
}

/// How long a rod that leans by `lean` takes to lean by `to`, on ground that holds it well or not at all: its height gives its speed.
fn falling_over(half: f64, radius: f64, inertia: f64, holds: bool, lean: f64, to: f64) -> f64 {
    let speed = |angle: f64| {
        let (sine, cosine) = angle.sin_cos();
        let going = if holds {
            // Its lower end rolls: the centre goes with it, and around it.
            radius * radius + half * half + 2.0 * radius * half * cosine
        } else {
            // Its centre goes straight down.
            half * half * sine * sine
        };
        (2.0 * G * half * (lean.cos() - cosine) / (inertia + going)).sqrt()
    };
    // The first instants, which the speed alone does not tell: x = x₀·cosh(k·t).
    let begun = lean * 1.01;
    let still = if holds {
        (radius + half).powi(2)
    } else {
        half * half * lean * lean
    };
    let rate = (G * half * lean.sin() / lean / (inertia + still)).sqrt();
    let first = 1.01_f64.acosh() / rate;
    const CUTS: u32 = 200_000;
    let width = (to - begun) / f64::from(CUTS);
    let middles = (0..CUTS).map(|cut| begun + (f64::from(cut) + 0.5) * width);
    first + middles.map(|angle| width / speed(angle)).sum::<f64>()
}

#[test]
fn a_capsule_falls_over() {
    let (half, radius) = (0.8, 0.2);
    let ends = radius * 2.0 / 3.0 / (half + radius * 2.0 / 3.0);
    let square = radius * radius;
    let inertia = (1.0 - ends) * (0.25 * square + half * half / 3.0)
        + ends * (0.4 * square + half * half + 0.75 * half * radius);
    for (friction, holds) in [(0.0, false), (5.0, true)] {
        let lean = 0.1_f64;
        let mut world = world();
        let id = world
            .add(Body {
                rotation: Quat::from_rotation_z(-lean as f32),
                shape: Shape::Capsule {
                    half_length: half as f32,
                    radius: radius as f32,
                },
                surface: surface(friction, 0.0),
                ..at(0.0, radius + half * lean.cos(), 0.0)
            })
            .unwrap();
        let walls = floor(Quat::IDENTITY, surface(friction, 0.0));
        let (mut before, mut step) = (lean, 0);
        // Until it leans by a radian: past that, its lower end may leave the ground.
        let time = loop {
            world.step(&walls);
            step += 1;
            let up = world.body(id).unwrap().rotation * Vec3::Y;
            let now = f64::from(up.x).atan2(f64::from(up.y));
            if now > 1.0 {
                break (f64::from(step) - (now - 1.0) / (now - before)) * STEP;
            }
            assert!(step < 600, "it still stands");
            before = now;
        };
        let expected = falling_over(half, radius, inertia, holds, lean, 1.0);
        assert!(
            (time / expected - 1.0).abs() < 0.01,
            "{time} s for {expected}, friction {friction}"
        );
        let body = world.body(id).unwrap();
        if !holds {
            assert!(body.position.x.abs() < 1e-3, "it went aside: {body:?}");
        }
        run(&mut world, &walls, 600);
        let body = world.body(id).unwrap();
        assert!((body.position.y - radius).abs() < 1e-3, "it lies: {body:?}");
    }
}

#[test]
fn round_things_roll_and_slide_over_a_floor_in_several_pieces() {
    let rod = Shape::Capsule {
        half_length: 0.4,
        radius: 0.2,
    };
    let across = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let along = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let starts = if cfg!(debug_assertions) { 2 } else { 40 };
    for wide in [2.0, 20.0, 100.0] {
        let slab = |rank: i32, half: f32| Wall {
            position: DVec3::new(wide * f64::from(rank), -0.5, 0.0),
            rotation: Quat::IDENTITY,
            shape: boxed(Vec3::new(half, 0.5, 50.0)),
            surface: Surface::default(),
        };
        let whole = Walls::new([slab(0, 500.0)]).unwrap();
        let pieces = Walls::new((-2..12).map(|rank| slab(rank, 0.5 * wide as f32))).unwrap();
        for (shape, rotation, radius, rolls) in [
            (BALL, Quat::IDENTITY, 0.3, true),
            (Shape::Ball { radius: 0.05 }, Quat::IDENTITY, 0.05, true),
            (rod, across, 0.2, true),
            (rod, along, 0.2, false),
        ] {
            for speed in [0.5, 5.0, 15.0] {
                for start in 0..starts {
                    let body = Body {
                        shape,
                        rotation,
                        linear_velocity: DVec3::X * speed,
                        angular_velocity: if rolls {
                            Vec3::Z * (-speed as f32 / radius)
                        } else {
                            Vec3::ZERO
                        },
                        ..at(
                            0.5 * wide - 0.7 - 0.007 * f64::from(start),
                            f64::from(radius),
                            0.0,
                        )
                    };
                    let [there, expected] = [&pieces, &whole].map(|walls| {
                        let mut world = world();
                        let id = world.add(body).unwrap();
                        let mut highest = 0.0_f64;
                        for _ in 0..60 {
                            world.step(walls);
                            highest = highest.max(world.body(id).unwrap().position.y);
                        }
                        (world.body(id).unwrap().position, highest)
                    });
                    let off = there.0.distance(expected.0);
                    let jump = there.1 - expected.1;
                    assert!(
                        off < 5e-3 && jump < 1e-3,
                        "{shape:?}, slabs of {wide} m, {speed} m/s, {start}: {off} m off, {jump} m up"
                    );
                }
            }
        }
    }
}

#[test]
fn a_ball_dropped_bounces_as_its_restitution_says() {
    for (height, restitution) in [(5.0, 0.5_f32), (2.0, 0.8)] {
        let mut world = world();
        let id = world
            .add(Body {
                shape: BALL,
                ..at(0.0, 0.3 + height, 0.0)
            })
            .unwrap();
        let bouncy = Surface {
            restitution,
            ..Surface::default()
        };
        let walls = floor(Quat::IDENTITY, bouncy);
        let mut before = 0.0;
        let top = loop {
            world.step(&walls);
            let body = world.body(id).unwrap();
            if before > 0.0 && body.linear_velocity.y <= 0.0 {
                break body.position.y - 0.3;
            }
            before = body.linear_velocity.y;
        };
        let expected = height * f64::from(restitution).powi(2);
        assert!((top / expected - 1.0).abs() < 0.01, "{top} for {expected}");
    }
}

#[test]
fn two_balls_that_strike_aside_part_as_the_book_says() {
    // Alike, without friction, all given back: they exchange their speeds along the line of their centres, and keep the rest.
    let slick = Surface {
        restitution: 1.0,
        ..surface(0.0, 0.0)
    };
    for aside in [0.0, 0.1, 0.3, 0.5] {
        for speed in [3.0, 40.0] {
            let mut world = weightless();
            let struck = Body {
                shape: BALL,
                surface: slick,
                ..Body::default()
            };
            let thrown = Body {
                position: DVec3::new(-3.0, aside, 0.0),
                linear_velocity: DVec3::X * speed,
                ..struck
            };
            let [thrown, struck] = [thrown, struck].map(|body| world.add(body).unwrap());
            run(&mut world, &nothing(), 90);
            let sine = aside / 0.6;
            let line = DVec3::new((1.0 - sine * sine).sqrt(), -sine, 0.0);
            let given = line * (speed * line.x);
            for (id, expected) in [(struck, given), (thrown, DVec3::X * speed - given)] {
                let found = world.body(id).unwrap().linear_velocity;
                assert!(
                    found.distance(expected) < 1e-3 * speed,
                    "{found:?} for {expected:?}, {aside} m aside at {speed} m/s"
                );
            }
        }
    }
}

/// The energy of a body for each kilogram, a height above the ground included.
fn energy(body: &Body, inertia: DVec3) -> f64 {
    let spin = (body.rotation.inverse() * body.angular_velocity).as_dvec3();
    0.5 * (body.linear_velocity.length_squared() + (spin * spin).dot(inertia)) + G * body.position.y
}

#[test]
fn capsules_land_and_lie_still() {
    let walls = ground();
    let seeds = if cfg!(debug_assertions) { 2 } else { 60 };
    for (half_length, radius) in [(0.5_f32, 0.2_f32), (1.0, 0.02), (0.05, 0.3), (0.3, 0.05)] {
        let (h, r) = (f64::from(half_length), f64::from(radius));
        let ends = r * 2.0 / 3.0 / (h + r * 2.0 / 3.0);
        let across = (1.0 - ends) * (0.25 * r * r + h * h / 3.0)
            + ends * (0.4 * r * r + h * h + 0.75 * h * r);
        let inertia = DVec3::new(across, around_axis(h, r) * r * r, across);
        for seed in 0..seeds {
            let mut random = Random(seed);
            let mut vector = |most: f64| {
                DVec3::new(
                    random.within(most),
                    random.within(most),
                    random.within(most),
                )
            };
            let body = Body {
                rotation: Quat::from_scaled_axis(vector(3.0).as_vec3()),
                shape: Shape::Capsule {
                    half_length,
                    radius,
                },
                angular_velocity: vector(3.0).as_vec3(),
                ..at(0.0, 2.0, 0.0)
            };
            let mut world = world();
            let id = world.add(body).unwrap();
            let before = energy(&body, inertia);
            for step in 0..900 {
                world.step(&walls);
                let now = world.body(id).unwrap();
                let energy = energy(&now, inertia);
                assert!(
                    energy < before * 1.02,
                    "{half_length}, {radius}, {seed}, {step}: {energy} J/kg for {before}"
                );
            }
            // Some still roll: on their side, and slower and slower.
            let now = world.body(id).unwrap();
            assert!((now.position.y - r).abs() < 2e-3, "{now:?}");
            let lean = (now.rotation * Vec3::Y).y;
            assert!(lean.abs() < 0.01, "{lean}: {now:?}");
            run(&mut world, &walls, 1800);
            let now = world.body(id).unwrap();
            let lean = (now.rotation * Vec3::Y).y;
            assert!(lean.abs() < 1e-3, "{lean}: {now:?}");
            assert!(now.linear_velocity.length() < 1e-3, "{seed}: {now:?}");
            assert!(now.angular_velocity.length() < 5e-3, "{seed}: {now:?}");
        }
    }
}
