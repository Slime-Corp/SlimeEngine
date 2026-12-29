//! A world, or a subtree of it, written back as a scene file, its placements kept as placements
//! (`docs/adr/0092-a-world-written-back-as-a-scene.md`).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};

use slime_assets::AssetId;
use slime_reflect::{Problem, Reflect, ReflectError, Value};
use slime_serialize::{Composer, References};

use crate::components::{Name, Unsaved};
use crate::document::{ADDED, CHANGED, DocumentError, REMOVED, SetAside};
use crate::entity::Entity;
use crate::identity::PersistentId;
use crate::library::{
    AssetName, MAX_ENTITIES, MAX_NESTING, MAX_SCENE_SIZE, NO_RECORD, Placement, Record, Resolved,
    ResolvedScene, entity_count,
};
use crate::parts::{OWN, SpawnedPart};
use crate::scene_file::{
    ASSETS, COMPONENTS, COMPONENTS_REMOVED, ENTITIES, ENTITIES_REMOVED, FORMER, ID, LAYOUT,
    LAYOUT_VERSION, MAX_ID, PARENT, PARTS, PATH, PREFAB, ROOT, ROOT_NAME, SCENE, VERSIONS,
    for_each_entity, valid_id,
};
use crate::scene_upgrade::HEADED;
use crate::transform::Transform;
use crate::world::{Identity, SpawnedScene, World};

/// A scene file written from a world ([`World::write_scene`]), and what it could not hold.
#[derive(Debug)]
pub struct Written {
    /// The scene file's text.
    pub text: String,
    /// The texts of the level's parts, the other files that hold its entities, in the order in
    /// which its file names them; none for a scene of one file.
    pub parts: Vec<WrittenPart>,
    /// What the file could not hold as the world has it, each with its entity and why: an entity of
    /// another scene, or one that a key names ([`World::spawn_keyed`]), left out, with its
    /// descendants; an entity created outside a scene that holds [`Unsaved`], or is under
    /// an entity that does, left out; the place, or the order among its siblings, of an entity of a
    /// placement, which a scene file cannot say; a placement under an entity of its own, written
    /// under the root; an entity whose place in its prefab is removed; an
    /// override that no longer fits its prefab and whose value changed since; an entity whose ID a
    /// file cannot hold, written under another; a root without a `Name` or a `Transform`, which
    /// spawning gives it; a former identity that another entity has now; and an entity out of the
    /// subtree that a value refers to, written `""`.
    pub left_out: Vec<SetAside>,
}

/// A part of a level written from a world ([`Written::parts`]).
#[derive(Debug)]
pub struct WrittenPart {
    /// The asset ID of its scene file.
    pub scene: AssetId,
    /// The scene file's text.
    pub text: String,
}

/// An entity that a scene file written from a world holds a record of.
struct Entry {
    /// The file that holds it: 0 for the scene's own, then its parts', in their order.
    file: usize,
    entity: Entity,
    /// Its ID in the file.
    id: String,
    /// What it places, if it is a placement's root.
    placement: Option<std::sync::Arc<Placement>>,
    /// The entity that its record names as its parent, `None` for the root.
    parent: Option<Entity>,
}

/// Where the files of a scene hold an entity.
#[derive(Clone, Copy)]
struct Held {
    /// The file, as [`Entry::file`].
    file: usize,
    /// The parent that its record names, `None` for the root.
    parent: Option<Entity>,
}

/// A place among the records of a file: that of a record of the file read, then 0 for it, or for
/// one that comes after it, how far the hierarchy's walk had gone.
type Rank = (usize, usize);

/// Where the files read held an entry, among their records.
#[derive(Clone, Copy)]
struct Place {
    /// Its own place, in the file that holds it now.
    own: Option<usize>,
    /// That of the entry of its file that a walk met last before it.
    met: Option<usize>,
}

/// The overrides of a placement being written, by the paths of their entities from it, `.` for
/// itself, in the order of those paths and of the components' names.
#[derive(Default)]
struct Sections {
    changed: BTreeMap<(String, String), Value>,
    added: BTreeMap<(String, String), Value>,
    removed: BTreeSet<String>,
    removed_components: BTreeMap<String, BTreeSet<String>>,
}

/// The identities that an entry's entities had before, by their paths from it, `.` for itself.
type Former = Vec<(String, Vec<String>)>;

/// A file of a scene being written: the scene's own, or a part's.
struct LevelFile<'a> {
    /// The scene's root, whose components its own file holds.
    root: Option<Entity>,
    /// The parts that the scene's own file names.
    parts: &'a [SpawnedPart],
    /// The table of assets of the file that the scene was read from.
    assets: &'a [AssetName],
    /// Those of every file of the scene, which name what moved from one to another.
    others: &'a [&'a [AssetName]],
    /// Its entities, with the overrides of its placements and the identities they had before.
    entries: Vec<(&'a Entry, &'a Sections, &'a Former)>,
    /// The components of the root and of the entities that the scene makes.
    held: &'a HashMap<Entity, Vec<(String, Value)>>,
}

/// Names the entities of a scene file being written by their paths from its root, and its assets
/// by the short names of its table; writing only.
struct WriteNames {
    /// The path of each entity that the file holds, by the bits of its handle.
    paths: HashMap<u64, String>,
    /// The short name of each asset of the file's table, by its ID.
    assets: HashMap<u128, String>,
    /// The entities that values refer to and that the file does not hold, by their bits.
    outside: RefCell<BTreeSet<u64>>,
}

impl References for WriteNames {
    /// An entity that the file does not hold is no entity, `""`.
    fn name(&self, entity: u64) -> Option<String> {
        if entity == Entity::NONE.to_bits() {
            return Some(String::new());
        }
        Some(match self.paths.get(&entity) {
            Some(path) => path.clone(),
            None => {
                self.outside.borrow_mut().insert(entity);
                String::new()
            }
        })
    }

    fn entity(&self, _: &str) -> Option<u64> {
        None
    }

    fn asset_name(&self, id: u128) -> Option<String> {
        self.assets.get(&id).cloned()
    }

    fn asset(&self, _: &str) -> Option<u128> {
        None
    }
}

/// The most bytes of a name that an ID takes: what follows them, [`free_id`]'s, fits in an ID.
const LONGEST_BASE: usize = MAX_ID - 1 - LONGEST_SUFFIX;

/// What an ID that the world gives an entity of a scene file starts with: `name` with `/` replaced
/// by `-` and trimmed, its start if it is too long, or `entity` if it is still not an ID that a file can hold, or there is no
/// name.
pub(crate) fn id_base(name: Option<&str>) -> String {
    name.map(|name| name[..name.floor_char_boundary(LONGEST_BASE)].replace('/', "-"))
        .map(|name| name.trim().to_owned())
        .filter(|name| valid_id(name).is_ok())
        .unwrap_or_else(|| "entity".to_owned())
}

/// `base`, `-` and six random letters or digits, `torch-k3f9x2`, so that two people who each add a
/// thousand entities of one name to a level draw one ID twice once in some thousands of times: the
/// first drawn that `free` accepts, `salt`, the slot of the entity named, making the draws of a
/// file's entities differ. A base whose IDs of six are mostly taken gets longer ones, so that a free
/// one is always found.
pub(crate) fn free_id<T>(
    random: &RandomState,
    base: &str,
    salt: u32,
    free: impl Fn(String) -> Option<T>,
) -> T {
    (0_u64..)
        .find_map(|attempt| {
            let longer = usize::try_from(attempt / DRAWS).unwrap_or(LONGEST_SUFFIX);
            let length = SUFFIX.saturating_add(longer).min(LONGEST_SUFFIX);
            let mut bits = random.hash_one((salt, attempt));
            let letters: String = (0..length)
                .map(|_| {
                    let digit = (bits % 36) as u32;
                    bits /= 36;
                    char::from_digit(digit, 36).expect("a digit below 36")
                })
                .collect();
            free(format!("{base}-{letters}"))
        })
        .expect("an ID is free among 36¹² for each name")
}

/// How many letters or digits end an ID that [`free_id`] makes, after a dash, but for a base that
/// too many entities share.
const SUFFIX: usize = 6;

/// How many ended one before 0.7, which files written then hold.
const EARLIER_SUFFIX: usize = 4;

/// The most letters or digits that end an ID: what the 64 bits of a draw give.
const LONGEST_SUFFIX: usize = 12;

/// How many draws of one length are tried before a longer one.
const DRAWS: u64 = 32;

