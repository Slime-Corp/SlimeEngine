//! What the readers of a world's files are tried on, by the tests of damaged files and by the fuzz
//! targets of `fuzz/`, which include it with `#[path]`: for each reader, the valid files that it
//! starts from, and a function that gives it any bytes, checks what it read, and tells whether it
//! accepted them.

#[path = "../../../slime-assets/tests/common/folder.rs"]
mod folder;

use std::collections::BTreeMap;
use std::fs;

use folder::Folder;
use slime_assets::{
    AssetId, AssetKind, CookedAssets, CookedScene, Extra, LightKind, MANIFEST_FILE, Manifest,
    ManifestEntry, SceneLight, SceneNode,
};
use slime_math::{DVec3, Mat4};
use slime_reflect::{Reflect, Value};
use slime_serialize::encode;
use slime_world::{
    Command, Component, Entity, Hidden, Name, PersistentId, ResolvedScene, SceneLibrary, Transform,
    Unsaved, World,
};

/// What an entity aims at.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Aim")]
struct Aim {
    at: Entity,
}
impl Component for Aim {}

const LAMP: AssetId = AssetId::from_u128(2);
const YARD: AssetId = AssetId::from_u128(3);
const PART: AssetId = AssetId::from_u128(4);

/// A lamp, whose light was called a bulb.
const LAMP_FILE: &str = "layout = 2\n[entities.post.components]\nName = \"post\"\n\
                         Transform = { translation = { x = 0.0, y = 1.0, z = 0.0 } }\n\n\
                         [entities.light]\nparent = \"post\"\nformer = [\"bulb\"]\n\n\
                         [entities.light.components]\n\
                         Light = { Point = { color = { r = 1.0, g = 0.8, b = 0.6, a = 1.0 }, intensity = 40.0 } }\n\
                         \"test::Aim\" = { at = \"post\" }\n";

fn node(name: &str, parent: Option<u32>) -> SceneNode {
    SceneNode {
        name: name.to_owned(),
        parent,
        transform: Mat4::IDENTITY.to_cols_array(),
        meshes: Vec::new(),
        light: None,
        extras: Vec::new(),
        components: Vec::new(),
    }
}

/// The world that a run starts from: a glTF scene of a gate and a well, and a hero and a stone, each
/// created under a key.
fn start() -> World {
    let mut world = World::new();
    world.register::<Aim>();
    let scene = CookedScene {
        name: "yard".to_owned(),
        nodes: vec![node("gate", None), node("well", None)],
    };
    let scene = ResolvedScene::from_cooked(AssetId::from_u128(1), &scene, world.registry());
    world
        .spawn_scene("yard", &scene.expect("resolved"))
        .expect("spawned");
    let hero = world.spawn_keyed("hero").expect("a key");
    world.insert(hero, Name("hero".to_owned()));
    let stone = world.spawn_keyed("stone").expect("a key");
    world.insert(stone, Transform::IDENTITY);
    world.settle();
    world
}

/// The scenes that a save, a command or a scene file may place.
fn library() -> SceneLibrary {
    let mut scenes = SceneLibrary::new();
    scenes.insert_file(LAMP, "lamp", LAMP_FILE);
    scenes
}

fn found(world: &World, id: &str) -> Entity {
    world
        .find(&id.parse().expect("an identity"))
        .expect("an entity")
}

/// A run that changed, added, removed, placed and created something of every kind that a save says.
pub fn saves() -> Vec<Vec<u8>> {
    let mut run = start();
    let (gate, well, hero) = (
        found(&run, "yard/gate"),
        found(&run, "yard/well"),
        found(&run, "hero"),
    );
    run.insert(gate, Transform::from_translation(DVec3::new(1.0, 2.0, 3.0)));
    run.insert(gate, Aim { at: hero });
    run.insert(well, Hidden);
    run.set_parent(hero, Some(gate)).expect("a parent");
    let arrow = run.spawn();
    run.insert(arrow, Aim { at: well });
    let spark = run.spawn();
    run.insert(spark, Unsaved);
    run.despawn(found(&run, "stone"));
    let about = BTreeMap::from([("game".to_owned(), "0.5".to_owned())]);
    let alone = run.save(&about).expect("saved");
    let lamp = library().resolve(run.registry(), LAMP).expect("a lamp");
    run.spawn_scene("lamp", &lamp).expect("spawned");
    let light = found(&run, "lamp/light");
    run.insert(light, Name("dim".to_owned()));
    let with_a_scene = run.save(&about).expect("saved");
    vec![alone.into_bytes(), with_a_scene.into_bytes()]
}

