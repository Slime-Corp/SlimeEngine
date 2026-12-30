//! What a person can reach in the place, on foot, every door open.

use open_world_rules::Use;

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
