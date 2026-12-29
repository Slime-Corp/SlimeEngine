//! The world's benchmarks: a frame built from many entities, their transforms, a reader of what
//! changed among many, a large hierarchy changed, a scene file of many placements resolved, and
//! frames built around a sun that does not move, a subtree deleted then restored, and a very deep
//! hierarchy.

use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant};

use slime_assets::{AssetId, CookedScene, SceneNode};
use slime_color::LinearColor;
use slime_math::{DVec3, Mat4, Quat, Vec3};
use slime_render::{AssetCache, Renderer};
use slime_world::{
    Command, Entity, Light, Meshes, Name, PersistentId, ResolvedScene, SceneLibrary, Transform,
    World,
};
use slime_world_render::FrameBuilder;

use crate::measure::{Context, LOAD_LIMIT, Row, meshes_of, ms, percentile, timed};
use crate::render::{FORMAT, sky_and_sun};

/// The parents of the large world, and the children of each.
const PARENTS: usize = 1_000;
const CHILDREN: usize = 100;

/// A world of `PARENTS` entities on a grid, each the parent of `CHILDREN` that place one of
/// `meshes` each, in turn, on a grid of their own: its parents, and its transforms computed.
fn large_world(meshes: &[AssetId]) -> Result<(World, Vec<Entity>), String> {
    let mut world = World::new();
    let mut parents = Vec::with_capacity(PARENTS);
    for index in 0..PARENTS {
        let parent = world.spawn();
        let (x, z) = ((index % 32) as f64, (index / 32) as f64);
        world.insert(
            parent,
            Transform::from_translation(DVec3::new(x * 40.0, 0.0, z * 40.0)),
        );
        for child_index in 0..CHILDREN {
            let child = world.spawn();
            let (x, z) = ((child_index % 10) as f64, (child_index / 10) as f64);
            world.insert(
                child,
                Transform::from_translation(DVec3::new(x * 3.0, 0.0, z * 3.0)),
            );
            if !meshes.is_empty() {
                world.insert(
                    child,
                    Meshes {
                        ids: vec![meshes[child_index % meshes.len()]],
                        casts_shadows: true,
                    },
                );
            }
            world
                .set_parent(child, Some(parent))
                .map_err(|error| error.to_string())?;
        }
        parents.push(parent);
    }
    world.update_transforms();
    Ok((world, parents))
}

/// Spawns in `world` a sun that casts shadows and shows in the sky; returns it, and the transform
/// that places it.
pub fn spawn_sun(world: &mut World) -> (Entity, Transform) {
    let sun = world.spawn();
    let at = Transform {
        rotation: Quat::from_rotation_x(-0.9) * Quat::from_rotation_y(0.4),
        ..Transform::IDENTITY
    };
    world.insert(sun, at);
    world.insert(
        sun,
        Light::Directional {
            color: LinearColor::rgb(1.0, 0.98, 0.9),
            illuminance: 100_000.0,
            casts_shadows: true,
            shadow_distance: None,
            in_sky: true,
        },
    );
    (sun, at)
}

/// Builds frames of `world` until the cache holds every mesh it places, and returns how many
/// instances the last one draws.
fn load_all(
    world: &World,
    builder: &mut FrameBuilder,
    cache: &mut AssetCache,
    context: &Context,
) -> Result<usize, String> {
    let start = Instant::now();
    loop {
        let frame = builder
            .build(world, cache, &context.gpu, 0.0)
            .map_err(|error| error.to_string())?;
        if let Some((_, error)) = frame.errors.first() {
            return Err(error.to_string());
        }
        if frame.loading == 0 {
            return Ok(frame.instances.len());
        }
        if start.elapsed() > LOAD_LIMIT {
            return Err(format!("the meshes did not load in {LOAD_LIMIT:?}"));
        }
        drop(frame);
        thread::sleep(Duration::from_millis(1));
    }
}

