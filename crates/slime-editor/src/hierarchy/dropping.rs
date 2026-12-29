//! Where what is dragged in the hierarchy goes.

use std::collections::HashSet;

use slime_world::{Entity, World};

use crate::arrange::{self, Spot};
use crate::handles;

/// Where what is dropped on a row goes: before its entity, among its siblings, after it, or into
/// it, as its last children (`docs/adr/0168-rearranging-the-hierarchy.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    Before,
    After,
    Into,
}

impl Place {
    /// The place of a drop `at` a row's height from its top, 0, to its bottom, 1: its top quarter
    /// before, its bottom quarter after, between into.
    pub(super) fn at(at: f32) -> Self {
        if at < 0.25 {
            Self::Before
        } else if at > 0.75 {
            Self::After
        } else {
            Self::Into
        }
    }

    /// The parent under which what is dropped on `target`'s row goes, and its spot among the
    /// parent's children; none before or after a root.
    pub(super) fn spot(self, world: &World, target: Entity) -> Option<(Entity, Spot)> {
        Some(match self {
            Self::Before => (world.parent(target)?, Spot::Before(target)),
            Self::After => (world.parent(target)?, Spot::After(target)),
            Self::Into => (target, Spot::Last),
        })
    }
}

/// What a drag of `source`'s row carries, `selection` selected: the outermost of what is selected
/// below the level's root, as the operations move it, when the row is selected; its entity alone
/// otherwise.
pub(super) fn dragged(world: &World, source: Entity, selection: &[Entity]) -> Vec<Entity> {
    if selection.contains(&source) {
        handles::outermost_below_root(world, selection)
    } else {
        vec![source]
    }
}

/// Where `dragged`, what a drag carries, goes once dropped at `place` in `target`'s row: the parent
/// and the first one's spot among its children, or none where one of them may not go
/// ([`arrange::refusal`]). Dropped before or after one of its own, it goes where that one stands,
/// before the first of its siblings after it that the drag does not carry.
pub(super) fn drop_spot(
    world: &World,
    dragged: &[Entity],
    target: Entity,
    place: Place,
) -> Option<(Entity, Spot)> {
    let (parent, mut spot) = place.spot(world, target)?;
    if place != Place::Into && dragged.contains(&target) {
        let carried: HashSet<Entity> = dragged.iter().copied().collect();
        spot = world
            .children(parent)
            .skip_while(|&child| child != target)
            .find(|child| !carried.contains(child))
            .map_or(Spot::Last, Spot::Before);
    }
    let allowed = !dragged.is_empty()
        && dragged
            .iter()
            .all(|&entity| arrange::refusal(world, entity, parent, spot).is_none());
    allowed.then_some((parent, spot))
}
