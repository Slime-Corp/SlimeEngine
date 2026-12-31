//! Levels of several files, the identities that entities had before, and scene files of layout 1
//! (`docs/adr/0362-levels-of-several-files.md`), through the public API.

use std::collections::BTreeMap;

use slime_assets::{AssetId, CookedScene, SceneNode};
use slime_reflect::{Path, Reflect, Value};
use slime_world::{
    Component, Entity, MAX_NESTING, Name, PersistentId, SceneError, SceneLibrary, Transform, World,
    Written, upgrade_scene,
};

/// A lever that opens a door.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Opens")]
struct Opens {
    door: Entity,
}
impl Component for Opens {}

/// What hangs on a wall, an asset.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Hangs")]
struct Hangs {
    picture: AssetId,
}
impl Component for Hangs {}

/// A door, whose opening was in degrees at version 1.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Door", version = 2, upgrade = radians)]
struct Door {
    opening: f32,
}
impl Component for Door {}

fn radians(_from: u32, mut value: Value, _partial: bool) -> Result<Value, String> {
    if let Some(Value::F64(opening)) = value.get_mut(&Path::default().field("opening")) {
        *opening = opening.to_radians();
    }
    Ok(value)
}

const LAMP: AssetId = AssetId::from_u128(2);
const ZONE: AssetId = AssetId::from_u128(3);
const NORTH: AssetId = AssetId::from_u128(4);
const SOUTH: AssetId = AssetId::from_u128(5);
const STALL: AssetId = AssetId::from_u128(6);
const MARKET: AssetId = AssetId::from_u128(7);

const LAMP_FILE: &str = r#"layout = 2

[entities.post.components]
Name = "post"

[entities.light]
parent = "post"

[entities.light.components.Light.Point]
color = { r = 1.0, g = 0.5, b = 0.25, a = 1.0 }
intensity = 40.0
range = 8.0
"#;

/// A level of three files, as the engine writes them: a lever of one opens a door of another, and
/// one hangs on the other's.
const ZONE_FILE: &str = r#"layout = 2

[assets]
lamp = { id = "00000000-0000-0000-0000-000000000002", path = "lamp.scene" }
north = { id = "00000000-0000-0000-0000-000000000004", path = "north.scene" }
south = { id = "00000000-0000-0000-0000-000000000005", path = "south.scene" }

[parts.north]
scene = "north"

[parts.south]
scene = "south"

[root.components.Transform]
translation = { x = 1.0, y = 0.0, z = 0.0 }

[entities.wall]
components = { Name = "wall" }

[entities.gate]
prefab = "lamp"
parent = "wall"

[entities.gate.changed.light.Light]
Point = { intensity = 10.0 }
"#;

const NORTH_FILE: &str = r#"layout = 2

[assets]
lantern = { id = "00000000-0000-0000-0000-000000000002" }

[entities.lever.components]
Name = "lever"
"test::Opens" = { door = "door" }

[entities.torch]
prefab = "lantern"

[entities.torch.changed.".".Transform]
translation = { x = 3.0 }

[entities.torch.added.post]
"test::Opens" = { door = "gate/light" }

[entities.torch.removed]
entities = ["light"]
"#;

const SOUTH_FILE: &str = r#"layout = 2

[entities.door]
versions = { "test::Door" = 2 }

[entities.door.components]
Name = "door"
"test::Door" = { opening = 1.5 }

[entities.handle]
parent = "door"
components = { Name = "handle" }
"#;

fn world() -> World {
    let mut world = World::new();
    world.register::<Opens>();
    world.register::<Door>();
    world.register::<Hangs>();
    world
}

fn library(files: &[(AssetId, &str, &str)]) -> SceneLibrary {
    let mut scenes = SceneLibrary::new();
    for &(id, name, text) in files {
        scenes.insert_file(id, name, text);
    }
    scenes
}

fn zone() -> SceneLibrary {
    library(&[
        (LAMP, "lamp", LAMP_FILE),
        (ZONE, "zone", ZONE_FILE),
        (NORTH, "north", NORTH_FILE),
        (SOUTH, "south", SOUTH_FILE),
    ])
}

fn spawned(scenes: &mut SceneLibrary) -> (World, Entity) {
    let mut world = world();
    let scene = scenes.resolve(world.registry(), ZONE).expect("resolved");
    let root = world.spawn_scene("zone", &scene).expect("spawned");
    world.settle();
    (world, root)
}

fn entity(world: &World, id: &str) -> Entity {
    let id: PersistentId = id.parse().expect("an identity");
    world.find(&id).unwrap_or_else(|| panic!("no `{id}`"))
}

/// The texts of the zone's three files, in their order.
fn texts(written: &Written) -> [&str; 3] {
    let [north, south] = &written.parts[..] else {
        panic!("two parts: {written:?}");
    };
    assert_eq!((north.scene, south.scene), (NORTH, SOUTH));
    [&written.text, &north.text, &south.text]
}