/// `FrameBuilder::build` over the large world, its meshes those of the examples' sample, once the
/// cache holds them all, and the frame dropped: twenty frames, without a sky.
pub fn frame(context: &mut Context) -> Result<Vec<Row>, String> {
    let assets = context.sample()?;
    let (world, _) = large_world(&meshes_of(&assets))?;
    let renderer = Renderer::new(&context.gpu, FORMAT).map_err(|error| error.to_string())?;
    let mut cache = AssetCache::new(&renderer, assets);
    let mut builder = FrameBuilder::new(None);
    let drawn = load_all(&world, &mut builder, &mut cache, context)?;
    let mut times = Vec::new();
    for _ in 0..context.runs(20) {
        // The frame dropped inside, as a game drops it once drawn: what it holds is counted.
        let (built, duration) = timed(|| {
            builder
                .build(&world, &mut cache, &context.gpu, 0.0)
                .map(|frame| frame.instances.len())
        });
        built.map_err(|error| error.to_string())?;
        times.push(duration);
    }
    let mut rows = Vec::from(Row::times("`FrameBuilder::build`", &times));
    rows.push(Row::count("instances in a frame", drawn));
    Ok(rows)
}

/// `World::update_transforms` over the large world, once all its parents moved: twenty times.
pub fn transforms(_context: &mut Context) -> Result<Vec<Row>, String> {
    let (mut world, parents) = large_world(&[])?;
    let mut times = Vec::new();
    for step in 0..20 {
        for (index, &parent) in parents.iter().enumerate() {
            let (x, z) = ((index % 32) as f64, (index / 32) as f64);
            world.insert(
                parent,
                Transform::from_translation(DVec3::new(x * 40.0, f64::from(step), z * 40.0)),
            );
        }
        let ((), duration) = timed(|| world.update_transforms());
        times.push(duration);
    }
    Ok(Vec::from(Row::times(
        "`World::update_transforms` after 1 000 parents moved",
        &times,
    )))
}

/// A parent of 10 000, then 20 000 children, each of which is given no parent in turn: once each.
pub fn children(_context: &mut Context) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for count in [10_000, 20_000] {
        let mut world = World::new();
        let parent = world.spawn();
        let mut children = Vec::with_capacity(count);
        for _ in 0..count {
            let child = world.spawn();
            world
                .set_parent(child, Some(parent))
                .map_err(|error| error.to_string())?;
            children.push(child);
        }
        let (emptied, duration) = timed(|| {
            children
                .iter()
                .try_for_each(|&child| world.set_parent(child, None))
        });
        emptied.map_err(|error| error.to_string())?;
        rows.push(Row::new(
            format!("a parent of {count} children emptied, once"),
            ms(duration),
        ));
    }
    Ok(rows)
}

/// How deep [`deep`]'s hierarchy is.
const DEPTH: usize = 10_000;

/// A hierarchy [`DEPTH`] deep, each entity with a key and a transform, and the child of the one
/// before it:
/// spawned from its root down, each given its parent as it is spawned, once; settled, each moved,
/// then saved five times; then, after a fixed step that moved its root and teleported the root's
/// child, which leaves the child's descendants carried by the root, where each of its entities is
/// drawn halfway to the next step, twenty times. Each walk of every entity's ancestors costs it the
/// square of its depth (G32).
pub fn deep(_context: &mut Context) -> Result<Vec<Row>, String> {
    let mut world = World::new();
    let mut entities = Vec::with_capacity(DEPTH);
    let (spawned, duration) = timed(|| {
        let mut parent = None;
        for at in 0..DEPTH {
            let entity = world.spawn_keyed(&format!("e{at}"))?;
            world.insert(entity, Transform::from_translation(DVec3::X));
            world.set_parent(entity, parent)?;
            entities.push(entity);
            parent = Some(entity);
        }
        Ok::<_, slime_world::WorldError>(())
    });
    spawned.map_err(|error| error.to_string())?;
    if world.parent(entities[DEPTH - 1]) != Some(entities[DEPTH - 2]) {
        return Err("the hierarchy is not a chain".to_owned());
    }
    world.settle();
    for &entity in &entities {
        if let Some(mut transform) = world.get_mut::<Transform>(entity) {
            transform.translation.y = 1.0;
        }
    }
    let mut saves = Vec::new();
    for _ in 0..5 {
        let (saved, duration) = timed(|| world.save(&Default::default()));
        saved.map_err(|error| error.to_string())?;
        saves.push(duration);
    }
    world.update_transforms();
    world.begin_fixed_step();
    if let Some(mut transform) = world.get_mut::<Transform>(entities[0]) {
        transform.translation.z = 1.0;
    }
    world.teleport(entities[1]);
    world.end_fixed_step();
    let mut drawn = Vec::new();
    for _ in 0..20 {
        let (placed, duration) = timed(|| {
            entities
                .iter()
                .filter_map(|&entity| world.interpolated_transform(entity, 0.5))
                .count()
        });
        if placed != DEPTH {
            return Err(format!("{placed} of {DEPTH} entities placed"));
        }
        drawn.push(duration);
    }
    let mut rows = vec![Row::new(
        format!("{DEPTH} entities spawned, each the child of the one before, once"),
        ms(duration),
    )];
    rows.extend(Row::times("`World::save`, each moved", &saves));
    rows.extend(Row::times(
        "`World::interpolated_transform` of each, carried by its root",
        &drawn,
    ));
    Ok(rows)
}

