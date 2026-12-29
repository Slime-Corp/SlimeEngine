//! The world: its entities, the storages of their components, and their hierarchy.

use std::any::{Any, TypeId};
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};
use std::mem;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use slime_assets::AssetId;
use slime_reflect::{Reflect, Registry};

use crate::change::{Log, Mut, Tick, TransformMarks};
use crate::components::{Driven, Extras, Hidden, Light, Meshes, Name, Persistence, Unsaved};
use crate::entity::{Entities, Entity};
use crate::hierarchy::{children_of, leave_parent};
use crate::identity::PersistentId;
use crate::library::{Placement, ResolvedScene};
use crate::parts::SpawnedPart;
use crate::query::{Query, QueryIter, QueryMut};
use crate::storage::{AnyStorage, Storage};
use crate::transform::{GlobalTransform, Transform};
use crate::unload::Unloaded;

/// A value that an entity can hold, of a type that threads can share, that reflection describes
/// ([`Reflect`]), so that every component can be listed, edited and saved by name
/// (`docs/adr/0085-reflection.md`), and that can be cloned, so that a world can be copied
/// (`docs/adr/0108-what-the-world-knows-of-its-changes.md`): what cannot be, a physics world or
/// an open file, lives beside the world, and a component holds a handle to it. An entity holds at
/// most one component of each type.
///
/// A type becomes a component by saying so, `impl Component for Position {}`, so that a tuple or a
/// function given to [`World::insert`] by mistake does not compile.
pub trait Component: Reflect + Clone {}

/// The entities of a game, their components and their hierarchy
/// (`docs/adr/0079-the-engines-own-world.md`).
///
/// A world gives out [`Entity`] handles, keeps the components attached to them, one of each type
/// at most, and finds the entities that hold the components a [query](crate::Query) asks for. It
/// keeps each entity's parent and children, and where each entity with a [`Transform`] is in the
/// world. It holds no GPU object and needs no window. Worlds are values: a program holds as many as
/// it needs, and threads can share them.
///
/// ```
/// use slime_reflect::Reflect;
/// use slime_world::{Component, World};
///
/// #[derive(Clone, Debug, PartialEq, Reflect)]
/// #[reflect(name = "demo::Position")]
/// struct Position(f64);
/// impl Component for Position {}
/// #[derive(Clone, Reflect)]
/// #[reflect(name = "demo::Velocity")]
/// struct Velocity(f64);
/// impl Component for Velocity {}
///
/// let mut world = World::new();
/// let hero = world.spawn();
/// world.insert(hero, Position(0.0));
/// world.insert(hero, Velocity(3.0));
/// let rock = world.spawn();
/// world.insert(rock, Position(10.0));
///
/// // What moves moves: the rock has no velocity, so the query does not visit it.
/// world.query_mut::<(&mut Position, &Velocity)>(|_, (mut position, velocity)| {
///     position.0 += velocity.0 / 60.0;
/// });
/// assert_eq!(world.get::<Position>(hero), Some(&Position(0.05)));
/// assert_eq!(world.get::<Position>(rock), Some(&Position(10.0)));
/// assert_eq!(world.query::<&Position>().count(), 2);
/// ```
///
/// A world keeps the registry of the types its components are ([`World::registry`]), which
/// reaches every component by its name, without its type: [`World::component_value`],
/// [`World::set_property`].
///
/// # Costs
///
/// Reading, changing, attaching or detaching an entity's component looks up its type, then its
/// slot. Destroying an entity takes a step for each component type that the world has held, for it
/// and each of its descendants; a child leaves its parent in a few steps, whatever its siblings.
/// A query walks the components of the type that the fewest entities hold, and looks the others up
/// for each of them. A type that no entity has held costs nothing; one that entities have held
/// keeps its storage, whose index from slots to values grows with the highest slot that held one.
/// Each value also holds its two ticks, 16 bytes, and each block of 16 values a summary of their
/// changes, 8 bytes; a write through a guard stamps the value, its block and its storage once, and
/// a removal logs the entity it left. Changing a transform marks the entity's subtree, which
/// [`World::update_transforms`] computes again, and which reading a transform in the world
/// computes meanwhile; during a fixed step, it also keeps the subtree's transforms from before the
/// step, once per entity and step. Adding or removing [`Hidden`], or giving an entity another
/// parent, sets the hidden flag of the entity and of its descendants whose flag changes, which
/// [`World::is_hidden`] then reads in one step.
/// `docs/adr/0082-the-worlds-storage-and-handles.md` gives what 100 000 entities cost, and
/// `docs/adr/0083-transforms-and-the-hierarchy.md` what the hierarchy changed of it and what their
/// transforms cost.
pub struct World {
    /// Its number among the worlds that the process made ([`World::number`]).
    pub(crate) number: u64,
    pub(crate) entities: Entities,
    /// One storage per component type that an entity has held, at the index of its component ID.
    pub(crate) storages: Vec<Box<dyn AnyStorage>>,
    /// The component ID of each type: the index of its storage. IDs are the world's own, given in
    /// the order types are first inserted.
    pub(crate) component_ids: ComponentIds,
    /// The type of each storage, by component ID.
    pub(crate) component_types: Vec<TypeId>,
    /// The types of the components, those the world has stored and those registered ahead, and
    /// the types their values hold.
    pub(crate) registry: Registry,
    /// Each slot's place in the hierarchy, identity and transform in the world.
    pub(crate) nodes: Vec<Node>,
    /// What changed of the transforms in the world.
    pub(crate) changes: Changes,
    /// The entity of each persistent identity of a scene's entity.
    pub(crate) identities: HashMap<PersistentId, Entity>,
    /// The entities created outside scenes, by their numbers.
    pub(crate) created: Created,
    /// The number that the next entity created outside a scene takes, from 1: saves keep it, so that
    /// no number is given twice.
    pub(crate) next_created: u64,
    /// The scenes spawned in the world, by the keys they were spawned under, the last under each:
    /// what a save names, so that loading it says which changed since. A scene stays when its root
    /// is destroyed, since its entities moved elsewhere live on.
    pub(crate) scenes: BTreeMap<String, SpawnedScene>,
    /// What the world keeps of the scenes that it unloaded, by the keys they were spawned under and
    /// their assets (`World::unload_scene`): applied again when one is spawned again under its key.
    pub(crate) unloaded: BTreeMap<(String, AssetId), Unloaded>,
    /// The identities that the entities adopted had in their scenes, by the keys that adopting gave
    /// them (`World::adopt`): what references written before find them by.
    pub(crate) formers: BTreeMap<String, Former>,
    /// The prefabs of the placements made while the world runs, by their numbers: kept while an
    /// entity of one lives, as a save writes those whose entities live on, their root destroyed,
    /// and forgotten some time after, as more are made.
    pub(crate) placements: BTreeMap<u64, ResolvedScene>,
    /// How many placements made while the world runs it kept when it last forgot those of which no
    /// entity lives.
    pub(crate) placements_kept: usize,
    /// The tick at which the world was last settled, if it ever was (`World::settle`).
    pub(crate) settled: Option<Tick>,
    /// The count of the entities created outside scenes when the world was first settled, after
    /// which the run's are numbered.
    pub(crate) start_created: u64,
    /// The numbers of the entities that the start created outside scenes without a key, alive when
    /// the world was first settled: a save of the world refuses those that it would hold.
    pub(crate) unkeyed_at_start: Vec<u64>,
    /// The entities settled that the run destroyed since, by their persistent identities, each
    /// with the [`Persistence`] that it held then: what a save says the run removed, so that it
    /// costs what changed. Those that saves leave out are not kept, nor those of a scene or a
    /// placement once it goes, or is spawned again.
    pub(crate) gone: HashMap<PersistentId, Option<Persistence>>,
    /// The latest tick given: each operation that may change the world takes the next one.
    pub(crate) tick: Tick,
    /// The latest tick at which an entity was spawned or destroyed, or changed parent.
    pub(crate) structure: Tick,
    /// The entities destroyed.
    pub(crate) destroyed: Log,
    /// How many transforms in the world were computed again, for the tests.
    #[cfg(test)]
    pub(crate) computed: usize,
}