/// The message of the refusal of the zone of `files`, and the scene that it names.
fn refused(files: &[(AssetId, &str, &str)]) -> (String, String) {
    match library(files).resolve(world().registry(), ZONE) {
        Err(SceneError::File { scene, error }) => (scene, error.to_string()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_level_of_several_files_is_one_scene_whose_files_are_written_back_as_they_were() {
    let mut scenes = zone();
    let (mut world, root) = spawned(&mut scenes);
    let children: Vec<String> = world
        .children(root)
        .map(|child| world.persistent_id(child).expect("named").to_string())
        .collect();
    assert_eq!(
        children,
        ["zone/wall", "zone/lever", "zone/torch", "zone/door"],
        "the level's own entities, then each part's: no file is in an identity"
    );
    let door = |world: &World, id: &str| world.get::<Opens>(entity(world, id)).map(|it| it.door);
    assert_eq!(
        door(&world, "zone/lever"),
        Some(entity(&world, "zone/door"))
    );
    assert_eq!(
        door(&world, "zone/torch/post"),
        Some(entity(&world, "zone/gate/light"))
    );
    let written = world.write_scene(root).expect("written");
    assert!(written.left_out.is_empty(), "{:?}", written.left_out);
    assert_eq!(texts(&written), [ZONE_FILE, NORTH_FILE, SOUTH_FILE]);
    let scene = scenes.resolve(world.registry(), ZONE).expect("resolved");
    assert_eq!(scene.parts().collect::<Vec<_>>(), [NORTH, SOUTH]);
}

#[test]
fn a_change_touches_the_lines_of_its_entity_alone() {
    let mut scenes = zone();
    let (mut world, root) = spawned(&mut scenes);
    let lever = entity(&world, "zone/lever");
    world.insert(
        lever,
        Transform::from_translation(slime_math::DVec3::new(2.0, 0.0, 0.0)),
    );
    let written = world.write_scene(root).expect("written");
    let [zone, north, south] = texts(&written);
    assert_eq!((zone, south), (ZONE_FILE, SOUTH_FILE));
    assert_eq!(
        north,
        NORTH_FILE.replace(
            "\"test::Opens\" = { door = \"door\" }\n",
            "\n[entities.lever.components.Transform]\n\
             translation = { x = 2.0, y = 0.0, z = 0.0 }\n\n\
             [entities.lever.components.\"test::Opens\"]\ndoor = \"door\"\n"
        )
    );
}

#[test]
fn an_entity_goes_to_the_file_of_its_parent_and_keeps_its_identity() {
    let mut scenes = zone();
    let (mut world, root) = spawned(&mut scenes);
    let (gate, door) = (entity(&world, "zone/gate"), entity(&world, "zone/door"));
    world.set_parent(gate, Some(door)).expect("alive");
    let made = world
        .spawn_as(&"zone/hinge".parse().expect("an identity"))
        .expect("free");
    world.set_parent(made, Some(gate)).expect("alive");
    let written = world.write_scene(root).expect("written");
    let [zone, north, south] = texts(&written);
    assert_eq!(north, NORTH_FILE);
    assert_eq!(
        zone,
        ZONE_FILE
            .replace(
                "lamp = { id = \"00000000-0000-0000-0000-000000000002\", path = \"lamp.scene\" }\n",
                ""
            )
            .split("\n[entities.gate]")
            .next()
            .expect("the start"),
    );
    for kept in [
        "lamp = { id = \"00000000-0000-0000-0000-000000000002\" }",
        "[entities.gate]\nprefab = \"lamp\"\nparent = \"door\"\n",
        "[entities.gate.changed.light.Light]\nPoint = { intensity = 10.0 }\n",
        "[entities.hinge]\nparent = \"gate\"\n",
    ] {
        assert!(south.contains(kept), "{kept} in {south}");
    }
    let mut again = library(&[
        (LAMP, "lamp", LAMP_FILE),
        (ZONE, "zone", zone),
        (NORTH, "north", north),
        (SOUTH, "south", south),
    ]);
    let (reread, _) = spawned(&mut again);
    assert_eq!(world.first_difference(&reread), None);
}

#[test]
fn an_entity_given_another_parent_keeps_the_place_of_its_lines() {
    let text = "layout = 2\n\n[entities.yard]\n\n[entities.wall]\n\n[entities.fence]\n\n\
                [entities.\"post 1\"]\nparent = \"fence\"\n\n[entities.\"post 2\"]\n\
                parent = \"fence\"\n\n[entities.gate]\n";
    let mut scenes = library(&[(ZONE, "zone", text)]);
    let (mut world, root) = spawned(&mut scenes);
    let (fence, yard) = (entity(&world, "zone/fence"), entity(&world, "zone/yard"));
    world.set_parent(fence, Some(yard)).expect("alive");
    assert_eq!(
        world.write_scene(root).expect("written").text,
        text.replace(
            "[entities.fence]\n",
            "[entities.fence]\nparent = \"yard\"\n"
        )
    );
    // An order that the lines must say moves the lines of what changed place.
    let post = entity(&world, "zone/post 1");
    world.set_parent(post, None).expect("alive");
    world.set_parent(post, Some(fence)).expect("alive");
    let written = world.write_scene(root).expect("written").text;
    assert_eq!(
        written,
        "layout = 2\n\n[entities.yard]\n\n[entities.wall]\n\n[entities.fence]\nparent = \"yard\"\n\n\
         [entities.\"post 2\"]\nparent = \"fence\"\n\n[entities.\"post 1\"]\nparent = \"fence\"\n\n\
         [entities.gate]\n"
    );
    // A new entity goes after its sibling before it, not at the file's end.
    let made = world
        .spawn_as(&"zone/rail".parse().expect("an identity"))
        .expect("free");
    world.set_parent(made, Some(fence)).expect("alive");
    assert_eq!(
        world.write_scene(root).expect("written").text,
        written.replace(
            "[entities.gate]\n",
            "[entities.rail]\nparent = \"fence\"\n\n[entities.gate]\n"
        )
    );
}

#[test]
fn the_order_of_entities_of_two_files_moves_the_lines_of_neither() {
    let mut scenes = zone();
    let (mut world, root) = spawned(&mut scenes);
    let wall = entity(&world, "zone/wall");
    world.set_parent(wall, None).expect("alive");
    world.set_parent(wall, Some(root)).expect("alive");
    let written = world.write_scene(root).expect("written");
    assert_eq!(texts(&written), [ZONE_FILE, NORTH_FILE, SOUTH_FILE]);
}

/// The scene `text` of a level of one file, whose lamp is `lamp`, spawned under `zone`.
fn one_file(lamp: &str, text: &str) -> (SceneLibrary, World, Entity) {
    let mut scenes = library(&[(LAMP, "lamp", lamp), (ZONE, "zone", text)]);
    let (world, root) = spawned(&mut scenes);
    (scenes, world, root)
}

/// The identities of the children of `id`, without the zone's.
fn children(world: &World, id: &str) -> Vec<String> {
    world
        .children(entity(world, id))
        .map(|child| world.persistent_id(child).expect("named").to_string())
        .map(|id| id.trim_start_matches("zone/").to_owned())
        .collect()
}

#[test]
fn an_entity_moved_among_its_siblings_moves_its_own_lines_alone() {
    let block = |id: &str, parent: Option<&str>| {
        let parent = parent.map_or(String::new(), |it| format!("parent = \"{it}\"\n"));
        format!("\n[entities.{id}]\n{parent}")
    };
    let mut text = "layout = 2\n".to_owned();
    for house in 0..20 {
        text += &block(&format!("house{house}"), None);
        for door in 0..3 {
            text += &block(
                &format!("door{house}-{door}"),
                Some(&format!("house{house}")),
            );
        }
    }
    for (moved, to) in [(19, 0), (19, 10), (0, 19), (3, 12)] {
        let (_, mut world, root) = one_file(LAMP_FILE, &text);
        let mut order: Vec<Entity> = world.children(root).collect();
        let house = order.remove(moved);
        order.insert(to, house);
        for &house in &order {
            world.set_parent(house, None).expect("alive");
            world.set_parent(house, Some(root)).expect("alive");
        }
        let written = world.write_scene(root).expect("written").text;
        let own = block(&format!("house{moved}"), None);
        assert_ne!(written, text, "{moved} to {to}");
        assert_eq!(
            written.replacen(&own, "", 1),
            text.replacen(&own, "", 1),
            "{moved} to {to}"
        );
        let (_, again, _) = one_file(LAMP_FILE, &written);
        assert_eq!(world.first_difference(&again), None, "{moved} to {to}");
        assert_eq!(children(&again, "zone"), children(&world, "zone"));
    }
}

/// The IDs of the entities of `text`, a scene file, in its order.
fn ids(text: &str) -> Vec<&str> {
    let headers = text.lines().filter_map(|line| {
        let header = line.strip_prefix("[entities.")?.strip_suffix(']')?;
        header.split('.').next()
    });
    let mut ids: Vec<&str> = headers.collect();
    ids.dedup();
    ids
}

#[test]
fn what_does_not_move_keeps_its_place_whatever_moves_or_is_made_beside_it() {
    let text = "layout = 2\n\n[entities.a]\n\n[entities.a1]\nparent = \"a\"\n\n[entities.b]\n\n\
                [entities.b1]\nparent = \"b\"\n\n[entities.c]\n\n[entities.c1]\nparent = \"c\"\n\n\
                [entities.d]\n\n[entities.d1]\nparent = \"d\"\n\n[entities.e]\n";
    // Two moved at once: they alone.
    let (_, mut world, root) = one_file(LAMP_FILE, text);
    for id in ["zone/a", "zone/c"] {
        let moved = entity(&world, id);
        world.set_parent(moved, None).expect("alive");
        world.set_parent(moved, Some(root)).expect("alive");
    }
    let written = world.write_scene(root).expect("written").text;
    assert_eq!(
        ids(&written),
        ["a1", "b", "b1", "c1", "d", "d1", "e", "a", "c"]
    );
    // One made between two others: after the children of the one before it.
    let made = |world: &mut World, before: &[&str], root| {
        let new = world.spawn_as(&"zone/new".parse().expect("an identity"));
        world
            .set_parent(new.expect("free"), Some(root))
            .expect("alive");
        for id in before {
            let after = entity(world, id);
            world.set_parent(after, None).expect("alive");
            world.set_parent(after, Some(root)).expect("alive");
        }
    };
    let (_, mut world, root) = one_file(LAMP_FILE, text);
    made(&mut world, &["zone/c", "zone/d", "zone/e"], root);
    let written = world.write_scene(root).expect("written").text;
    assert_eq!(
        ids(&written),
        ["a", "a1", "b", "b1", "new", "c", "c1", "d", "d1", "e"]
    );
    // One made before the first of its siblings: just before it, not at the file's start.
    let child_first = "layout = 2\n\n[entities.a1]\nparent = \"a\"\n\n[entities.a]\n";
    let (_, mut world, root) = one_file(LAMP_FILE, child_first);
    made(&mut world, &["zone/a"], root);
    let written = world.write_scene(root).expect("written").text;
    assert_eq!(ids(&written), ["a1", "new", "a"]);
    // One that goes to another file: after its new parent there, whatever its place was in its own.
    let (mut world, root) = spawned(&mut zone());
    let (handle, lever) = (entity(&world, "zone/handle"), entity(&world, "zone/lever"));
    world.set_parent(handle, Some(lever)).expect("alive");
    let written = world.write_scene(root).expect("written");
    assert_eq!(ids(texts(&written)[1]), ["lever", "handle", "torch"]);
}

#[test]
fn an_entity_put_under_a_placement_is_written_after_it() {
    let zone = format!(
        "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.barn]\n\n\
         [entities.mast]\nprefab = \"lamp\"\n"
    );
    let two = "layout = 2\n\n[entities.post]\n\n[entities.hook]\n";
    for under in ["zone/mast", "zone/mast/post"] {
        let (_, mut world, root) = one_file(two, &zone);
        let (barn, above) = (entity(&world, "zone/barn"), entity(&world, under));
        world.set_parent(barn, Some(above)).expect("alive");
        let written = world.write_scene(root).expect("written");
        assert!(written.left_out.is_empty(), "{:?}", written.left_out);
        let (_, mut again, root) = one_file(two, &written.text);
        assert_eq!(children(&again, under), children(&world, under));
        let twice = again.write_scene(root).expect("written");
        assert!(twice.left_out.is_empty(), "{:?}", twice.left_out);
        assert_eq!(twice.text, written.text);
    }
}

#[test]
fn what_is_under_an_entity_moved_out_of_its_placement_stays_in_the_file_of_the_placement() {
    let mut scenes = zone();
    let (mut world, root) = spawned(&mut scenes);
    let (post, door) = (
        entity(&world, "zone/torch/post"),
        entity(&world, "zone/door"),
    );
    let (lever, wall) = (entity(&world, "zone/lever"), entity(&world, "zone/wall"));
    world.set_parent(post, Some(door)).expect("alive");
    for hung in [lever, wall] {
        world.set_parent(hung, Some(post)).expect("alive");
    }
    let written = world.write_scene(root).expect("written");
    let [zone, north, south] = texts(&written);
    for hung in ["lever", "wall"] {
        let header = format!("[entities.{hung}]\nparent = \"torch/post\"\n");
        assert!(north.contains(&header), "{north}");
    }
    let mut again = library(&[
        (LAMP, "lamp", LAMP_FILE),
        (ZONE, "zone", zone),
        (NORTH, "north", north),
        (SOUTH, "south", south),
    ]);
    let (again, _) = spawned(&mut again);
    assert_eq!(
        again.parent(entity(&again, "zone/lever")),
        Some(entity(&again, "zone/torch/post"))
    );
}

#[test]
fn a_placement_under_an_entity_of_its_own_is_written_under_the_root() {
    let zone = format!(
        "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.mast]\nprefab = \"lamp\"\n"
    );
    let (_, mut world, root) = one_file(LAMP_FILE, &zone);
    let (post, mast) = (
        entity(&world, "zone/mast/post"),
        entity(&world, "zone/mast"),
    );
    world.set_parent(post, Some(root)).expect("alive");
    world.set_parent(mast, Some(post)).expect("alive");
    let written = world.write_scene(root).expect("written");
    assert!(
        written
            .left_out
            .iter()
            .any(|aside| aside.entity == "zone/mast" && aside.reason.contains("under the root")),
        "{:?}",
        written.left_out
    );
    let (_, again, _) = one_file(LAMP_FILE, &written.text);
    assert_eq!(children(&again, "zone"), ["mast"]);
}

#[test]
fn a_scene_that_could_not_be_opened_again_is_not_written() {
    let mut scenes = zone();
    let (mut world, root) = spawned(&mut scenes);
    for (placed, says) in [(ZONE, "places the scene that holds it"), (SOUTH, "a part")] {
        let prefab = scenes.resolve(world.registry(), placed).expect("resolved");
        let made = world.spawn_placement(&prefab, Some(root)).expect("placed");
        let error = world.write_scene(root).expect_err(says).to_string();
        assert!(error.contains(says), "{error}");
        world.despawn(made);
    }
    assert!(world.write_scene(root).is_ok());
    // Scenes that each place the one before: the last is as deep as a scene may be, so that one that
    // places it would be too deep.
    let placing = |id: AssetId| {
        format!(
            "layout = 2\n\n[assets]\nit = {{ id = \"{id}\" }}\n\n[entities.it]\nprefab = \"it\"\n"
        )
    };
    let deep = |index: usize| AssetId::from_u128(100 + index as u128);
    for index in 0..MAX_NESTING {
        let placed = if index == 0 {
            LAMP_FILE.to_owned()
        } else {
            placing(deep(index - 1))
        };
        scenes.insert_file(deep(index), format!("deep{index}"), placed);
    }
    // Two scenes, the second of which places the level through the first.
    let (first, second) = (deep(50), deep(51));
    scenes.insert_file(first, "first", placing(ZONE));
    scenes.insert_file(second, "second", placing(first));
    for (placed, says) in [
        (deep(MAX_NESTING - 1), "nests more scenes"),
        (second, "places the scene that holds it"),
    ] {
        let prefab = scenes.resolve(world.registry(), placed).expect("resolved");
        let made = world.spawn_placement(&prefab, Some(root)).expect("placed");
        let error = world.write_scene(root).expect_err(says).to_string();
        assert!(error.contains(says), "{error}");
        world.despawn(made);
    }
    let prefab = scenes
        .resolve(world.registry(), deep(MAX_NESTING - 2))
        .expect("resolved");
    world.spawn_placement(&prefab, Some(root)).expect("placed");
    assert!(world.write_scene(root).is_ok());
}

#[test]
fn an_id_has_a_bound_that_what_the_world_names_keeps_to() {
    let long = "é".repeat(200);
    let (_, error) = refused(&[(
        ZONE,
        "zone",
        &format!("layout = 2\n\n[entities.{long:?}]\n"),
    )]);
    assert!(
        error.contains("at most 255 bytes, and `éééééééééé…` takes 400"),
        "{error}"
    );
    let fits = "a".repeat(255);
    let (_, mut world, root) = one_file(LAMP_FILE, &format!("layout = 2\n\n[entities.{fits}]\n"));
    let made = world.spawn();
    world.insert(made, Name(long.clone()));
    world.set_parent(made, Some(root)).expect("alive");
    let written = world.write_scene(root).expect("written").text;
    let (_, again, _) = one_file(LAMP_FILE, &written);
    let [kept, named] = &children(&again, "zone")[..] else {
        panic!("{written}");
    };
    assert_eq!(kept, &fits);
    assert!(named.starts_with("éé") && named.len() <= 255, "{named}");
    // A node of a glTF scene that has such a name is known by its index.
    let node = |name: &str| SceneNode {
        name: name.to_owned(),
        parent: None,
        transform: slime_math::Mat4::IDENTITY.to_cols_array(),
        meshes: Vec::new(),
        light: None,
        extras: Vec::new(),
        components: Vec::new(),
    };
    let mut scenes = SceneLibrary::new();
    let nodes = vec![node(&long), node("."), node("post")];
    let name = "lamp".to_owned();
    scenes.insert_cooked(ZONE, CookedScene { name, nodes });
    let (world, _) = spawned(&mut scenes);
    assert_eq!(children(&world, "zone"), ["#0", "#1", "post"]);
}

#[test]
fn an_asset_keeps_its_short_name_in_the_file_that_its_entity_goes_to() {
    const PICTURE: AssetId = AssetId::from_u128(9);
    let zone = ZONE_FILE
        .replace(
            "[parts.north]",
            &format!("harbour = {{ id = \"{PICTURE}\" }}\n\n[parts.north]"),
        )
        .replace(
            "components = { Name = \"wall\" }",
            "components = { \"test::Hangs\" = { picture = \"harbour\" } }",
        );
    let mut scenes = library(&[
        (LAMP, "lamp", LAMP_FILE),
        (ZONE, "zone", &zone),
        (NORTH, "north", NORTH_FILE),
        (SOUTH, "south", SOUTH_FILE),
    ]);
    let (mut world, root) = spawned(&mut scenes);
    let (wall, door) = (entity(&world, "zone/wall"), entity(&world, "zone/door"));
    world.set_parent(wall, Some(door)).expect("alive");
    let written = world.write_scene(root).expect("written");
    let [zone, _, south] = texts(&written);
    assert!(!zone.contains("harbour"), "{zone}");
    assert!(
        south.contains(&format!("harbour = {{ id = \"{PICTURE}\" }}\n"))
            && south.contains("{ picture = \"harbour\" }"),
        "{south}"
    );
}

#[test]
fn what_each_file_cannot_name_is_reported() {
    let mut scenes = zone();
    let (mut world, root) = spawned(&mut scenes);
    let stranger = world.spawn();
    let lever = entity(&world, "zone/lever");
    world.insert(lever, Opens { door: stranger });
    let written = world.write_scene(root).expect("written");
    let [aside] = &written.left_out[..] else {
        panic!("{:?}", written.left_out);
    };
    assert!(
        aside.reason.contains("out of the subtree written"),
        "{aside:?}"
    );
}

#[test]
fn a_prefab_made_of_a_part_of_a_level_is_one_file() {
    let mut scenes = zone();
    // The identities that they had in the level are none of the prefab's.
    let south = SOUTH_FILE.replace(
        "[entities.handle]\n",
        "[entities.handle]\nformer = [\"knob\"]\n",
    ) + "\n[entities.bell]\nprefab = \"lamp\"\nparent = \"door\"\nformer = { \".\" = [\"gong\"], light = [\"glow\"] }\n";
    let south = south.replacen(
        "layout = 2\n",
        &format!("layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n"),
        1,
    );
    scenes.insert_file(SOUTH, "south", south);
    let (mut world, _) = spawned(&mut scenes);
    let door = entity(&world, "zone/door");
    let written = world.write_scene(door).expect("written");
    assert!(written.text.contains("[entities.bell]"), "{}", written.text);
    assert!(!written.text.contains("former"), "{}", written.text);
    assert!(written.parts.is_empty());
    assert!(
        written.text.contains("[entities.handle]"),
        "{}",
        written.text
    );
    assert!(
        written
            .text
            .contains("[root]\nversions = { \"test::Door\" = 2 }\n"),
        "{}",
        written.text
    );
}

#[test]
fn a_level_whose_files_do_not_hold_together_is_refused_with_the_file_at_fault() {
    let files = |zone: &str, north: &str, south: &str| {
        refused(&[
            (LAMP, "lamp", LAMP_FILE),
            (ZONE, "zone", zone),
            (NORTH, "north", north),
            (SOUTH, "south", south),
        ])
    };
    let says = |(scene, error): (String, String), at: &str, said: &str| {
        assert_eq!(scene, at, "{error}");
        assert!(error.contains(said), "{error}");
    };
    let twice = format!("{NORTH_FILE}\n[entities.door]\n");
    says(
        files(ZONE_FILE, &twice, SOUTH_FILE),
        "south",
        "`north` holds an entity `door` already",
    );
    let across = format!("{NORTH_FILE}\n[entities.hook]\nparent = \"handle\"\n");
    says(
        files(ZONE_FILE, &across, SOUTH_FILE),
        "north",
        "`handle` is in `south`",
    );
    let placed = format!("{ZONE_FILE}\n[entities.copy]\nprefab = \"north\"\n");
    says(
        files(&placed, NORTH_FILE, SOUTH_FILE),
        "zone",
        "`north` is a part of this level",
    );
    let rooted = format!("{NORTH_FILE}\n[root.components]\nName = \"north\"\n");
    says(
        files(ZONE_FILE, &rooted, SOUTH_FILE),
        "north",
        "whose entities alone it holds",
    );
    let cut = "layout = 2\n\n[assets]\nmore = { id = \"00000000-0000-0000-0000-000000000006\" }\n\n\
               [parts.more]\nscene = \"more\"\n";
    says(
        files(ZONE_FILE, NORTH_FILE, cut),
        "south",
        "whose entities alone it holds",
    );
    let same = ZONE_FILE.replace("scene = \"south\"", "scene = \"north\"");
    says(
        files(&same, NORTH_FILE, SOUTH_FILE),
        "zone",
        "the part `north` is the same scene file",
    );
    let own = ZONE_FILE.replace("000000000005", "000000000003");
    says(
        files(&own, NORTH_FILE, SOUTH_FILE),
        "zone",
        "whose entities alone it holds",
    );
    let named = ZONE_FILE.replace("[parts.north]", "[parts.\"a/b\"]");
    says(files(&named, NORTH_FILE, SOUTH_FILE), "zone", "holds `/`");
    let nowhere = NORTH_FILE.replace("\"door\" }", "\"doors\" }");
    says(
        files(ZONE_FILE, &nowhere, SOUTH_FILE),
        "north",
        "no entity is named `doors`",
    );
    let top = format!("\"$versions\" = {{ \"test::Door\" = 2 }}\n{SOUTH_FILE}");
    says(
        files(ZONE_FILE, NORTH_FILE, &top),
        "south",
        "the versions of its types in its entities",
    );
    match library(&[(LAMP, "lamp", LAMP_FILE), (ZONE, "zone", ZONE_FILE)])
        .resolve(world().registry(), ZONE)
    {
        Err(SceneError::Missing { id, placed_by }) => {
            assert_eq!((id, placed_by.as_deref()), (NORTH, Some("zone")));
        }
        other => panic!("{other:?}"),
    }
    let mut scenes = zone();
    scenes.insert_cooked(
        NORTH,
        CookedScene {
            name: "north".to_owned(),
            nodes: Vec::new(),
        },
    );
    match scenes.resolve(world().registry(), ZONE) {
        Err(SceneError::File { scene, error }) => {
            assert_eq!(scene, "zone");
            assert!(error.to_string().contains("a glTF scene"), "{error}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn values_that_two_branches_wrote_at_two_versions_of_a_type_are_each_read_at_theirs() {
    let merged =
        format!("{SOUTH_FILE}\n[entities.old.components.\"test::Door\"]\nopening = 90.0\n");
    let mut scenes = zone();
    scenes.insert_file(SOUTH, "south", merged);
    let (world, _) = spawned(&mut scenes);
    let opening = |id: &str| world.get::<Door>(entity(&world, id)).map(|it| it.opening);
    assert_eq!(opening("zone/door"), Some(1.5));
    assert_eq!(opening("zone/old"), Some(90.0_f32.to_radians()));
}

/// The zone once the door is renamed, the wall's gate too, and the light of the lamp called a bulb.
fn renamed() -> SceneLibrary {
    let mut scenes = zone();
    scenes.insert_file(
        LAMP,
        "lamp",
        LAMP_FILE
            .replace("[entities.light]", "[entities.bulb]\nformer = [\"light\"]")
            .replace("entities.light.", "entities.bulb."),
    );
    scenes.insert_file(
        SOUTH,
        "south",
        SOUTH_FILE
            .replace(
                "[entities.door]",
                "[entities.portal]\nformer = [\"door\", \"shutter\"]",
            )
            .replace("entities.door.", "entities.portal."),
    );
    scenes.insert_file(
        ZONE,
        "zone",
        ZONE_FILE
            .replace(
                "[entities.gate]\nprefab = \"lamp\"",
                "[entities.sconce]\nprefab = \"lamp\"\nformer = [\"gate\"]",
            )
            .replace("entities.gate.", "entities.sconce."),
    );
    scenes
}

#[test]
fn what_names_an_entity_by_an_identity_that_it_had_finds_it() {
    let mut scenes = renamed();
    let (mut world, root) = spawned(&mut scenes);
    let portal = entity(&world, "zone/portal");
    let door = |id: &str| world.get::<Opens>(entity(&world, id)).map(|it| it.door);
    assert_eq!(door("zone/lever"), Some(portal), "a link");
    assert_eq!(
        door("zone/torch/post"),
        Some(entity(&world, "zone/sconce/bulb")),
        "through a placement and its prefab"
    );
    assert_eq!(world.parent(entity(&world, "zone/handle")), Some(portal));
    let scene = scenes.resolve(world.registry(), ZONE).expect("resolved");
    assert!(scene.set_aside().is_empty(), "{:?}", scene.set_aside());
    let written = world.write_scene(root).expect("written");
    let [zone, north, south] = texts(&written);
    assert!(zone.contains("former = [\"gate\"]\n"), "{zone}");
    assert!(
        zone.contains("[entities.sconce.changed.bulb.Light]"),
        "{zone}"
    );
    assert!(north.contains("{ door = \"portal\" }"), "{north}");
    assert!(north.contains("{ door = \"sconce/bulb\" }"), "{north}");
    assert!(
        north.contains("[entities.torch.removed]\nentities = [\"bulb\"]"),
        "{north}"
    );
    assert!(
        south.contains("[entities.portal]\nformer = [\"door\", \"shutter\"]\n"),
        "{south}"
    );
}

#[test]
fn what_a_run_changed_of_an_entity_follows_it_under_another_identity() {
    let (mut run, _) = spawned(&mut zone());
    let handle = entity(&run, "zone/handle");
    run.insert(entity(&run, "zone/door"), Door { opening: 0.25 });
    run.insert(entity(&run, "zone/gate/light"), Name("dimmed".to_owned()));
    let (door, gate) = (entity(&run, "zone/door"), entity(&run, "zone/gate"));
    run.set_parent(handle, Some(gate)).expect("alive");
    let key = run.spawn();
    run.insert(key, Opens { door });
    let post = entity(&run, "zone/gate/post");
    run.despawn(post);
    let save = run.save(&BTreeMap::new()).expect("saved");

    let mut scenes = renamed();
    let (mut world, _) = spawned(&mut scenes);
    let loaded = world
        .load(&save, &mut scenes, &mut |_, _| {})
        .expect("loaded");
    assert!(loaded.set_aside.is_empty(), "{:?}", loaded.set_aside);
    let portal = entity(&world, "zone/portal");
    assert_eq!(world.get::<Door>(portal), Some(&Door { opening: 0.25 }));
    assert_eq!(
        world.parent(entity(&world, "zone/handle")),
        Some(entity(&world, "zone/sconce"))
    );
    assert_eq!(
        world.get::<Opens>(entity(&world, "created/1")),
        Some(&Opens { door: portal })
    );
    assert!(world.find(&"zone/sconce/post".parse().unwrap()).is_none());
    // Saved again, under the identities that they have now.
    let again = world.save(&BTreeMap::new()).expect("saved");
    assert!(!again.contains("zone/door"), "{again}");
    let (carried, loaded) = run
        .carry(spawned(&mut scenes).0, &mut scenes, &mut |_, _| {})
        .expect("carried");
    assert!(loaded.set_aside.is_empty(), "{:?}", loaded.set_aside);
    assert_eq!(world.first_difference(&carried), None);
}

#[test]
fn an_entity_made_under_a_former_identity_takes_it_and_the_file_is_read_again() {
    let mut scenes = renamed();
    let (mut world, root) = spawned(&mut scenes);
    let door = world
        .spawn_as(&"zone/door".parse().expect("an identity"))
        .expect("no entity has it");
    world.set_parent(door, Some(root)).expect("alive");
    let written = world.write_scene(root).expect("written");
    let reasons: Vec<&str> = written
        .left_out
        .iter()
        .map(|aside| aside.reason.as_str())
        .collect();
    assert!(
        matches!(reasons[..], [reason] if reason.starts_with("its former identity `door` is another")),
        "{reasons:?}"
    );
    let [zone, north, south] = texts(&written);
    assert!(south.contains("former = [\"shutter\"]\n"), "{south}");
    scenes.insert_file(ZONE, "zone", zone);
    scenes.insert_file(NORTH, "north", north);
    scenes.insert_file(SOUTH, "south", south);
    let (reread, _) = spawned(&mut scenes);
    assert_eq!(world.first_difference(&reread), None);
}

#[test]
fn an_entity_moved_into_a_prefab_is_followed_by_its_file() {
    let before = "layout = 2\n\n[entities.lid.components]\nName = \"lid\"\n\n\
                  [entities.string]\nparent = \"lid\"\n\n[entities.string.components]\n\
                  \"test::Opens\" = { door = \"lid\" }\n";
    let after = format!(
        "layout = 2\n\n[assets]\nstall = {{ id = \"{STALL}\" }}\n\n[entities.stall]\n\
         prefab = \"stall\"\n\n[entities.stall.former]\n\"box/lid\" = [\"lid\"]\n\n\
         [entities.string]\nparent = \"stall/box/lid\"\n\n[entities.string.components]\n\
         \"test::Opens\" = {{ door = \"stall/box/lid\" }}\n"
    );
    let boxed = AssetId::from_u128(7);
    let mut scenes = library(&[
        (
            STALL,
            "stall",
            &format!(
                "layout = 2\n\n[assets]\nbox = {{ id = \"{boxed}\" }}\n\n[entities.box]\n\
                 prefab = \"box\"\n"
            ),
        ),
        (
            boxed,
            "box",
            "layout = 2\n\n[entities.lid.components]\nName = \"lid\"\n",
        ),
        (ZONE, "zone", before),
    ]);
    let (mut run, _) = spawned(&mut scenes);
    let lid = entity(&run, "zone/lid");
    run.insert(lid, Door { opening: 0.5 });
    let save = run.save(&BTreeMap::new()).expect("saved");
    scenes.insert_file(ZONE, "zone", after.clone());
    let (mut world, root) = spawned(&mut scenes);
    let loaded = world
        .load(&save, &mut scenes, &mut |_, _| {})
        .expect("loaded");
    assert!(loaded.set_aside.is_empty(), "{:?}", loaded.set_aside);
    let lid = entity(&world, "zone/stall/box/lid");
    assert_eq!(world.get::<Door>(lid), Some(&Door { opening: 0.5 }));
    let (mut world, _) = {
        let _ = (root, world);
        spawned(&mut scenes)
    };
    let root = entity(&world, "zone");
    assert_eq!(world.write_scene(root).expect("written").text, after);
}

#[test]
fn a_former_identity_that_would_mislead_is_refused() {
    let zone = |more: &str| refused(&[(ZONE, "zone", &format!("layout = 2\n\n{more}"))]).1;
    let error = zone("[entities.crate]\nformer = [\"box\"]\n\n[entities.box]\n");
    assert!(
        error.contains("`box` is the former identity of `crate`, and an entity"),
        "{error}"
    );
    let error =
        zone("[entities.crate]\nformer = [\"box\"]\n\n[entities.case]\nformer = [\"box\"]\n");
    assert!(
        error.contains("former identity of `crate` already"),
        "{error}"
    );
    let deep = ["a"; 18].join("/");
    for wrong in ["box/", "#3", "box/..", &deep] {
        let error = zone(&format!("[entities.crate]\nformer = [\"{wrong}\"]\n"));
        assert!(error.contains("not a path of IDs"), "{wrong}: {error}");
    }
    // A cooker, which reads each file by itself, says the same.
    for (more, says) in [
        (
            "[entities.crate]\nformer = [\"box\"]\n\n[entities.box]\n",
            "line 4, column 10: `entities.crate.former`: `box` is the former identity of `crate`",
        ),
        (
            "[entities.crate]\nformer = [\"box\"]\n\n[entities.case]\nformer = [\"box\"]\n",
            "former identity of `crate` already",
        ),
        (
            "[entities.crate]\nformer = [\"box/\"]\n",
            "not a path of IDs",
        ),
    ] {
        let error = slime_world::outline("zone", &format!("layout = 2\n\n{more}"));
        let error = error.expect_err(says).to_string();
        assert!(error.contains(says), "{error}");
    }
    let top = "\"$versions\" = { \"test::Door\" = 2 }\nlayout = 2\n";
    let error = slime_world::outline("zone", top).expect_err("said at the top");
    assert!(error.to_string().contains("not at its top"), "{error}");
    let error = zone("[entities.\"..\"]\n");
    assert!(error.contains("names no entity"), "{error}");
    // An override given under both identities of one entity, as a merge of two branches gives.
    let (_, error) = refused(&[
        (
            LAMP,
            "lamp",
            &LAMP_FILE
                .replace("[entities.light]", "[entities.bulb]\nformer = [\"light\"]")
                .replace("entities.light.", "entities.bulb."),
        ),
        (
            ZONE,
            "zone",
            &format!(
                "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.gate]\n\
                 prefab = \"lamp\"\n\n[entities.gate.changed.light.Light.Point]\nintensity = 3.0\n\n\
                 [entities.gate.changed.bulb.Light.Point]\nintensity = 4.0\n"
            ),
        ),
    ]);
    assert!(error.contains("`Light` is given twice"), "{error}");
}

/// The lamp, its light called a bulb now.
fn lamp_renamed() -> String {
    LAMP_FILE
        .replace("[entities.light]", "[entities.bulb]\nformer = [\"light\"]")
        .replace("entities.light.", "entities.bulb.")
}

#[test]
fn the_former_identities_of_a_level_go_on_through_those_of_its_prefabs() {
    let zone = |more: &str| {
        format!(
            "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.gate]\nprefab = \"lamp\"\n{more}"
        )
    };
    // What the level says that the lamp's light was, before the lamp calls it a bulb.
    let before = zone(
        "former = { light = [\"torch\"] }\n\n[entities.lever.components]\n\"test::Opens\" = { door = \"torch\" }\n",
    );
    let (mut scenes, mut world, root) = one_file(&lamp_renamed(), &before);
    let scene = scenes.resolve(world.registry(), ZONE).expect("resolved");
    assert!(scene.set_aside().is_empty(), "{:?}", scene.set_aside());
    let bulb = entity(&world, "zone/gate/bulb");
    let opens = world.get::<Opens>(entity(&world, "zone/lever"));
    assert_eq!(opens.expect("held").door, bulb);
    let written = world.write_scene(root).expect("written").text;
    assert!(
        written.contains("[entities.gate.former]\nbulb = [\"torch\"]\n"),
        "{written}"
    );
    // Two lists for one entity, by the ID that it had and by its own, as a merge gives.
    let merged = zone("former = { light = [\"torch\"], bulb = [\"lantern\", \"glow\"] }\n");
    let (_, mut world, root) = one_file(&lamp_renamed(), &merged);
    let written = world.write_scene(root).expect("written").text;
    assert!(
        written.contains("[entities.gate.former]\nbulb = [\"torch\", \"lantern\", \"glow\"]\n"),
        "{written}"
    );
    // The level's own go first, whatever the order of the IDs: it took the light out of the lamp.
    for taken in ["abulb", "zbulb"] {
        let level = zone(&format!(
            "\n[entities.{taken}]\nformer = [\"gate/light\"]\n\n[entities.lever.components]\n\
             \"test::Opens\" = {{ door = \"gate/light\" }}\n"
        ));
        let (_, world, _) = one_file(&lamp_renamed(), &level);
        let opens = world.get::<Opens>(entity(&world, "zone/lever"));
        let door = opens.expect("held").door;
        assert_eq!(door, entity(&world, &format!("zone/{taken}")));
        // So does a save.
        let (_, mut run, _) = one_file(LAMP_FILE, &zone(""));
        let light = entity(&run, "zone/gate/light");
        run.insert(light, Door { opening: 0.25 });
        let save = run.save(&BTreeMap::new()).expect("saved");
        let (mut scenes, mut world, _) = one_file(&lamp_renamed(), &level);
        world
            .load(&save, &mut scenes, &mut |_, _| {})
            .expect("loaded");
        let opening = |id: &str| world.get::<Door>(entity(&world, id)).map(|it| it.opening);
        assert_eq!(opening(&format!("zone/{taken}")), Some(0.25));
        assert_eq!(opening("zone/gate/bulb"), None);
    }
}

#[test]
fn a_save_and_a_file_follow_what_a_prefab_three_levels_down_renamed() {
    let stall = format!(
        "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.lamp]\nprefab = \"lamp\"\n"
    );
    let market = format!(
        "layout = 2\n\n[assets]\nstall = {{ id = \"{STALL}\" }}\n\n[entities.stall]\nprefab = \"stall\"\n"
    );
    let zone = format!(
        "layout = 2\n\n[assets]\nmarket = {{ id = \"{MARKET}\" }}\n\n[entities.market]\nprefab = \"market\"\n\n\
         [entities.lever.components]\n\"test::Opens\" = {{ door = \"market/stall/lamp/light\" }}\n"
    );
    let with = |lamp: &str| {
        library(&[
            (LAMP, "lamp", lamp),
            (STALL, "stall", &stall),
            (MARKET, "market", &market),
            (ZONE, "zone", &zone),
        ])
    };
    let (mut run, _) = spawned(&mut with(LAMP_FILE));
    let light = entity(&run, "zone/market/stall/lamp/light");
    run.insert(light, Door { opening: 0.25 });
    let save = run.save(&BTreeMap::new()).expect("saved");
    let mut scenes = with(&lamp_renamed());
    let (mut world, _) = spawned(&mut scenes);
    let loaded = world
        .load(&save, &mut scenes, &mut |_, _| {})
        .expect("loaded");
    assert!(loaded.set_aside.is_empty(), "{:?}", loaded.set_aside);
    let bulb = world.get::<Door>(entity(&world, "zone/market/stall/lamp/bulb"));
    assert_eq!(bulb, Some(&Door { opening: 0.25 }));
    let opens = world.get::<Opens>(entity(&world, "zone/lever"));
    let bulb = entity(&world, "zone/market/stall/lamp/bulb");
    assert_eq!(opens.expect("held").door, bulb);
}

#[test]
fn a_former_identity_that_a_prefab_gives_an_entity_since_is_set_aside() {
    let zone = format!(
        "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.gate]\nprefab = \"lamp\"\n\n\
         [entities.hook]\nformer = [\"gate/light\", \"gate/#4\"]\n\n[entities.lever.components]\n\
         \"test::Opens\" = {{ door = \"gate/light\" }}\n"
    );
    let (mut scenes, mut world, root) = one_file(LAMP_FILE, &zone);
    let scene = scenes.resolve(world.registry(), ZONE).expect("resolved");
    let [aside] = scene.set_aside() else {
        panic!("{:?}", scene.set_aside());
    };
    assert_eq!(aside.entity, "gate/light");
    // What the file itself names is what its author named.
    let opens = world.get::<Opens>(entity(&world, "zone/lever"));
    assert_eq!(opens.expect("held").door, entity(&world, "zone/hook"));
    let written = world.write_scene(root).expect("written");
    assert!(
        written.text.contains("former = [\"gate/#4\"]\n"),
        "{}",
        written.text
    );
    // What is under the prefab's entity is still named so, where the other has nothing there.
    let stall = format!(
        "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.lamp]\nprefab = \"lamp\"\n"
    );
    let zone = zone
        .replace(&LAMP.to_string(), &STALL.to_string())
        .replace(
            "former = [\"gate/light\", \"gate/#4\"]",
            "former = [\"gate/lamp\"]",
        )
        .replace("door = \"gate/light\"", "door = \"gate/lamp/light\"");
    let mut scenes = library(&[
        (LAMP, "lamp", LAMP_FILE),
        (STALL, "stall", &stall),
        (ZONE, "zone", &zone),
    ]);
    let (world, _) = spawned(&mut scenes);
    let opens = world.get::<Opens>(entity(&world, "zone/lever"));
    let light = entity(&world, "zone/gate/lamp/light");
    assert_eq!(opens.expect("held").door, light);
}

#[test]
fn the_longest_former_identity_decides_and_one_of_nothing_is_set_aside() {
    let zone = format!(
        "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.gate]\nprefab = \"lamp\"\n\n\
         [entities.gate.former]\n\".\" = [\"torch\"]\nlost = [\"cord\"]\n\n\
         [entities.hook]\nprefab = \"lamp\"\nformer = [\"torch/light\"]\n\n[entities.nail]\nparent = \"torch/post\"\n\n\
         [entities.lever]\nparent = \"torch/light/post\"\n"
    );
    let (mut scenes, world, _) = one_file(LAMP_FILE, &zone);
    let parent = |id: &str| world.parent(entity(&world, id));
    assert_eq!(parent("zone/lever"), Some(entity(&world, "zone/hook/post")));
    assert_eq!(parent("zone/nail"), Some(entity(&world, "zone/gate/post")));
    let scene = scenes.resolve(world.registry(), ZONE).expect("resolved");
    let [aside] = scene.set_aside() else {
        panic!("{:?}", scene.set_aside());
    };
    assert_eq!(aside.entity, "gate/lost");
    // A cooker, which reads no prefab, finds the same.
    let outline = slime_world::outline("zone", &zone).expect("an outline");
    assert_eq!(outline.entities.len(), 4);
    // And no circle where a file names a parent by the former path of another entity.
    let moved = format!(
        "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.gate]\nprefab = \"lamp\"\n\
         parent = \"rail\"\n\n[entities.rail]\nparent = \"gate/hook\"\n\n[entities.hook]\nformer = [\"gate/hook\"]\n"
    );
    let (_, world, _) = one_file(LAMP_FILE, &moved);
    let rail = entity(&world, "zone/rail");
    assert_eq!(world.parent(rail), Some(entity(&world, "zone/hook")));
    slime_world::outline("zone", &moved).expect("no circle");
}

#[test]
fn a_save_says_that_a_part_of_its_level_changed() {
    let mut scenes = zone();
    let (run, _) = spawned(&mut scenes);
    let save = run.save(&BTreeMap::new()).expect("saved");
    for (south, changed) in [
        (SOUTH_FILE.to_owned(), &[][..]),
        (SOUTH_FILE.replace("1.5", "1.0"), &["zone"][..]),
    ] {
        scenes.insert_file(SOUTH, "south", south);
        let (mut world, _) = spawned(&mut scenes);
        let report = world
            .load(&save, &mut scenes, &mut |_, _| {})
            .expect("loaded");
        assert_eq!(report.scenes_changed, changed);
    }
}

#[test]
fn what_a_run_made_and_a_file_took_is_found_under_its_new_identity() {
    let zone = format!("layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.wall]\n");
    let (mut scenes, mut run, root) = one_file(LAMP_FILE, &zone);
    let lamp = scenes.resolve(run.registry(), LAMP).expect("resolved");
    let placed = run.spawn_placement(&lamp, Some(root)).expect("placed");
    let made = run.spawn();
    run.insert(made, Name("case".to_owned()));
    run.set_parent(made, Some(root)).expect("alive");
    let written = run.write_scene(root).expect("written").text;
    // After the file is written, the run opens the case, and puts something new in it.
    run.insert(made, Door { opening: 0.5 });
    let post = run.children(placed).next().expect("the post");
    run.insert(post, Door { opening: 0.75 });
    let lid = run.spawn();
    run.insert(lid, Name("lid".to_owned()));
    run.set_parent(lid, Some(made)).expect("alive");
    let on = run.spawn();
    run.insert(on, Name("on".to_owned()));
    run.set_parent(on, Some(post)).expect("alive");
    let save = run.save(&BTreeMap::new()).expect("saved");
    // The file's author gives both other IDs.
    let mut text = written;
    for (base, now) in [("case-", "crate"), ("lamp-", "torch")] {
        let at = text.find(&format!("[entities.{base}")).expect(base) + "[entities.".len();
        let end = at + text[at..].find([']', '.']).expect("an end");
        let id = text[at..end].to_owned();
        text = text.replace(&id, now);
        let header = format!("[entities.{now}]\n");
        let former = format!("{header}former = [\"{id}\"]\n");
        text = if text.contains(&header) {
            text.replacen(&header, &former, 1)
        } else {
            text.replacen(
                &format!("[entities.{now}.components]"),
                &format!("{former}\n[entities.{now}.components]"),
                1,
            )
        };
    }
    scenes.insert_file(ZONE, "zone", text);
    let (mut world, _) = spawned(&mut scenes);
    let report = world
        .load(&save, &mut scenes, &mut |_, _| {})
        .expect("loaded");
    assert!(report.set_aside.is_empty(), "{report:?}");
    assert_eq!(children(&world, "zone"), ["wall", "torch", "crate"]);
    let opening = |id: &str| world.get::<Door>(entity(&world, id)).map(|it| it.opening);
    assert_eq!(opening("zone/crate"), Some(0.5));
    assert_eq!(opening("zone/torch/post"), Some(0.75));
    for (above, name) in [("zone/crate", "lid"), ("zone/torch/post", "on")] {
        let named = world
            .children(entity(&world, above))
            .filter_map(|child| world.get::<Name>(child))
            .any(|held| held.0 == name);
        assert!(named, "{name} under {above}");
    }
}

#[test]
fn a_placement_that_a_run_made_follows_the_identities_of_its_prefab() {
    let (mut scenes, mut run, root) = one_file(LAMP_FILE, "layout = 2\n\n[entities.wall]\n");
    let lamp = scenes.resolve(run.registry(), LAMP).expect("resolved");
    let placed = run.spawn_placement(&lamp, Some(root)).expect("placed");
    let post = run.children(placed).next().expect("the post");
    let light = run.children(post).next().expect("the light");
    run.insert(light, Door { opening: 0.75 });
    let save = run.save(&BTreeMap::new()).expect("saved");
    scenes.insert_file(LAMP, "lamp", lamp_renamed());
    let (mut world, _) = spawned(&mut scenes);
    let report = world
        .load(&save, &mut scenes, &mut |_, _| {})
        .expect("loaded");
    assert!(report.set_aside.is_empty(), "{report:?}");
    let bulb = entity(&world, "created/1/bulb");
    assert_eq!(world.get::<Door>(bulb).expect("kept").opening, 0.75);
}

#[test]
fn a_link_by_a_former_identity_to_what_a_prefab_lost_is_set_aside() {
    let zone = format!(
        "layout = 2\n\n[assets]\nlamp = {{ id = \"{LAMP}\" }}\n\n[entities.gate]\nprefab = \"lamp\"\n\
         former = [\"torch\"]\n\n[entities.lever]\nparent = \"torch/gone\"\n\n\
         [entities.lever.components]\n\"test::Opens\" = {{ door = \"torch/lost\" }}\n"
    );
    let (mut scenes, world, _) = one_file(LAMP_FILE, &zone);
    let scene = scenes.resolve(world.registry(), ZONE).expect("resolved");
    assert_eq!(scene.set_aside().len(), 2, "{:?}", scene.set_aside());
    let lever = entity(&world, "zone/lever");
    assert_eq!(world.parent(lever), Some(entity(&world, "zone")));
    let opens = world.get::<Opens>(lever).expect("held");
    assert!(!world.contains(opens.door));
}

/// The zone's file as layout 1 wrote it, with its author's comments.
const LAYOUT_1: &str = r#"# The zone.
"$versions" = { "test::Door" = 2 }

[assets]
lamp = { id = "00000000-0000-0000-0000-000000000002", path = "lamp.scene" }

[root.components]
Name = "the zone" # shown on the map

[entities]
# By the road.
gate = { prefab = "lamp" }
porch = { prefab = "lamp", parent = "gate/post" }

[entities.door.components]
"test::Door" = { opening = 1.5 }

# Dimmer than the others.
[changed."gate/light".Light.Point]
intensity = 10.0 # candelas

[changed.gate.Transform]
translation = { x = 4.0 }

[added."porch/post"]
# It opens the door.
"test::Opens" = { door = "door" }

[removed]
# Of no use by day.
entities = ["porch/light"]

[removed.components]
"gate/post" = ["Name"] # nameless
"#;

#[test]
fn versions_that_no_component_needs_are_kept_in_the_first_entity_once_converted() {
    let versions = "\"$versions\" = { \"test::Door\" = 2 }\n";
    for (old, new) in [
        // An empty table says nothing, and a part of a level may have no root.
        ("\"$versions\" = {}\n".to_owned(), "layout = 2\n"),
        (
            format!("{versions}[entities.sign]\n"),
            "layout = 2\n\n[entities.sign]\nversions = { \"test::Door\" = 2 }\n",
        ),
        // The first is no entity: it is refused, until its author mends it.
        (
            format!("{versions}[entities]\npost = 3\nsign = {{}}\n"),
            "layout = 2\n\n[entities]\npost = 3\n\n\
             [entities.sign]\nversions = { \"test::Door\" = 2 }\n",
        ),
        (
            versions.to_owned(),
            "layout = 2\n\n[root]\nversions = { \"test::Door\" = 2 }\n",
        ),
    ] {
        let converted = slime_world::upgrade_scene("zone", &old).expect("a scene file");
        assert_eq!(converted.as_deref(), Some(new), "{old}");
    }
}

#[test]
fn a_scene_file_of_layout_1_is_read_and_converted_with_its_comments() {
    let new = upgrade_scene("zone", LAYOUT_1)
        .expect("converted")
        .expect("of layout 1");
    assert_eq!(
        new,
        r#"# The zone.
layout = 2

[assets]
lamp = { id = "00000000-0000-0000-0000-000000000002", path = "lamp.scene" }

[root]
versions = { "test::Door" = 2 }
components = { Name = "the zone" } # shown on the map

# By the road.
# Of no use by day.
[entities.gate]
prefab = "lamp"
versions = { "test::Door" = 2 }

[entities.gate.changed.light.Light]
# Dimmer than the others.
Point = { intensity = 10.0 } # candelas

[entities.gate.changed.".".Transform]
translation = { x = 4.0 }

[entities.gate.removed.components]
post = ["Name"] # nameless

[entities.porch]
prefab = "lamp"
parent = "gate/post"
versions = { "test::Door" = 2 }

[entities.porch.added.post]
# It opens the door.
"test::Opens" = { door = "door" }

[entities.porch.removed]
entities = ["light"]

[entities.door]
versions = { "test::Door" = 2 }

[entities.door.components]
"test::Door" = { opening = 1.5 }
"#
    );
    assert_eq!(upgrade_scene("zone", &new).expect("read"), None);
    let world_of = |text: &str| {
        spawned(&mut library(&[
            (LAMP, "lamp", LAMP_FILE),
            (ZONE, "zone", text),
        ]))
        .0
    };
    let outline = slime_world::outline("zone", LAYOUT_1).expect("an outline");
    assert_eq!(outline.entities.len(), 3);
    let old = world_of(LAYOUT_1);
    assert_eq!(old.first_difference(&world_of(&new)), None);
    assert_eq!(
        old.get::<Door>(entity(&old, "zone/door")),
        Some(&Door { opening: 1.5 }),
        "read at the version that its top says"
    );
    assert!(
        refused(&[(
            ZONE,
            "zone",
            "[entities.door]\nversions = { \"test::Door\" = 2 }\n"
        )])
        .1
        .contains("does not say `layout = 2`")
    );
    for (wrong, says) in [
        ("[changed.gate.Name]\n", "places nothing"),
        ("[entities]\n[changed.gate.Name]\n", "no placement `gate`"),
        (
            "[entities.gate]\n\n[changed.gate.Name]\n",
            "not a placement",
        ),
        (
            "[entities]\ngate = { prefab = \"lamp\" }\n[changed]\ngate = {}\n\"gate/.\" = {}\n",
            "given twice",
        ),
        ("layout = 3\n", "layout 3"),
        // Of layout 2, whose line was lost.
        (
            "[entities.door]\nversions = { \"test::Door\" = 2 }\n",
            "does not say `layout = 2`",
        ),
        (
            "[parts.north]\nscene = \"north\"\n",
            "does not say `layout = 2`",
        ),
        ("[root]\nversions = {}\n", "does not say `layout = 2`"),
        (
            "[entities.crate]\nformer = [\"box\"]\n",
            "does not say `layout = 2`",
        ),
        (
            "[entities.gate]\nprefab = \"lamp\"\nchanged = {}\n",
            "does not say `layout = 2`",
        ),
        (
            "[entities.gate]\nprefab = \"lamp\"\nadded = {}\n",
            "does not say `layout = 2`",
        ),
        (
            "[entities.gate]\nprefab = \"lamp\"\nremoved = {}\n",
            "does not say `layout = 2`",
        ),
        ("layout = \"2\"\n", "is a number"),
        ("[removed]\nentity = []\n[entities]\n", "a list of paths"),
        ("changed = 3\n[entities]\n", "is a table"),
        ("[entities\n", "TOML"),
    ] {
        let error = upgrade_scene("zone", wrong).expect_err(wrong).to_string();
        assert!(error.contains(says), "{wrong}: {error}");
    }
}