/// `id` without the dash and the letters and digits that [`free_id`] ends an ID with, so that a
/// copy of a copy does not grow a suffix at each copy: those whose letters hold a digit, which
/// most of its suffixes do, and few words, so that `stone-wall` keeps its last word.
pub(crate) fn unsuffixed(id: &str) -> &str {
    match id.rsplit_once('-') {
        Some((base, suffix))
            if !base.is_empty()
                && [SUFFIX, EARLIER_SUFFIX].contains(&suffix.len())
                && suffix
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                && suffix.chars().any(|c| c.is_ascii_digit()) =>
        {
            base
        }
        _ => id,
    }
}

/// The entity of a [`SetAside`] report: its persistent identity, or its handle if it has none.
fn reported(world: &World, entity: Entity) -> String {
    world
        .persistent_id(entity)
        .map_or_else(|| format!("{entity:?}"), |id| id.to_string())
}

impl World {
    /// The subtree of `root` written as a scene file (`docs/adr/0089-scenes-and-prefabs.md`): a file
    /// that spawned under `root`'s key gives the same world, its placements kept as placements, and
    /// that the same world writes in the same bytes.
    ///
    /// The file is of the layout that [`SceneLibrary`](crate::SceneLibrary) describes.
    ///
    /// - The root's components are the file's root's: its `Name` left out when it is the last ID of
    ///   its identity, which spawning gives it back, and its `Transform` when it is the identity. A
    ///   root created outside a scene writes its `Name`: the file spawned under that name gives it
    ///   back, and the world spawned so writes the file without it.
    /// - Each entity of the subtree that the scene of `root` holds, `zone/door` under `zone`, is a
    ///   record of the file under its ID, with its parent and its components, whole; an entity of
    ///   another scene, or one that a key names ([`World::spawn_keyed`]), which a file cannot name,
    ///   is left out, with its descendants, and reported; each one
    ///   created outside a scene, and each whose ID a file cannot hold, such as a glTF node without
    ///   a name of its own, `#3`, is a record under an ID that the world gives it: its `Name`, or its
    ///   prefab's name for a placement, or `entity`, and six random letters or digits,
    ///   `torch-k3f9x2`, unique in the scene, which the world keeps and gives again while it is free.
    /// - Records keep the order of the file read, but for as few as the order of the children of an
    ///   entity asks to move, and those put under a placement, which come after it; one that moves, or
    ///   is new, comes after its sibling before it, or its parent. A change to an entity so changes
    ///   the lines of no other.
    /// - A level of several files is written in as many ([`Written::parts`]): each entity goes to
    ///   its parent's, and each child of the root to its own ([`World::file_of`]). A file cannot
    ///   say the order between the root's children of two files: those of the scene's own file come
    ///   first, then each part's, when they are read again.
    /// - The identities that an entity had before are kept, as the files say them, but for one that
    ///   another entity has now, reported.
    /// - Each placement is a record that names its prefab, with what differs from it: values as
    ///   parts, components added and removed, entities removed. The overrides that the scene that
    ///   placed it wrote are kept: one that holds the prefab's value still, and one set aside, whose
    ///   entity or component the prefab no longer has, or that no longer fits it, while the value
    ///   is the prefab's; one whose entity or component the world removed since is not.
    /// - A component that its entity marks driven ([`Driven`](crate::Driven)) is written as its
    ///   author wrote it, never its value of the moment: as the scene's record of the entity holds
    ///   it, or for a placement as the prefab gives it, with the override that the scene wrote for
    ///   it, if it wrote one. One that no author wrote, on an entity created outside scenes or added
    ///   to one, is written as it is.
    /// - [`Unsaved`], which leaves an entity out of saves, is written as any other component, for
    ///   the root, the scene's entities and its placements' alike. Entities created outside scenes
    ///   that hold it, or that are under an entity other than the root that holds it, are left
    ///   out, with their descendants, and reported: what a run creates and does not save. Fields
    ///   marked transient, and fields that hold their defaults, are left out.
    /// - References to entities are paths from the root, `.` the root itself; one to an entity that
    ///   the file does not hold is `""`, no entity, and reported if it is alive. Assets are named by
    ///   the short names of a table: those of the file that the scene was spawned from, else a
    ///   prefab's name, `lamp`, or `lamp-` and the start of its ID when another asset has it, else
    ///   `asset-` and that start.
    ///
    /// What the file cannot hold as the world has it is reported ([`Written::left_out`]). Entities
    /// created outside scenes keep their identities, `created/<number>`: the file gives them their
    /// IDs when it is spawned under the scene's key, which the world remembers and its saves say,
    /// so that a run carried into the file cooked again finds each there, once ([`World::carry`]).
    /// The comments of the file that the scene was read from are not kept.
    ///
    /// The cost is linear in the entities of the subtree, but that each entity created outside
    /// scenes looks for [`Unsaved`] among its ancestors below the root. Measured in a release build
    /// on a Ryzen 7 7800X3D: a world of a thousand placements of a prefab of 10 entities, 11 001
    /// entities, is written in 0.07 s; of a prefab of 100 entities, 101 001 entities, in 0.52 s,
    /// both files 163 kB, the prefab's entities placed, not copied; 10 000 entities created outside
    /// scenes, in 0.03 s, 568 kB; 80 000, in 0.38 s, 4.7 MB.
    ///
    /// ```
    /// use slime_assets::AssetId;
    /// use slime_world::{Name, SceneLibrary, World};
    ///
    /// let mut scenes = SceneLibrary::new();
    /// scenes.insert_file(AssetId::from_u128(1), "yard", "[entities.well.components]\nName = \"well\"\n");
    /// let mut world = World::new();
    /// let scene = scenes.resolve(world.registry(), AssetId::from_u128(1)).expect("a scene");
    /// let yard = world.spawn_scene("yard", &scene).expect("spawned");
    /// let bucket = world.spawn();
    /// world.insert(bucket, Name("bucket".to_owned()));
    /// world.set_parent(bucket, Some(yard)).expect("both are alive");
    /// let written = world.write_scene(yard).expect("written");
    /// assert!(written.text.contains("Name = \"well\""));
    /// assert!(written.text.contains("Name = \"bucket\""));
    /// assert_eq!(world.write_scene(yard).expect("written").text, written.text);
    /// ```
    ///
    /// # Errors
    ///
    /// [`DocumentError::NotARoot`] if `root` is not alive, has no identity, is a placement, or is an
    /// entity of one, which the scene that places it writes; [`DocumentError::Write`] if a value
    /// cannot be written, the file would be larger or deeper than a reader reads, or the scene would
    /// not be resolved: larger than [`MAX_ENTITIES`] or [`MAX_SCENE_SIZE`], its placements nested
    /// deeper than [`MAX_NESTING`], or one of them the scene itself or a part of it.
    pub fn write_scene(&mut self, root: Entity) -> Result<Written, DocumentError> {
        let namespace = self.namespace_of(root)?;
        let mut left_out = Vec::new();
        let walked = self.walk(root, namespace.as_deref(), &mut left_out);
        self.give_ids(&walked, namespace.as_deref(), &mut left_out);
        if let Some(key) = namespace.as_deref() {
            for &entity in &walked {
                if matches!(
                    self.nodes[entity.index() as usize].identity,
                    Identity::Created(_)
                ) {
                    let id = PersistentId::new([key, &self.file_id(entity)]);
                    self.nodes[entity.index() as usize].written_as = Some(id);
                }
            }
        }
        let held = self.held_in(root, namespace.as_deref(), &walked, &mut left_out);
        let entries: Vec<Entry> = walked
            .into_iter()
            .zip(held)
            .map(|(entity, held)| Entry {
                file: held.file,
                entity,
                id: self.file_id(entity),
                placement: self.nodes[entity.index() as usize].placement.clone(),
                parent: held.parent,
            })
            .collect();
        let entries = self.in_file_order(root, namespace.as_deref(), entries);
        self.can_place(root, namespace.as_deref(), &entries)?;
        let placed = entries.iter().map(|entry| {
            let placement = entry.placement.as_deref();
            (entry.id.as_str(), placement.map(|placed| &placed.prefab))
        });
        if entity_count(placed).is_none() {
            return Err(DocumentError::Write(ReflectError::new(Problem::Invalid(
                format!(
                    "the scene would hold more than {MAX_ENTITIES} entities, or take more than \
                     {MAX_SCENE_SIZE} bytes, its placements' counted, past which it is not opened \
                     again"
                ),
            ))));
        }
        self.compose(root, namespace.as_deref(), &entries, left_out)
    }

