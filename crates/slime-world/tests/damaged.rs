//! A world's files damaged (`docs/adr/0096-the-files-the-engine-reads.md`): a save and a scene
//! file, cut at every byte, their bytes changed and mutated at random, are refused or loaded, and
//! never make the world panic.

#[path = "../../slime-assets/tests/common/damage.rs"]
mod damage;

use std::collections::BTreeMap;

use damage::damage;
use slime_assets::{AssetId, CookedScene, SceneNode};
use slime_math::{DVec3, Mat4};
use slime_reflect::Reflect;
use slime_world::{
    Component, Entity, Hidden, Name, ResolvedScene, SceneLibrary, Transform, Unsaved, World,
};

/// What an entity aims at.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Aim")]
struct Aim {
    at: Entity,
}
impl Component for Aim {}

/// A glTF scene of a gate and a well, resolved.
fn yard() -> ResolvedScene {
    let node = |name: &str| SceneNode {
        name: name.to_owned(),
        parent: None,
        transform: Mat4::IDENTITY.to_cols_array(),
        meshes: Vec::new(),
        light: None,
        extras: Vec::new(),
        components: Vec::new(),
    };
    let scene = CookedScene {
        name: "yard".to_owned(),
        nodes: vec![node("gate"), node("well")],
    };
    ResolvedScene::from_cooked(AssetId::from_u128(1), &scene, World::new().registry())
        .expect("resolved")
}

/// The world that a run starts from: the yard, and a hero and a stone, each created under a key.
fn start() -> World {
    let mut world = World::new();
    world.register::<Aim>();
    world.spawn_scene("yard", &yard()).expect("spawned");
    let hero = world.spawn_keyed("hero").expect("a key");
    world.insert(hero, Name("hero".to_owned()));
    let stone = world.spawn_keyed("stone").expect("a key");
    world.insert(stone, Transform::IDENTITY);
    world.settle();
    world
}

#[test]
fn a_damaged_save_is_refused_or_loaded_never_a_panic() {
    // A run that changed, added, removed and created something of every kind that a save says.
    let mut run = start();
    let find = |world: &World, id: &str| {
        world
            .find(&id.parse().expect("an identity"))
            .expect("an entity")
    };
    let (gate, well, hero) = (
        find(&run, "yard/gate"),
        find(&run, "yard/well"),
        find(&run, "hero"),
    );
    run.insert(gate, Transform::from_translation(DVec3::new(1.0, 2.0, 3.0)));
    run.insert(gate, Aim { at: hero });
    run.insert(well, Hidden);
    run.set_parent(hero, Some(gate)).expect("a parent");
    let arrow = run.spawn();
    run.insert(arrow, Aim { at: well });
    let spark = run.spawn();
    run.insert(spark, Unsaved);
    run.despawn(find(&run, "stone"));
    let save = run
        .save(&BTreeMap::from([("game".to_owned(), "0.5".to_owned())]))
        .expect("saved");
    assert!(
        start()
            .load(&save, &mut SceneLibrary::new(), &mut |_, _| {})
            .is_ok()
    );
    damage(save.as_bytes(), |bytes| {
        let mut world = start();
        let _ = world.load(
            &String::from_utf8_lossy(bytes),
            &mut SceneLibrary::new(),
            &mut |_, _| {},
        );
    });
}

#[test]
fn a_damaged_scene_file_is_refused_or_spawned_never_a_panic() {
    let lamp = "[entities.post.components]\nName = \"post\"\n\
                Transform = { translation = { x = 0.0, y = 1.0, z = 0.0 } }\n\n\
                [entities.light]\nparent = \"post\"\n\n[entities.light.components]\n\
                Light = { Point = { color = { r = 1.0, g = 0.8, b = 0.6, a = 1.0 }, intensity = 40.0 } }\n\
                \"test::Aim\" = { at = \"post\" }\n";
    let yard = format!(
        "[assets]\nlamp = {{ id = \"{}\" }}\n\n[root.components]\nName = \"yard\"\n\n\
         [entities.gate]\nprefab = \"lamp\"\n\n[entities.porch]\nprefab = \"lamp\"\n\n\
         [entities.sign]\nparent = \"gate/post\"\n\n[entities.sign.components]\n\
         \"test::Aim\" = {{ at = \"porch/light\" }}\n\n\
         [changed.\"gate/light\".Light.Point]\nintensity = 10.0\n\n\
         [removed]\nentities = [\"porch/light\"]\n",
        AssetId::from_u128(2)
    );
    let mut scenes = SceneLibrary::new();
    scenes.insert_file(AssetId::from_u128(2), "lamp", lamp);
    let registry = start();
    scenes.insert_file(AssetId::from_u128(3), "yard", yard.clone());
    let resolved = scenes
        .resolve(registry.registry(), AssetId::from_u128(3))
        .expect("resolved");
    assert!(
        resolved.set_aside().is_empty(),
        "{:?}",
        resolved.set_aside()
    );
    damage(yard.as_bytes(), |bytes| {
        scenes.insert_file(
            AssetId::from_u128(3),
            "yard",
            String::from_utf8_lossy(bytes).into_owned(),
        );
        if let Ok(scene) = scenes.resolve(registry.registry(), AssetId::from_u128(3)) {
            let mut world = start();
            let _ = world.spawn_scene("placed", &scene);
        }
    });
}

