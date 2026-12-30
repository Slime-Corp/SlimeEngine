//! The place for the tests, from its scene files, and a map of where a person can walk in it. The
//! pieces that the place is made of are not needed, only the scene files, which are in git.

#![allow(dead_code, reason = "each test file takes its own part of this module")]

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;

use open_world_rules::{
    Bounds, Door, Obstacle, OpenWorld, Person, ground_height, obstacles, obstacles_near, person,
    step_to, within_reach,
};
use slime_assets::AssetId;
use slime_math::{DVec2, DVec3};
use slime_sim::{Host, HostConfig};
use slime_world::{Component, Entity, SceneLibrary, Transform, World};

/// The place's scene files, and an empty scene for each piece, whose meshes the rules never read.
fn scenes() -> SceneLibrary {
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
    assert!(found > 400, "{found} files in {}", assets.display());
    scenes
}

/// A new run of the place.
pub fn started() -> (Host, OpenWorld) {
    let mut rules = OpenWorld::new(scenes(), Err("this run is not saved".to_owned()));
    let mut host = Host::new(&HostConfig::default());
    host.start(&mut rules).expect("the place can be played");
    (host, rules)
}

/// The one entity that holds a `T`, and what it holds.
pub fn one<T: Component>(world: &World) -> (Entity, T) {
    let mut held = world.query::<&T>();
    let (entity, component) = held.next().expect("one of them");
    assert!(held.next().is_none(), "one alone");
    (entity, component.clone())
}

/// The heights that count as one place of a cell, in parts of a metre.
const LEVELS: f64 = 10.0;

/// Where a person can walk in a new run whose doors are gone, as whoever walks opens them: the
/// places of a grid, on every floor that they can climb to.
pub struct Map {
    /// The side of a cell of the grid, in metres.
    side: f64,
    /// Each place's feet, in the world.
    pub places: Vec<DVec3>,
    /// The places that lead to each one in a step.
    from: Vec<Vec<usize>>,
    /// The places of each cell.
    cells: HashMap<(i32, i32), Vec<usize>>,
}

/// The new run that a map is made of, its doors gone.
pub fn without_doors() -> Host {
    let (mut host, _) = started();
    let world = host.world_mut();
    let doors: Vec<Entity> = world.query::<&Door>().map(|(door, _)| door).collect();
    assert!(!doors.is_empty());
    for door in doors {
        world.despawn(door);
    }
    host
}

