//! The game played by a test: a player written in code walks the real place, from its scene files,
//! finds the fuse, brings the power back, works the hoist and rests, without a window. Its hands are
//! the game's inputs, step by step, and hesitate from a seed: they stray, stop, and use what they
//! pass. The world is asked at each step, not at the end alone: a game that finishes may still have
//! broken its rules on the way.
//!
//! The pieces that the place is made of are not needed, only the scene files, which are in git.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use open_world_rules::actions::{FORWARD, LOOK, RIGHT, USE};
use open_world_rules::{
    Act, Bounds, Cable, Fuse, Hoist, OpenWorld, ShownWhen, Station, Time, Use, look, obstacles,
    person, saves, station, within_reach,
};
use slime_assets::AssetId;
use slime_math::{DVec2, DVec3, atan2};
use slime_sim::{Host, HostConfig, Simulation};
use slime_world::{Component, Entity, SceneLibrary, Transform, World};

/// The place's scene files, and an empty scene for each piece, whose meshes the rules never read.
fn place() -> SceneLibrary {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../open-world/assets");
    let mut scenes = SceneLibrary::new();
    let mut found = 0;
    for directory in [assets.clone(), assets.join("pieces")] {
        for entry in std::fs::read_dir(&directory).expect("the game's assets") {
            let metadata = entry.expect("an entry").path();
            if metadata.extension().is_none_or(|end| end != "meta") {
                continue;
            }
            let id = std::fs::read_to_string(&metadata).expect("a metadata file");
            let id: AssetId = id
                .split('"')
                .nth(1)
                .and_then(|id| id.parse().ok())
                .expect("an ID");
            let source = metadata.with_extension("");
            let name = source.display().to_string();
            let text = if source.extension().is_some_and(|end| end == "scene") {
                std::fs::read_to_string(&source).expect("a scene file")
            } else {
                "layout = 2\n".to_owned()
            };
            scenes.insert_file(id, name, text);
            found += 1;
        }
    }
    assert!(found > 40, "{found} files in {}", assets.display());
    scenes
}

/// Numbers that follow from a seed, the same on every machine (SplitMix64).
#[derive(Clone)]
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// One time in `times`.
    fn once_in(&mut self, times: u64) -> bool {
        self.roll().is_multiple_of(times)
    }

    /// From −1 to 1.
    fn sway(&mut self) -> f32 {
        (self.roll() % 2001) as f32 / 1000.0 - 1.0
    }
}

/// What the player wants next: to do `act` with the thing used as `with`, then see `done`.
struct Goal {
    with: Use,
    act: Act,
    done: fn(&World) -> bool,
}

const GOALS: [Goal; 5] = [
    Goal {
        with: Use::Fuse,
        act: Act::TakeFuse,
        done: |world| state(world).fuse == Fuse::Carried,
    },
    Goal {
        with: Use::Panel,
        act: Act::PutFuse,
        done: |world| state(world).power,
    },
    Goal {
        with: Use::Hoist,
        act: Act::Raise,
        done: |world| hoist(world).height == hoist(world).highest,
    },
    Goal {
        with: Use::Hoist,
        act: Act::Lower,
        done: |world| hoist(world).height == hoist(world).lowest,
    },
    Goal {
        with: Use::Rest,
        act: Act::RestUntilDay,
        done: |world| state(world).time == Time::Day,
    },
];

fn state(world: &World) -> Station {
    station(world).expect("a station").1
}

fn one<T: Component>(world: &World) -> (Entity, T) {
    let mut held = world.query::<&T>();
    let (entity, component) = held.next().expect("one of them");
    assert!(held.next().is_none(), "one alone");
    (entity, component.clone())
}

fn hoist(world: &World) -> Hoist {
    one::<Hoist>(world).1
}

fn on_ground(world: &World, entity: Entity) -> DVec2 {
    let at = world.global_transform(entity).expect("a place").translation;
    DVec2::new(at.x, at.z)
}

/// The side of a cell of the player's map of the ground, in metres.
const CELL: f64 = 0.5;