/// A save, loaded into the start of a run. What the world holds then is saved, and that save loaded
/// again, into the same world; one refused changes nothing.
pub fn save(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    let _ = World::about(&text);
    let mut world = start();
    if world.load(&text, &mut library(), &mut |_, _| {}).is_err() {
        assert_eq!(world.first_difference(&start()), None, "a save refused");
        return false;
    }
    let saved = world
        .save(&BTreeMap::new())
        .expect("a world loaded is saved");
    let mut again = start();
    again
        .load(&saved, &mut library(), &mut |_, _| {})
        .expect("and loaded again");
    assert_eq!(world.first_difference(&again), None, "{saved}");
    true
}

/// A yard that places lamps, changes them, and has a part, then its part.
fn yard() -> [String; 2] {
    [
        format!(
            "layout = 2\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\nnorth = {{ id = \"{PART}\" }}\n\n\
             [root.components]\nName = \"yard\"\n\n\
             [parts.north]\nscene = \"north\"\n\n[entities.gate]\nprefab = \"lamp\"\n\
             former = {{ \".\" = [\"door\"], post = [\"pole\"] }}\n\n\
             [entities.gate.changed.bulb]\n\"test::Aim\" = {{ at = \"sign\" }}\n\n\
             [entities.gate.removed.components]\npost = [\"Name\"]\n\n\
             [entities.bench]\nparent = \"gate/post\"\n"
        ),
        format!(
            "layout = 2\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.sign]\n\
             former = [\"board\"]\n\n[entities.sign.components]\n\
             \"test::Aim\" = {{ at = \"door/light\" }}\n\n\
             [entities.arrow]\nparent = \"board\"\n\n[entities.porch]\nprefab = \"lamp\"\n\n\
             [entities.porch.added.\".\"]\nHidden = {{}}\n\n\
             [entities.porch.removed]\nentities = [\"light\"]\n"
        ),
    ]
}

pub fn levels() -> Vec<Vec<u8>> {
    let [level, _] = yard();
    vec![level.into_bytes()]
}

pub fn parts() -> Vec<Vec<u8>> {
    let [_, part] = yard();
    vec![part.into_bytes()]
}

/// A level's own file, beside its part.
pub fn level(bytes: &[u8]) -> bool {
    let [_, part] = yard();
    placed_and_written_back([String::from_utf8_lossy(bytes).into_owned(), part])
}

/// The file of a level's part, beside the level's own.
pub fn part(bytes: &[u8]) -> bool {
    let [level, _] = yard();
    placed_and_written_back([level, String::from_utf8_lossy(bytes).into_owned()])
}

/// Whether the level of two files `texts` is spawned. It is then written back in files that read as
/// the same level.
fn placed_and_written_back([level, part]: [String; 2]) -> bool {
    let _ = slime_world::outline("level", &level);
    let _ = slime_world::outline("level", &part);
    let mut scenes = library();
    scenes.insert_file(YARD, "level", level);
    scenes.insert_file(PART, "level", part);
    let types = start();
    let Ok(scene) = scenes.resolve(types.registry(), YARD) else {
        return false;
    };
    let mut world = start();
    let Ok(root) = world.spawn_scene("level", &scene) else {
        return false;
    };
    let Ok(written) = world.write_scene(root) else {
        return true;
    };
    scenes.insert_file(YARD, "level", written.text.clone());
    for part in &written.parts {
        scenes.insert_file(part.scene, "level", part.text.clone());
    }
    let again = scenes
        .resolve(types.registry(), YARD)
        .unwrap_or_else(|error| panic!("{error}\n{written:?}"));
    if written.left_out.is_empty() && scene.set_aside().is_empty() {
        let mut same = start();
        same.spawn_scene("level", &again).expect("spawned");
        assert_eq!(world.first_difference(&same), None, "{written:?}");
    }
    true
}

