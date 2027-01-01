//! What never moves, apart from the worlds that it stops.

use slime_math::{DVec3, Mat3};

use crate::body::{Refused, Surface, Wall, checked_pose};
use crate::bounds::{Bounds, Through, Tree};
use crate::collide::{Turned, Whole};
use crate::ground::{Ground, Laid, UNDER};
use crate::hash::Hash;
use crate::hull::Hull;
use crate::layers::Layers;
use crate::ray::{Entry, Line};
use crate::shape::Shape;
use crate::state::placed_centre;

/// The shapes and the grounds that never move, which a [`World`](crate::World) is given at each step.
///
/// They are held apart so that several worlds meet the same ones, held once, and so that a world's copy leaves them out.
#[derive(Clone, Debug)]
pub struct Walls {
    walls: Vec<Fixed>,
    tree: Tree,
    /// How far from its centre the largest of them goes.
    pub(crate) largest: f64,
    grounds: Vec<Laid>,
    /// Of the boxes around the grounds.
    ground_tree: Tree,
    /// Of every wall, in their order.
    hash: u64,
}

/// A wall, as the search for contacts reads it.
#[derive(Clone, Debug)]
pub(crate) struct Fixed {
    /// Of its centre, on the grid.
    pub position: DVec3,
    pub shape: Turned,
    /// If it is one.
    hull: Option<Hull>,
    pub surface: Surface,
    pub layers: Layers,
}

impl Fixed {
    pub fn whole(&self) -> Whole<'_> {
        Whole {
            turned: &self.shape,
            solid: self.hull.as_ref().map(Hull::solid),
        }
    }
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
            wall.shape.check().map_err(refused)?;
            wall.surface.check().map_err(refused)?;
            hash.place(position);
            hash.rotation(rotation);
            hash.shape(&wall.shape);
            hash.surface(&wall.surface);
            // Not its layers, which no step reads: bodies need not look for their neighbours again when they alone change.
            let hull = match &wall.shape {
                Shape::Hull(hull) => Some(hull.clone()),
                _ => None,
            };
            fixed.push(Fixed {
                position: placed_centre(position, rotation, wall.shape.centre()),
                shape: Turned::new(&wall.shape, Mat3::from_quat(rotation)),
                hull,
                surface: wall.surface,
                layers: wall.layers,
            });
        }
        let mut tree = Tree::default();
        let bounds = fixed
            .iter()
            .map(|wall| Bounds::around(wall.position, wall.whole()));
        tree.build_to_last(&bounds.collect::<Vec<_>>());
        let sizes = fixed.iter().map(|wall| wall.shape.farthest());
        Ok(Self {
            largest: sizes.fold(0.0, f64::max),
            walls: fixed,
            tree,
            grounds: Vec::new(),
            ground_tree: Tree::default(),
            hash: hash.finish(),
        })
    }

    /// These walls, and these grounds in the place of those that they had.
    ///
    /// # Errors
    ///
    /// The first ground that is not well made, as [`Ground`] says, by its rank and by what is wrong with it.
    pub fn with_grounds(
        mut self,
        grounds: impl IntoIterator<Item = Ground>,
    ) -> Result<Self, (usize, Refused)> {
        self.grounds.clear();
        for (rank, ground) in grounds.into_iter().enumerate() {
            if rank >= crate::contact::WALL as usize {
                return Err((rank, Refused::Count));
            }
            self.grounds
                .push(Laid::new(ground).map_err(|why| (rank, why))?);
        }
        let bounds: Vec<_> = self.grounds.iter().map(Laid::bounds).collect();
        self.ground_tree.build_to_last(&bounds);
        Ok(self)
    }

    /// Of all that a step reads. Without a ground, it is that of the walls alone.
    pub(crate) fn hash(&self) -> u64 {
        if self.grounds.is_empty() {
            return self.hash;
        }
        let mut hash = Hash::new();
        hash.word(self.hash);
        for ground in &self.grounds {
            hash.place(ground.position);
            hash.rotation(ground.rotation);
            hash.word(ground.built().hash);
            hash.surface(&ground.surface);
        }
        hash.finish()
    }

    /// The grounds, whose ranks [`ground_tree`](Self::ground_tree) gives.
    pub(crate) fn grounds(&self) -> &[Laid] {
        &self.grounds
    }

    pub(crate) fn ground_tree(&self) -> &Tree {
        &self.ground_tree
    }

    /// Calls `met` with each triangle that a line enters within `reach`, of the grounds that `is_seen` says, and the rank of its ground. It gives how far is still to be looked at.
    /// Whether a line that begins a hair under a ground begins on it is as [`Laid::see`] says.
    pub(crate) fn along_grounds<'a>(
        &'a self,
        line: &Line,
        reach: f64,
        may_begin_on: bool,
        is_seen: impl Fn(&Laid) -> bool,
        mut met: impl FnMut(&'a Laid, u32, Entry, u32) -> f64,
    ) {
        // For what begins a little under a ground.
        let through = Through::new(line.from, line.direction, line.rounded() + UNDER);
        let mut left = reach;
        self.ground_tree.along(&through, reach, |rank| {
            let ground = &self.grounds[rank as usize];
            if is_seen(ground) {
                left = ground.along(line, left, may_begin_on, |entry, index| {
                    met(ground, rank, entry, index)
                });
            }
            left
        });
    }

    pub(crate) fn tree(&self) -> &Tree {
        &self.tree
    }

    #[cfg(test)]
    pub(crate) fn count(&self) -> u32 {
        self.walls.len() as u32
    }

    /// The wall of this rank, among those that the tree found.
    pub(crate) fn get(&self, rank: u32) -> &Fixed {
        &self.walls[rank as usize]
    }
}