    /// The root of the outermost placement that `entity` belongs to, if it belongs to one: the
    /// placement whose prefab a scene file written from the world compares it with
    /// ([`World::write_scene`]). A placement's root belongs to itself, unless a placement holds
    /// it.
    pub fn placement_root(&self, entity: Entity) -> Option<Entity> {
        let id = self.persistent_id(entity)?;
        let parts = id.parts();
        (2..=parts.len()).find_map(|length| {
            let root = self.find(&PersistentId::new(
                parts[..length].iter().map(String::as_str),
            ))?;
            self.nodes[root.index() as usize]
                .placement
                .is_some()
                .then_some(root)
        })
    }

    /// Whether the value of `entity`'s component named `component` differs from the one that the
    /// prefab of its outermost placement gives it ([`World::placement_root`]), floats by their
    /// bits: what an inspector marks as overridden. `true` if the prefab gives it no such component;
    /// `None` if the entity belongs to no placement, or holds no such component.
    pub fn differs_from_prefab(&self, entity: Entity, component: &str) -> Option<bool> {
        let root = self.placement_root(entity)?;
        let placement = self.nodes[root.index() as usize].placement.as_deref()?;
        let value = self.component_value(entity, component)?;
        let root_id = self.persistent_id(root)?;
        let id = self.persistent_id(entity)?;
        let inner = &id.parts()[root_id.parts().len()..];
        let placed = self.placed(root, placement);
        let entities: Vec<Option<Entity>> = placed.iter().map(|(_, entity)| *entity).collect();
        let index = placed.iter().position(|(record, _)| record.path == inner)?;
        let name = self.registry.get(component)?.info().name.clone();
        let Some(expected) = expected(
            placed[index].0,
            index,
            Some(&self.file_id(root)),
            &entities,
            &name,
        ) else {
            return Some(true);
        };
        Some(matches!(
            self.registry.difference(&name, &expected, &value, false),
            Ok(Some(_))
        ))
    }

    /// The key of the scene whose entities a file written from `root` holds, or none for an entity
    /// created outside a scene.
    fn namespace_of(&self, root: Entity) -> Result<Option<String>, DocumentError> {
        let refused = |reason: &str| DocumentError::NotARoot {
            entity: self
                .persistent_id(root)
                .map_or_else(|| format!("{root:?}"), |id| format!("`{id}`")),
            reason: reason.to_owned(),
        };
        if !self.contains(root) {
            return Err(refused("it is not alive"));
        }
        let node = &self.nodes[root.index() as usize];
        if node.placement.is_some() {
            return Err(refused(
                "it is a placement, which the scene that places it writes",
            ));
        }
        match &node.identity {
            Identity::Created(_) => Ok(None),
            Identity::Scene(id) if id.parts().len() <= 2 => Ok(Some(id.parts()[0].clone())),
            Identity::Scene(_) => Err(refused(
                "it is an entity of a placement, which the scene that places it writes",
            )),
            Identity::None => Err(refused("it has no identity")),
        }
    }

    /// The entities of the subtree of `root` that the file holds records of, in the order of a walk
    /// of the hierarchy, children in their order: those of the scene `namespace` that its file
    /// makes or places, and those created outside a scene. The entities of a placement of the
    /// subtree are its prefab's, wherever they are; those of another scene, and those created outside
    /// a scene that a save of the subtree would leave out ([`World::left_unsaved`]), are left out,
    /// with their descendants, and reported.
    fn walk(
        &self,
        root: Entity,
        namespace: Option<&str>,
        left_out: &mut Vec<SetAside>,
    ) -> Vec<Entity> {
        // The placements of the subtree first, so that an entity of one moved before it is known.
        let mut placements: HashSet<Vec<String>> = HashSet::new();
        let mut next: Vec<Entity> = self.children(root).collect();
        while let Some(entity) = next.pop() {
            if self.nodes[entity.index() as usize].placement.is_some()
                && let Some(id) = self.persistent_id(entity)
            {
                placements.insert(id.parts().to_vec());
            }
            next.extend(self.children(entity));
        }
        let mut entries = Vec::new();
        let mut next: Vec<Entity> = self.children(root).rev().collect();
        while let Some(entity) = next.pop() {
            if self.left_unsaved(root, entity) {
                left_out.push(SetAside {
                    entity: reported(self, entity),
                    component: None,
                    reason: "created outside a scene, and Unsaved holds it or an entity above it: \
                             left out, with its descendants"
                        .to_owned(),
                });
                continue;
            }
            let node = &self.nodes[entity.index() as usize];
            let inside = match &node.identity {
                Identity::Scene(id) => {
                    (2..id.parts().len()).any(|length| placements.contains(&id.parts()[..length]))
                }
                _ => false,
            };
            if !inside {
                let ours = match &node.identity {
                    Identity::Created(_) => true,
                    Identity::Scene(id) => {
                        id.parts().len() == 2 && Some(id.parts()[0].as_str()) == namespace
                    }
                    Identity::None => false,
                };
                if !ours {
                    let reason = match &node.identity {
                        // One part, as the root of a scene spawned under a key has too.
                        Identity::Scene(id)
                            if id.parts().len() == 1
                                && !self.scenes.contains_key(&id.parts()[0]) =>
                        {
                            "a key names it (`World::spawn_keyed`), which a scene file does not \
                             hold: left out, with its descendants"
                        }
                        _ => {
                            "it belongs to another scene than the one written, or to a placement \
                             out of it: left out, with its descendants"
                        }
                    };
                    left_out.push(SetAside {
                        entity: reported(self, entity),
                        component: None,
                        reason: reason.to_owned(),
                    });
                    continue;
                }
                entries.push(entity);
            }
            next.extend(self.children(entity).rev());
        }
        entries
    }

    /// Gives an ID of the file to each entity of `entries` that has none it can keep: one created
    /// outside a scene, and one of the scene whose ID a file cannot hold, which is reported. The ID
    /// is its name, or its prefab's name for a placement, or `entity`, and random letters or digits
    /// ([`free_id`]), unique in the file and in the scene `namespace`; one that the world gave before is
    /// kept while it is free.
    fn give_ids(
        &mut self,
        entries: &[Entity],
        namespace: Option<&str>,
        left_out: &mut Vec<SetAside>,
    ) {
        // The IDs of the scene's entities come first: their identities hold them.
        let mut taken: HashSet<String> = HashSet::new();
        let mut needing = Vec::new();
        for &entity in entries {
            let node = &self.nodes[entity.index() as usize];
            if let (None, Identity::Scene(id)) = (&node.written_id, &node.identity) {
                let own = id.parts().last().cloned().unwrap_or_default();
                if valid_id(&own).is_ok() && taken.insert(own) {
                    continue;
                }
            }
            needing.push(entity);
        }
        let random = RandomState::new();
        for entity in needing {
            let free = |world: &World, taken: &HashSet<String>, id: &str| {
                !taken.contains(id)
                    && namespace.is_none_or(|key| {
                        world
                            .identities
                            .get(&PersistentId::new([key, id]))
                            .is_none_or(|&other| other == entity)
                    })
            };
            if let Some(id) = &self.nodes[entity.index() as usize].written_id
                && free(self, &taken, id)
            {
                taken.insert(id.to_string());
                continue;
            }
            let node = &self.nodes[entity.index() as usize];
            let name = self.get::<Name>(entity).map(|Name(name)| name.as_str());
            let prefab = node
                .placement
                .as_ref()
                .map(|placement| placement.prefab.name());
            let base = id_base(name.or(prefab));
            let id = free_id(&random, &base, entity.index(), |id| {
                free(self, &taken, &id).then_some(id)
            });
            if let Identity::Scene(own) = &node.identity {
                left_out.push(SetAside {
                    entity: own.to_string(),
                    component: None,
                    reason: format!(
                        "a scene file cannot hold its ID: written as `{id}`, which names it when \
                         the file is spawned"
                    ),
                });
            }
            taken.insert(id.clone());
            self.nodes[entity.index() as usize].written_id = Some(id.into_boxed_str());
        }
    }

    /// The scene spawned under `namespace`, if `root` is its root: what is written from another
    /// entity, a prefab made of a part of a level, is a file of its own.
    fn level_of(&self, root: Entity, namespace: Option<&str>) -> Option<&SpawnedScene> {
        let own = matches!(
            &self.nodes[root.index() as usize].identity,
            Identity::Scene(id) if id.parts().len() == 1
        );
        let level = self.scenes.get(namespace?)?;
        own.then_some(level)
    }