/// A lamp, whose light was called a bulb.
const LAMP: &str = "layout = 2\n[entities.post.components]\nName = \"post\"\n\n\
                    [entities.light]\nparent = \"post\"\nformer = [\"bulb\"]\n\n\
                    [entities.light.components]\n\"test::Aim\" = { at = \"post\" }\n";

/// A level of two files, one damaged: refused, or spawned and written back in files that read as the
/// same level.
fn damaged_level(file: usize) {
    let [lamp, zone, part] = [2, 3, 4].map(AssetId::from_u128);
    let texts = [
        format!(
            "layout = 2\n[assets]\nlamp = {{ id = \"{lamp}\" }}\nnorth = {{ id = \"{part}\" }}\n\n\
             [parts.north]\nscene = \"north\"\n\n[entities.gate]\nprefab = \"lamp\"\n\
             former = {{ \".\" = [\"door\"], post = [\"pole\"] }}\n\n\
             [entities.gate.changed.bulb]\n\"test::Aim\" = {{ at = \"sign\" }}\n\n\
             [entities.gate.removed.components]\npost = [\"Name\"]\n"
        ),
        format!(
            "layout = 2\n[assets]\nlamp = {{ id = \"{lamp}\" }}\n\n[entities.sign]\n\
             former = [\"board\"]\n\n[entities.sign.components]\n\
             \"test::Aim\" = {{ at = \"door/light\" }}\n\n\
             [entities.arrow]\nparent = \"board\"\n\n[entities.porch]\nprefab = \"lamp\"\n\n\
             [entities.porch.added.\".\"]\nHidden = {{}}\n\n\
             [entities.porch.removed]\nentities = [\"light\"]\n"
        ),
    ];
    let mut scenes = SceneLibrary::new();
    scenes.insert_file(lamp, "lamp", LAMP);
    for (id, text) in [zone, part].into_iter().zip(&texts) {
        scenes.insert_file(id, "level", text.clone());
    }
    let types = start();
    let resolved = scenes.resolve(types.registry(), zone).expect("resolved");
    assert_eq!(resolved.set_aside().len(), 0);
    damage(texts[file].as_bytes(), |bytes| {
        let ids = [zone, part];
        for (id, text) in ids.into_iter().zip(&texts) {
            scenes.insert_file(id, "level", text.clone());
        }
        scenes.insert_file(ids[file], "level", String::from_utf8_lossy(bytes));
        let Ok(scene) = scenes.resolve(types.registry(), zone) else {
            return;
        };
        let mut world = start();
        let Ok(root) = world.spawn_scene("level", &scene) else {
            return;
        };
        let Ok(written) = world.write_scene(root) else {
            return;
        };
        scenes.insert_file(zone, "level", written.text.clone());
        for part in &written.parts {
            scenes.insert_file(part.scene, "level", part.text.clone());
        }
        let again = scenes
            .resolve(types.registry(), zone)
            .unwrap_or_else(|error| panic!("{error}\n{written:?}"));
        if written.left_out.is_empty() && scene.set_aside().is_empty() {
            let mut same = start();
            same.spawn_scene("level", &again).expect("spawned");
            assert_eq!(world.first_difference(&same), None, "{written:?}");
        }
    });
}

#[test]
fn a_level_whose_file_is_damaged_is_refused_or_written_back_the_same() {
    damaged_level(0);
}

#[test]
fn a_level_whose_part_is_damaged_is_refused_or_written_back_the_same() {
    damaged_level(1);
}

#[test]
fn a_damaged_file_of_layout_1_is_refused_or_converted_into_one_that_says_the_same() {
    let yard = format!(
        "# The yard.\n\"$versions\" = {{ \"test::Aim\" = 1 }}\n[assets]\n\
         lamp = {{ id = \"{}\" }}\n\n[entities]\n# The gate.\ngate = {{ prefab = \"lamp\" }}\n\n\
         [entities.sign.components]\n\"test::Aim\" = {{ at = \"gate/light\" }} # there\n\n\
         [changed.\"gate/light\".\"test::Aim\"]\nat = \"sign\"\n\n\
         [removed.components]\n\"gate/post\" = [\"Name\"]\n",
        AssetId::from_u128(2)
    );
    let types = start();
    let mut scenes = SceneLibrary::new();
    scenes.insert_file(AssetId::from_u128(2), "lamp", LAMP);
    let mut world_of = |text: &str| {
        scenes.insert_file(AssetId::from_u128(3), "yard", text);
        let scene = scenes.resolve(types.registry(), AssetId::from_u128(3));
        scene.ok().map(|scene| {
            let mut world = start();
            world.spawn_scene("placed", &scene).expect("spawned");
            world
        })
    };
    assert!(world_of(&yard).is_some());
    damage(yard.as_bytes(), |bytes| {
        let text = String::from_utf8_lossy(bytes);
        let Ok(Some(new)) = slime_world::upgrade_scene("yard", &text) else {
            return;
        };
        match (world_of(&text), world_of(&new)) {
            (Some(old), Some(new)) => assert_eq!(old.first_difference(&new), None),
            (None, None) => {}
            (old, _) => panic!("one is refused, the old: {}\n{text}\n{new}", old.is_none()),
        }
    });
}
