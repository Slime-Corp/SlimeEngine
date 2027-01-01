//! What balls and capsules do, as calculation says: they roll, stop, fall over, bounce and lie still.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use std::time::Duration;

use common::{
    Body, G, Random, STEP, World, at, boxed, floor, ground, nothing, run, weightless, world,
};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{BodyId, Settings, Shape, Surface, Wall, Walls};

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
        Shape::Box { .. } | Shape::Hull(_) => panic!("it does not roll"),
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
                let (way, down, body) =
                    roll_down(shape.clone(), angle, heading, surface(0.6, rolling));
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
fn the_surface_that_holds_the_more_from_rolling_decides() {
    // The tangent of the slope is 0.05.
    let slope = Quat::from_rotation_z(-0.05_f32.atan());
    for (ball, ground) in [(0.055, 0.0), (0.0, 0.055)] {
        let mut world = world();
        let start = slope.as_dquat() * DVec3::Y * 0.3;
        let id = world
            .add(Body {
                position: start,
                shape: BALL,
                surface: surface(0.6, ball),
                ..Body::default()
            })
            .unwrap();
        run(&mut world, &floor(slope, surface(0.6, ground)), 120);
        let way = world.body(id).unwrap().position.distance(start);
        assert!(way < 1e-3, "{ball} on {ground}: it crept by {way} m");
    }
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
            ..Wall::default()
        };
        let whole = Walls::new([slab(0, 500.0)]).unwrap();
        let pieces = Walls::new((-2..12).map(|rank| slab(rank, 0.5 * wide as f32))).unwrap();
        for (shape, rotation, radius, rolls) in [
            (BALL, Quat::IDENTITY, 0.3, true),
            (Shape::Ball { radius: 0.05 }, Quat::IDENTITY, 0.05, true),
            (rod.clone(), across, 0.2, true),
            (rod.clone(), along, 0.2, false),
        ] {
            for speed in [0.5, 5.0, 15.0] {
                for start in 0..starts {
                    let body = Body {
                        shape: shape.clone(),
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
                        let id = world.add(body.clone()).unwrap();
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
                ..struck.clone()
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

#[test]
fn balls_that_pass_beside_each_other_do_not_touch() {
    for (radius, speed) in [(0.1_f32, 10.0), (0.1, 40.0), (0.05, 83.0), (0.3, 40.0)] {
        // From a hair beside to several radii, wherever in its step the one passes the other.
        for beside in [0.002, 0.02, 0.1, 0.3] {
            for phase in 0..400 {
                let mut world = weightless();
                let surface = Surface {
                    restitution: 1.0,
                    ..Surface::default()
                };
                let start = 2.0 + speed * STEP * f64::from(phase) / 400.0;
                let still = world
                    .add(Body {
                        shape: Shape::Ball { radius },
                        surface,
                        ..at(0.0, 0.0, 0.0)
                    })
                    .unwrap();
                world
                    .add(Body {
                        shape: Shape::Ball { radius },
                        linear_velocity: DVec3::X * speed,
                        surface,
                        ..at(-start, 2.0 * f64::from(radius) + beside, 0.0)
                    })
                    .unwrap();
                run(&mut world, &nothing(), 60);
                let struck = world.body(still).unwrap().linear_velocity;
                assert_eq!(
                    struck,
                    DVec3::ZERO,
                    "{beside} m beside, radius {radius}, {speed} m/s"
                );
            }
        }
    }
}

#[test]
fn a_body_whose_shape_changes_where_it_lies_stays_there() {
    let (mut world, walls) = (world(), ground());
    let shapes = [
        BALL,
        boxed(Vec3::splat(0.3)),
        Shape::Capsule {
            half_length: 0.4,
            radius: 0.3,
        },
        boxed(Vec3::new(0.3, 0.7, 0.3)),
        BALL,
    ];
    let lying = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let id = world
        .add(Body {
            shape: BALL,
            rotation: lying,
            ..at(0.0, 0.3, 0.0)
        })
        .unwrap();
    for shape in shapes {
        let body = world.body(id).unwrap();
        world
            .set(
                id,
                Body {
                    shape: shape.clone(),
                    ..body
                },
            )
            .unwrap();
        for step in 0..60 {
            world.step(&walls);
            let place = world.body(id).unwrap().position;
            let off = place.distance(DVec3::Y * 0.3);
            assert!(off < 2e-3, "{off} m off as {shape:?} at {step}");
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
            let id = world.add(body.clone()).unwrap();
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

/// Two capsules side by side along z, or along x, `apart` from the middle, their centres `height` high.
fn logs(shape: Shape, apart: f64, height: f64, along_x: bool) -> [Body; 2] {
    let along_z = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    [-apart, apart].map(|aside| {
        let (x, z) = if along_x { (0.0, aside) } else { (aside, 0.0) };
        Body {
            shape: shape.clone(),
            rotation: if along_x {
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * along_z
            } else {
                along_z
            },
            mass: 10.0,
            ..at(x, height, z)
        }
    })
}

#[test]
fn round_things_bear_and_are_borne() {
    let crate_of = |half_size: Vec3, mass: f32, height: f64| Body {
        shape: boxed(half_size),
        mass,
        ..at(0.0, height, 0.0)
    };
    let rod = Shape::Capsule {
        half_length: 0.4,
        radius: 0.1,
    };
    // A crate a hundred times as heavy as each of the three balls under it.
    let mut on_balls = vec![crate_of(Vec3::new(0.7, 0.1, 0.7), 1_000.0, 0.5)];
    on_balls.extend([0.0_f64, 2.1, 4.2].map(|turn| Body {
        shape: Shape::Ball { radius: 0.2 },
        mass: 10.0,
        ..at(0.4 * turn.cos(), 0.2, 0.4 * turn.sin())
    }));
    // Five crates, each on two logs across those below.
    let mut parted = Vec::new();
    for level in 0..5 {
        let height = 0.6 * f64::from(level);
        parted.extend(logs(rod.clone(), 0.4, height + 0.1, level % 2 == 1));
        parted.push(crate_of(Vec3::new(0.6, 0.2, 0.6), 20.0, height + 0.4));
    }
    // Logs piled in a wedge, four, three, two and one, between two posts.
    let mut wedge = Vec::new();
    for row in 0..4 {
        for column in 0..4 - row {
            let across = 0.2 * (f64::from(column) + 0.5 * f64::from(row)) - 0.3;
            let [mut log, _] = logs(
                rod.clone(),
                0.0,
                0.1 + 0.1 * 3.0_f64.sqrt() * f64::from(row),
                false,
            );
            log.position.x = across;
            wedge.push(log);
        }
    }
    let post = |x: f64| Wall {
        position: DVec3::new(x, 0.5, 0.0),
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::new(0.1, 0.5, 0.5)),
        surface: Surface::default(),
        ..Wall::default()
    };
    let level = Wall {
        position: DVec3::Y * -1.0,
        shape: boxed(Vec3::new(10.0, 1.0, 10.0)),
        ..post(0.0)
    };
    let walls = Walls::new([level, post(-0.5), post(0.5)]).unwrap();
    for (name, bodies, walls, sinks) in [
        ("a crate on balls", on_balls, ground(), 0.012),
        ("crates parted by logs", parted, ground(), 0.021),
        ("a wedge of logs", wedge, walls, 0.004),
    ] {
        for rate in [30, 60] {
            let mut world = World::new(Settings {
                step: Duration::from_secs(1) / rate,
                ..Settings::default()
            })
            .unwrap();
            let ids: Vec<_> = bodies
                .iter()
                .map(|body| world.add(body.clone()).unwrap())
                .collect();
            let places = |world: &World| -> Vec<DVec3> {
                let of = |&id: &BodyId| world.body(id).unwrap().position;
                ids.iter().map(of).collect()
            };
            let farthest = |places: &[DVec3], before: &[DVec3]| {
                let ways = places.iter().zip(before).map(|(a, b)| a.distance(*b));
                ways.fold(0.0, f64::max)
            };
            let begun = places(&world);
            run(&mut world, &walls, 3 * rate as usize);
            let settled = places(&world);
            let sunk = farthest(&settled, &begun);
            assert!(sunk < sinks, "{name}: {sunk} m as it settles, at {rate} Hz");
            run(&mut world, &walls, 20 * rate as usize);
            let moved = farthest(&places(&world), &settled);
            assert!(moved < 1e-4, "{name}: {moved} m once still, at {rate} Hz");
        }
    }
}

#[test]
fn a_rod_that_hangs_over_a_rim_stays() {
    let table = Wall {
        position: DVec3::Y * -0.5,
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::new(0.5, 0.5, 1.0)),
        surface: Surface::default(),
        ..Wall::default()
    };
    let walls = Walls::new([table]).unwrap();
    // Its middle is on the table, by a little on one side, or it is longer than the table is wide.
    for (half_length, aside) in [(0.6, 0.4), (1.6, 0.0), (1.6, 0.3)] {
        let mut world = world();
        let rod = Body {
            shape: Shape::Capsule {
                half_length,
                radius: 0.15,
            },
            rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            ..at(aside, 0.15, 0.0)
        };
        let id = world.add(rod.clone()).unwrap();
        for step in 0..1_200 {
            world.step(&walls);
            let moved = world.body(id).unwrap().position.distance(rod.position);
            assert!(moved < 2e-4, "{moved} m off after {step} steps, {aside}");
        }
    }
}

#[test]
fn no_ball_goes_through_a_thin_wall() {
    // A room whose walls are 2 cm thick, in which each ball bounces for two seconds.
    let bouncy = Surface {
        friction: 0.3,
        restitution: 0.9,
        ..Surface::default()
    };
    let walls = [DVec3::X, DVec3::Y, DVec3::Z].into_iter().flat_map(|axis| {
        [-3.0, 3.0].map(|place| Wall {
            position: axis * place,
            rotation: Quat::IDENTITY,
            shape: boxed(Vec3::splat(3.2) - axis.as_vec3() * 3.19),
            surface: bouncy,
            ..Wall::default()
        })
    });
    let walls = Walls::new(walls).unwrap();
    let mut random = Random(1);
    let mut vector = |most: f64| {
        DVec3::new(
            random.within(most),
            random.within(most),
            random.within(most),
        )
    };
    for radius in [0.02_f32, 0.1, 0.5] {
        for _ in 0..if cfg!(debug_assertions) { 20 } else { 400 } {
            let mut world = world();
            let id = world
                .add(Body {
                    position: vector(2.0),
                    shape: Shape::Ball { radius },
                    linear_velocity: vector(1.0).normalize() * 83.0,
                    surface: bouncy,
                    ..Body::default()
                })
                .unwrap();
            for _ in 0..120 {
                world.step(&walls);
                let body = world.body(id).unwrap();
                // In a corner, three walls push at once, and it may enter one a little.
                let reached = body.position.abs().max_element();
                assert!(reached < 3.0, "{reached} m from the middle: {body:?}");
            }
        }
    }
}

#[test]
fn a_ball_on_a_much_larger_one_is_held_by_its_own_radius() {
    // What holds from rolling follows the radius of what rolls, not that of the great round wall under it.
    let great = Wall {
        position: DVec3::Y * -500.0,
        rotation: Quat::IDENTITY,
        shape: Shape::Ball { radius: 500.0 },
        surface: Surface::default(),
        ..Wall::default()
    };
    let mut world = world();
    let id = world
        .add(Body {
            shape: BALL,
            linear_velocity: DVec3::X,
            angular_velocity: Vec3::Z * (-1.0 / 0.3),
            surface: surface(0.6, 0.1),
            ..at(0.0, 0.3, 0.0)
        })
        .unwrap();
    run(&mut world, &Walls::new([great]).unwrap(), 60);
    let speed = world.body(id).unwrap().linear_velocity.x;
    let expected = 1.0 - 0.1 * G * 5.0 / 7.0;
    assert!((speed - expected).abs() < 0.01, "{speed} for {expected}");
}

#[test]
fn a_rod_that_spins_does_not_enter_the_wall_beside_it() {
    let wall = Wall {
        position: DVec3::X * 0.9,
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::new(0.5, 5.0, 5.0)),
        surface: Surface::default(),
        ..Wall::default()
    };
    let walls = Walls::new([wall]).unwrap();
    for spin in [5.0, 10.0, 20.0] {
        let mut world = weightless();
        let id = world
            .add(Body {
                shape: Shape::Capsule {
                    half_length: 0.6,
                    radius: 0.1,
                },
                angular_velocity: Vec3::Z * spin,
                ..Body::default()
            })
            .unwrap();
        for step in 0..60 {
            world.step(&walls);
            let body = world.body(id).unwrap();
            let up = f64::from((body.rotation * Vec3::Y).x);
            let deep = body.position.x + 0.6 * up.abs() + 0.1 - 0.4;
            assert!(deep < 0.02, "{deep} m in the wall at {step}, {spin} rad/s");
        }
        let body = world.body(id).unwrap();
        assert!(body.position.x < -0.05, "it is pushed back: {body:?}");
    }
}
