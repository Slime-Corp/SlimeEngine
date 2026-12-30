//! A run around its steps: saved, resumed, started again, and what happens when that fails. In the
//! smallest place that has everything, its scene written here.

use std::path::{Path, PathBuf};

use open_world_rules::actions::{LOAD, LOOK, RESTART, SAVE, USE};
use open_world_rules::{Fuse, OpenWorld, PLACE, Station, Time, look, notice, saves, station};
use slime_assets::CookedAssets;
use slime_sim::{Action, Host, HostConfig};
use slime_world::{SceneLibrary, World};

const SMALL: &str = r#"
layout = 2

[entities.ground.components]
Transform = {}
"open_world::Bounds" = { half_x = 10.0, half_z = 10.0 }

[entities.station.components]
"open_world::Station" = { time = "Night", power = false, fuse = "Lost" }
"open_world::Notice" = {}

[entities.person.components]
Transform = {}
"open_world::Person" = { speed = 3.0, radius = 0.3, height = 1.8, reach = 1.5 }
"open_world::Look" = { yaw = 0.0 }

[entities.fuse.components]
Transform = {}
"open_world::Use" = "Fuse"
"open_world::ShownWhen" = "FuseLost"
"#;

/// A directory of a test's own, removed with it.
struct Directory(PathBuf);

impl Directory {
    fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("open-world-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a directory");
        Self(path)
    }

    fn save(&self) -> PathBuf {
        self.0.join("save.toml")
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn rules(save: &Path) -> OpenWorld {
    let mut scenes = SceneLibrary::new();
    scenes.insert_file(PLACE, "place", SMALL);
    OpenWorld::new(scenes, saves::hold(Some(save.to_owned())))
}

fn started(rules: &mut OpenWorld) -> Host {
    let mut host = Host::new(&HostConfig::default());
    host.start(rules).expect("it can be played");
    host
}

fn frame(host: &mut Host, rules: &mut OpenWorld) {
    host.frame(rules, HostConfig::default().fixed_step);
}

/// Presses `action` for a frame, then lets it go for another.
fn press(host: &mut Host, rules: &mut OpenWorld, action: Action) {
    for held in [1.0, 0.0] {
        host.input_mut().set(action, held);
        frame(host, rules);
    }
}

fn state(world: &World) -> Station {
    station(world).expect("a station").1
}

#[test]
fn a_place_has_one_relief_at_most_whose_heights_are_numbers() {
    let relief = |name: &str, last: &str| {
        format!(
            "\n[entities.{name}.components]\nTransform = {{}}\n\
             \"open_world::Relief\" = {{ step = 1.0, columns = 2, heights = [0.0, 0.0, 0.0, {last}] }}\n"
        )
    };
    let started = |more: &str| {
        let mut scenes = SceneLibrary::new();
        scenes.insert_file(PLACE, "place", format!("{SMALL}{more}"));
        let mut rules = OpenWorld::new(scenes, Err("nothing is saved".to_owned()));
        Host::new(&HostConfig::default())
            .start(&mut rules)
            .map_err(|error| error.to_string())
    };
    assert_eq!(started(&relief("hills", "-1.5")), Ok(()));
    let two = started(&(relief("hills", "0.0") + &relief("more", "0.0")));
    assert!(
        two.as_ref().is_err_and(|why| why.contains("2 reliefs")),
        "{two:?}"
    );
    for no_number in ["nan", "inf"] {
        let refused = started(&relief("hills", no_number));
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("not a number")),
            "{refused:?}"
        );
    }
}

#[test]
fn a_run_goes_on_from_its_save_where_the_player_looked() {
    let directory = Directory::new("goes-on");
    {
        let mut rules = rules(&directory.save());
        let mut host = started(&mut rules);
        host.input_mut().set(LOOK, 1.25);
        press(&mut host, &mut rules, USE);
        assert_eq!(state(host.world()).fuse, Fuse::Carried);
        host.stop(&mut rules);
        assert!(host.take_error().is_none());
    }
    let mut rules = rules(&directory.save()).resuming();
    let mut host = started(&mut rules);
    // The step after reads the look from the inputs, which the run gave back to them.
    frame(&mut host, &mut rules);
    assert_eq!(state(host.world()).fuse, Fuse::Carried);
    assert_eq!(look(host.world()).yaw, 1.25);
    assert_eq!(notice(host.world()), None);
}

#[test]
fn the_player_starts_again_saves_and_loads_with_keys() {
    let directory = Directory::new("keys");
    let mut rules = rules(&directory.save()).starting_at(Time::Day);
    let mut host = started(&mut rules);
    press(&mut host, &mut rules, LOAD);
    assert_eq!(notice(host.world()), Some("there is no save"));
    press(&mut host, &mut rules, USE);
    press(&mut host, &mut rules, SAVE);
    assert_eq!(notice(host.world()), Some("the run is saved"));
    press(&mut host, &mut rules, RESTART);
    assert_eq!(state(host.world()).fuse, Fuse::Lost);
    assert_eq!(state(host.world()).time, Time::Day);
    assert_eq!(notice(host.world()), None);
    press(&mut host, &mut rules, LOAD);
    assert_eq!(state(host.world()).fuse, Fuse::Carried);
    assert_eq!(notice(host.world()), None, "a save keeps no notice");
}

