# open-world-rules

The rules of [`open-world`](../open-world/README.md), the engine's test game of a realistic open world: the components
of its place, what a step of game time does, the player's orders and the saves.

## Role

- Registers the game's component types (`register`), which the game's scene files name `open_world::…`: the person,
  the ground, its slopes and what stands on it, doors, the station's state, what shows when, what is used and what for, the hoist.
- Runs as a simulation of [`slime-sim`](../../crates/slime-sim/README.md) (`OpenWorld`): the person walks, climbs steps, opens doors,
  uses what is within reach, and the hoist goes up and down, in steps of game time; between two steps, a run is started, saved,
  loaded, or carried into scenes that changed.
- Saves a run in `open-world/save.toml` of the user's data directory, resumes it, and sets aside what it cannot resume
  (`saves`).

## Must not

- Depend on a window, a renderer, sound or an interface: a server, a test and a tool run it alone.
  `scripts/check.sh` refuses such a dependency.
- Read what the renderer computes other than as an input recorded with the player's, or two machines would play two
  games.

## Playing it without a window

`tests/played.rs` plays the real place from its scene files, step by step, from a seed, and asks the world at each
step. `tests/reached.rs` walks everywhere that a person can go, and refuses a door or a thing to use that is offered from
none of these places, a place from which no way leads back, and a door that bars the way once open.

```rust
use open_world_rules::{OpenWorld, PLACE};
use slime_sim::{Host, HostConfig};
use slime_world::SceneLibrary;

// The smallest place that can be played: a person, a station, a ground.
let place = r#"
layout = 2

[entities.ground.components]
Transform = {}
"open_world::Bounds" = { half_x = 10.0, half_z = 10.0 }

[entities.station.components]
"open_world::Station" = { time = "Night", power = false, fuse = "Lost" }

[entities.person.components]
Transform = {}
"open_world::Person" = { speed = 3.0, radius = 0.3, height = 1.8, reach = 1.5 }
"open_world::Look" = { yaw = 0.0 }
"#;
let mut scenes = SceneLibrary::new();
scenes.insert_file(PLACE, "place", place);
let mut rules = OpenWorld::new(scenes, Err("an example saves nothing".to_owned()));
let mut host = Host::new(&HostConfig::default());
host.start(&mut rules).expect("it can be played");
host.input_mut().set(open_world_rules::actions::FORWARD, 1.0);
for _ in 0..60 {
    host.frame(&mut rules, HostConfig::default().fixed_step);
}
let (person, _) = open_world_rules::person(host.world()).expect("a person");
let at = host.world().global_transform(person).expect("a place").translation;
assert!((at.z + 3.0).abs() < 1e-3, "three metres to the north in a second: {at}");
```