    /// Where the files of the scene `namespace` hold each of `walked`, the entities of its records,
    /// in the order of a walk from `root`: in the file of its parent, whichever held it before,
    /// that of the placement for a parent within one; under the root, in its own
    /// ([`World::file_of`]). A placement that would be under an entity of its own, moved out of it
    /// and written in its place, is put under the root, and reported.
    fn held_in(
        &self,
        root: Entity,
        namespace: Option<&str>,
        walked: &[Entity],
        left_out: &mut Vec<SetAside>,
    ) -> Vec<Held> {
        let level = self.level_of(root, namespace);
        let records: HashSet<Entity> = walked.iter().copied().collect();
        // The record that a parent is of: itself, or its placement.
        let record_of = |parent: Entity| {
            Some(parent)
                .filter(|parent| records.contains(parent))
                .or_else(|| self.placement_root(parent))
                .filter(|holder| records.contains(holder))
        };
        let mut held: HashMap<Entity, Held> = HashMap::with_capacity(walked.len());
        for &entity in walked {
            // From the entity up to a record whose file is known, then back down to it.
            let mut above = Vec::new();
            let mut on_the_way = HashSet::new();
            let mut next = Some(entity);
            let mut file = None;
            while let Some(at) = next {
                if let Some(known) = held.get(&at) {
                    file = Some(known.file);
                    break;
                }
                on_the_way.insert(at);
                let parent = self.parent(at).filter(|&parent| parent != root);
                let holder = parent.and_then(record_of);
                if holder.is_some_and(|holder| on_the_way.contains(&holder)) {
                    left_out.push(SetAside {
                        entity: reported(self, at),
                        component: None,
                        reason: "it is under an entity that its own placement holds, or that is \
                                 under it in the file: written under the root"
                            .to_owned(),
                    });
                    above.push((at, None));
                    break;
                }
                above.push((at, parent));
                next = holder;
            }
            for (at, parent) in above.into_iter().rev() {
                let file = *file.get_or_insert_with(|| {
                    let number = level.map_or(OWN, |_| self.nodes[at.index() as usize].file);
                    number as usize
                });
                held.insert(at, Held { file, parent });
            }
        }
        walked.iter().map(|entity| held[entity]).collect()
    }

    /// Refuses a file that no library would resolve: one whose placements nest too deep, that places
    /// the scene itself, or that places a part of the level.
    fn can_place(
        &self,
        root: Entity,
        namespace: Option<&str>,
        entries: &[Entry],
    ) -> Result<(), DocumentError> {
        let level = self.level_of(root, namespace);
        let refused = |entry: &Entry, reason: &str| {
            Err(DocumentError::Write(ReflectError::new(Problem::Invalid(
                format!(
                    "`{}` {reason}: the scene would not be opened again",
                    entry.id
                ),
            ))))
        };
        let mut seen = HashSet::new();
        for entry in entries {
            let Some(placement) = &entry.placement else {
                continue;
            };
            if placement.prefab.0.depth >= MAX_NESTING {
                return refused(entry, "nests more scenes than one may");
            }
            let Some(level) = level else {
                continue;
            };
            let prefab = placement.prefab.id();
            if (level.parts.iter()).any(|part| !part.gone && part.file.scene == prefab) {
                return refused(entry, "places a part of the level");
            }
            if places(&placement.prefab, level.scene.id(), &mut seen) {
                return refused(entry, "places the scene that holds it");
            }
        }
        Ok(())
    }