/// The way on foot from `from` to within `near` metres of `to`, by a map of the ground of `world`
/// that keeps clear of what stands on it.
fn way(world: &World, from: DVec2, to: DVec2, near: f64) -> Option<Vec<DVec2>> {
    let (entity, bounds) = one::<Bounds>(world);
    let corner = on_ground(world, entity) - DVec2::new(bounds.half_x.into(), bounds.half_z.into());
    let wide = (f64::from(bounds.half_x) * 2.0 / CELL) as usize;
    let long = (f64::from(bounds.half_z) * 2.0 / CELL) as usize;
    let middle = |cell: usize| {
        corner + DVec2::new((cell % wide) as f64 + 0.5, (cell / wide) as f64 + 0.5) * CELL
    };
    let obstacles = obstacles(world);
    let clear = |at: DVec2| {
        let feet = DVec3::new(at.x, 0.2, at.y);
        obstacles.iter().all(|obstacle| !obstacle.holds(feet, 0.4))
    };
    let start = (from - corner) / CELL;
    let start = start.x as usize + start.y as usize * wide;
    let mut came_from = vec![usize::MAX; wide * long];
    came_from[start] = start;
    let mut next = VecDeque::from([start]);
    while let Some(cell) = next.pop_front() {
        if middle(cell).distance(to) <= near {
            let mut way = vec![middle(cell)];
            let mut at = cell;
            while came_from[at] != at {
                at = came_from[at];
                way.push(middle(at));
            }
            way.pop();
            way.reverse();
            return Some(way);
        }
        let (x, z) = (cell % wide, cell / wide);
        let beside = [
            (x > 0).then(|| cell - 1),
            (x + 1 < wide).then(|| cell + 1),
            (z > 0).then(|| cell - wide),
            (z + 1 < long).then(|| cell + wide),
        ];
        for beside in beside.into_iter().flatten() {
            if came_from[beside] == usize::MAX && clear(middle(beside)) {
                came_from[beside] = cell;
                next.push_back(beside);
            }
        }
    }
    None
}

/// A player: what they want, the way that they follow, and how they hesitate.
#[derive(Clone)]
struct Player {
    dice: Dice,
    goal: usize,
    way: Vec<DVec2>,
    /// The steps that they still stray for, and how: to the right, and forward.
    straying: (u32, f32, f32),
    using: bool,
}

impl Player {
    fn new(seed: u64) -> Self {
        Self {
            dice: Dice(seed),
            goal: 0,
            way: Vec::new(),
            straying: (0, 0.0, 0.0),
            using: false,
        }
    }

    fn finished(&self) -> bool {
        self.goal == GOALS.len()
    }

    /// Sets the inputs of the next step, from what the world shows.
    fn play(&mut self, host: &mut Host) {
        while !self.finished() && (GOALS[self.goal].done)(host.world()) {
            self.goal += 1;
            self.way.clear();
        }
        let Some(goal) = GOALS.get(self.goal) else {
            return;
        };
        let world = host.world();
        let body = person(world).expect("a person").0;
        let from = on_ground(world, body);
        let (mut right, mut forward, mut yaw) = (0.0, 0.0, look(world).yaw);
        let ready = within_reach(world).is_some_and(|(_, act)| act == goal.act);
        if self.straying.0 > 0 {
            (right, forward) = (self.straying.1, self.straying.2);
            self.straying.0 -= 1;
            if self.straying.0 == 0 {
                self.way.clear();
            }
        } else if self.dice.once_in(150) {
            let steps = 5 + (self.dice.roll() % 60) as u32;
            self.straying = (steps, self.dice.sway(), self.dice.sway());
        } else if !ready {
            if self.way.is_empty() {
                let mut all = world.query::<&Use>();
                let thing = all
                    .find(|(_, what)| **what == goal.with)
                    .expect("it is there");
                let to = on_ground(world, thing.0);
                self.way = way(world, from, to, 1.2).expect("a way there");
            }
            while self.way.len() > 1 && self.way[0].distance(from) < 0.3 {
                self.way.remove(0);
            }
            if let Some(next) = self.way.first() {
                let to = *next - from;
                yaw = atan2(-to.x, -to.y) as f32;
                forward = (to.length() * 10.0).min(1.0) as f32;
            }
        }
        // They press again once they let go; and, now and then, for nothing.
        let work = matches!(goal.act, Act::Raise | Act::Lower) && !ready;
        self.using = !self.using && (ready || !work && self.dice.once_in(400));
        let input = host.input_mut();
        input.set(LOOK, yaw);
        input.set(RIGHT, right);
        input.set(FORWARD, forward);
        input.set(USE, f32::from(u8::from(self.using)));
    }
}

/// What must hold after every step, whatever the player did.
fn rules_hold(world: &World) {
    let (body, walker) = person(world).expect("a person");
    let at = world.global_transform(body).expect("a place").translation;
    assert_eq!(at.y, 0.0, "on the flat ground");
    let (ground, bounds) = one::<Bounds>(world);
    let out = (on_ground(world, body) - on_ground(world, ground)).abs();
    assert!(
        out.x <= f64::from(bounds.half_x) && out.y <= f64::from(bounds.half_z),
        "out of the ground: {at}"
    );
    for height in [0.0, 0.9, f64::from(walker.height)] {
        let middle = DVec3::new(at.x, height, at.z);
        let inside = obstacles(world)
            .into_iter()
            .find(|obstacle| obstacle.holds(middle, 0.0));
        assert_eq!(inside, None, "inside something, at {middle}");
    }

    let station = state(world);
    assert!(!station.power || station.fuse == Fuse::InPanel);
    let burn = station.power && station.time == Time::Night;
    for (entity, when) in world.query::<&ShownWhen>() {
        let expected = match when {
            ShownWhen::LampsOn => burn,
            ShownWhen::LampsOff => !burn,
            ShownWhen::Day => station.time == Time::Day,
            ShownWhen::Night => station.time == Time::Night,
            ShownWhen::PowerOn => station.power,
            ShownWhen::PowerOff => !station.power,
            ShownWhen::FuseLost => station.fuse == Fuse::Lost,
            ShownWhen::FuseInPanel => station.fuse == Fuse::InPanel,
        };
        assert_eq!(!world.is_hidden(entity), expected, "{when:?}");
    }

    let (hook, hoist) = one::<Hoist>(world);
    assert!((hoist.lowest..=hoist.highest).contains(&hoist.height));
    let hook = world.get::<Transform>(hook).expect("a place").translation.y;
    assert_eq!(hook, f64::from(hoist.height));
    let (cable, _) = one::<Cable>(world);
    let cable = world.get::<Transform>(cable).expect("a place");
    let end = cable.translation.y - f64::from(cable.stretch.y);
    assert!(
        (end - hook).abs() < 1e-5,
        "the cable ends at {end}, the hook is at {hook}"
    );
}