/// A scene file that places a lamp, a prefab of a post and its light, `count` times, each lamp's
/// light changed: 2 000, then 8 000 placements, resolved three times each.
pub fn placements(_context: &mut Context) -> Result<Vec<Row>, String> {
    let lamp = "layout = 2\n\n[entities.post.components]\nName = \"post\"\n\
                Transform = { translation = { x = 0.0, y = 1.0, z = 0.0 } }\n\n\
                [entities.light]\nparent = \"post\"\n\n[entities.light.components]\n\
                Light = { Point = { color = { r = 1.0, g = 0.8, b = 0.6, a = 1.0 }, \
                intensity = 40.0 } }\n";
    let (lamp_id, yard_id) = (AssetId::from_u128(1), AssetId::from_u128(2));
    let registry = World::new();
    let mut rows = Vec::new();
    for count in [2_000, 8_000] {
        let mut yard = format!("layout = 2\n\n[assets]\nlamp = {{ id = \"{lamp_id}\" }}\n\n");
        for index in 0..count {
            yard.push_str(&format!(
                "[entities.lamp{index}]\nprefab = \"lamp\"\n\n\
                 [entities.lamp{index}.changed.light.Light.Point]\nintensity = 10.0\n\n"
            ));
        }
        let mut times = Vec::new();
        for _ in 0..3 {
            let mut scenes = SceneLibrary::new();
            scenes.insert_file(lamp_id, "lamp", lamp);
            scenes.insert_file(yard_id, "yard", yard.clone());
            let (resolved, duration) = timed(|| scenes.resolve(registry.registry(), yard_id));
            resolved.map_err(|error| error.to_string())?;
            times.push(duration);
        }
        rows.push(Row::new(
            format!("{count} placements resolved, median of 3"),
            ms(percentile(&times, 0.5)),
        ));
    }
    Ok(rows)
}

/// Frames built around a sun that does not move, after fixed steps that set the sun where it
/// already is, as a game that sets the time of day at each step does: twenty-four frames, with the
/// examples' sky, at the fractions of a fixed step at which a display of 144 Hz shows frames of a
/// game that steps at 60 Hz, after a first frame, which makes the sky's environment for the first
/// time and is not counted.
pub fn sky(context: &mut Context) -> Result<Vec<Row>, String> {
    let assets = context.sample()?;
    let (sky, _) = sky_and_sun();
    let mut world = World::new();
    let (sun, at) = spawn_sun(&mut world);
    world.update_transforms();
    let renderer = Renderer::new(&context.gpu, FORMAT).map_err(|error| error.to_string())?;
    let mut cache = AssetCache::new(&renderer, assets);
    let mut builder = FrameBuilder::new(Some(slime_render::Sky { sun: None, ..sky }));
    builder
        .build(&world, &mut cache, &context.gpu, 0.0)
        .map_err(|error| error.to_string())?;
    let mut times = Vec::new();
    for frame in 1..=24 {
        world.begin_fixed_step();
        if let Some(mut transform) = world.get_mut::<Transform>(sun) {
            *transform = at;
        }
        world.end_fixed_step();
        world.update_transforms();
        let fraction = (f64::from(frame) * 60.0 / 144.0).fract();
        let (built, duration) = timed(|| builder.build(&world, &mut cache, &context.gpu, fraction));
        built.map_err(|error| error.to_string())?;
        times.push(duration);
    }
    // A frame that makes the sky's environment again takes tens of milliseconds, one that keeps it
    // a few microseconds.
    let remade = times
        .iter()
        .filter(|&&time| time > Duration::from_millis(1))
        .count();
    Ok(vec![
        Row::new(
            "`FrameBuilder::build`, median of 24",
            ms(percentile(&times, 0.5)),
        ),
        Row::new(
            "`FrameBuilder::build`, slowest of 24",
            ms(percentile(&times, 1.0)),
        ),
        Row::new(
            "frames that made the sky again, longer than 1 ms, of 24",
            remade.to_string(),
        ),
    ])
}