/// Yards in the layout before: one of each section that it holds at its top, and one whose versions no
/// component needs.
pub fn earlier_scenes() -> Vec<Vec<u8>> {
    let yard = format!(
        "# The yard.\n\"$versions\" = {{ \"test::Aim\" = 1 }}\n[assets]\n\
         lamp = {{ id = \"{LAMP}\" }}\n\n[root.components]\nName = \"yard\"\n\n\
         [entities]\n# The gate.\ngate = {{ prefab = \"lamp\" }}\nporch = {{ prefab = \"lamp\" }}\n\n\
         [entities.sign]\nparent = \"gate/post\"\n\n\
         [entities.sign.components]\n\"test::Aim\" = {{ at = \"gate/light\" }} # there\n\n\
         [changed.\"gate/light\".\"test::Aim\"]\nat = \"sign\"\n\n\
         [removed]\nentities = [\"porch/light\"]\n\n\
         [removed.components]\n\"gate/post\" = [\"Name\"]\n"
    );
    let bare =
        "\"$versions\" = { Name = 1 }\n[entities.sign]\n[entities.post]\nparent = \"sign\"\n";
    vec![yard.into_bytes(), bare.into()]
}

/// A scene file of the layout before, converted into one that says the same, as a level of its own
/// and as a part of one.
pub fn earlier_scene(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    let types = start();
    let spawned = |mut scenes: SceneLibrary| {
        let scene = scenes.resolve(types.registry(), YARD).ok()?;
        let mut world = start();
        world.spawn_scene("placed", &scene).expect("spawned");
        Some(world)
    };
    let alone = |text: &str| {
        let mut scenes = library();
        scenes.insert_file(YARD, "yard", text);
        spawned(scenes)
    };
    let within = |text: &str| {
        let level = format!(
            "layout = 2\n[assets]\nnorth = {{ id = \"{PART}\" }}\n\n[parts.north]\nscene = \"north\"\n"
        );
        let mut scenes = library();
        scenes.insert_file(YARD, "yard", level);
        scenes.insert_file(PART, "north", text);
        spawned(scenes)
    };
    let new = match slime_world::upgrade_scene("yard", &text) {
        Ok(Some(new)) => new,
        // Of the layout now.
        Ok(None) => return false,
        Err(error) => {
            assert!(alone(&text).is_none(), "read, but not converted: {error}");
            return false;
        }
    };
    let the_same = |old: &Option<World>, converted: Option<World>| match (old, converted) {
        (Some(old), Some(converted)) => assert_eq!(old.first_difference(&converted), None),
        (None, None) => {}
        (old, _) => panic!("one is refused, the old: {}\n{text}\n{new}", old.is_none()),
    };
    let old = alone(&text);
    the_same(&old, alone(&new));
    // The one that differs: a file that holds versions and no entity keeps them in its root, which a
    // part may not have. It is refused then, where it added nothing to its level.
    let whole = |text: &str| slime_world::outline("yard", text).is_ok_and(|outline| outline.whole);
    let nothing_but_its_root = start().len() + 1;
    let given_a_root = whole(&new) && !whole(&text);
    if !given_a_root
        || old
            .as_ref()
            .is_some_and(|old| old.len() != nothing_but_its_root)
    {
        the_same(&within(&text), within(&new));
    }
    old.is_some()
}

pub fn cooked_scene_files() -> Vec<Vec<u8>> {
    // Without its part, which a scene file cooked alone does not find, nor what names it.
    let [level, _] = yard();
    let level = level
        .replace("[parts.north]\nscene = \"north\"\n", "")
        .replace("at = \"sign\"", "at = \"bench\"");
    vec![encode(&level).expect("a scene file is encoded")]
}

thread_local! {
    /// The directory of cooked data, whose files each read writes over.
    static COOKED: Folder = Folder::new();
}

/// A scene file in the binary encoding, read from a directory of cooked data and spawned.
pub fn cooked_scene_file(bytes: &[u8]) -> bool {
    let folder = COOKED.with(|folder| folder.0.clone());
    let mut manifest = Manifest::new();
    let lamp = encode(LAMP_FILE).expect("a scene file is encoded");
    for (id, name, bytes) in [(LAMP, "lamp", lamp.as_slice()), (YARD, "yard", bytes)] {
        fs::write(folder.join(name), bytes).expect("written");
        manifest.insert(
            id,
            ManifestEntry {
                kind: AssetKind::SCENE_FILE,
                file: name.to_owned(),
                size: bytes.len() as u64,
                needs: Vec::new(),
                source: format!("{name}.scene"),
            },
        );
    }
    fs::write(folder.join(MANIFEST_FILE), manifest.to_bytes()).expect("written");
    let assets = CookedAssets::open(&folder).expect("the manifest is read");
    let mut world = start();
    let scene = SceneLibrary::of(assets).resolve(world.registry(), YARD);
    scene.is_ok_and(|scene| world.spawn_scene("placed", &scene).is_ok())
}