/// A slot's place in the hierarchy, its identity, and its transform in the world.
#[derive(Clone, Debug, Default)]
pub(crate) struct Node {
    pub(crate) parent: Option<Entity>,
    /// Its first and last children, in their order, each child linked to the siblings before and
    /// after it: a child leaves its parent without a walk among its siblings (`crate::hierarchy`).
    pub(crate) first_child: Option<Entity>,
    pub(crate) last_child: Option<Entity>,
    /// How many children it has.
    pub(crate) child_count: u32,
    /// The sibling before it and the one after it among its parent's children.
    pub(crate) previous_sibling: Option<Entity>,
    pub(crate) next_sibling: Option<Entity>,
    /// How files and saves name it.
    pub(crate) identity: Identity,
    /// Where the entity is in the world: its ancestors' transforms and its own composed, an absent
    /// transform counting as none. Current unless `stale`.
    pub(crate) global: GlobalTransform,
    /// Whether `global` must be computed again. A stale node's descendants are stale too.
    pub(crate) stale: bool,
    /// Whether the entity, or one of its ancestors, holds [`Hidden`].
    pub(crate) hidden: bool,
    /// Whether the entity, or one of its ancestors, holds [`Unsaved`].
    pub(crate) unsaved: bool,
    /// Its index in [`Changes::moved`] plus one, if its transform in the world changed during the
    /// last fixed step; 0 if it did not, or changed outside a step since.
    pub(crate) moved: u32,
    /// The index in [`Changes::moved`] plus one of the nearest of its ancestors whose transform in
    /// the world changed during the last fixed step, which carries it, if it did not change itself;
    /// 0 for none. Read while [`Changes::carriers_known`] holds.
    pub(crate) carried: u32,
    /// What the scene that spawned it placed here, if it is a placement's root.
    pub(crate) placement: Option<Arc<Placement>>,
    /// The tick at which it was settled, at or before which its values are the base that a save
    /// compares them with; zero if it never was (`World::settle`).
    pub(crate) base: Tick,
    /// Its parent when it was settled, by identity, kept at the first change of parent after it.
    pub(crate) parent_kept: Option<Option<PersistentId>>,
    /// The ID that a scene file written from the world gave it, an entity created outside a scene,
    /// which it keeps when the world is written again.
    pub(crate) written_id: Option<Box<str>>,
    /// The identity that it takes when the scene file written from the world under a scene's key is
    /// spawned under that key, `zone/torch-0rdx`, for an entity created outside a scene: what a
    /// save says of it, so that the run carried into the file cooked again finds it there
    /// (`docs/adr/0109-stable-references-and-undo.md`).
    pub(crate) written_as: Option<PersistentId>,
    /// The number of its level's file that holds it (`crate::parts`), read for a child of the
    /// level's root alone: any other is in the file of its parent.
    pub(crate) file: u32,
}

/// How files and saves name an entity.
#[derive(Clone, Debug, Default)]
pub(crate) enum Identity {
    /// No name: an entity that a scene spawns before it names it.
    #[default]
    None,
    /// The path through the scenes that placed it, or the key that the game gave it
    /// (`World::spawn_keyed`).
    Scene(PersistentId),
    /// Its number, as an entity created outside a scene: its persistent identity is
    /// `created/<number>`.
    Created(u64),
}

/// The identity that an entity adopted had in its scene, and that scene, by its asset: a scene
/// spawned under a key, or a placement's prefab (`World::adopt`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Former {
    pub(crate) id: PersistentId,
    pub(crate) scene: AssetId,
}

/// A scene spawned in a world: a fingerprint of what it held then, and the scene.
#[derive(Clone, Debug)]
pub(crate) struct SpawnedScene {
    /// The scene's fingerprint (`ResolvedScene`): another content gives another fingerprint, but
    /// for a chance of one in 2⁶⁴.
    pub(crate) content: u64,
    /// The scene, as it was resolved: what writing the world back as a scene file reads.
    pub(crate) scene: ResolvedScene,
    /// Its parts, for a level of several files: those of `scene`, then those that commands added.
    pub(crate) parts: Vec<SpawnedPart>,
    /// Whether the world settled it since it was spawned (`World::settle`), which applies what the
    /// world kept of it when it was unloaded.
    pub(crate) settled: bool,
}