/// How many entities [`changes`] holds, and how many of them change between two reads.
const READ_ENTITIES: usize = 100_000;
const CHANGED_ENTITIES: usize = 1_000;

/// A light whose intensity is `intensity`.
fn point_light(intensity: f32) -> Light {
    Light::Point {
        color: LinearColor::rgb(1.0, 0.8, 0.6),
        intensity,
        range: None,
    }
}

/// Readers of 100 000 entities that place a light each, of which 1 % change between two reads:
/// the lights changed through `World::get_mut`, then found by a reader that compares every light
/// with the copy it keeps, and by one that asks the world for what changed since it last read
/// (`World::changed`), twenty times with the lights changed spread over the world, every hundredth;
/// then by the second, twenty times with the lights changed side by side.
pub fn changes(_context: &mut Context) -> Result<Vec<Row>, String> {
    let mut world = World::new();
    let entities: Vec<Entity> = (0..READ_ENTITIES)
        .map(|index| {
            let entity = world.spawn();
            world.insert(entity, point_light(index as f32));
            entity
        })
        .collect();
    let mut copy: HashMap<Entity, Light> = world
        .query::<&Light>()
        .map(|(entity, light)| (entity, *light))
        .collect();
    let mut read = world.tick();
    let (mut writes, mut compared, mut asked, mut side_by_side) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let found = |found: usize| {
        if found == CHANGED_ENTITIES {
            Ok(())
        } else {
            Err(format!(
                "the reader found {found} lights changed, not {CHANGED_ENTITIES}"
            ))
        }
    };
    for round in 0..40 {
        // Twenty rounds of lights spread over the world, then twenty of lights side by side.
        let spread = round < 20;
        let changed: Vec<Entity> = if spread {
            entities
                .iter()
                .skip(round)
                .step_by(READ_ENTITIES / CHANGED_ENTITIES)
                .copied()
                .collect()
        } else {
            let first = (round - 20) * CHANGED_ENTITIES;
            entities[first..first + CHANGED_ENTITIES].to_vec()
        };
        let ((), duration) = timed(|| {
            for &entity in &changed {
                if let Some(mut light) = world.get_mut::<Light>(entity) {
                    *light = point_light(-1.0 - round as f32);
                }
            }
        });
        writes.push(duration);
        if spread {
            let (count, duration) = timed(|| {
                let mut count = 0;
                for (entity, light) in world.query::<&Light>() {
                    let kept = copy.entry(entity).or_insert(*light);
                    if kept != light {
                        *kept = *light;
                        count += 1;
                    }
                }
                count
            });
            found(count)?;
            compared.push(duration);
        }
        let (count, duration) = timed(|| {
            let count = world.changed::<Light>(read).count();
            read = world.tick();
            count
        });
        found(count)?;
        if spread {
            asked.push(duration);
        } else {
            side_by_side.push(duration);
        }
    }
    let mut rows = Vec::from(Row::times(
        "1 000 lights changed through `World::get_mut`",
        &writes,
    ));
    rows.extend(Row::times(
        "a reader that compares each light with its copy, the 1 000 found",
        &compared,
    ));
    rows.extend(Row::times(
        "a reader that asks for the lights changed since it last read, the 1 000 found",
        &asked,
    ));
    rows.extend(Row::times(
        "the same, the 1 000 side by side",
        &side_by_side,
    ));
    Ok(rows)
}

/// A level of `READ_ENTITIES` entities, each with a name and a transform, resolved from a cooked
/// scene.
fn level() -> Result<ResolvedScene, String> {
    let nodes = (0..READ_ENTITIES)
        .map(|index| SceneNode {
            name: format!("n{index}"),
            parent: None,
            transform: Mat4::from_translation(Vec3::new(index as f32, 0.0, 0.0)).to_cols_array(),
            meshes: Vec::new(),
            light: None,
            extras: Vec::new(),
            components: Vec::new(),
        })
        .collect();
    let cooked = CookedScene {
        name: "level".to_owned(),
        nodes,
    };
    let registry = World::new();
    ResolvedScene::from_cooked(AssetId::from_u128(1), &cooked, registry.registry())
        .map_err(|error| error.to_string())
}

