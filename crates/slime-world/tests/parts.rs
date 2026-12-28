//! Commands across the files of a level (`docs/adr/0362-levels-of-several-files.md`): entities put
//! in a file, moved from one to another, copied and brought back in theirs, and files added to a
//! level and taken out of it, through the public API.

use slime_assets::AssetId;
use slime_reflect::Reflect as _;
use slime_world::{
    Command, Entity, Name, Part, PersistentId, Renaming, SceneLibrary, World, WorldError, Written,
};

const LAMP: AssetId = AssetId::from_u128(2);
const ZONE: AssetId = AssetId::from_u128(3);
const NORTH: AssetId = AssetId::from_u128(4);
const SOUTH: AssetId = AssetId::from_u128(5);
const WEST: AssetId = AssetId::from_u128(6);

const LAMP_FILE: &str = "layout = 2\n\n[entities.light.components]\nName = \"light\"\n";

/// A level of three files: a wall and a bench of its own, a lever and a lamp in the north, a door
/// and its handle in the south.
const ZONE_FILE: &str = r#"layout = 2

[assets]
north = { id = "00000000-0000-0000-0000-000000000004", path = "north.scene" }
south = { id = "00000000-0000-0000-0000-000000000005", path = "south.scene" }

[parts.north]
scene = "north"

[parts.south]
scene = "south"

[entities.wall]
components = { Name = "wall" }

[entities.bench]
components = { Name = "bench" }
"#;

const NORTH_FILE: &str = r#"layout = 2

[assets]
lamp = { id = "00000000-0000-0000-0000-000000000002", path = "lamp.scene" }

[entities.lever]
components = { Name = "lever" }

[entities.torch]
prefab = "lamp"
"#;

const SOUTH_FILE: &str = r#"layout = 2

[entities.door]
components = { Name = "door" }

[entities.handle]
parent = "door"
components = { Name = "handle" }
"#;

fn library(files: &[(AssetId, &str, &str)]) -> SceneLibrary {
    let mut scenes = SceneLibrary::new();
    for &(id, name, text) in files {
        scenes.insert_file(id, name, text);
    }
    scenes
}

fn zone() -> (World, SceneLibrary, Entity) {
    spawned(library(&[
        (LAMP, "lamp", LAMP_FILE),
        (ZONE, "zone", ZONE_FILE),
        (NORTH, "north", NORTH_FILE),
        (SOUTH, "south", SOUTH_FILE),
    ]))
}

/// The zone as the texts of `written` read again.
fn read_again(written: &Written) -> World {
    let mut scenes = library(&[(LAMP, "lamp", LAMP_FILE), (ZONE, "zone", &written.text)]);
    for part in &written.parts {
        scenes.insert_file(part.scene, "part", part.text.as_str());
    }
    spawned(scenes).0
}

fn spawned(mut scenes: SceneLibrary) -> (World, SceneLibrary, Entity) {
    let mut world = World::new();
    let scene = scenes.resolve(world.registry(), ZONE).expect("resolved");
    let root = world.spawn_scene("zone", &scene).expect("spawned");
    (world, scenes, root)
}

fn id(text: &str) -> PersistentId {
    text.parse().expect("an identity")
}

fn file<'w>(world: &'w World, entity: &str) -> &'w str {
    let entity = world.find(&id(entity)).expect("alive");
    world.file_of(entity).expect("in a level")
}

/// The files of the level, their texts.
fn texts(world: &mut World, root: Entity) -> Vec<String> {
    let written = world.write_scene(root).expect("written");
    assert!(written.left_out.is_empty(), "{:?}", written.left_out);
    let parts = written.parts.into_iter().map(|part| part.text);
    std::iter::once(written.text).chain(parts).collect()
}

/// The root's children, by the ends of their identities.
fn children(world: &World, root: Entity) -> Vec<String> {
    let children = world.children(root);
    children
        .map(|child| world.persistent_id(child).expect("named").parts()[1].clone())
        .collect()
}

fn reparent(entity: &str, rank: Option<usize>, file: Option<&str>) -> Command {
    Command::Reparent {
        entity: id(entity),
        parent: Some(id("zone")),
        rank,
        file: file.map(str::to_owned),
    }
}

fn create(entity: &str, parent: &str, file: Option<&str>) -> Command {
    Command::Create {
        entity: id(entity),
        parent: Some(id(parent)),
        rank: None,
        file: file.map(str::to_owned),
        components: vec![("Name".to_owned(), Name("made".to_owned()).to_value())],
    }
}

fn add_part(part: &str, scene: AssetId) -> Command {
    Command::AddPart {
        level: id("zone"),
        part: part.to_owned(),
        scene,
        path: format!("{part}.scene"),
    }
}