#[test]
fn what_the_player_is_told_goes_away() {
    let directory = Directory::new("told");
    let mut rules = rules(&directory.save());
    let mut host = started(&mut rules);
    press(&mut host, &mut rules, SAVE);
    for _ in 0..60 * 5 {
        frame(&mut host, &mut rules);
    }
    assert!(
        notice(host.world()).is_some(),
        "it stays long enough to be read"
    );
    for _ in 0..60 * 2 {
        frame(&mut host, &mut rules);
    }
    assert_eq!(notice(host.world()), None);
}

#[test]
fn a_save_that_cannot_be_resumed_is_kept_aside_and_the_player_told_why() {
    let directory = Directory::new("aside");
    let good = {
        let mut rules = rules(&directory.save());
        let mut host = started(&mut rules);
        press(&mut host, &mut rules, USE);
        host.stop(&mut rules);
        std::fs::read_to_string(directory.save()).expect("saved")
    };
    let version = format!("\"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(good.contains(&version), "{good}");
    let cases = [
        ("not a save [".to_owned(), "unreadable"),
        (String::new(), "unreadable"),
        (good.replace(&version, "\"99.0.0\""), "later-version"),
        (good.replace("Carried", "Swallowed"), "unknown-content"),
    ];
    for (text, why) in cases {
        std::fs::write(directory.save(), &text).expect("written");
        let mut rules = rules(&directory.save()).resuming();
        let host = started(&mut rules);
        assert_eq!(state(host.world()).fuse, Fuse::Lost, "{why}: a new run");
        let told = notice(host.world()).unwrap_or_default().to_owned();
        assert!(
            told.starts_with("the save is not resumed: "),
            "{why}: {told}"
        );
        assert!(told.contains(why), "{why}: {told}");
        assert!(!directory.save().exists(), "{why}: moved");
        let kept = std::fs::read_dir(&directory.0)
            .expect("listed")
            .map(|entry| entry.expect("an entry").path())
            .find(|path| path.to_string_lossy().contains(why))
            .unwrap_or_else(|| panic!("{why}: no file kept"));
        assert_eq!(std::fs::read_to_string(&kept).expect("read"), text, "{why}");
        std::fs::remove_file(kept).expect("removed");
    }
}

#[test]
fn a_run_that_cannot_be_saved_says_so_at_once_and_ends_in_an_error() {
    let directory = Directory::new("unsaved");
    // What stands in the save's place is no file: it is left alone.
    std::fs::create_dir(directory.save()).expect("a directory");
    let mut rules = rules(&directory.save()).resuming();
    let mut host = started(&mut rules);
    let told = |host: &Host| notice(host.world()).unwrap_or_default().to_owned();
    assert!(
        told(&host).starts_with("the run is not saved: "),
        "{}",
        told(&host)
    );
    press(&mut host, &mut rules, RESTART);
    assert_eq!(told(&host), "");
    press(&mut host, &mut rules, SAVE);
    assert!(
        told(&host).starts_with("the run is not saved: "),
        "{}",
        told(&host)
    );
    // It is played all the same.
    press(&mut host, &mut rules, USE);
    assert_eq!(state(host.world()).fuse, Fuse::Carried);
    host.stop(&mut rules);
    let error = host.take_error().expect("an error").to_string();
    assert!(error.starts_with("the run is not saved: "), "{error}");
    assert!(directory.save().is_dir(), "left as it was");
}

#[test]
fn a_run_goes_on_in_scenes_that_change_and_stays_as_it_was_in_those_that_cannot_be_played() {
    let directory = Directory::new("watched");
    let (sources, cooked) = (directory.0.join("sources"), directory.0.join("cooked"));
    std::fs::create_dir(&sources).expect("a directory");
    let metadata = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../open-world/assets")
        .join("place.scene.meta");
    std::fs::copy(metadata, sources.join("place.scene.meta")).expect("copied");
    let cook = |text: &str| {
        std::fs::write(sources.join("place.scene"), text).expect("written");
        slime_cook::cook(&sources, &cooked).expect("cooked");
        CookedAssets::open(&cooked).expect("opened")
    };
    let assets = cook(SMALL);
    let scenes = SceneLibrary::of(assets.clone());
    let mut rules = OpenWorld::new(scenes, Err("not here".to_owned())).watching(assets);
    let mut host = started(&mut rules);
    press(&mut host, &mut rules, USE);
    let bounds = |host: &Host| {
        let world = host.world();
        let mut bounds = world.query::<&open_world_rules::Bounds>();
        bounds.next().expect("a ground").1.half_x
    };
    // The cooked data is looked at twice a second, in real time.
    let mut look_again = |host: &mut Host| {
        std::thread::sleep(slime_assets::ManifestWatch::INTERVAL);
        frame(host, &mut rules);
        frame(host, &mut rules);
    };

    // Two stations: a scene as good as another for the cooker, that no run can be played in.
    let second = "\n[entities.second.components]\n\"open_world::Station\" = \
                  { time = \"Day\", power = false, fuse = \"Lost\" }\n";
    let before = saved(host.world());
    cook(&format!("{SMALL}{second}"));
    look_again(&mut host);
    assert_eq!(state(host.world()).fuse, Fuse::Carried);
    assert_eq!(saved(host.world()), before, "the run is as it was");
    assert_eq!(bounds(&host), 10.0);

    // Corrected, with a wider ground: the run goes on there.
    cook(&SMALL.replace("half_x = 10.0", "half_x = 12.0"));
    look_again(&mut host);
    assert_eq!(bounds(&host), 12.0);
    assert_eq!(state(host.world()).fuse, Fuse::Carried);
}

/// What a save of `world` holds.
fn saved(world: &World) -> String {
    world.save(&Default::default()).expect("saved")
}