    /// `entries`, given in the order of a walk from `root`, in the order that their files hold them:
    /// that of the files that the scene `namespace` was spawned from, but for as few as the order of
    /// an entity's children asks to move. One that moves, or is new, comes after the one that the
    /// walk meets before it, where the order of its siblings allows it. What is under a placement
    /// comes after it, as a reader puts the children of the file after those of the prefab. An entity
    /// that changes, or moves, so moves the lines of no other.
    fn in_file_order(
        &self,
        root: Entity,
        namespace: Option<&str>,
        entries: Vec<Entry>,
    ) -> Vec<Entry> {
        let Some(scene) = namespace.and_then(|key| Some(&self.scenes.get(key)?.scene.0)) else {
            return entries;
        };
        // The place of each record of the files read, from 1, and the file that it was in.
        let read: HashMap<&str, (usize, usize)> = scene
            .records
            .iter()
            .filter(|record| record.path.len() == 1)
            .enumerate()
            .map(|(order, record)| {
                let id = record.path[0].as_str();
                let part = scene.entries.get(id).and_then(|facts| facts.part);
                (id, (order + 1, part.map_or(0, |part| part + 1)))
            })
            .collect();
        let own = self.level_of(root, namespace).is_some();
        let mut last_met: HashMap<usize, usize> = HashMap::new();
        let places: Vec<Place> = entries
            .iter()
            .map(|entry| {
                let met = last_met.get(&entry.file).copied();
                let read = read.get(entry.id.as_str());
                let read = read.filter(|(_, file)| !own || *file == entry.file);
                let own = read.map(|&(order, _)| order);
                if let Some(order) = own {
                    last_met.insert(entry.file, order);
                }
                Place { own, met }
            })
            .collect();
        // The siblings that one file holds, by their parent, in the order of the walk, a parent's
        // before those of its children.
        let mut families: Vec<Vec<usize>> = Vec::new();
        let mut family_of: HashMap<(Option<Entity>, usize), usize> = HashMap::new();
        let index_of: HashMap<Entity, usize> = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.entity, index))
            .collect();
        for (index, entry) in entries.iter().enumerate() {
            let family = *family_of
                .entry((entry.parent, entry.file))
                .or_insert_with(|| {
                    families.push(Vec::new());
                    families.len() - 1
                });
            families[family].push(index);
        }
        // The families under each record, its own children's and, for a placement, those of its
        // entities': a record is ranked before what it holds, which a walk may meet first.
        let mut under: HashMap<Option<usize>, Vec<usize>> = HashMap::new();
        for (family, members) in families.iter().enumerate() {
            let above = entries[members[0]].parent.and_then(|parent| {
                let holder = index_of.get(&parent).copied();
                holder.or_else(|| index_of.get(&self.placement_root(parent)?).copied())
            });
            under.entry(above).or_default().push(family);
        }
        let mut ranks: Vec<Option<Rank>> = vec![None; entries.len()];
        let mut next = vec![None];
        while let Some(above) = next.pop() {
            for family in under.remove(&above).unwrap_or_default() {
                let family = &families[family];
                next.extend(family.iter().map(|&index| Some(index)));
                rank_family(&entries, &places, family, above, &mut ranks);
            }
        }
        let mut entries: Vec<(Option<Rank>, Entry)> = ranks.into_iter().zip(entries).collect();
        entries.sort_by_key(|(rank, _)| *rank);
        entries.into_iter().map(|(_, entry)| entry).collect()
    }

    /// The ID of an entity that a scene file written from the world holds a record of: the ID that
    /// the world gave it, else the last of its identity.
    pub(crate) fn file_id(&self, entity: Entity) -> String {
        let node = &self.nodes[entity.index() as usize];
        match (&node.written_id, &node.identity) {
            (Some(id), _) => id.to_string(),
            (None, Identity::Scene(id)) => id.parts().last().cloned().unwrap_or_default(),
            (None, _) => String::new(),
        }
    }

    /// The scene file of `root` and of `entries`, the scene `namespace`'s, what it leaves out added
    /// to `left_out`.
    fn compose(
        &self,
        root: Entity,
        namespace: Option<&str>,
        entries: &[Entry],
        mut left_out: Vec<SetAside>,
    ) -> Result<Written, DocumentError> {
        let scene = namespace.and_then(|key| Some((key, &self.scenes.get(key)?.scene)));
        let mut paths: HashMap<u64, String> = HashMap::new();
        paths.insert(root.to_bits(), ROOT_NAME.to_owned());
        for entry in entries {
            paths.insert(entry.entity.to_bits(), entry.id.clone());
            if let Some(placement) = &entry.placement {
                for (record, entity) in self.placed(entry.entity, placement) {
                    if let Some(entity) = entity
                        && !record.path.is_empty()
                    {
                        paths.insert(
                            entity.to_bits(),
                            format!("{}/{}", entry.id, record.path.join("/")),
                        );
                    }
                }
            }
        }
        let mut overrides = Vec::with_capacity(entries.len());
        for entry in entries {
            overrides.push(match &entry.placement {
                Some(placement) => {
                    self.overrides_of(root, entry, placement, scene, &mut left_out)?
                }
                None => Sections::default(),
            });
        }
        for (component, missing) in [
            ("Name", self.get::<Name>(root).is_none()),
            ("Transform", self.get::<Transform>(root).is_none()),
        ] {
            if missing {
                left_out.push(SetAside {
                    entity: reported(self, root),
                    component: Some(component.to_owned()),
                    reason: "the root holds none, and spawning gives it one".to_owned(),
                });
            }
        }
        // The records of the scene of `root`, by their paths, which give the driven components as
        // their author wrote them.
        let records: HashMap<&[String], &Record> = scene
            .map(|(_, resolved)| {
                resolved
                    .0
                    .records
                    .iter()
                    .map(|record| (record.path.as_slice(), record))
                    .collect()
            })
            .unwrap_or_default();
        let held: HashMap<Entity, Vec<(String, Value)>> = std::iter::once(root)
            .chain(
                entries
                    .iter()
                    .filter(|entry| entry.placement.is_none())
                    .map(|entry| entry.entity),
            )
            .map(|entity| {
                let components = self.written_components(entity, entity == root, scene, &records);
                (entity, components)
            })
            .collect();
        let mut outside = BTreeSet::new();
        let level = self.level_of(root, namespace);
        let parts = level.map_or(&[][..], |level| level.parts.as_slice());
        // The own file's names the parts that commands added, too.
        let mut own = scene.map_or_else(Vec::new, |(_, resolved)| resolved.0.assets.clone());
        own.extend(parts.iter().filter_map(|part| part.asset.clone()));
        let read = namespace.and_then(|key| self.scenes.get(key));
        let read = read.into_iter().flat_map(|level| &level.parts);
        let tables: Vec<&[AssetName]> = std::iter::once(own.as_slice())
            .chain(read.map(|part| part.file.assets.as_slice()))
            .collect();
        let former = {
            let living: HashSet<&str> = paths.values().map(String::as_str).collect();
            let read = level.map(|level| &*level.scene.0);
            let of = |entry| self.identities_before(entry, read, &living, &mut left_out);
            entries.iter().map(of).collect::<Vec<Former>>()
        };
        let mut paths = Some(paths);
        let mut texts = Vec::with_capacity(parts.len() + 1);
        let mut held_by_one = 0;
        for file in 0..=parts.len() {
            if file > 0 && parts[file - 1].gone {
                continue;
            }
            held_by_one += entries.iter().filter(|entry| entry.file == file).count();
            let written = LevelFile {
                root: (file == 0).then_some(root),
                parts: if file == 0 { parts } else { &[] },
                assets: tables.get(file).copied().unwrap_or_default(),
                others: &tables,
                entries: entries
                    .iter()
                    .zip(overrides.iter().zip(&former))
                    .filter(|(entry, _)| entry.file == file)
                    .map(|(entry, (sections, former))| (entry, sections, former))
                    .collect(),
                held: &held,
            };
            let mut names = WriteNames {
                paths: paths.take().unwrap_or_default(),
                assets: HashMap::new(),
                outside: RefCell::new(std::mem::take(&mut outside)),
            };
            texts.push(self.file_text(&written, &mut names)?);
            outside = names.outside.take();
            paths = Some(names.paths);
        }
        if held_by_one != entries.len() {
            return Err(DocumentError::Write(ReflectError::new(Problem::Invalid(
                "an entity is in no file of the level: the level would lose it".to_owned(),
            ))));
        }
        for bits in outside {
            // A destroyed entity is no entity, as a save writes it: nothing to report.
            let Some(entity) = Entity::from_bits(bits) else {
                continue;
            };
            if !self.contains(entity) {
                continue;
            }
            let reason = if self.left_unsaved(root, entity) {
                "a value refers to it, which is left out with Unsaved: `\"\"`, no entity, there"
            } else {
                "a value refers to it, out of the subtree written: `\"\"`, no entity, there"
            };
            left_out.push(SetAside {
                entity: reported(self, entity),
                component: None,
                reason: reason.to_owned(),
            });
        }
        let mut texts = texts.into_iter();
        Ok(Written {
            text: texts.next().unwrap_or_default(),
            parts: parts
                .iter()
                .filter(|part| !part.gone)
                .zip(texts)
                .map(|(part, text)| WrittenPart {
                    scene: part.file.scene,
                    text,
                })
                .collect(),
            left_out,
        })
    }

    /// The identities that the entities of `entry` had before, as the file that it was read from says
    /// in `level`: but for one that an entity of the scene, whose paths are `living`, has now, which
    /// a reader would refuse. It is left out, and reported: a save names the entity that has it.
    fn identities_before(
        &self,
        entry: &Entry,
        level: Option<&Resolved>,
        living: &HashSet<&str>,
        left_out: &mut Vec<SetAside>,
    ) -> Former {
        let own = level.and_then(|level| Some(&level.entries.get(&entry.id)?.former));
        let own = own.map(|olds| (ROOT_NAME.to_owned(), olds));
        let placement = entry.placement.iter();
        // Those of a placement are paths from the level's root: another file's would mislead.
        let inside = placement
            .filter(|_| level.is_some())
            .flat_map(|placement| &placement.overrides.former);
        let mut former = Vec::new();
        for (path, olds) in own
            .into_iter()
            .chain(inside.map(|(inner, olds)| (inner.join("/"), olds)))
        {
            let (taken, kept): (Vec<String>, Vec<String>) = olds
                .iter()
                .cloned()
                .partition(|old| living.contains(old.as_str()));
            for old in taken {
                left_out.push(SetAside {
                    entity: reported(self, entry.entity),
                    component: None,
                    reason: format!(
                        "its former identity `{old}` is another entity's now: left out, and what \
                         names it names that one"
                    ),
                });
            }
            if !kept.is_empty() {
                former.push((path, kept));
            }
        }
        former
    }

    /// The text of `level`, one of a scene's files, whose entities `names` names, and is given the names
    /// of its assets.
    fn file_text(
        &self,
        level: &LevelFile<'_>,
        names: &mut WriteNames,
    ) -> Result<String, DocumentError> {
        // The assets that the file names: its parts, its prefabs, and those that its values hold.
        let mut used: Vec<AssetId> = Vec::new();
        let mut use_asset = |id: AssetId| {
            if !used.contains(&id) {
                used.push(id);
            }
        };
        let parts = || level.parts.iter().filter(|part| !part.gone);
        for part in parts() {
            use_asset(part.file.scene);
        }
        for (entry, ..) in &level.entries {
            if let Some(placement) = &entry.placement {
                use_asset(placement.prefab.id());
            }
        }
        let components = |entity: Entity| level.held.get(&entity).into_iter().flatten();
        for value in level
            .entries
            .iter()
            .flat_map(|(_, sections, _)| sections.changed.values().chain(sections.added.values()))
            .chain(
                level
                    .root
                    .into_iter()
                    .chain(level.entries.iter().map(|(entry, ..)| entry.entity))
                    .flat_map(components)
                    .map(|(_, value)| value),
            )
        {
            for_each_asset(value, &mut |id| use_asset(AssetId::from_u128(id)));
        }
        let mut table = asset_names(&used, level);
        table.sort_by(|a, b| a.0.cmp(&b.0));
        names.assets = table
            .iter()
            .map(|(name, id, _)| (id.as_u128(), name.clone()))
            .collect();
        let mut file = Composer::new(&self.registry)
            .naming(names)
            .without_transient()
            .without_defaults();
        for place in HEADED {
            file = file.with_headers(place);
        }
        let write = DocumentError::Write;
        let text = |text: String| ("String", Value::Text(text));
        let texts = |texts: &mut dyn Iterator<Item = &String>| {
            let texts = texts.map(|text| Value::Text(text.clone())).collect();
            ("Vec<String>", Value::List(texts))
        };
        let mut put =
            |place: &[&str], (ty, value): (&str, Value)| file.put(place, ty, &value).map_err(write);
        put(&[LAYOUT], ("u64", Value::UInt(LAYOUT_VERSION)))?;
        for (name, id, path) in &table {
            put(&[ASSETS, name, ID], text(id.to_string()))?;
            if let Some(path) = path {
                put(&[ASSETS, name, PATH], text(path.clone()))?;
            }
        }
        let asset = |id: AssetId| names.asset_name(id.as_u128()).unwrap_or_default();
        for part in parts() {
            put(&[PARTS, &part.file.id, SCENE], text(asset(part.file.scene)))?;
        }
        if let Some(root) = level.root
            && components(root).next().is_some()
        {
            file.versions_at(&[ROOT], VERSIONS).map_err(write)?;
            for (name, value) in components(root) {
                file.put(&[ROOT, COMPONENTS, name], name, value)
                    .map_err(write)?;
            }
        }
        for (entry, sections, former) in &level.entries {
            let id = entry.id.as_str();
            let mut put = |place: &[&str], (ty, value): (&str, Value)| {
                let place = [&[ENTITIES, id], place].concat();
                file.put(&place, ty, &value).map_err(write)
            };
            if let Some(placement) = &entry.placement {
                put(&[PREFAB], text(asset(placement.prefab.id())))?;
            }
            if let Some(parent) = entry.parent {
                let path = names.name(parent.to_bits()).unwrap_or_default();
                if path.is_empty() {
                    let reason = format!(
                        "`{id}` is under an entity that the scene does not hold: the scene would \
                         not be opened again; move it elsewhere first"
                    );
                    return Err(DocumentError::Write(ReflectError::new(Problem::Invalid(
                        reason,
                    ))));
                }
                put(&[PARENT], text(path))?;
            }
            match former.as_slice() {
                [] => {}
                [(path, olds)] if path == ROOT_NAME => put(&[FORMER], texts(&mut olds.iter()))?,
                former => {
                    for (path, olds) in former {
                        put(&[FORMER, path], texts(&mut olds.iter()))?;
                    }
                }
            }
            file.versions_at(&[ENTITIES, id], VERSIONS).map_err(write)?;
            if entry.placement.is_none() {
                for (name, value) in components(entry.entity) {
                    file.put(&[ENTITIES, id, COMPONENTS, name], name, value)
                        .map_err(write)?;
                }
            }
            for ((path, name), part) in &sections.changed {
                file.put_part(&[ENTITIES, id, CHANGED, path, name], name, part)
                    .map_err(write)?;
            }
            for ((path, name), value) in &sections.added {
                file.put(&[ENTITIES, id, ADDED, path, name], name, value)
                    .map_err(write)?;
            }
            let mut put = |place: &[&str], (ty, value): (&str, Value)| {
                let place = [&[ENTITIES, id, REMOVED], place].concat();
                file.put(&place, ty, &value).map_err(write)
            };
            if !sections.removed.is_empty() {
                put(&[ENTITIES_REMOVED], texts(&mut sections.removed.iter()))?;
            }
            for (path, components) in &sections.removed_components {
                put(&[COMPONENTS_REMOVED, path], texts(&mut components.iter()))?;
            }
        }
        file.finish().map_err(write)
    }

    /// The components that a scene file writes of `entity`, by their names, in their order: the
    /// root's without the `Name` that spawning gives it and without the identity as its transform;
    /// a component that `entity` marks driven as its record in `scene`, the scene of the file's
    /// root, whose `records` are given by their paths, holds it, as its author wrote it, if the
    /// record holds it.
    fn written_components(
        &self,
        entity: Entity,
        root: bool,
        scene: Option<(&str, &ResolvedScene)>,
        records: &HashMap<&[String], &Record>,
    ) -> Vec<(String, Value)> {
        let spawned_name = match &self.nodes[entity.index() as usize].identity {
            Identity::Scene(id) => id.parts().last().cloned(),
            _ => None,
        };
        self.component_names_sorted(entity)
            .into_iter()
            .filter_map(|name| {
                let authored = if self.drives(entity, name) {
                    self.authored_component(entity, name, scene, records)
                } else {
                    None
                };
                let value = authored.or_else(|| self.component_value(entity, name))?;
                if root
                    && name == "Name"
                    && spawned_name
                        .as_ref()
                        .is_some_and(|spawned| value.same(&Name(spawned.clone()).to_value()))
                {
                    return None;
                }
                if root && name == "Transform" && value.same(&Transform::IDENTITY.to_value()) {
                    return None;
                }
                Some((name.to_owned(), value))
            })
            .collect()
    }

    /// Whether a scene file written from `root` leaves `entity` out: an entity created outside a
    /// scene that holds [`Unsaved`], or whose ancestor below `root` does, what a run creates and does
    /// not save. The scene's own entities and its placements are written whatever they hold.
    fn left_unsaved(&self, root: Entity, entity: Entity) -> bool {
        if !matches!(
            self.nodes[entity.index() as usize].identity,
            Identity::Created(_)
        ) {
            return false;
        }
        // Below a root that nothing leaves unsaved, the flag that the world keeps says it at once.
        if !self.unsaved(root) {
            return self.unsaved(entity);
        }
        let mut next = Some(entity);
        while let Some(entity) = next.filter(|&entity| entity != root) {
            if self.get::<Unsaved>(entity).is_some() {
                return true;
            }
            next = self.parent(entity);
        }
        false
    }

    /// Sets the entities of the placement of `root` back to what its prefab gives them: each
    /// component of a record as the record holds it, the root named by its ID, and the components
    /// that the record does not hold removed. Loading a save that describes the placement from its
    /// prefab does it first, when the world has the placement from a scene file written since, with
    /// its overrides (`World::load`).
    pub(crate) fn reset_to_prefab(&mut self, root: Entity) {
        let Some(placement) = self.nodes[root.index() as usize].placement.clone() else {
            return;
        };
        let root_name = self.file_id(root);
        let placed = self.placed(root, &placement);
        let entities: Vec<Option<Entity>> = placed.iter().map(|(_, entity)| *entity).collect();
        for (index, (record, entity)) in placed.iter().enumerate() {
            let Some(entity) = *entity else {
                continue;
            };
            let held: Vec<String> = self
                .component_names(entity)
                .into_iter()
                .map(str::to_owned)
                .collect();
            for name in &held {
                match expected(record, index, Some(&root_name), &entities, name) {
                    Some(value) => {
                        // A value that the prefab gives is one that its types accept.
                        let _ = self.set_component_value(entity, name, value);
                    }
                    None => {
                        self.remove_component_value(entity, name);
                    }
                }
            }
            for (name, _) in &record.components {
                if !held.contains(name)
                    && let Some(value) = expected(record, index, Some(&root_name), &entities, name)
                {
                    let _ = self.insert_component_value(entity, name, value);
                }
            }
        }
    }

    /// The records of `placement`'s prefab, each with the entity of the world that has its identity
    /// under the placement's root, `root`, if one is alive.
    pub(crate) fn placed<'p>(
        &self,
        root: Entity,
        placement: &'p Placement,
    ) -> Vec<(&'p Record, Option<Entity>)> {
        let base = self
            .persistent_id(root)
            .map(|id| id.parts().to_vec())
            .unwrap_or_default();
        placement
            .prefab
            .0
            .records
            .iter()
            .map(|record| {
                let id = PersistentId::new(base.iter().chain(&record.path).map(String::as_str));
                (record, self.find(&id))
            })
            .collect()
    }

    /// What differs between the placement of `entry`, in a file written from `root`, and its prefab,
    /// and the overrides that the scene that placed it wrote, `scene`, that still say something; adds
    /// to `left_out` what the file cannot say of it.
    fn overrides_of(
        &self,
        root: Entity,
        entry: &Entry,
        placement: &Placement,
        scene: Option<(&str, &ResolvedScene)>,
        left_out: &mut Vec<SetAside>,
    ) -> Result<Sections, DocumentError> {
        let mut sections = Sections::default();
        let placed = self.placed(entry.entity, placement);
        let entities: Vec<Option<Entity>> = placed.iter().map(|(_, entity)| *entity).collect();
        let index_of: HashMap<Entity, usize> = entities
            .iter()
            .enumerate()
            .filter_map(|(index, entity)| Some(((*entity)?, index)))
            .collect();
        let path_of = |inner: &[String]| {
            if inner.is_empty() {
                ROOT_NAME.to_owned()
            } else {
                inner.join("/")
            }
        };
        let report = |left_out: &mut Vec<SetAside>, entity: Entity, reason: &str| {
            left_out.push(SetAside {
                entity: reported(self, entity),
                component: None,
                reason: reason.to_owned(),
            });
        };
        let write = DocumentError::Write;
        // Each record whose entity is lost with its place in the prefab, or held out of the file.
        let mut lost = vec![false; placed.len()];
        let mut differences: BTreeMap<(String, String), Value> = BTreeMap::new();
        for (index, (record, entity)) in placed.iter().enumerate() {
            let path = path_of(&record.path);
            let parent = record.parent.map(|parent| parent as usize);
            let place_gone =
                parent.is_some_and(|parent| entities[parent].is_none() || lost[parent]);
            let Some(entity) = *entity else {
                lost[index] = place_gone;
                if !place_gone {
                    sections.removed.insert(path);
                }
                continue;
            };
            if place_gone {
                lost[index] = true;
                report(
                    left_out,
                    entity,
                    "its place in the prefab is removed: it is lost when the file is spawned",
                );
                continue;
            }
            if let Some(parent) = parent
                && self.parent(entity) != entities[parent]
            {
                report(
                    left_out,
                    entity,
                    "it moved out of its place in the prefab, which a scene file cannot say: \
                     written in its place",
                );
            }
            // A placement's entities keep its prefab's order, before the file's.
            let mut last = None;
            let mut file_child_seen = false;
            let ordered = self.children(entity).all(|child| {
                if self.left_unsaved(root, child) {
                    return true;
                }
                match index_of.get(&child) {
                    Some(&at) if placed[at].0.parent == Some(index as u32) => {
                        let in_order = !file_child_seen && last.is_none_or(|last| last < at);
                        last = Some(at);
                        in_order
                    }
                    _ => {
                        file_child_seen = true;
                        true
                    }
                }
            });
            if !ordered {
                report(
                    left_out,
                    entity,
                    "the order of its children, which a scene file cannot say: written in the \
                     order of its prefab, then of the file",
                );
            }
            let names: Vec<String> = record
                .components
                .iter()
                .map(|(name, _)| name.clone())
                .chain(
                    (index == 0 && !record.components.iter().any(|(name, _)| name == "Name"))
                        .then(|| "Name".to_owned()),
                )
                .collect();
            for name in &names {
                let base = expected(record, index, Some(&entry.id), &entities, name)
                    .expect("a component of the record");
                match self.component_value(entity, name) {
                    None => {
                        sections
                            .removed_components
                            .entry(path.clone())
                            .or_default()
                            .insert(name.clone());
                    }
                    // As its author wrote it: the prefab's, or the scene's override, below.
                    Some(_) if self.drives(entity, name) => {}
                    Some(value) => {
                        if let Some(part) = self
                            .registry
                            .difference(name, &base, &value, false)
                            .map_err(write)?
                        {
                            differences.insert((path.clone(), name.clone()), part);
                        }
                    }
                }
            }
            for name in self.component_names_sorted(entity) {
                if !names.iter().any(|held| held == name)
                    && let Some(value) = self.component_value(entity, name)
                {
                    sections
                        .added
                        .insert((path.clone(), name.to_owned()), value);
                }
            }
        }
        // The overrides that the scene wrote, kept where they still say something.
        let at = |inner: &[String]| placed.iter().position(|(record, _)| record.path == inner);
        let authored = &placement.overrides;
        for inner in &authored.removed {
            match at(inner) {
                // Set aside, or removed since, the topmost or not.
                None => {
                    sections.removed.insert(path_of(inner));
                }
                Some(index) if entities[index].is_none() && !lost[index] => {
                    sections.removed.insert(path_of(inner));
                }
                Some(_) => {}
            }
        }
        for (inner, names) in &authored.removed_components {
            let held = at(inner);
            for name in names {
                let kept = match held {
                    None => true,
                    Some(index) => match entities[index] {
                        Some(entity) => {
                            self.component_value(entity, name).is_none()
                                && !placed[index]
                                    .0
                                    .components
                                    .iter()
                                    .any(|(held, _)| held == name)
                        }
                        None => false,
                    },
                };
                if kept {
                    sections
                        .removed_components
                        .entry(path_of(inner))
                        .or_default()
                        .insert(name.clone());
                }
            }
        }
        for (inner, name, value) in &authored.added {
            let key = (path_of(inner), name.clone());
            match at(inner) {
                None => {
                    sections.added.insert(key, self.authored(value, scene));
                }
                Some(index) => {
                    if let Some(entity) = entities[index]
                        && !lost[index]
                        && let Some(now) = self.component_value(entity, name)
                    {
                        differences.remove(&key);
                        let value = if self.drives(entity, name) {
                            self.authored(value, scene)
                        } else {
                            now
                        };
                        sections.added.insert(key, value);
                    }
                }
            }
        }
        for (inner, name, part) in &authored.changed {
            let key = (path_of(inner), name.clone());
            if sections.added.contains_key(&key) {
                continue;
            }
            let written = self.authored(part, scene);
            let Some(index) = at(inner) else {
                // The prefab no longer has its entity: set aside, as written.
                differences.insert(key, written);
                continue;
            };
            let Some(entity) = entities[index].filter(|_| !lost[index]) else {
                // Removed since: the removal says it.
                continue;
            };
            let base = expected(placed[index].0, index, Some(&entry.id), &entities, name);
            match (base, self.component_value(entity, name)) {
                // The prefab no longer has its component: set aside, as written.
                (None, None) => {
                    differences.insert(key, written);
                }
                // Removed since, or added since whole: the removal or the addition says it.
                (Some(_), None) | (None, Some(_)) => {}
                // As its author wrote it.
                (Some(_), Some(_)) if self.drives(entity, name) => {
                    differences.insert(key, written);
                }
                (Some(base), Some(now)) => {
                    let mut overlaid = base.clone();
                    if self.registry.overlay(name, &mut overlaid, &written).is_ok() {
                        let shape = match differences.get(&key) {
                            Some(difference) => shape_union(part, difference),
                            None => part.clone(),
                        };
                        differences.insert(key, part_like(&now, &shape));
                    } else if self
                        .registry
                        .difference(name, &base, &now, false)
                        .map_err(write)?
                        .is_none()
                    {
                        // It no longer fits the prefab, which the value still holds: set aside, as
                        // written.
                        differences.insert(key, written);
                    } else {
                        left_out.push(SetAside {
                            entity: reported(self, entity),
                            component: Some(name.clone()),
                            reason: "the override that its scene wrote no longer fits the \
                                     prefab, and the value changed since: written as it is now"
                                .to_owned(),
                        });
                    }
                }
            }
        }
        sections.changed.extend(differences);
        Ok(sections)
    }

    /// The value of `entity`'s component named `name` as its record in `scene`, the scene whose key
    /// begins its identity, holds it, its references made references to the world's entities;
    /// `None` if no record of it holds one: its author wrote none. `records` are the scene's, by
    /// their paths.
    fn authored_component(
        &self,
        entity: Entity,
        name: &str,
        scene: Option<(&str, &ResolvedScene)>,
        records: &HashMap<&[String], &Record>,
    ) -> Option<Value> {
        let (key, _) = scene?;
        let id = self.persistent_id(entity)?;
        let (first, path) = id.parts().split_first()?;
        if first != key {
            return None;
        }
        let record = records.get(path)?;
        let (_, value) = record.components.iter().find(|(held, _)| held == name)?;
        Some(self.authored(value, scene))
    }

    /// `value`, an override as a scene file wrote it, its references to the records of the scene
    /// that placed it, `scene`, made references to the entities of the world that have their
    /// identities now, or to no entity.
    fn authored(&self, value: &Value, scene: Option<(&str, &ResolvedScene)>) -> Value {
        let mut value = value.clone();
        for_each_entity(&mut value, &mut |bits| {
            let found = scene.and_then(|(key, scene)| {
                let record = scene.0.records.get(usize::try_from(*bits).ok()?)?;
                let id = PersistentId::new(
                    std::iter::once(key).chain(record.path.iter().map(String::as_str)),
                );
                self.find(&id)
            });
            *bits = found.unwrap_or(Entity::NONE).to_bits();
        });
        value
    }
}

