//! What a person can reach in the place, on foot, and that they always get back.

use std::collections::HashSet;

use open_world_rules::{Door, Opens, Use};
use slime_math::{DVec3, Quat};
use slime_world::Transform;

mod place;

/// A door closed in a wall, a counter pushed too near, a step too high: each would leave a thing
/// that nobody can use, or a room that nobody can enter.
#[test]
fn everything_that_can_be_used_is_reached() {
    // Fine enough for the narrowest way that a person can squeeze through.
    let map = place::Map::new(place::without_doors().world(), 0.1, 0.0);
    let (mut host, _) = place::started();
    let things: Vec<_> = (host.world().query::<&Use>())
        .map(|(thing, what)| (thing, *what))
        .collect();
    let doors = things.iter().filter(|(_, what)| *what == Use::Door);
    assert!(doors.count() > 30, "the doors of the street");
    for what in [Use::Fuse, Use::Panel, Use::Hoist, Use::Rest] {
        assert!(things.iter().any(|(_, other)| *other == what), "{what:?}");
    }
    let mut unreached = Vec::new();
    for (thing, what) in things {
        let at = host.world().global_transform(thing);
        if map.offered(host.world_mut(), thing).is_empty() {
            unreached.push((what, at));
        }
    }
    assert_eq!(unreached, [], "offered from nowhere");
}

/// A pit that one falls into and cannot climb out of would end a run, saved there.
#[test]
fn every_place_leads_back() {
    let map = place::Map::new(place::without_doors().world(), 0.1, 0.0);
    let mut ends = vec![0];
    // The map's steps go along x or z: between two pieces, the way out may be askew.
    let held = loop {
        let steps = map.steps_to(&ends);
        let held: Vec<usize> = (0..steps.len()).filter(|&at| steps[at].is_none()).collect();
        let freed = held.iter().copied().filter(|&at| {
            let mut beside = map.askew_of(at);
            beside.any(|beside| steps[beside].is_some())
        });
        let before = ends.len();
        ends.extend(freed);
        if ends.len() == before {
            break held;
        }
    };
    let held: Vec<_> = held.iter().map(|&at| map.places[at]).collect();
    assert_eq!(held, [], "no way back from there");
}

/// A door opens away from whoever opens it: wide open on either side, its leaf leaves the way free, but
/// for the corner behind it.
#[test]
fn no_door_bars_the_way_once_open() {
    let map = place::Map::new(place::without_doors().world(), 0.1, 0.0);
    let (mut host, _) = place::started();
    let world = host.world_mut();
    let doors: Vec<_> = (world.query::<(&Door, &Transform)>())
        .map(|(door, (held, hangs))| (door, *held, *hangs))
        .collect();
    // Each is tried alone: the others wait far below.
    let away = DVec3::new(0.0, -100.0, 0.0);
    for &(door, _, hangs) in &doors {
        let below = Transform::from_translation(hangs.translation + away);
        world.insert(door, below);
    }
    let mut barring = Vec::new();
    for (door, held, hangs) in doors {
        let wide = held.swing.abs();
        let ways: &[f32] = match held.opens {
            Opens::Away => &[wide, -wide],
            Opens::Positive => &[wide],
            Opens::Negative => &[-wide],
        };
        for &turned in ways {
            let mut open = hangs;
            open.rotation = Quat::from_rotation_y(turned);
            world.insert(door, open);
            world.update_transforms();
            let hinge = world.global_transform(door).expect("a place").translation;
            let barred: HashSet<usize> = map.barred(world, hinge, 2.0);
            let steps = map.steps_around(&[0], &barred);
            let cut = (steps.iter().enumerate())
                .filter(|(place, steps)| steps.is_none() && !barred.contains(place))
                .count();
            // A square metre, in places of a tenth of a metre.
            if cut > 100 {
                barring.push((hinge, turned, cut));
            }
        }
        world.insert(door, Transform::from_translation(hangs.translation + away));
    }
    assert_eq!(barring, [], "each opened that way cuts places off");
}
