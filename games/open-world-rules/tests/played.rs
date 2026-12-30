//! The game played by a test: a player written in code walks the real place, from its scene files,
//! finds the fuse, brings the power back, works the hoist and rests, without a window. Its hands are
//! the game's inputs, step by step, and hesitate from a seed: they stray, stop, and use what they
//! pass. The world is asked at each step, not at the end alone: a game that finishes may still have
//! broken its rules on the way.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use open_world_rules::actions::{FORWARD, LOOK, RIGHT, USE};
use open_world_rules::{
    Act, Bounds, Cable, Door, Fuse, Hoist, OpenWorld, ShownWhen, Station, Time, Use, look,
    obstacles_near, person, saves, station, within_reach,
};
use slime_math::{DVec2, DVec3, atan2};
use slime_sim::{Host, HostConfig, Simulation};
use slime_world::{Entity, Transform, World};

mod place;
use place::{Map, one};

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

fn hoist(world: &World) -> Hoist {
    one::<Hoist>(world).1
}

fn on_ground(world: &World, entity: Entity) -> DVec2 {
    let at = world.global_transform(entity).expect("a place").translation;
    DVec2::new(at.x, at.z)
}

/// The thing of `world` that is used for `what`.
fn with(world: &World, what: Use) -> Entity {
    let mut all = world.query::<&Use>();
    let thing = all.find(|(_, other)| **other == what);
    thing.expect("it is there").0
}

/// The map that the players share, and the steps left from each of its places to each of the
/// [`GOALS`]' things.
fn ways() -> &'static (Map, Vec<Vec<Option<u32>>>) {
    static WAYS: OnceLock<(Map, Vec<Vec<Option<u32>>>)> = OnceLock::new();
    WAYS.get_or_init(|| {
        let mut host = place::without_doors();
        // Cells smaller than the room that a door leaves, and ways that brush against nothing.
        let map = Map::new(host.world(), 0.2, 0.04);
        let steps = GOALS.iter().map(|goal| {
            let thing = with(host.world(), goal.with);
            map.steps_to(&map.offered(host.world_mut(), thing))
        });
        let steps = steps.collect();
        (map, steps)
    })
}

/// A player: what they want, and how they hesitate.
#[derive(Clone)]
struct Player {
    dice: Dice,
    goal: usize,
    /// The steps that they still stray for, and how: to the right, and forward.
    straying: (u32, f32, f32),
    using: bool,
    /// Where they were at the last steps, the newest last: they see so that something holds them.
    lately: VecDeque<DVec2>,
}

impl Player {
    fn new(seed: u64) -> Self {
        Self {
            dice: Dice(seed),
            goal: 0,
            straying: (0, 0.0, 0.0),
            using: false,
            lately: VecDeque::new(),
        }
    }

    fn finished(&self) -> bool {
        self.goal == GOALS.len()
    }

    /// Whether they have hardly moved in the last quarter of a second.
    fn held(&mut self, at: DVec2) -> bool {
        self.lately.push_back(at);
        if self.lately.len() <= 15 {
            return false;
        }
        let before = self.lately.pop_front();
        before.is_some_and(|before| before.distance(at) < 0.1)
    }

    /// Sets the inputs of the next step, from what the world shows.
    fn play(&mut self, host: &mut Host) {
        while !self.finished() && (GOALS[self.goal].done)(host.world()) {
            self.goal += 1;
        }
        let Some(goal) = GOALS.get(self.goal) else {
            return;
        };
        let world = host.world();
        let body = person(world).expect("a person").0;
        let feet = world.global_transform(body).expect("a place").translation;
        let from = on_ground(world, body);
        let (mut right, mut forward, mut yaw) = (0.0, 0.0, look(world).yaw);
        let offered = within_reach(world).map(|(_, act)| act);
        let ready = offered == Some(goal.act);
        let held = self.held(from);
        // They press again once they let go; and, now and then, for nothing.
        let mut wants = ready;
        if self.straying.0 > 0 {
            (right, forward) = (self.straying.1, self.straying.2);
            self.straying.0 -= 1;
        } else if self.dice.once_in(150) {
            let steps = 5 + (self.dice.roll() % 60) as u32;
            self.straying = (steps, self.dice.sway(), self.dice.sway());
        } else if !ready {
            let (map, steps) = ways();
            if held && offered == Some(Act::OpenDoor) {
                wants = true;
            } else if held {
                self.straying = (20, self.dice.sway(), self.dice.sway());
            } else if let Some(next) = map.onward(&steps[self.goal], feet, 2) {
                let to = DVec2::new(next.x, next.z) - from;
                yaw = atan2(-to.x, -to.y) as f32;
                forward = (to.length() * 10.0).min(1.0) as f32;
            } else {
                // Straying, they squeezed in where their map, which keeps clear of things, sees no
                // way out: they stray again. One who is truly held never finishes.
                self.straying = (20, self.dice.sway(), self.dice.sway());
            }
        }
        let work = matches!(goal.act, Act::Raise | Act::Lower) && !ready;
        self.using = !self.using && (wants || !work && self.dice.once_in(400));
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
    assert!((0.0..5.0).contains(&at.y), "on a floor of the place: {at}");
    let (ground, bounds) = one::<Bounds>(world);
    let out = (on_ground(world, body) - on_ground(world, ground)).abs();
    assert!(
        out.x <= f64::from(bounds.half_x) && out.y <= f64::from(bounds.half_z),
        "out of the ground: {at}"
    );
    let obstacles = obstacles_near(world, on_ground(world, body), 1.0);
    // Above what is no higher than a step, which they walk on.
    for height in [0.4, 0.9, f64::from(walker.height)] {
        let middle = DVec3::new(at.x, at.y + height, at.z);
        let inside = obstacles
            .iter()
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

fn file(test: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("open-world-{test}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("a directory");
    directory.join("save.toml")
}

/// A test finds the fuse and brings the power back, saves on the way and resumes: the run resumed
/// goes on to the same world as the one that was never stopped, to the last bit.
fn found_saved_and_resumed(seed: u64) {
    let file = file(&format!("played-{seed}"));
    let (mut host, mut rules) = place::started();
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

    let (mut resumed, mut again) = place::started();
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

/// The save kept in this repository, from the version that first had one: every later one resumes it,
/// in the place as it has become, and the run can be finished.
#[test]
fn the_save_kept_is_resumed_and_its_run_finished() {
    let kept = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/save.toml");
    let (mut host, mut rules) = place::started();
    let open = |world: &World| world.query::<&Door>().filter(|(_, door)| door.open).count();
    let open_before = open(host.world());
    host.load(&mut rules, &kept).expect("resumed");
    let (body, _) = person(host.world()).expect("a person");
    let stands = on_ground(host.world(), body);
    let kept_at = DVec2::new(24.557_882_547_310_13, 15.961_951_533_932_664);
    assert_eq!(stands, kept_at, "where the person was");
    assert_eq!(open(host.world()), open_before + 2, "two doors left open");
    let (_, station) = one::<Station>(host.world());
    assert_eq!((station.fuse, station.power), (Fuse::InPanel, true));
    rules_hold(host.world());
    let mut player = Player::new(1);
    player.goal = 2;
    play(&mut host, &mut rules, &mut player, Player::finished);
}

#[test]
fn the_same_hands_give_the_same_world_to_the_last_bit() {
    let save = |seed| {
        let (mut host, mut rules) = place::started();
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
