//! Rearranging the level's tree (`docs/adr/0168-rearranging-the-hierarchy.md`): where an entity may
//! move, and the commands that move entities among a parent's children, each where it was in the
//! world, which a drag of the hierarchy's rows and the operations of Alt and the arrows make.

use std::collections::{HashMap, HashSet};

use slime_world::{Command, Entity, World};

use crate::error::EditError;
use crate::handles;

/// Where an entity moves among a parent's children: before one of them, after one, or last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spot {
    Before(Entity),
    After(Entity),
    Last,
}

/// Why `entity` of `world` cannot move under `parent` at `spot`; none when it can. An entity at the
/// world's root, as the level's root is, stays, as does one that a placement holds but for its
/// root, which a scene file cannot move out of its place in the prefab; a parent that is the
/// entity or one of its descendants would hold it; a placement's entities keep their prefab's
/// order, before the file's, so that nothing goes before or after one of them; an entity or a
/// parent without an identity is out of the level.
pub(crate) fn refusal(world: &World, entity: Entity, parent: Entity, spot: Spot) -> Option<String> {
    let name = |entity: Entity| {
        world
            .persistent_id(entity)
            .map_or_else(|| format!("{entity:?}"), |id| id.to_string())
    };
    if world.persistent_id(entity).is_none() || world.persistent_id(parent).is_none() {
        return Some(format!("`{}` is out of the level", name(entity)));
    }
    if world.parent(entity).is_none() {
        return Some(format!("`{}` is a root, which stays", name(entity)));
    }
    if held(world, entity) {
        return Some(format!(
            "`{}` belongs to a placement, out of which it cannot be moved",
            name(entity)
        ));
    }
    if std::iter::successors(Some(parent), |&each| world.parent(each)).any(|each| each == entity) {
        return Some(format!("`{}` cannot hold itself", name(entity)));
    }
    if let Spot::Before(sibling) | Spot::After(sibling) = spot {
        if sibling == entity {
            return Some(format!("`{}` cannot move beside itself", name(entity)));
        }
        if held(world, sibling) {
            return Some(format!(
                "`{}` belongs to a placement, whose entities keep their prefab's order",
                name(sibling)
            ));
        }
    }
    None
}

/// Whether a placement holds `entity` of `world`, but for its root.
pub(crate) fn held(world: &World, entity: Entity) -> bool {
    world
        .placement_root(entity)
        .is_some_and(|root| root != entity)
}

/// Refuses `command`, the step's `index`, where it moves an entity that a placement holds: a scene file
/// cannot say that it went, and would leave it out.
pub(crate) fn not_held(world: &World, index: usize, command: &Command) -> Result<(), EditError> {
    match command {
        Command::Reparent { entity, .. }
            if world.find(entity).is_some_and(|moved| held(world, moved)) =>
        {
            Err(EditError::Held {
                index,
                entity: entity.clone(),
            })
        }
        _ => Ok(()),
    }
}

/// Whether `parent` is the root of a level of several files, each of whose children is in the file
/// that a command says.
pub(crate) fn in_files(world: &World, parent: Entity) -> bool {
    world
        .persistent_id(parent)
        .is_some_and(|id| match id.parts() {
            [key] => world.parts(key).next().is_some(),
            _ => false,
        })
}