/// The value of the component named `name` that `record`, a scene's record at `index`, gives the
/// entity spawned from it, its references made references to `entities`; the root is named
/// `root_name` unless the scene names it: a placement's ID in a file, a scene's key, none for a
/// placement made while the world runs. `None` if the record gives no such component.
pub(crate) fn expected(
    record: &Record,
    index: usize,
    root_name: Option<&str>,
    entities: &[Option<Entity>],
    name: &str,
) -> Option<Value> {
    match record.components.iter().find(|(held, _)| held == name) {
        Some((_, value)) => Some(with_handles(value, entities)),
        None if index == 0 && name == "Name" => root_name.map(|id| Name(id.to_owned()).to_value()),
        None => None,
    }
}

/// `value`, a resolved scene's, its references to the scene's records made references to the
/// entities that `entities` gives them, in the records' order, or to no entity.
pub(crate) fn with_handles(value: &Value, entities: &[Option<Entity>]) -> Value {
    let mut value = value.clone();
    for_each_entity(&mut value, &mut |bits| {
        let entity = if *bits == NO_RECORD {
            None
        } else {
            entities.get(*bits as usize).copied().flatten()
        };
        *bits = entity.unwrap_or(Entity::NONE).to_bits();
    });
    value
}

/// Calls `visit` on the bits of every asset ID that `value` holds.
fn for_each_asset(value: &Value, visit: &mut impl FnMut(u128)) {
    match value {
        Value::Asset(id) => visit(*id),
        Value::Struct(fields) | Value::Enum(_, fields) => {
            for (_, field) in fields {
                for_each_asset(field, visit);
            }
        }
        Value::Option(Some(held)) => for_each_asset(held, visit),
        Value::List(elements) => {
            for element in elements {
                for_each_asset(element, visit);
            }
        }
        _ => {}
    }
}