/// Applies `commands`, checks that what they wrote reads again as the same world, undoes them, does
/// them again and undoes them, and checks that each gives the files that it should. Gives the files
/// that the commands made.
fn there_and_back(world: &mut World, root: Entity, commands: &[Command]) -> Vec<String> {
    let before = texts(world, root);
    let order = children(world, root);
    let mut undo = Vec::new();
    for command in commands {
        undo.push(world.apply(command).expect("applied"));
    }
    let after = texts(world, root);
    let written = world.write_scene(root).expect("written");
    assert_eq!(world.first_difference(&read_again(&written)), None);
    let mut redo = Vec::new();
    for inverse in undo.iter().rev() {
        redo.push(world.apply(inverse).expect("undone"));
    }
    assert_eq!(texts(world, root), before);
    assert_eq!(children(world, root), order);
    let mut undo = Vec::new();
    for command in redo.iter().rev() {
        undo.push(world.apply(command).expect("done again"));
    }
    assert_eq!(texts(world, root), after);
    for inverse in undo.iter().rev() {
        world.apply(inverse).expect("undone again");
    }
    assert_eq!(texts(world, root), before);
    after
}

#[test]
fn a_level_says_its_files_and_which_holds_each_entity() {
    let (world, _, root) = zone();
    assert_eq!(
        world.parts("zone").collect::<Vec<_>>(),
        [
            Part {
                id: "north",
                scene: NORTH,
                path: Some("north.scene")
            },
            Part {
                id: "south",
                scene: SOUTH,
                path: Some("south.scene")
            },
        ]
    );
    assert_eq!(world.parts("elsewhere").count(), 0);
    for (entity, held) in [
        ("zone", "."),
        ("zone/wall", "."),
        ("zone/lever", "north"),
        ("zone/torch", "north"),
        ("zone/torch/light", "north"),
        ("zone/door", "south"),
        ("zone/handle", "south"),
    ] {
        assert_eq!(file(&world, entity), held, "{entity}");
    }
    assert_eq!(
        children(&world, root),
        ["wall", "bench", "lever", "torch", "door"]
    );
    let mut world = world;
    let apart = world.spawn();
    assert_eq!(world.file_of(apart), None);
}

#[test]
fn an_entity_moves_to_another_file_with_what_is_under_it() {
    let (mut world, _, root) = zone();
    let after = there_and_back(
        &mut world,
        root,
        &[reparent("zone/door", None, Some("north"))],
    );
    assert_eq!(after[0], ZONE_FILE);
    assert_eq!(
        after[1],
        format!(
            "{NORTH_FILE}\n{}",
            SOUTH_FILE.trim_start_matches("layout = 2\n\n")
        )
    );
    assert_eq!(after[2], "layout = 2\n");

    // To the level's own file, and of one that places a prefab.
    let own = there_and_back(&mut world, root, &[reparent("zone/torch", None, Some("."))]);
    assert!(
        own[0].contains("[entities.torch]\nprefab = \"lamp\"\n"),
        "{}",
        own[0]
    );
    assert!(!own[1].contains("torch"), "{}", own[1]);
}

#[test]
fn a_move_that_changes_the_file_alone_is_a_change_of_the_structure() {
    let (mut world, _, root) = zone();
    let before = world.structure();
    world
        .apply(&reparent("zone/bench", None, Some("north")))
        .expect("applied");
    assert_eq!(file(&world, "zone/bench"), "north");
    assert_ne!(world.structure(), before);
    // The bench was the last of its file and is the last of the north's: from its own to the
    // south's empty end and back, its rank stays, and the change is one all the same.
    let door = reparent("zone/door", None, Some("north"));
    world.apply(&door).expect("applied");
    let (before, order) = (world.structure(), children(&world, root));
    world
        .apply(&reparent("zone/door", None, Some("south")))
        .expect("applied");
    assert_eq!(children(&world, root), order);
    assert_ne!(world.structure(), before);
}

#[test]
fn the_root_s_children_stay_together_by_file_whatever_the_rank_asked() {
    let (mut world, _, root) = zone();
    // Before those of its file, after them, and among them.
    for (rank, order) in [
        (Some(0), ["wall", "bench", "torch", "lever", "door"]),
        (Some(4), ["wall", "bench", "lever", "torch", "door"]),
        (Some(2), ["wall", "bench", "torch", "lever", "door"]),
    ] {
        world
            .apply(&reparent("zone/torch", rank, None))
            .expect("applied");
        assert_eq!(children(&world, root), order, "{rank:?}");
        assert_eq!(file(&world, "zone/torch"), "north");
    }
    let made = there_and_back(
        &mut world,
        root,
        &[create("zone/post", "zone", Some("north"))],
    );
    assert!(made[1].contains("[entities.post]"), "{}", made[1]);
    let made = there_and_back(&mut world, root, &[create("zone/post", "zone", None)]);
    assert!(made[0].contains("[entities.post]"), "{}", made[0]);
}