pub fn cooked_scenes() -> Vec<Vec<u8>> {
    let mut door = node("door", Some(0));
    door.light = Some(SceneLight {
        kind: LightKind::Spot {
            inner_cone_angle: 0.2,
            outer_cone_angle: 0.4,
        },
        color: [1.0, 0.5, 0.25],
        intensity: 100.0,
        range: Some(5.0),
    });
    door.meshes = vec![AssetId::from_u128(1)];
    door.extras = vec![
        ("door".to_owned(), Extra::Bool(true)),
        ("height".to_owned(), Extra::Number(2.5)),
        ("key".to_owned(), Extra::Text("brass".to_owned())),
    ];
    door.components = encode("\"test::Aim\" = { at = \"\" }\nHidden = {}\n").expect("encoded");
    let mut walls = node("walls", None);
    walls.transform = Mat4::from_scale(slime_math::Vec3::new(1.0, 2.0, 1.0)).to_cols_array();
    let scene = CookedScene {
        name: "ruin".to_owned(),
        nodes: vec![walls, door],
    };
    vec![scene.to_bytes()]
}

/// A glTF scene as cooked, written back the same, and spawned.
pub fn cooked_scene(bytes: &[u8]) -> bool {
    let Ok(scene) = CookedScene::from_bytes(bytes) else {
        return false;
    };
    let written = scene.to_bytes();
    let again = CookedScene::from_bytes(&written).expect("a scene written is read");
    assert_eq!(format!("{again:?}"), format!("{scene:?}"), "once written");
    scene.world_transforms();
    let mut world = start();
    if let Ok(scene) = ResolvedScene::from_cooked(YARD, &scene, world.registry()) {
        let _ = world.spawn_scene("placed", &scene);
    }
    true
}

pub fn commands() -> Vec<Vec<u8>> {
    let world = start();
    let lamp = library().resolve(world.registry(), LAMP).expect("a lamp");
    let id = |id: &str| -> PersistentId { id.parse().expect("an identity") };
    let commands = [
        Command::SetProperty {
            entity: id("hero"),
            component: "Name".to_owned(),
            path: "0".parse().expect("a path"),
            value: Value::Text("heroine".to_owned()),
        },
        Command::Create {
            entity: id("yard/bench"),
            parent: Some(id("yard/gate")),
            rank: Some(0),
            file: None,
            components: vec![("Hidden".to_owned(), Hidden.to_value())],
        },
        Command::Place {
            entity: id("yard/lamp"),
            parent: Some(id("yard")),
            rank: None,
            file: None,
            prefab: lamp,
        },
        Command::Delete {
            entity: id("yard/well"),
        },
        Command::Reparent {
            entity: id("yard/well"),
            parent: Some(id("yard/gate")),
            rank: None,
            file: None,
        },
        Command::Insert {
            entity: id("stone"),
            component: "Hidden".to_owned(),
            value: Hidden.to_value(),
        },
        Command::Remove {
            entity: id("stone"),
            component: "Transform".to_owned(),
        },
    ];
    commands
        .iter()
        .map(|command| command.write(&world).expect("written").into_bytes())
        .collect()
}

/// A command as the editor's journal and its tools write it: written back the same, then applied,
/// and undone by its inverse.
pub fn command(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    let mut world = start();
    let mut scenes = library();
    let Ok(command) = Command::read(&text, &world, &mut scenes) else {
        return false;
    };
    let written = command.write(&world).expect("a command read is written");
    let again = Command::read(&written, &world, &mut scenes).expect("and read again");
    assert_eq!(again.write(&world).as_ref().ok(), Some(&written));
    if let Ok(inverse) = world.apply(&command) {
        world.apply(&inverse).expect("undone");
    }
    // Refused, it changed nothing either.
    assert_eq!(world.first_difference(&start()), None, "{written}");
    true
}