/// Ranks `family`, the indices in `entries` of the siblings that one file holds, in the order of the
/// walk, under the record `above`, ranked already: as many as can keep their place of `places`
/// ([`World::in_file_order`]).
fn rank_family(
    entries: &[Entry],
    places: &[Place],
    family: &[usize],
    above: Option<usize>,
    ranks: &mut [Option<Rank>],
) {
    let above_rank = above.and_then(|above| ranks[above]);
    let floor = above
        .filter(|&above| entries[above].placement.is_some())
        .and(above_rank);
    let own: Vec<Option<usize>> = family
        .iter()
        .map(|&index| {
            let own = places[index].own;
            own.filter(|&order| floor.is_none_or(|floor| (order, 0) > floor))
        })
        .collect();
    let kept = longest_rising(&own);
    // From the last to the first: the place of the next that keeps its own.
    let mut limits = vec![usize::MAX; family.len()];
    let mut limit = usize::MAX;
    for at in (0..family.len()).rev() {
        limits[at] = limit;
        if kept[at] {
            limit = own[at].unwrap_or(limit);
        }
    }
    let mut before = floor;
    for (at, &index) in family.iter().enumerate() {
        let rank = if kept[at] {
            (own[at].unwrap_or_default(), 0)
        } else {
            // After what the walk meets before it, else its sibling, else what it is under,
            // else just before the next that keeps its place.
            let met = places[index].met.map(|met| (met, index + 1));
            let after = [met, before, above_rank]
                .into_iter()
                .flatten()
                .find(|&after| before.is_none_or(|before| after >= before) && after.0 < limits[at]);
            let order = match (after, limits[at]) {
                (Some((order, _)), _) => order,
                (None, usize::MAX) => 0,
                (None, limit) => limit - 1,
            };
            (order, index + 1)
        };
        ranks[index] = Some(rank);
        before = Some(rank);
    }
}