impl Map {
    /// The map of the ground of `world`, from where its person stands, in cells of `side` metres. It
    /// keeps `room` metres between a person and what stands beside them.
    pub fn new(world: &World, side: f64, room: f32) -> Self {
        /// The side of the tiles that each know what stands near, in metres.
        const TILE: f64 = 4.0;
        let (ground, bounds) = one::<Bounds>(world);
        let ground = world.global_transform(ground).expect("a place").translation;
        let (body, walker) = person(world).expect("a person");
        let walker = Person {
            radius: walker.radius + room,
            ..walker
        };
        let half = DVec2::new(bounds.half_x.into(), bounds.half_z.into());
        let all = obstacles(world);
        let mut near: HashMap<(i32, i32), Vec<Obstacle>> = HashMap::new();
        let start = world.global_transform(body).expect("a place").translation;
        let mut map = Self {
            side,
            places: Vec::new(),
            from: Vec::new(),
            cells: HashMap::new(),
        };
        let mut known = HashMap::new();
        let mut next = VecDeque::new();
        let here = map.cell(DVec2::new(start.x, start.z));
        map.add(&mut known, &mut next, here, start.y);
        while let Some((here, from)) = next.pop_front() {
            for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let to = (here.0 + x, here.1 + z);
                let at = map.middle(to);
                let away = (at - DVec2::new(ground.x, ground.z)).abs() + f64::from(walker.radius);
                if away.x > half.x || away.y > half.y {
                    continue;
                }
                let tile = (at / TILE).floor();
                let near = near
                    .entry((tile.x as i32, tile.y as i32))
                    .or_insert_with(|| {
                        let at = (tile + 0.5) * TILE;
                        let around = TILE * 0.75 + f64::from(walker.radius);
                        let mut near = all.clone();
                        near.retain(|obstacle| obstacle.is_near(at, around));
                        near
                    });
                let stands = ground_height(world, at).expect("a ground");
                if let Some(stands) = step_to(&walker, near, stands, at, map.places[from].y) {
                    let place = map.add(&mut known, &mut next, to, stands);
                    map.from[place].push(from);
                }
            }
        }
        map
    }

    fn cell(&self, at: DVec2) -> (i32, i32) {
        let cell = (at / self.side).floor();
        (cell.x as i32, cell.y as i32)
    }

    fn middle(&self, cell: (i32, i32)) -> DVec2 {
        (DVec2::new(cell.0.into(), cell.1.into()) + 0.5) * self.side
    }

    /// The places at the height of `place` in the four cells that touch its own by a corner.
    pub fn askew_of(&self, place: usize) -> impl Iterator<Item = usize> {
        let at = self.places[place];
        let (x, z) = self.cell(DVec2::new(at.x, at.z));
        [(-1, -1), (-1, 1), (1, -1), (1, 1)]
            .into_iter()
            .filter_map(move |(to_x, to_z)| self.cells.get(&(x + to_x, z + to_z)))
            .flatten()
            .copied()
            .filter(move |&beside| (self.places[beside].y - at.y).abs() < 1.0 / LEVELS)
    }

    /// The place of `cell` at the height `stands`, new if nothing led there yet.
    fn add(
        &mut self,
        known: &mut HashMap<((i32, i32), i32), usize>,
        next: &mut VecDeque<((i32, i32), usize)>,
        cell: (i32, i32),
        stands: f64,
    ) -> usize {
        let level = (stands * LEVELS).round() as i32;
        *known.entry((cell, level)).or_insert_with(|| {
            let place = self.places.len();
            let at = self.middle(cell);
            self.places.push(DVec3::new(at.x, stands, at.y));
            self.from.push(Vec::new());
            self.cells.entry(cell).or_default().push(place);
            next.push_back((cell, place));
            place
        })
    }

    /// The places where a person has no room in `world`, among those within `far` metres of `at`.
    pub fn barred(&self, world: &World, at: DVec3, far: f64) -> HashSet<usize> {
        let (_, walker) = person(world).expect("a person");
        let middle = DVec2::new(at.x, at.z);
        let near = obstacles_near(world, middle, far + f64::from(walker.radius));
        let has_room =
            |to: &DVec3| step_to(&walker, &near, f64::MIN, DVec2::new(to.x, to.z), to.y).is_some();
        (self.places.iter().enumerate())
            .filter(|(_, to)| (DVec2::new(to.x, to.z) - middle).length() <= far)
            .filter(|(_, to)| !has_room(to))
            .map(|(place, _)| place)
            .collect()
    }

    /// The places from which the person of `world`, once there, is offered to use `thing`; three at
    /// most.
    pub fn offered(&self, world: &mut World, thing: Entity) -> Vec<usize> {
        let (body, walker) = person(world).expect("a person");
        let at = world.global_transform(thing).expect("a place").translation;
        let reach = f64::from(walker.reach);
        let mut near: Vec<(f64, usize)> = (self.places.iter().enumerate())
            .map(|(place, to)| (DVec2::new(to.x - at.x, to.z - at.z).length(), place))
            .filter(|(away, _)| *away <= reach)
            .collect();
        near.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        let offers = near.into_iter().filter(|&(_, place)| {
            let mut stands = world.get_mut::<Transform>(body).expect("a place");
            stands.translation = self.places[place];
            world.update_transforms();
            within_reach(world).is_some_and(|(offered, _)| offered == thing)
        });
        offers.take(3).map(|(_, place)| place).collect()
    }

    /// The steps from each place to the nearest of `ends`; none from where no way leads there.
    pub fn steps_to(&self, ends: &[usize]) -> Vec<Option<u32>> {
        self.steps_around(ends, &HashSet::new())
    }

    /// The [`Self::steps_to`] `ends` that go through none of the places of `barred`.
    pub fn steps_around(&self, ends: &[usize], barred: &HashSet<usize>) -> Vec<Option<u32>> {
        let mut steps = vec![None; self.places.len()];
        let mut next: VecDeque<usize> = ends.iter().copied().collect();
        for &end in ends {
            steps[end] = Some(0);
        }
        while let Some(place) = next.pop_front() {
            for &before in &self.from[place] {
                if steps[before].is_none() && !barred.contains(&before) {
                    steps[before] = steps[place].map(|steps| steps + 1);
                    next.push_back(before);
                }
            }
        }
        steps
    }

    /// Among the places within `far` cells of `at`, on its floor, the one with the fewest `steps`
    /// left.
    pub fn onward(&self, steps: &[Option<u32>], at: DVec3, far: i32) -> Option<DVec3> {
        let here = self.cell(DVec2::new(at.x, at.z));
        let around = (-far..=far).flat_map(|x| (-far..=far).map(move |z| (x, z)));
        around
            .filter_map(|(x, z)| self.cells.get(&(here.0 + x, here.1 + z)))
            .flatten()
            .filter(|&&place| (self.places[place].y - at.y).abs() < 0.5)
            .filter_map(|&place| Some((steps[place]?, place)))
            .min()
            .map(|(_, place)| self.places[place])
    }
}