/// The commands that make each move, an entity, its new parent and its spot among the parent's
/// children, in their order, the entity where it was in the world: each rank is counted as the
/// world counts it once the commands before it applied, without the entity. A move that [`refusal`]
/// refuses is left out; none at all when no entity changes its parent, its rank or the file that
/// holds it, which is that of the sibling that it goes beside under the root of a level of several
/// files.
pub(crate) fn moved(world: &World, moves: &[(Entity, Entity, Spot)]) -> Vec<Command> {
    // The children of each parent that a move reads, as the moves before leave them.
    let mut children: HashMap<Entity, Vec<Entity>> = HashMap::new();
    let mut commands = Vec::new();
    let mut changed = false;
    // The files that the moves before put entities in.
    let mut files: HashMap<Entity, String> = HashMap::new();
    for &(entity, parent, spot) in moves {
        if refusal(world, entity, parent, spot).is_some() {
            continue;
        }
        let (Some(id), Some(parent_id)) =
            (world.persistent_id(entity), world.persistent_id(parent))
        else {
            continue;
        };
        // Where it stood among its parent's children, as the moves before left them.
        let was = world.parent(entity);
        let mut stood = None;
        if let Some(was) = was {
            let siblings = children
                .entry(was)
                .or_insert_with(|| world.children(was).collect());
            stood = siblings.iter().position(|&each| each == entity);
            siblings.retain(|&each| each != entity);
        }
        let siblings = children
            .entry(parent)
            .or_insert_with(|| world.children(parent).collect());
        let rank = match spot {
            Spot::Before(sibling) => siblings.iter().position(|&each| each == sibling),
            Spot::After(sibling) => siblings
                .iter()
                .position(|&each| each == sibling)
                .map(|at| at + 1),
            // Last of its own file in a level of several: past the others it would be there all the
            // same, since the root's children stay in the order of the files.
            Spot::Last if in_files(world, parent) => {
                let of = |each: Entity| match files.get(&each) {
                    Some(file) => Some(file.as_str()),
                    None => world.file_of(each),
                };
                let own = of(entity);
                let last = siblings.iter().rposition(|&each| of(each) == own);
                // Alone of its file, it stays where it stands.
                last.map(|at| at + 1)
                    .or(stood.filter(|_| was == Some(parent)))
            }
            Spot::Last => None,
        }
        .unwrap_or(siblings.len());
        siblings.insert(rank, entity);
        // Beside an entity of another file of the level, it goes to that file.
        let file = match spot {
            Spot::Before(sibling) | Spot::After(sibling) if in_files(world, parent) => {
                let moved = files.get(&sibling).cloned();
                moved.or_else(|| world.file_of(sibling).map(str::to_owned))
            }
            _ => None,
        };
        if let Some(file) = &file {
            files.insert(entity, file.clone());
        }
        changed |= was != Some(parent)
            || stood != Some(rank)
            || file.is_some() && file.as_deref() != world.file_of(entity);
        commands.push(Command::Reparent {
            entity: id.clone(),
            parent: Some(parent_id.clone()),
            rank: Some(rank),
            file,
        });
        if was != Some(parent)
            && let Some(kept) =
                handles::kept(world, entity, &handles::placed_at(world, Some(parent)))
        {
            commands.push(handles::set_transform(id, &kept));
        }
    }
    if !changed {
        commands.clear();
    }
    commands
}

/// Which way what is selected moves in the hierarchy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// Before its previous sibling.
    Up,
    /// After its next sibling.
    Down,
    /// Beside its parent, after it.
    Out,
    /// Into its previous sibling, last.
    In,
}

/// The moves of `selected`, the outermost of what is selected, the way `way`. Entities selected one
/// after the other move together, in their order; none passes over another selected.
pub(crate) fn moves(world: &World, selected: &[Entity], way: Way) -> Vec<(Entity, Entity, Spot)> {
    let chosen: HashSet<Entity> = selected.iter().copied().collect();
    // Each parent of what is selected, with its children as they stand, in the order in which the
    // selection first names them.
    let mut parents: Vec<(Entity, Vec<Entity>)> = Vec::new();
    let mut seen = HashSet::new();
    for &entity in selected {
        let Some(parent) = world.parent(entity) else {
            continue;
        };
        if seen.insert(parent) {
            parents.push((parent, world.children(parent).collect()));
        }
    }
    let mut moves = Vec::new();
    for (parent, siblings) in parents {
        let is_chosen = |at: usize| chosen.contains(&siblings[at]);
        match way {
            // Each run of entities selected one after the other passes the sibling before it, its
            // last first, each before the one after it; down, its first first, each after the one
            // before it, so that they keep their order.
            Way::Up => {
                for at in (1..siblings.len()).rev() {
                    if is_chosen(at) && !is_chosen(at - 1) {
                        let mut end = at;
                        while end + 1 < siblings.len() && is_chosen(end + 1) {
                            end += 1;
                        }
                        for each in (at..=end).rev() {
                            let spot = if each == end {
                                Spot::Before(siblings[at - 1])
                            } else {
                                Spot::Before(siblings[each + 1])
                            };
                            moves.push((siblings[each], parent, spot));
                        }
                    }
                }
            }
            Way::Down => {
                for at in 0..siblings.len().saturating_sub(1) {
                    if is_chosen(at) && !is_chosen(at + 1) {
                        let mut start = at;
                        while start > 0 && is_chosen(start - 1) {
                            start -= 1;
                        }
                        for each in start..=at {
                            let spot = if each == start {
                                Spot::After(siblings[at + 1])
                            } else {
                                Spot::After(siblings[each - 1])
                            };
                            moves.push((siblings[each], parent, spot));
                        }
                    }
                }
            }
            Way::Out => {
                let Some(grandparent) = world.parent(parent) else {
                    continue;
                };
                for (at, &entity) in siblings.iter().enumerate().rev() {
                    if is_chosen(at) {
                        moves.push((entity, grandparent, Spot::After(parent)));
                    }
                }
            }
            Way::In => {
                let mut into = None;
                for (at, &entity) in siblings.iter().enumerate() {
                    if !is_chosen(at) {
                        into = Some(entity);
                    } else if let Some(into) = into {
                        moves.push((entity, into, Spot::Last));
                    }
                }
            }
        }
    }
    moves
}

