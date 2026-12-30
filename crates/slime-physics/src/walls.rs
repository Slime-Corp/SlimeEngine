//! What never moves, apart from the worlds that it stops.

use slime_math::{DVec3, Mat3, Vec3};

use crate::body::{Refused, Surface, Wall, check_box, checked_pose};
use crate::bounds::{Bounds, Tree};
use crate::hash::Hash;

/// The boxes that never move, which a [`World`](crate::World) is given at each step.
///
/// They are held apart so that several worlds meet the same ones, held once, and so that a world's copy leaves them out.
#[derive(Clone, Debug)]
pub struct Walls {
    walls: Vec<Fixed>,
    tree: Tree,
    /// Of every wall, in their order: a world knows by it that it is given others.
    hash: u64,
}

/// A wall, as the search for contacts reads it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fixed {
    pub position: DVec3,
    pub axes: Mat3,
    pub half_size: Vec3,
    pub surface: Surface,
}

impl Walls {
    /// These walls, for any count of worlds.
    ///
    /// # Errors
    ///
    /// The first wall that is not well made, as [`Wall`] says, by its rank and by what is wrong with it.
    pub fn new(walls: impl IntoIterator<Item = Wall>) -> Result<Self, (usize, Refused)> {
        let mut hash = Hash::new();
        let mut fixed = Vec::new();
        for (rank, wall) in walls.into_iter().enumerate() {
            if rank >= crate::contact::WALL as usize {
                return Err((rank, Refused::Count));
            }
            let refused = |why| (rank, why);
            let (position, rotation) =
                checked_pose(wall.position, wall.rotation).map_err(refused)?;
            check_box(wall.half_size, wall.surface).map_err(refused)?;
            hash.place(position);
            hash.rotation(rotation);
            hash.vector(wall.half_size);
            hash.number(wall.surface.friction);
            hash.number(wall.surface.restitution);
            fixed.push(Fixed {
                position,
                axes: Mat3::from_quat(rotation),
                half_size: wall.half_size,
                surface: wall.surface,
            });
        }
        let mut tree = Tree::default();
        let bounds = fixed
            .iter()
            .map(|wall| Bounds::of_box(wall.position, &wall.axes, wall.half_size));
        tree.build(&bounds.collect::<Vec<_>>());
        Ok(Self {
            walls: fixed,
            tree,
            hash: hash.finish(),
        })
    }

    pub(crate) fn hash(&self) -> u64 {
        self.hash
    }

    pub(crate) fn tree(&self) -> &Tree {
        &self.tree
    }

    /// The wall of this rank, among those that the tree found.
    pub(crate) fn get(&self, rank: u32) -> &Fixed {
        &self.walls[rank as usize]
    }
}