const STEPS: u32 = 60 * 60 * 5;

/// Plays until `until` says so, asking the world at each step.
fn play(
    host: &mut Host,
    rules: &mut OpenWorld,
    player: &mut Player,
    until: impl Fn(&Player) -> bool,
) -> u32 {
    let step = HostConfig::default().fixed_step;
    for played in 0..STEPS {
        player.play(host);
        if until(player) {
            return played;
        }
        host.frame(rules, step);
        rules_hold(host.world());
    }
    panic!(
        "after {STEPS} steps the player still wants {:?}, {:?}",
        GOALS[player.goal].act,
        state(host.world())
    );
}

fn started() -> (Host, OpenWorld) {
    let mut rules = OpenWorld::new(place(), Err("this run is not saved".to_owned()));
    let mut host = Host::new(&HostConfig::default());
    host.start(&mut rules).expect("the place can be played");
    rules_hold(host.world());
    (host, rules)
}

fn file(test: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("open-world-{test}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("a directory");
    directory.join("save.toml")
}

/// A test finds the fuse and brings the power back, saves on the way and resumes: the run resumed
/// goes on to the same world as the one that was never stopped, to the last bit.
fn found_saved_and_resumed(seed: u64) {
    let file = file(&format!("played-{seed}"));
    let (mut host, mut rules) = started();
    let mut player = Player::new(seed);
    // Stopped while the hoist goes up: the fuse found, the power back, the world in motion.
    play(&mut host, &mut rules, &mut player, |player| {
        player.goal == 2
    });
    for _ in 0..200 {
        player.play(&mut host);
        host.frame(&mut rules, HostConfig::default().fixed_step);
        rules_hold(host.world());
    }
    rules.save(host.world(), &file).expect("saved");

    let (mut resumed, mut again) = started();
    resumed.load(&mut again, &file).expect("resumed");
    rules_hold(resumed.world());
    let left = host.world().first_difference(resumed.world());
    assert_eq!(left, None, "seed {seed}: just resumed");

    let mut same_player = player.clone();
    let steps = play(&mut host, &mut rules, &mut player, Player::finished);
    let after = play(&mut resumed, &mut again, &mut same_player, Player::finished);
    assert_eq!(steps, after, "seed {seed}");
    let left = host.world().first_difference(resumed.world());
    assert_eq!(left, None, "seed {seed}: at the end");
    std::fs::remove_dir_all(file.parent().expect("a directory")).expect("removed");
}

#[test]
fn the_power_comes_back_in_a_run_saved_and_resumed() {
    // Each seed is another player; all at once, as each is a run of its own.
    std::thread::scope(|scope| {
        for seed in 1..=4 {
            scope.spawn(move || found_saved_and_resumed(seed));
        }
    });
}

#[test]
fn the_same_hands_give_the_same_world_to_the_last_bit() {
    let save = |seed| {
        let (mut host, mut rules) = started();
        let mut player = Player::new(seed);
        play(&mut host, &mut rules, &mut player, |player| {
            player.goal == 2
        });
        let file = file(&format!("same-{seed}-{:?}", std::thread::current().id()));
        saves::write(host.world(), &file).expect("saved");
        let text = std::fs::read_to_string(&file).expect("read");
        std::fs::remove_dir_all(file.parent().expect("a directory")).expect("removed");
        text
    };
    let first = save(7);
    assert_eq!(first, save(7));
    assert_ne!(first, save(8), "another player plays otherwise");
}

/// The place holds together: a person can go nowhere through the rockfall nor the gate, so that they
/// never leave the station.
#[test]
fn both_ends_of_the_road_are_closed() {
    let (host, _) = started();
    let world = host.world();
    let from = on_ground(world, person(world).expect("a person").0);
    for beyond in [DVec2::new(-6.0, -65.5), DVec2::new(-16.0, 37.0)] {
        assert_eq!(way(world, from, beyond, 1.0), None, "{beyond} is reached");
    }
}