/// The entities created outside scenes, by their numbers, kept so that spawning and destroying one
/// cost next to nothing, which a hash map's insertions and removals did not (ADR-0087): in the
/// order of their numbers, which spawning keeps, since the world's count is larger than every number
/// given; the destroyed ones left in until they are more than half; one found by a binary search.
#[derive(Clone, Default)]
pub(crate) struct Created {
    /// Each number given, and its entity, alive or not, in the order of the numbers.
    entries: Vec<(u64, Entity)>,
    /// How many of the entries' entities were destroyed.
    destroyed: usize,
}

impl Created {
    /// Adds the entity of `number`, larger than every number held.
    pub(crate) fn push(&mut self, number: u64, entity: Entity) {
        debug_assert!(self.entries.last().is_none_or(|&(last, _)| last < number));
        self.entries.push((number, entity));
    }

    /// Adds entities under numbers in any order, as a save gives them.
    pub(crate) fn extend(&mut self, created: impl IntoIterator<Item = (u64, Entity)>) {
        self.entries.extend(created);
        self.entries.sort_unstable_by_key(|&(number, _)| number);
    }

    /// The entity of `number`, if it is alive in `entities`.
    pub(crate) fn find(&self, number: u64, entities: &Entities) -> Option<Entity> {
        let first = self.entries.partition_point(|&(held, _)| held < number);
        self.entries[first..]
            .iter()
            .take_while(|&&(held, _)| held == number)
            .map(|&(_, entity)| entity)
            .find(|&entity| entities.contains(entity))
    }

    /// Counts one of the entities destroyed, which `entities` no longer holds, and leaves out the
    /// destroyed ones once they are more than half: as many destroyed as the entries left out since
    /// the last time pay for it.
    pub(crate) fn destroyed(&mut self, entities: &Entities) {
        self.destroyed += 1;
        if self.destroyed * 2 > self.entries.len() {
            self.forget_destroyed(entities);
        }
    }

    /// Leaves out the entries whose entities `entities` no longer holds.
    pub(crate) fn forget_destroyed(&mut self, entities: &Entities) {
        self.entries
            .retain(|&(_, entity)| entities.contains(entity));
        self.destroyed = 0;
    }
}

/// What changed of the transforms in the world: what [`World::update_transforms`] computes again,
/// and what moved during the last fixed step, to draw between its two transforms.
#[derive(Clone, Default)]
pub(crate) struct Changes {
    /// Slots whose transform in the world went stale since [`World::update_transforms`] last ran,
    /// each the top of a stale subtree when it was marked, or a stale entity given a new parent.
    pub(crate) stale: Vec<u32>,
    /// Whether a fixed step goes on ([`World::begin_fixed_step`]).
    pub(crate) in_step: bool,
    /// The transform in the world, before the last fixed step, of each slot whose transform went
    /// stale during it.
    pub(crate) moved: Vec<(u32, GlobalTransform)>,
    /// The entities teleported during the fixed step going on.
    pub(crate) teleported: Vec<Entity>,
    /// The slots whose [`Node::carried`] the end of the last fixed step marked.
    pub(crate) carried: Vec<u32>,
    /// Whether each node's [`Node::carried`] holds what it says: from the end of a fixed step until,
    /// outside a step, an entity that moved during it changes again, is teleported, or an entity
    /// changes parent.
    pub(crate) carriers_known: bool,
}

impl Changes {
    /// Marks a current node stale. During a fixed step, its transform in the world before the step
    /// is kept, the first time it goes stale in the step; outside one, the transform kept is
    /// forgotten, so that the node is drawn at once where it goes.
    fn went_stale(&mut self, node: &mut Node, slot: u32) {
        node.stale = true;
        if !self.in_step {
            // Its descendants are no longer carried by it.
            if node.moved != 0 {
                self.carriers_known = false;
            }
            node.moved = 0;
        } else if node.moved == 0 {
            self.moved.push((slot, node.global));
            node.moved = u32::try_from(self.moved.len()).expect("fewer moves than slots");
        }
    }
}

/// Marks a slot's transform in the world stale, with its subtree's, unless it is already.
pub(crate) fn mark_stale(nodes: &mut [Node], changes: &mut Changes, slot: u32) {
    let node = &mut nodes[slot as usize];
    if node.stale {
        return;
    }
    changes.went_stale(node, slot);
    changes.stale.push(slot);
    // Each descendant read once: it gives its first child and its next sibling. Empty for an
    // entity without children, as most are: nothing to allocate then.
    let mut subtree: Vec<u32> = node.first_child.map(Entity::index).into_iter().collect();
    while let Some(slot) = subtree.pop() {
        let node = &mut nodes[slot as usize];
        subtree.extend(node.next_sibling.map(Entity::index));
        if !node.stale {
            changes.went_stale(node, slot);
            subtree.extend(node.first_child.map(Entity::index));
        }
    }
}

/// Each component type's index among a world's storages. A `TypeId` is a hash already, which the
/// standard hasher would hash again at each lookup: a frame looks up a few storages per entity.
/// Public in a private module: the queries' traits name it, and nothing outside the crate can.
pub type ComponentIds = HashMap<TypeId, usize, BuildHasherDefault<TypeIdHasher>>;

/// The hasher of [`ComponentIds`]: it keeps the hash that a `TypeId` writes.
#[derive(Default)]
pub struct TypeIdHasher(u64);

impl Hasher for TypeIdHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write_u64(&mut self, hash: u64) {
        self.0 ^= hash;
    }

    // A `TypeId` writes a `u64` today; any other way of writing it still hashes every byte.
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = self.0.rotate_left(8) ^ u64::from(byte);
        }
    }
}

/// The storage of `T` among a world's, if an entity has ever held a `T`: [`World::storage`], for
/// code that borrows the world's other fields apart.
pub(crate) fn storage_in<'s, T: Component>(
    component_ids: &ComponentIds,
    storages: &'s [Box<dyn AnyStorage>],
) -> Option<&'s Storage<T>> {
    let id = *component_ids.get(&TypeId::of::<T>())?;
    let storage: &dyn Any = &*storages[id];
    Some(
        storage
            .downcast_ref::<Storage<T>>()
            .expect("a storage holds the type it is registered under"),
    )
}

/// The storage of `T` among a world's, to change, if an entity has ever held a `T`, for code that
/// borrows the world's other fields apart.
pub(crate) fn storage_in_mut<'s, T: Component>(
    component_ids: &ComponentIds,
    storages: &'s mut [Box<dyn AnyStorage>],
) -> Option<&'s mut Storage<T>> {
    let id = *component_ids.get(&TypeId::of::<T>())?;
    let storage: &mut dyn Any = &mut *storages[id];
    Some(
        storage
            .downcast_mut::<Storage<T>>()
            .expect("a storage holds the type it is registered under"),
    )
}