#[test]
fn an_entity_taken_out_from_under_another_stays_in_the_file_that_holds_it() {
    let (mut world, _, root) = zone();
    let after = there_and_back(&mut world, root, &[reparent("zone/handle", None, None)]);
    assert!(
        after[2].contains("[entities.handle]\ncomponents"),
        "{}",
        after[2]
    );
    // Under an entity of another file, it goes to that one's.
    let under = Command::Reparent {
        entity: id("zone/handle"),
        parent: Some(id("zone/lever")),
        rank: None,
        file: None,
    };
    let after = there_and_back(&mut world, root, &[under]);
    assert!(
        after[1].contains("[entities.handle]\nparent = \"lever\""),
        "{}",
        after[1]
    );
}

#[test]
fn a_deleted_entity_comes_back_in_its_file() {
    let (mut world, _, root) = zone();
    let delete = |entity: &str| Command::Delete { entity: id(entity) };
    there_and_back(
        &mut world,
        root,
        &[
            delete("zone/door"),
            delete("zone/torch"),
            delete("zone/wall"),
        ],
    );
    assert_eq!(file(&world, "zone/handle"), "south");
}

#[test]
fn a_file_that_the_level_does_not_have_or_that_is_not_the_parent_s_is_refused() {
    let (mut world, _, root) = zone();
    let before = texts(&mut world, root);
    for (command, reason) in [
        (reparent("zone/door", None, Some("west")), "no such file"),
        (create("zone/post", "zone", Some("west")), "no such file"),
        (
            create("zone/post", "zone/door", Some("north")),
            "in the file of its parent",
        ),
    ] {
        let error = world.apply(&command).expect_err("refused");
        assert!(matches!(error, WorldError::NoFile { .. }), "{error:?}");
        assert!(error.to_string().contains(reason), "{error}");
    }
    assert_eq!(texts(&mut world, root), before);
    // The file of the parent, said again.
    world
        .apply(&create("zone/post", "zone/door", Some("south")))
        .expect("applied");
    assert_eq!(file(&world, "zone/post"), "south");
}

#[test]
fn a_file_is_added_to_a_level_filled_emptied_and_taken_out() {
    let (mut world, _, root) = zone();
    let commands = [
        add_part("west", WEST),
        reparent("zone/bench", None, Some("west")),
        create("zone/post", "zone", Some("west")),
    ];
    let after = there_and_back(&mut world, root, &commands);
    assert_eq!(after.len(), 4);
    assert_eq!(
        after[0],
        ZONE_FILE
            .replace(
                "\n[parts.north]",
                "west = { id = \"00000000-0000-0000-0000-000000000006\", path = \"west.scene\" }\n\n\
                 [parts.north]"
            )
            .replace(
                "[entities.wall]",
                "[parts.west]\nscene = \"west\"\n\n[entities.wall]"
            )
            .replace("\n[entities.bench]\ncomponents = { Name = \"bench\" }\n", ""),
    );
    assert!(after[3].contains("[entities.bench]"), "{}", after[3]);
    assert!(after[3].contains("[entities.post]"), "{}", after[3]);

    // A part that holds an entity is not taken out, and one taken out keeps no entity.
    let remove = |part: &str| Command::RemovePart {
        level: id("zone"),
        part: part.to_owned(),
    };
    let error = world.apply(&remove("south")).expect_err("refused");
    assert!(error.to_string().contains("zone/door"), "{error}");
    let after = there_and_back(
        &mut world,
        root,
        &[reparent("zone/door", None, Some("north")), remove("south")],
    );
    assert_eq!(after.len(), 2);
    assert!(!after[0].contains("south"), "{}", after[0]);
}

/// What reads the world again once its tick moves, as an editor's look at a proposed step, sees the
/// files of a level change.
#[test]
fn a_file_added_or_taken_out_moves_the_world_s_tick() {
    let (mut world, ..) = zone();
    let read = world.tick();
    let undo = world.apply(&add_part("west", WEST)).expect("applied");
    assert_ne!(world.tick(), read, "added");
    let read = world.tick();
    world.apply(&undo).expect("applied");
    assert_ne!(world.tick(), read, "taken out");
    let read = world.tick();
    world.apply(&add_part("west", WEST)).expect("applied");
    assert_ne!(world.tick(), read, "back");
}