/// Which of `places` rise from one to the next, as many as can: one that has none does not.
fn longest_rising(places: &[Option<usize>]) -> Vec<bool> {
    // The end of the lowest rise of each length, and what comes before each place in its rise.
    let mut ends: Vec<usize> = Vec::new();
    let mut before: Vec<Option<usize>> = vec![None; places.len()];
    for (at, place) in places.iter().enumerate() {
        if place.is_none() {
            continue;
        }
        let length = ends.partition_point(|&end| places[end] < *place);
        before[at] = length.checked_sub(1).map(|shorter| ends[shorter]);
        match ends.get_mut(length) {
            Some(end) => *end = at,
            None => ends.push(at),
        }
    }
    let mut rising = vec![false; places.len()];
    let mut next = ends.last().copied();
    while let Some(at) = next {
        rising[at] = true;
        next = before[at];
    }
    rising
}

/// Whether `prefab` is the scene `id`, or places it at any depth; `seen` holds the scenes that do
/// not.
pub(crate) fn places(prefab: &ResolvedScene, id: AssetId, seen: &mut HashSet<AssetId>) -> bool {
    prefab.id() == id
        || seen.insert(prefab.id())
            && prefab
                .0
                .records
                .iter()
                .filter_map(|record| record.placement.as_ref())
                .any(|placement| places(&placement.prefab, id, seen))
}

/// The table of assets of `level`, which names the assets `used`, in their order: each the name and
/// the path that the file it was read from gave it, else its prefab's name, or the one that another
/// file of the scene gives it, else `asset`. A name taken, and `asset`, are followed by the start of
/// the asset's ID, so that an asset never takes the name of another that the file no longer names,
/// nor one that another branch gives.
fn asset_names(used: &[AssetId], level: &LevelFile<'_>) -> Vec<(String, AssetId, Option<String>)> {
    let known = |id: AssetId| level.assets.iter().find(|asset| asset.id == id);
    let mut taken: HashSet<String> = level
        .assets
        .iter()
        .map(|asset| asset.name.clone())
        .collect();
    used.iter()
        .map(|&id| {
            if let Some(asset) = known(id) {
                return (asset.name.clone(), id, asset.path.clone());
            }
            let prefab = level.entries.iter().find_map(|(entry, ..)| {
                let placement = entry.placement.as_ref()?;
                (placement.prefab.id() == id).then(|| placement.prefab.name().to_owned())
            });
            let name = prefab.filter(|name| !name.is_empty()).or_else(|| {
                let mut others = level.others.iter().copied().flatten();
                Some(others.find(|asset| asset.id == id)?.name.clone())
            });
            let hex = format!("{:032x}", id.as_u128());
            let base = name.as_deref().unwrap_or("asset");
            let name = name
                .iter()
                .cloned()
                .chain([8, 16, 32].map(|length| format!("{base}-{}", &hex[..length])))
                .chain((2..).map(|number| format!("{base}-{hex}-{number}")))
                .find(|name| !taken.contains(name))
                .expect("one of the numbers is free");
            taken.insert(name.clone());
            (name, id, None)
        })
        .collect()
}

/// The places of `a` and `b`, two parts of values of one type: the fields that either gives, at any
/// depth.
fn shape_union(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Struct(a), Value::Struct(b)) => Value::Struct(union_fields(a, b)),
        (Value::Enum(a_name, a), Value::Enum(b_name, b)) if a_name == b_name => {
            Value::Enum(a_name.clone(), union_fields(a, b))
        }
        (_, b) => b.clone(),
    }
}

/// The fields of `a` and of `b`, each the union of both where both give it.
fn union_fields(a: &[(String, Value)], b: &[(String, Value)]) -> Vec<(String, Value)> {
    let mut fields = a.to_vec();
    for (name, value) in b {
        match fields.iter_mut().find(|(held, _)| held == name) {
            Some((_, held)) => *held = shape_union(held, value),
            None => fields.push((name.clone(), value.clone())),
        }
    }
    fields
}

/// The part of `value` that has the places of `shape`, a part of a value of the same type: each
/// field that `shape` gives, `value`'s, at any depth; `value` whole where `shape` holds another
/// variant than `value`, or a value that is not a struct's or a variant's fields.
fn part_like(value: &Value, shape: &Value) -> Value {
    let fields_like = |fields: &[(String, Value)], shape: &[(String, Value)]| {
        shape
            .iter()
            .filter_map(|(name, place)| {
                fields
                    .iter()
                    .find(|(held, _)| held == name)
                    .map(|(_, field)| (name.clone(), part_like(field, place)))
            })
            .collect()
    };
    match (value, shape) {
        (Value::Struct(fields), Value::Struct(shape)) => Value::Struct(fields_like(fields, shape)),
        (Value::Enum(name, fields), Value::Enum(shape_name, shape)) if name == shape_name => {
            Value::Enum(name.clone(), fields_like(fields, shape))
        }
        _ => value.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_found_when_every_one_of_six_letters_is_taken() {
        let random = RandomState::new();
        let id = free_id(&random, "lamp", 7, |id| {
            (id.len() > "lamp-".len() + SUFFIX).then_some(id)
        });
        assert_eq!(id.len(), "lamp-".len() + SUFFIX + 1, "{id}");
        assert!(valid_id(&id).is_ok(), "{id}");
        let first = free_id(&random, "lamp", 7, Some);
        assert_eq!(first.len(), "lamp-".len() + SUFFIX, "{first}");
        // The start of a name too long, cut between two letters.
        let base = id_base(Some(&"é".repeat(MAX_ID)));
        assert_eq!(base.len(), LONGEST_BASE);
        let longest = free_id(&random, &base, 7, |id| {
            (id.len() == base.len() + 1 + LONGEST_SUFFIX).then_some(id)
        });
        assert!(valid_id(&longest).is_ok(), "{longest}");
    }
}