impl std::fmt::Debug for World {
    /// How many entities are alive: what a world holds is read through its queries.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("World")
            .field("entities", &self.len())
            .finish_non_exhaustive()
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

/// The number of the next world that the process makes.
static NUMBERS: AtomicU64 = AtomicU64::new(1);

impl World {
    /// An empty world, whose registry holds the engine's components: [`Transform`], [`Name`],
    /// [`Meshes`], [`Hidden`], [`Light`], [`Extras`], [`Unsaved`] and [`Driven`].
    pub fn new() -> Self {
        let mut world = Self {
            number: NUMBERS.fetch_add(1, Ordering::Relaxed),
            entities: Entities::default(),
            storages: Vec::new(),
            component_ids: ComponentIds::default(),
            component_types: Vec::new(),
            registry: Registry::new(),
            nodes: Vec::new(),
            changes: Changes::default(),
            identities: HashMap::new(),
            created: Created::default(),
            next_created: 1,
            scenes: BTreeMap::new(),
            unloaded: BTreeMap::new(),
            formers: BTreeMap::new(),
            placements: BTreeMap::new(),
            placements_kept: 0,
            settled: None,
            start_created: 0,
            unkeyed_at_start: Vec::new(),
            gone: HashMap::new(),
            tick: Tick::default(),
            structure: Tick::default(),
            destroyed: Log::EMPTY,
            #[cfg(test)]
            computed: 0,
        };
        world.register::<Transform>();
        world.register::<Name>();
        world.register::<Meshes>();
        world.register::<Hidden>();
        world.register::<Light>();
        world.register::<Extras>();
        world.register::<Unsaved>();
        world.register::<Driven>();
        world.register::<Persistence>();
        // What saves hold besides components: names, lists of them, counts.
        world.registry.register::<Option<String>>();
        world.registry.register::<Vec<String>>();
        world.registry.register::<u64>();
        world
    }

    /// A copy of the world as it is, another world whose changes this one does not see: its
    /// entities, under the same handles and identities, their components, each type's cloned
    /// without serialization, their ticks, and what the world keeps for its saves
    /// (`docs/adr/0108-what-the-world-knows-of-its-changes.md`). A handle of this world names in
    /// the copy the entity that it names here, until either changes: then each gives handles of its
    /// own, which may be equal and name different entities. The copy has a number of its own
    /// ([`World::number`]). Its cost follows what the world holds, `docs/measurements.md` gives it.
    ///
    /// ```
    /// use slime_world::{Name, World};
    ///
    /// let mut world = World::new();
    /// let torch = world.spawn();
    /// world.insert(torch, Name("torch".to_owned()));
    ///
    /// let mut copy = world.copy();
    /// copy.despawn(torch);
    /// assert!(world.contains(torch) && !copy.contains(torch));
    /// ```
    pub fn copy(&self) -> Self {
        // Every field named, so that one added is copied or does not compile.
        let Self {
            number: _,
            entities,
            storages,
            component_ids,
            component_types,
            registry,
            nodes,
            changes,
            identities,
            created,
            next_created,
            scenes,
            unloaded,
            formers,
            placements,
            placements_kept,
            settled,
            start_created,
            unkeyed_at_start,
            gone,
            tick,
            structure,
            destroyed,
            #[cfg(test)]
            computed,
        } = self;
        Self {
            number: NUMBERS.fetch_add(1, Ordering::Relaxed),
            entities: entities.clone(),
            storages: storages.iter().map(|storage| storage.copy()).collect(),
            component_ids: component_ids.clone(),
            component_types: component_types.clone(),
            registry: registry.clone(),
            nodes: nodes.clone(),
            changes: changes.clone(),
            identities: identities.clone(),
            created: created.clone(),
            next_created: *next_created,
            scenes: scenes.clone(),
            unloaded: unloaded.clone(),
            formers: formers.clone(),
            placements: placements.clone(),
            placements_kept: *placements_kept,
            settled: *settled,
            start_created: *start_created,
            unkeyed_at_start: unkeyed_at_start.clone(),
            gone: gone.clone(),
            tick: *tick,
            structure: *structure,
            destroyed: destroyed.clone(),
            #[cfg(test)]
            computed: *computed,
        }
    }

    /// A new entity, which holds no component and has no parent yet. Its persistent identity is
    /// `created/<number>`, the next number of the world's count of the entities it created outside
    /// scenes: a save holds it whole if the run created it, unless it or an ancestor holds
    /// [`Unsaved`]. A number names an entity by its rank of creation, which a later version of the
    /// game, or another order, gives to another: an entity that a game creates while it makes its
    /// start world is named by a key instead ([`World::spawn_keyed`]), or left out of saves, and
    /// saving a world whose start created others is refused ([`World::save`]). What the run
    /// created takes, when its save loads, the numbers that follow the count of the world that it is
    /// loaded into.
    ///
    /// # Panics
    ///
    /// If the world already holds `u32::MAX` slots, live or retired.
    pub fn spawn(&mut self) -> Entity {
        let entity = self.spawn_bare();
        let number = self.next_created;
        self.next_created += 1;
        self.nodes[entity.index() as usize].identity = Identity::Created(number);
        self.created.push(number, entity);
        entity
    }

    /// A new entity without a persistent identity, which a scene then gives it.
    pub(crate) fn spawn_bare(&mut self) -> Entity {
        let entity = self.entities.spawn();
        self.structure = self.next_tick();
        let slot = entity.index() as usize;
        if self.nodes.len() <= slot {
            self.nodes.resize_with(slot + 1, Node::default);
        } else {
            self.nodes[slot] = Node::default();
        }
        if self.changes.in_step {
            // Stale from the start, it keeps no transform from before the step: it is drawn at once
            // where the step leaves it.
            self.nodes[slot].stale = true;
            self.changes.stale.push(entity.index());
        }
        entity
    }