/// `entities`, entities of `world`, in the order of a walk of its tree, depth first, each parent's
/// children in their order: what a drag of several carries, in that order. It reads the children
/// of each of their ancestors once.
pub(crate) fn tree_order(world: &World, entities: &[Entity]) -> Vec<Entity> {
    let mut ranks: HashMap<Entity, usize> = HashMap::new();
    // Its root, then its ancestors' ranks and its own, from the root down.
    let mut key = |entity: Entity| -> (Entity, Vec<usize>) {
        let mut root = entity;
        let mut key = Vec::new();
        while let Some(parent) = world.parent(root) {
            if !ranks.contains_key(&root) {
                ranks.extend(
                    world
                        .children(parent)
                        .enumerate()
                        .map(|(at, child)| (child, at)),
                );
            }
            key.push(ranks[&root]);
            root = parent;
        }
        key.reverse();
        (root, key)
    };
    let mut keyed: Vec<((Entity, Vec<usize>), Entity)> = entities
        .iter()
        .map(|&entity| (key(entity), entity))
        .collect();
    keyed.sort();
    keyed.into_iter().map(|(_, entity)| entity).collect()
}

#[cfg(test)]
mod tests {
    use slime_world::{Name, PersistentId};

    use super::*;

    /// A level, `yard`, of five children, `a` to `e`, each named; a spawned entity has an identity.
    fn row() -> (World, Entity, [Entity; 5]) {
        let mut world = World::new();
        let yard = world.spawn();
        let children = ["a", "b", "c", "d", "e"].map(|name| {
            let entity = world.spawn();
            world.insert(entity, Name(name.to_owned()));
            world.set_parent(entity, Some(yard)).expect("alive");
            entity
        });
        (world, yard, children)
    }

    /// The names of `yard`'s children once `moves` of a new [`row`] applied.
    fn applied(moves: impl Fn([Entity; 5], &World) -> Vec<(Entity, Entity, Spot)>) -> Vec<String> {
        let (mut world, yard, children) = row();
        for command in moved(&world, &moves(children, &world)) {
            world.apply(&command).expect("applied");
        }
        world
            .children(yard)
            .map(|child| world.get::<Name>(child).expect("named").0.clone())
            .collect()
    }

    #[test]
    fn moves_count_their_ranks_as_the_world_does_once_those_before_applied() {
        let (world, yard, [a, b, c, _, e]) = row();
        // Several before one, after one, and last, in their order.
        assert_eq!(
            applied(|[a, b, _, d, _], _| vec![
                (d, yard, Spot::Before(b)),
                (a, yard, Spot::Before(b))
            ]),
            ["d", "a", "b", "c", "e"]
        );
        assert_eq!(
            applied(|[a, b, _, d, _], _| vec![
                (a, yard, Spot::After(d)),
                (b, yard, Spot::After(a))
            ]),
            ["c", "d", "a", "b", "e"]
        );
        assert_eq!(
            applied(|[a, b, ..], _| vec![(b, yard, Spot::Last), (a, yard, Spot::Last)]),
            ["c", "d", "e", "b", "a"]
        );
        // Into another, and nothing where nothing moves.
        assert_eq!(
            applied(|[a, b, .., e], _| vec![(a, e, Spot::Last), (b, e, Spot::Last)]),
            ["c", "d", "e"]
        );
        assert!(moved(&world, &[(c, yard, Spot::After(b))]).is_empty());
        assert!(moved(&world, &[(e, yard, Spot::Last)]).is_empty());
        assert_eq!(moved(&world, &[(a, yard, Spot::After(b))]).len(), 1);
    }