#[test]
fn a_level_of_one_file_is_cut_in_two_by_commands() {
    let text = "layout = 2\n\n[entities.wall]\n\n[entities.gate]\n";
    let (mut world, _, root) = spawned(library(&[(ZONE, "zone", text)]));
    let after = there_and_back(
        &mut world,
        root,
        &[
            add_part("north", NORTH),
            reparent("zone/wall", None, Some("north")),
        ],
    );
    assert_eq!(
        after,
        [
            "layout = 2\n\n[assets]\n\
             north = { id = \"00000000-0000-0000-0000-000000000004\", path = \"north.scene\" }\n\n\
             [parts.north]\nscene = \"north\"\n\n[entities.gate]\n",
            "layout = 2\n\n[entities.wall]\n",
        ]
    );
}

#[test]
fn a_part_that_the_level_cannot_have_is_refused() {
    let (mut world, _, root) = zone();
    let before = texts(&mut world, root);
    let elsewhere = Command::AddPart {
        level: id("zone/wall"),
        part: "west".to_owned(),
        scene: WEST,
        path: "west.scene".to_owned(),
    };
    for (command, reason) in [
        (add_part("north", WEST), "the level has the part `north`"),
        (add_part("west", NORTH), "the level has the part `north`"),
        (add_part("west", ZONE), "the level's own file"),
        (add_part("west", LAMP), "places its scene"),
        (add_part(".", WEST), "`.`"),
        (add_part("we/st", WEST), "we/st"),
        (elsewhere, "zone/wall"),
    ] {
        let error = world.apply(&command).expect_err("refused");
        assert!(error.to_string().contains(reason), "{error}");
    }
    assert_eq!(texts(&mut world, root), before);
}

#[test]
fn commands_across_files_are_text_that_reads_back() {
    let (world, mut scenes, _) = zone();
    for (command, text) in [
        (
            reparent("zone/door", None, Some("north")),
            "Reparent = { entity = \"zone/door\", parent = \"zone\", file = \"north\" }\n",
        ),
        (
            add_part("west", WEST),
            "AddPart = { level = \"zone\", part = \"west\", \
             scene = \"00000000-0000-0000-0000-000000000006\", path = \"west.scene\" }\n",
        ),
        (
            Command::RemovePart {
                level: id("zone"),
                part: "south".to_owned(),
            },
            "RemovePart = { level = \"zone\", part = \"south\" }\n",
        ),
    ] {
        assert_eq!(command.write(&world).expect("written"), text);
        assert_eq!(
            Command::read(text, &world, &mut scenes).expect("read"),
            command
        );
    }
}

#[test]
fn a_copy_goes_to_the_file_of_what_it_copies_where_the_level_has_it() {
    let (mut world, mut scenes, root) = zone();
    let copied: Vec<Entity> = ["zone/door", "zone/torch", "zone/wall"]
        .map(|entity| world.find(&id(entity)).expect("alive"))
        .to_vec();
    let commands = world.creating_commands(&copied).expect("copied");
    let copy: Vec<String> = commands
        .iter()
        .map(|command| command.write(&world).expect("written"))
        .collect();
    let paste = |world: &mut World, scenes: &mut SceneLibrary| -> Vec<(String, String)> {
        let texts: Vec<&str> = copy.iter().map(String::as_str).collect();
        let renaming = Renaming::of_commands(world, "zone", &texts).expect("a copy");
        let mut files = Vec::new();
        for text in &copy {
            let command =
                Command::read_renamed(text, world, scenes, &renaming).expect("read again");
            world.apply(&command).expect("applied");
            let made = world.find(command.entity()).expect("made");
            let of = command.entity().parts()[1]
                .rsplit_once('-')
                .expect("made anew")
                .0;
            files.push((
                of.to_owned(),
                world.file_of(made).expect("in it").to_owned(),
            ));
        }
        files
    };
    let said = |files: &[(String, String)]| -> Vec<String> {
        files
            .iter()
            .map(|(of, file)| format!("{of} {file}"))
            .collect()
    };
    assert_eq!(
        said(&paste(&mut world, &mut scenes)),
        ["door south", "handle south", "torch north", "wall ."]
    );
    assert_eq!(world.write_scene(root).expect("written").parts.len(), 2);

    // In a level of one file, none of whose names the copy's are.
    let (mut other, mut scenes, _) = spawned(library(&[
        (LAMP, "lamp", LAMP_FILE),
        (ZONE, "zone", "layout = 2\n"),
    ]));
    assert_eq!(
        said(&paste(&mut other, &mut scenes)),
        ["door .", "handle .", "torch .", "wall ."]
    );
}