/// A level of 100 000 entities, each with a name and a transform, spawned under the key `level`
/// from a cooked scene and settled; 1 % of them moved by a run, then saved and loaded again, five
/// times each: what a save costs when little changed.
pub fn save(context: &mut Context) -> Result<Vec<Row>, String> {
    let runs = context.runs(5);
    let scene = level()?;
    let start = || -> Result<World, String> {
        let mut world = World::new();
        world
            .spawn_scene("level", &scene)
            .map_err(|error| error.to_string())?;
        world.settle();
        Ok(world)
    };
    let mut run = start()?;
    let moved: Vec<Entity> = run
        .query::<&Name>()
        .map(|(entity, _)| entity)
        .step_by(READ_ENTITIES / CHANGED_ENTITIES)
        .collect();
    for &entity in &moved {
        if let Some(mut transform) = run.get_mut::<Transform>(entity) {
            transform.translation.y = 1.0;
        }
    }
    let (mut saves, mut loads) = (Vec::new(), Vec::new());
    let mut size = 0;
    for _ in 0..runs {
        let (saved, duration) = timed(|| run.save(&Default::default()));
        let saved = saved.map_err(|error| error.to_string())?;
        saves.push(duration);
        size = saved.len();
        let mut loaded = start()?;
        let (report, duration) =
            timed(|| loaded.load(&saved, &mut SceneLibrary::new(), &mut |_, _| {}));
        let report = report.map_err(|error| error.to_string())?;
        if !report.set_aside.is_empty() {
            return Err(format!("the save set aside {:?}", report.set_aside));
        }
        loads.push(duration);
    }
    Ok(vec![
        Row::new(
            format!("save of {READ_ENTITIES} entities, {CHANGED_ENTITIES} moved, median of {runs}"),
            ms(percentile(&saves, 0.5)),
        ),
        Row::new(
            format!("its load, median of {runs}"),
            ms(percentile(&loads, 0.5)),
        ),
        Row::count("bytes of the save", size),
    ])
}

/// The groups of the subtree that `undo` deletes and restores, and the entities of each.
const GROUPS: usize = 9;
const GROUP_ENTITIES: usize = 110;

/// A level of 100 000 entities, and a subtree of 1 000 in it, a group of 9 groups of 110 entities,
/// each with a name, a transform and a light: deleted by the world's command, then restored by the
/// command that deleting gave back, twenty times (`docs/adr/0109-stable-references-and-undo.md`).
pub fn undo(_context: &mut Context) -> Result<Vec<Row>, String> {
    let mut world = World::new();
    let level = world
        .spawn_scene("level", &level()?)
        .map_err(|error| error.to_string())?;
    let id = |name: &str| PersistentId::new(["level", name]);
    let add = |world: &mut World, name: &str, parent: Entity| -> Result<(), String> {
        let entity = world
            .spawn_as(&id(name))
            .map_err(|error| error.to_string())?;
        world.insert(entity, Name(name.to_owned()));
        world.insert(entity, Transform::from_translation(DVec3::X));
        world.insert(entity, point_light(10.0));
        world
            .set_parent(entity, Some(parent))
            .map_err(|error| error.to_string())
    };
    add(&mut world, "group", level)?;
    let group = world.find(&id("group")).ok_or("the group")?;
    for index in 0..GROUPS {
        let name = format!("group {index}");
        add(&mut world, &name, group)?;
        let parent = world.find(&id(&name)).ok_or("a group")?;
        for leaf in 0..GROUP_ENTITIES {
            add(&mut world, &format!("{name} entity {leaf}"), parent)?;
        }
    }
    let count = 1 + GROUPS * (1 + GROUP_ENTITIES);
    let delete = Command::Delete {
        entity: id("group"),
    };
    let (mut deletes, mut restores, mut both) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..20 {
        let (restore, deleted) = timed(|| world.apply(&delete));
        let restore = restore.map_err(|error| error.to_string())?;
        let (restored, restoring) = timed(|| world.apply(&restore));
        restored.map_err(|error| error.to_string())?;
        if world.len() != READ_ENTITIES + 1 + count {
            return Err(format!("{} entities after the restoration", world.len()));
        }
        deletes.push(deleted);
        restores.push(restoring);
        both.push(deleted + restoring);
    }
    let row = |what: &str, times: &[Duration]| {
        Row::new(
            format!("{what}, median and 90th percentile of 20"),
            format!(
                "{} / {}",
                ms(percentile(times, 0.5)),
                ms(percentile(times, 0.9))
            ),
        )
    };
    Ok(vec![
        row(
            &format!("{count} entities deleted, in a level of {READ_ENTITIES}"),
            &deletes,
        ),
        row("restored", &restores),
        row("deleted then restored", &both),
    ])
}