    /// Under the root of a level of several files, an entity put beside another goes to its file,
    /// and one put beside that one in the same moves too.
    #[test]
    fn an_entity_put_beside_another_goes_to_its_file() {
        let mut world = World::new();
        let id = slime_assets::AssetId::from_u128;
        let mut scenes = slime_world::SceneLibrary::new();
        let level = "layout = 2\n\n[entities.a]\n\n[entities.b]\n\n[entities.c]\n";
        scenes.insert_file(id(1), "yard.scene", level);
        let level = scenes.resolve(world.registry(), id(1)).expect("the level");
        let yard = world.spawn_scene("yard", &level).expect("made");
        let children: Vec<Entity> = world.children(yard).collect();
        let [a, b, c] = children[..] else {
            panic!("{children:?}");
        };
        let root = PersistentId::new(["yard"]);
        let north = Command::AddPart {
            level: root.clone(),
            part: "north".to_owned(),
            scene: id(2),
            path: "north.scene".to_owned(),
        };
        world.apply(&north).expect("added");
        let to_north = Command::Reparent {
            entity: world.persistent_id(c).expect("an identity"),
            parent: Some(root),
            rank: None,
            file: Some("north".to_owned()),
        };
        world.apply(&to_north).expect("moved");
        // The order of the files is that of the children: `b` stands before `c` already.
        for command in moved(
            &world,
            &[(b, yard, Spot::Before(c)), (a, yard, Spot::After(b))],
        ) {
            world.apply(&command).expect("applied");
        }
        assert_eq!(world.children(yard).collect::<Vec<_>>(), [b, a, c]);
        for entity in [a, b, c] {
            assert_eq!(world.file_of(entity), Some("north"));
        }
        assert!(moved(&world, &[(b, yard, Spot::Before(a))]).is_empty());
        // Last of the root is last of its own file, where the level's own come first.
        let to_own = Command::Reparent {
            entity: world.persistent_id(c).expect("an identity"),
            parent: Some(PersistentId::new(["yard"])),
            rank: None,
            file: Some(".".to_owned()),
        };
        world.apply(&to_own).expect("moved");
        assert_eq!(world.children(yard).collect::<Vec<_>>(), [c, b, a]);
        assert!(moved(&world, &[(c, yard, Spot::Last)]).is_empty());
        assert!(moved(&world, &[(a, yard, Spot::Last)]).is_empty());
        for command in moved(&world, &[(b, yard, Spot::Last)]) {
            world.apply(&command).expect("applied");
        }
        assert_eq!(world.children(yard).collect::<Vec<_>>(), [c, a, b]);
        // Beside the last of another file, in the same place among the children: the file alone
        // changes.
        for command in moved(&world, &[(a, yard, Spot::After(c))]) {
            world.apply(&command).expect("applied");
        }
        assert_eq!(world.children(yard).collect::<Vec<_>>(), [c, a, b]);
        assert_eq!(world.file_of(a), Some("."));
    }

    #[test]
    fn a_move_refuses_a_root_a_cycle_and_a_place_beside_itself() {
        let (mut world, yard, [a, b, ..]) = row();
        world.set_parent(b, Some(a)).expect("alive");
        assert!(refusal(&world, yard, a, Spot::Last).is_some(), "a root");
        assert!(
            refusal(&world, a, b, Spot::Last).is_some(),
            "into its child"
        );
        assert!(refusal(&world, a, a, Spot::Last).is_some(), "into itself");
        assert!(
            refusal(&world, a, yard, Spot::Before(a)).is_some(),
            "beside itself"
        );
        assert!(refusal(&world, b, yard, Spot::Before(a)).is_none());
    }

    #[test]
    fn the_keys_move_what_is_selected_together_in_its_order() {
        let keyed = |way: Way, picked: fn([Entity; 5]) -> Vec<Entity>| {
            applied(move |children, world| moves(world, &picked(children), way))
        };
        assert_eq!(
            keyed(Way::Up, |[_, _, c, d, _]| vec![c, d]),
            ["a", "c", "d", "b", "e"]
        );
        assert_eq!(
            keyed(Way::Up, |[a, _, c, ..]| vec![a, c]),
            ["a", "c", "b", "d", "e"]
        );
        assert_eq!(
            keyed(Way::Down, |[_, b, c, ..]| vec![b, c]),
            ["a", "d", "b", "c", "e"]
        );
        assert_eq!(
            keyed(Way::Down, |[.., c, _, e]| vec![c, e]),
            ["a", "b", "d", "c", "e"]
        );
        assert_eq!(
            keyed(Way::In, |[_, _, c, d, _]| vec![c, d]),
            ["a", "b", "e"]
        );
        let (mut world, yard, [a, b, c, d, e]) = row();
        for way in [Way::In, Way::Out] {
            for command in moved(&world, &moves(&world, &[c, d], way)) {
                world.apply(&command).expect("applied");
            }
            if way == Way::In {
                assert_eq!(world.children(b).collect::<Vec<_>>(), [c, d]);
            }
        }
        assert_eq!(world.children(yard).collect::<Vec<_>>(), [a, b, c, d, e]);
    }

    #[test]
    fn the_tree_order_walks_depth_first() {
        let (mut world, _, [a, b, c, d, e]) = row();
        world.set_parent(e, Some(b)).expect("alive");
        assert_eq!(tree_order(&world, &[d, e, a, c]), [a, e, c, d]);
    }
}