    /// Destroys an entity, with its descendants, and drops their components. `false` if no entity
    /// with this handle is alive in this world.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.entities.contains(entity) {
            return false;
        }
        let tick = self.next_tick();
        self.structure = tick;
        if self.nodes[entity.index() as usize].child_count == 0 {
            self.keep_gone(entity);
            self.destroy(entity, tick);
            return true;
        }
        // Each entity before its children, its first child first: destroyed in the opposite
        // order, each entity goes after its descendants.
        let mut subtree = Vec::new();
        let mut next = vec![entity];
        while let Some(entity) = next.pop() {
            subtree.push(entity);
            next.extend(children_of(&self.nodes, entity.index()).rev());
        }
        for &entity in &subtree {
            self.keep_gone(entity);
        }
        for &entity in subtree.iter().rev() {
            self.destroy(entity, tick);
        }
        true
    }

    /// Keeps the identity of `entity`, which is about to be destroyed, among those that the run
    /// destroyed (`gone`) if it was settled and saves hold it.
    fn keep_gone(&mut self, entity: Entity) {
        if self.nodes[entity.index() as usize].base == Tick::default() || self.unsaved(entity) {
            return;
        }
        if let Some(id) = self.persistent_id(entity) {
            let persistence = self.get::<Persistence>(entity).copied();
            self.gone.insert(id, persistence);
        }
    }

    /// Destroys a live entity whose children are destroyed already, logging at `tick` that it and
    /// its components left.
    fn destroy(&mut self, entity: Entity, tick: Tick) {
        let slot = entity.index();
        // Components first: if one panics as it is dropped, the entity stays alive with the
        // others, still its parent's child, rather than leaving them to the next entity of its
        // slot.
        for storage in &mut self.storages {
            storage.remove_slot(slot, entity, tick);
        }
        leave_parent(&mut self.nodes, entity);
        let node = mem::take(&mut self.nodes[slot as usize]);
        self.entities.despawn(entity);
        self.destroyed.push(tick, entity);
        match node.identity {
            Identity::None => {}
            Identity::Scene(identity) => {
                self.identities.remove(&identity);
            }
            Identity::Created(_) => self.created.destroyed(&self.entities),
        }
    }

    /// Whether an entity with this handle is alive in this world.
    pub fn contains(&self, entity: Entity) -> bool {
        self.entities.contains(entity)
    }

    /// How many entities are alive.
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Whether no entity is alive.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Attaches a component to an entity, and gives back the component of the same type that it
    /// replaced, if the entity held one. The component is stamped as changed, and as added unless
    /// it replaced one ([`Ticks`](crate::Ticks)). The first component of a type that the world
    /// stores registers the type ([`World::register`]).
    ///
    /// # Panics
    ///
    /// If the entity is not alive: a component attached to a destroyed entity would be lost, which
    /// only a bug does. As [`World::register`], the first time a component of `T` is stored.
    pub fn insert<T: Component>(&mut self, entity: Entity, component: T) -> Option<T> {
        assert!(
            self.entities.contains(entity),
            "a component attached to {entity:?}, which is not alive"
        );
        let tick = self.next_tick();
        let base = self.nodes[entity.index() as usize].base;
        let id = self.storage_id::<T>();
        let storage: &mut dyn Any = &mut *self.storages[id];
        let replaced = storage
            .downcast_mut::<Storage<T>>()
            .expect("a storage holds the type it is registered under")
            .insert(entity.index(), component, tick, base);
        self.held_changed(TypeId::of::<T>(), entity.index());
        // An entity placed for the first time during a fixed step had no place before it: it is
        // drawn at once where it is, rather than from where its parent was.
        if replaced.is_none() && TypeId::of::<T>() == TypeId::of::<Transform>() {
            self.teleport(entity);
        }
        replaced
    }

    /// Detaches the entity's component of type `T`, if it holds one, which the world's log of
    /// removals tells ([`World::removed`]).
    pub fn remove<T: Component>(&mut self, entity: Entity) -> Option<T> {
        if !self.entities.contains(entity) {
            return None;
        }
        let tick = self.next_tick();
        let base = self.nodes[entity.index() as usize].base;
        let removed = self
            .storage_mut::<T>()?
            .remove(entity.index(), entity, tick, base);
        if removed.is_some() {
            self.held_changed(TypeId::of::<T>(), entity.index());
        }
        removed
    }

    /// The entity's component of type `T`, if it is alive and holds one.
    pub fn get<T: Component>(&self, entity: Entity) -> Option<&T> {
        if !self.entities.contains(entity) {
            return None;
        }
        self.storage::<T>()?.get(entity.index())
    }

    /// The entity's component of type `T`, to change through a guard, if it is alive and holds
    /// one. The first write through the guard stamps the value as changed, for the world's readers
    /// ([`World::changed`]); a [`Transform`] written so marks where its entity and their
    /// descendants are in the world to be computed again. Reaching a value without writing it
    /// changes nothing.
    pub fn get_mut<T: Component>(&mut self, entity: Entity) -> Option<Mut<'_, T>> {
        if !self.entities.contains(entity) {
            return None;
        }
        let tick = self.next_tick();
        let slot = entity.index();
        let base = self.nodes[slot as usize].base;
        let Self {
            storages,
            component_ids,
            nodes,
            changes,
            ..
        } = self;
        let storage = storage_in_mut::<T>(component_ids, storages)?;
        let marks = (TypeId::of::<T>() == TypeId::of::<Transform>()).then_some(TransformMarks {
            nodes: nodes.as_mut_slice(),
            changes,
            slot,
        });
        storage.get_mut(slot, tick, base, marks)
    }

    /// The entities that hold every component that the query reads, with those components, in no
    /// particular order.
    ///
    /// ```
    /// use slime_reflect::Reflect;
    /// use slime_world::{Component, Name, World};
    ///
    /// #[derive(Clone, Reflect)]
    /// #[reflect(name = "demo::Lantern")]
    /// struct Lantern;
    /// impl Component for Lantern {}
    ///
    /// let mut world = World::new();
    /// for (name, lit) in [("north", true), ("south", false)] {
    ///     let entity = world.spawn();
    ///     world.insert(entity, Name(name.to_owned()));
    ///     if lit {
    ///         world.insert(entity, Lantern);
    ///     }
    /// }
    /// let lit: Vec<_> = world.query::<(&Name, &Lantern)>().map(|(_, (name, _))| &name.0).collect();
    /// assert_eq!(lit, ["north"]);
    /// ```
    pub fn query<Q: Query>(&self) -> QueryIter<'_, Q> {
        QueryIter::new(self)
    }

    /// Calls `visit` for each entity that holds every component that the query names, with those
    /// components, in no particular order: `&mut T` to change one, through a guard that stamps it
    /// once written, as [`World::get_mut`] does; `&T` to read it.
    ///
    /// # Panics
    ///
    /// If the query names a component type twice, as `(&mut Position, &Position)`: it would read a
    /// component while it changes it.
    pub fn query_mut<Q: QueryMut>(&mut self, mut visit: impl FnMut(Entity, Q::Item<'_>)) {
        let mut types = Vec::new();
        Q::component_types(&mut types);
        for (index, (type_id, name, _)) in types.iter().enumerate() {
            assert!(
                !types[..index].iter().any(|(other, _, _)| other == type_id),
                "a query names `{name}` twice"
            );
        }
        let changes_transforms = types
            .iter()
            .any(|&(type_id, _, mutable)| mutable && type_id == TypeId::of::<Transform>());
        let tick = self.next_tick();
        let Self {
            entities,
            storages,
            component_ids,
            nodes,
            changes,
            ..
        } = self;
        // Each storage borrowed apart, so that the query's parts borrow theirs together.
        let mut borrowed: Vec<Option<&mut dyn AnyStorage>> = storages
            .iter_mut()
            .map(|storage| Some(&mut **storage))
            .collect();
        let Some(mut borrow) = Q::borrow(component_ids, &mut borrowed) else {
            return;
        };
        // `visit` changes components, never which entities hold them: the slots stay as they are.
        for index in 0..Q::driver(&borrow).len() {
            let slot = Q::driver(&borrow)[index];
            let base = nodes[slot as usize].base;
            let mut marks = changes_transforms.then_some(TransformMarks {
                nodes: nodes.as_mut_slice(),
                changes: &mut *changes,
                slot,
            });
            if let Some(item) = Q::get(&mut borrow, slot, tick, base, &mut marks) {
                visit(entities.at(slot), item);
            }
        }
    }

    /// Keeps what the world derives from the components that the slot holds, once one of
    /// `type_id` was attached, replaced or detached: where a transform's entity and their
    /// descendants are in the world is computed again, and whether a subtree is hidden or left
    /// unsaved.
    pub(crate) fn held_changed(&mut self, type_id: TypeId, slot: u32) {
        if type_id == TypeId::of::<Transform>() {
            mark_stale(&mut self.nodes, &mut self.changes, slot);
        } else if type_id == TypeId::of::<Hidden>() || type_id == TypeId::of::<Unsaved>() {
            self.update_inherited(slot);
        }
    }

    /// The next tick, which an operation that may change the world stamps its changes with.
    pub(crate) fn next_tick(&mut self) -> Tick {
        self.tick = self.tick.next();
        self.tick
    }

    /// The component ID of `T`, its storage made and its type registered the first time.
    pub(crate) fn storage_id<T: Component>(&mut self) -> usize {
        if let Some(&id) = self.component_ids.get(&TypeId::of::<T>()) {
            return id;
        }
        self.registry.register::<T>();
        self.storages.push(Box::new(Storage::<T>::new()));
        self.component_types.push(TypeId::of::<T>());
        let id = self.storages.len() - 1;
        self.component_ids.insert(TypeId::of::<T>(), id);
        id
    }

    /// The storage of `T`, if an entity has ever held a `T`, or the type was registered.
    pub(crate) fn storage<T: Component>(&self) -> Option<&Storage<T>> {
        storage_in(&self.component_ids, &self.storages)
    }

    fn storage_mut<T: Component>(&mut self) -> Option<&mut Storage<T>> {
        storage_in_mut(&self.component_ids, &mut self.storages)
    }

    /// The handle of the entity alive in the slot, which a storage holds a value for.
    pub(crate) fn entity_at(&self, slot: u32) -> Entity {
        self.entities.at(slot)
    }
}
#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::*;

    #[derive(Clone, Debug, PartialEq, Reflect)]
    #[reflect(name = "test::Position")]
    struct Position(f64);
    impl Component for Position {}

    #[derive(Clone, Debug, PartialEq, Reflect)]
    #[reflect(name = "test::Velocity")]
    struct Velocity(f64);
    impl Component for Velocity {}

    #[derive(Clone, Debug, PartialEq, Reflect)]
    #[reflect(name = "test::Name")]
    struct Name(String);
    impl Component for Name {}

    /// A component type that no entity of the tests holds.
    #[derive(Clone, Reflect)]
    #[reflect(name = "test::Unused")]
    struct Unused;
    impl Component for Unused {}

    #[test]
    fn components_are_attached_read_changed_and_detached() {
        let mut world = World::new();
        let entity = world.spawn();
        assert_eq!(world.get::<Position>(entity), None);
        assert_eq!(world.insert(entity, Position(1.0)), None);
        assert_eq!(world.insert(entity, Position(2.0)), Some(Position(1.0)));
        world.get_mut::<Position>(entity).expect("held").0 += 1.0;
        assert_eq!(world.get::<Position>(entity), Some(&Position(3.0)));
        assert_eq!(world.remove::<Position>(entity), Some(Position(3.0)));
        assert_eq!(world.remove::<Position>(entity), None);
        assert_eq!(world.get::<Velocity>(entity), None, "a type never inserted");
    }

    /// A world of game components, a hierarchy, a hole left by an entity destroyed, a hidden
    /// subtree and transforms not computed again yet, and its entities.
    fn varied() -> (World, Vec<Entity>) {
        let mut world = World::new();
        let entities: Vec<Entity> = (0..40)
            .map(|index| {
                let entity = world.spawn();
                world.insert(entity, Position(f64::from(index)));
                world.insert(entity, Name(format!("entity {index}")));
                world.insert(
                    entity,
                    Transform::from_translation(slime_math::DVec3::new(f64::from(index), 0.0, 0.0)),
                );
                entity
            })
            .collect();
        for pair in entities[1..20].windows(2) {
            world.set_parent(pair[1], Some(pair[0])).expect("no cycle");
        }
        world.despawn(entities[30]);
        world.remove::<Position>(entities[31]);
        world.insert(entities[10], Hidden);
        world.update_transforms();
        world
            .get_mut::<Transform>(entities[1])
            .expect("held")
            .translation
            .y = 5.0;
        (world, entities)
    }

    /// What a reader sees of `world`: each slot's entity, components, ticks, place in the
    /// hierarchy and in the world.
    fn seen(world: &World) -> Vec<String> {
        world
            .entities_after(None)
            .map(|(slot, entity)| {
                let Some(entity) = entity else {
                    return format!("{slot} empty");
                };
                format!(
                    "{slot} {entity:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {}",
                    world.persistent_id(entity),
                    world.get::<Position>(entity),
                    world.get::<Name>(entity),
                    world.ticks::<Position>(entity),
                    world.parent(entity),
                    world.children(entity).collect::<Vec<_>>(),
                    world.global_transform(entity),
                    world.is_hidden(entity),
                )
            })
            .collect()
    }

    #[test]
    fn a_copy_reads_as_its_world_under_a_number_of_its_own() {
        let (world, entities) = varied();
        let copy = world.copy();
        assert_eq!(seen(&copy), seen(&world));
        assert_ne!(copy.number(), world.number());
        assert_eq!(copy.tick(), world.tick());
        assert_eq!(copy.structure(), world.structure());
        assert!(!copy.contains(entities[30]));
        let since = Tick::default();
        assert!(
            copy.destroyed(since)
                .expect("logged")
                .eq(world.destroyed(since).expect("logged"))
        );
        assert!(
            copy.query::<(&Position, &Name)>()
                .map(|(entity, _)| entity)
                .eq(world
                    .query::<(&Position, &Name)>()
                    .map(|(entity, _)| entity)),
            "in the same order"
        );
    }

    #[test]
    fn a_copy_and_its_world_change_apart_and_alike() {
        let (mut world, entities) = varied();
        let before = seen(&world);
        let mut copy = world.copy();
        let change = |world: &mut World| {
            world.despawn(entities[5]);
            let made = world.spawn();
            world.insert(made, Velocity(1.0));
            world.get_mut::<Position>(entities[0]).expect("held").0 = 9.0;
            world.set_parent(made, Some(entities[2])).expect("no cycle");
            world.update_transforms();
            made
        };
        let made = change(&mut copy);
        assert_eq!(
            seen(&world),
            before,
            "the world does not see its copy change"
        );
        assert_ne!(seen(&copy), before);
        // The same changes give the same handles, identities and ticks.
        assert_eq!(change(&mut world), made);
        assert_eq!(seen(&copy), seen(&world));
    }

    #[test]
    fn a_destroyed_entity_drops_its_components_and_its_handle_finds_nothing() {
        /// Counts how many of its values were dropped.
        #[derive(Clone, Reflect)]
        #[reflect(name = "test::Counted")]
        struct Counted(#[reflect(skip)] Arc<AtomicUsize>);
        impl Component for Counted {}
        impl Drop for Counted {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::Relaxed);
            }
        }
        let dropped = Arc::new(AtomicUsize::new(0));
        let mut world = World::new();
        let first = world.spawn();
        world.insert(first, Counted(Arc::clone(&dropped)));
        world.insert(first, Name("first".to_owned()));
        assert!(world.despawn(first));
        assert_eq!(dropped.load(Ordering::Relaxed), 1);
        assert!(!world.despawn(first));
        let second = world.spawn();
        assert_eq!(second.index(), first.index(), "the slot is reused");
        assert!(!world.contains(first));
        assert_eq!(world.get::<Name>(first), None);
        assert_eq!(
            world.get::<Name>(second),
            None,
            "the new entity holds nothing yet"
        );
        assert_eq!(world.remove::<Name>(first), None);
        assert_eq!(world.len(), 1);
    }

    #[test]
    #[should_panic(expected = "which is not alive")]
    fn a_component_attached_to_a_destroyed_entity_panics() {
        let mut world = World::new();
        let entity = world.spawn();
        world.despawn(entity);
        world.insert(entity, Name("lost".to_owned()));
    }

    #[test]
    fn queries_give_the_handles_of_the_entities_now_in_reused_slots() {
        let mut world = World::new();
        let old = world.spawn();
        world.insert(old, Name("old".to_owned()));
        world.despawn(old);
        let new = world.spawn();
        world.insert(new, Name("new".to_owned()));
        let visited: Vec<Entity> = world.query::<&Name>().map(|(entity, _)| entity).collect();
        assert_eq!(visited, [new]);
        world.query_mut::<&mut Name>(|entity, _| assert_eq!(entity, new));
        assert!(!world.contains(old));
    }

    #[test]
    fn a_component_replaced_is_still_held_once() {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, Name("first".to_owned()));
        world.insert(entity, Name("second".to_owned()));
        let names: Vec<&str> = world
            .query::<&Name>()
            .map(|(_, name)| name.0.as_str())
            .collect();
        assert_eq!(names, ["second"]);
    }

    #[test]
    fn a_retired_slot_drops_its_components_and_is_never_given_again() {
        let mut world = World::new();
        let entity = world.spawn();
        world
            .entities
            .set_generation(entity.index(), std::num::NonZeroU32::MAX);
        let last = world.entity_at(entity.index());
        world.insert(last, Name("last".to_owned()));
        assert!(world.despawn(last));
        assert_eq!(world.query::<&Name>().count(), 0);
        assert!(world.is_empty());
        let next = world.spawn();
        assert_ne!(next.index(), last.index());
        assert_eq!(world.len(), 1);
    }

    #[test]
    fn entities_created_outside_scenes_are_found_by_their_numbers_never_given_twice() {
        let mut world = World::new();
        let id = |number: u64| PersistentId::created(number);
        let entities: Vec<Entity> = (0..10).map(|_| world.spawn()).collect();
        for (number, &entity) in (1..).zip(&entities) {
            assert_eq!(world.persistent_id(entity), Some(id(number)));
            assert_eq!(world.find(&id(number)), Some(entity));
        }
        // Enough destroyed for the world to leave them out of its index, slots given again.
        for &entity in entities.iter().step_by(2).chain(&entities[1..4]) {
            world.despawn(entity);
        }
        let again = world.spawn();
        assert_eq!(world.persistent_id(again), Some(id(11)));
        for (number, &entity) in (1..).zip(&entities) {
            let alive = world.contains(entity);
            assert_eq!(world.find(&id(number)), alive.then_some(entity), "{number}");
        }
        assert_eq!(world.find(&id(11)), Some(again));
        assert_eq!(world.find(&id(12)), None);
    }

    #[test]
    fn a_component_that_panics_as_it_is_dropped_leaves_its_entity_alive() {
        #[derive(Clone, Reflect)]
        #[reflect(name = "test::Fragile")]
        struct Fragile;
        impl Component for Fragile {}
        impl Drop for Fragile {
            fn drop(&mut self) {
                panic!("dropped");
            }
        }
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, Fragile);
        world.insert(entity, Name("kept".to_owned()));
        let despawned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            world.despawn(entity);
        }));
        assert!(despawned.is_err());
        assert!(
            world.contains(entity),
            "its slot is not given to another entity"
        );
        let other = world.spawn();
        assert_ne!(other.index(), entity.index());
        assert_eq!(world.get::<Name>(other), None);
    }

    #[test]
    fn a_handle_means_something_only_in_the_world_that_gave_it_out() {
        let mut first = World::new();
        let mut second = World::new();
        let entity = first.spawn();
        first.insert(entity, Name("here".to_owned()));
        assert!(!second.contains(entity));
        assert_eq!(second.get::<Name>(entity), None);
        let _ = second.spawn();
        // The same slot and generation in another world: a handle means something only where it
        // came from, which a world cannot tell, so it finds that world's entity.
        assert!(second.contains(entity));
    }

    /// A world of entities that hold a position; every second one a velocity; every third one a
    /// name.
    fn world_of(count: usize) -> (World, Vec<Entity>) {
        let mut world = World::new();
        let entities = (0..count)
            .map(|index| {
                let entity = world.spawn();
                world.insert(entity, Position(index as f64));
                if index % 2 == 0 {
                    world.insert(entity, Velocity(1.0));
                }
                if index % 3 == 0 {
                    world.insert(entity, Name("named".to_owned()));
                }
                entity
            })
            .collect();
        (world, entities)
    }

    #[test]
    fn a_query_visits_exactly_the_entities_that_hold_what_it_asks_for() {
        let (mut world, entities) = world_of(12);
        world.despawn(entities[6]);
        let mut visited: Vec<Entity> = world
            .query::<(&Position, &Velocity, &Name)>()
            .map(|(entity, _)| entity)
            .collect();
        visited.sort_unstable();
        assert_eq!(
            visited,
            [entities[0]],
            "0 and 6 hold all three, and 6 is destroyed"
        );
        assert_eq!(world.query::<&Position>().count(), 11);
        assert_eq!(world.query::<(&Velocity, &Position)>().count(), 5);
        for (entity, position) in world.query::<&Position>() {
            assert_eq!(world.get::<Position>(entity), Some(position));
        }
        assert_eq!(
            world.query::<&Unused>().count(),
            0,
            "a type no entity has held"
        );
    }

    #[test]
    fn changes_made_through_a_query_are_in_the_world() {
        let (mut world, entities) = world_of(10);
        let mut visits = 0;
        world.query_mut::<(&mut Position, &Velocity)>(|_, (mut position, velocity)| {
            position.0 += velocity.0;
            visits += 1;
        });
        assert_eq!(visits, 5);
        for (index, &entity) in entities.iter().enumerate() {
            let moved = if index % 2 == 0 { 1.0 } else { 0.0 };
            assert_eq!(
                world.get::<Position>(entity),
                Some(&Position(index as f64 + moved))
            );
        }
        world.query_mut::<&mut Name>(|_, mut name| name.0 = "renamed".to_owned());
        assert!(world.query::<&Name>().all(|(_, name)| name.0 == "renamed"));
        world.query_mut::<(&mut Unused, &Position)>(|_, _| unreachable!("no entity holds one"));
    }

    #[test]
    #[should_panic(expected = "twice")]
    fn a_query_that_names_a_type_twice_panics() {
        let (mut world, _) = world_of(2);
        world.query_mut::<(&mut Position, &Position)>(|_, _| {});
    }

    #[test]
    fn a_world_can_be_sent_to_another_thread() {
        let (world, entities) = world_of(4);
        let world = thread::spawn(move || {
            assert_eq!(world.query::<&Position>().count(), 4);
            world
        })
        .join()
        .expect("the thread finished");
        assert!(world.contains(entities[3]));
    }

    /// Prints what spawning, querying, changing and destroying 100 000 entities cost. Run it in a
    /// release build:
    /// `cargo test --release -p slime-world --lib -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement, to run in a release build"]
    fn what_100_000_entities_cost() {
        const COUNT: usize = 100_000;
        let time = |what: &str, work: &mut dyn FnMut()| {
            // The best of five runs, to leave out the machine's noise.
            let best = (0..5)
                .map(|_| {
                    let started = Instant::now();
                    work();
                    started.elapsed()
                })
                .min()
                .unwrap_or(Duration::ZERO);
            eprintln!("{what}: {best:?}");
        };
        // Each world is dropped after it is timed.
        let mut worlds = Vec::new();
        time(
            "spawn 100 000 entities with a position, half with a velocity, a third with a name",
            &mut || worlds.push(world_of(COUNT)),
        );
        drop(worlds);
        let (mut world, entities) = world_of(COUNT);
        time("read the positions of 100 000 entities", &mut || {
            let sum: f64 = world.query::<&Position>().map(|(_, p)| p.0).sum();
            std::hint::black_box(sum);
        });
        time(
            "read the 16 667 entities with a position, a velocity and a name",
            &mut || {
                let count = world.query::<(&Position, &Velocity, &Name)>().count();
                std::hint::black_box(count);
            },
        );
        time("move the 50 000 entities with a velocity", &mut || {
            world.query_mut::<(&mut Position, &Velocity)>(|_, (mut position, velocity)| {
                position.0 += velocity.0;
            });
        });
        time(
            "read the positions of 100 000 entities one by one",
            &mut || {
                let sum: f64 = entities
                    .iter()
                    .filter_map(|&entity| world.get::<Position>(entity))
                    .map(|p| p.0)
                    .sum();
                std::hint::black_box(sum);
            },
        );
        // Each run destroys a world of its own, made before it is timed.
        let best = (0..5)
            .map(|_| {
                let (mut world, entities) = world_of(COUNT);
                let started = Instant::now();
                for entity in entities {
                    world.despawn(entity);
                }
                let elapsed = started.elapsed();
                std::hint::black_box(world);
                elapsed
            })
            .min()
            .unwrap_or(Duration::ZERO);
        eprintln!("destroy 100 000 entities: {best:?}");
    }
}
