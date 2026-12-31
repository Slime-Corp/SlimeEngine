//! Where one may walk: what stands in the way ([`Collider`]) and where the ground ends
//! ([`Bounds`]). The ground is flat but where a [`Relief`] raises or hollows it; what stands on it may
//! be walked on too, a step of stairs or an upper floor. The engine's physics will take this module's
//! place.
//!
//! Places on the ground are x and z in metres: x to the east, z to the south.

use slime_math::{DVec2, DVec3, atan2, hypot, sin_cos};
use slime_reflect::Reflect;
use slime_world::{Component, Entity, World};

/// What stands in the way of whoever walks: a shape that rises from its entity's origin, which is
/// the middle of its base. It is placed, turned about the vertical and scaled with its entity; the
/// entity's stretch, which is its mesh's alone, leaves it as it is.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "open_world::Collider")]
pub enum Collider {
    /// A box.
    Box {
        /// Half its size along the entity's x axis, in metres.
        #[reflect(range(min = 0.0), unit = "m")]
        half_x: f32,
        /// Half its size along the entity's z axis, in metres.
        #[reflect(range(min = 0.0), unit = "m")]
        half_z: f32,
        /// How high it rises, in metres.
        #[reflect(range(min = 0.0), unit = "m")]
        height: f32,
    },
    /// An upright cylinder.
    Cylinder {
        /// Its radius, in metres.
        #[reflect(range(min = 0.0), unit = "m")]
        radius: f32,
        /// How high it rises, in metres.
        #[reflect(range(min = 0.0), unit = "m")]
        height: f32,
    },
}

impl Component for Collider {}

/// The ground that one may walk, a rectangle around its entity's origin and at its height, along the
/// world's axes.
/// One entity of the place holds it.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "open_world::Bounds")]
pub struct Bounds {
    /// Half its size along x, in metres.
    #[reflect(range(min = 0.0), unit = "m")]
    pub half_x: f32,
    /// Half its size along z, in metres.
    #[reflect(range(min = 0.0), unit = "m")]
    pub half_z: f32,
}

impl Component for Bounds {}

/// How the ground rises and falls over a part of the place, a grid of heights that starts at its
/// entity's origin and goes along the world's axes; between four of them the ground is smooth, and
/// around the grid it is flat. The mesh of the ground is made of the same heights
/// (`place/relief.py`), and what stands on it is placed at them. One entity of the place holds it, or
/// none.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "open_world::Relief")]
pub struct Relief {
    /// From a height to the next, along x as along z, in metres.
    #[reflect(range(above = 0.0), unit = "m")]
    pub step: f32,
    /// How many heights a row has.
    pub columns: u32,
    /// The heights above the ground's own, below zero in a hollow, in metres: row after row to the
    /// south, each from west to east. A last row that is not whole is left out.
    pub heights: Vec<f32>,
}

impl Component for Relief {}

impl Relief {
    /// How much it raises the ground at `offset` from its first height.
    fn rise(&self, offset: DVec2) -> f64 {
        let columns = self.columns as usize;
        let rows = self.heights.len().checked_div(columns).unwrap_or(0);
        if columns < 2 || rows < 2 {
            return 0.0;
        }
        let last = DVec2::new((columns - 1) as f64, (rows - 1) as f64);
        let at = offset / f64::from(self.step);
        if at.clamp(DVec2::ZERO, last) != at {
            return 0.0;
        }
        // The square it is in; the last one's far sides are in it too.
        let first = at.floor().min(last - 1.0);
        let within = at - first;
        let row = |down: usize| {
            let start = (first.y as usize + down) * columns + first.x as usize;
            let (west, east) = (self.heights[start], self.heights[start + 1]);
            f64::from(west) * (1.0 - within.x) + f64::from(east) * within.x
        };
        row(0) * (1.0 - within.y) + row(1) * within.y
    }
}

/// A [`Collider`] where the world places it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    shape: Shape,
    center: DVec2,
    /// How high above the world's origin its base and its top are, in metres.
    base: f64,
    top: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// `along` is the direction of its first axis on the ground, of length 1.
    Box {
        half: DVec2,
        along: DVec2,
    },
    Cylinder {
        radius: f64,
    },
}

/// The part of `offset` along `along`, of length 1, and along what is a quarter turn from it.
fn within(along: DVec2, offset: DVec2) -> DVec2 {
    DVec2::new(
        offset.x * along.x + offset.y * along.y,
        offset.y * along.x - offset.x * along.y,
    )
}

/// The offset whose parts along `along` and a quarter turn from it are `parts`: [`within`] undone.
fn without(along: DVec2, parts: DVec2) -> DVec2 {
    DVec2::new(
        parts.x * along.x - parts.y * along.y,
        parts.x * along.y + parts.y * along.x,
    )
}

impl Obstacle {
    /// Whether it stands somewhere between the heights `low` and `high`, in metres.
    pub(crate) fn meets(&self, low: f64, high: f64) -> bool {
        self.base < high && self.top > low
    }

    /// How high its top is above the world's origin, in metres: the height of whoever stands on it.
    pub(crate) fn top(&self) -> f64 {
        self.top
    }

    /// Whether it is a post, a trunk or another thing too thin to hide a person.
    pub fn is_thin(&self) -> bool {
        const THIN: f64 = 0.3;
        match self.shape {
            Shape::Box { half, .. } => half.x < THIN && half.y < THIN,
            Shape::Cylinder { radius } => radius < THIN,
        }
    }

    /// Whether it stands within `margin` metres of `at` on the ground, whatever its height.
    pub fn is_near(&self, at: DVec2, margin: f64) -> bool {
        self.push_out(at, margin).is_some()
    }

    /// Whether `point` is within `margin` metres of it, or inside.
    pub fn holds(&self, point: DVec3, margin: f64) -> bool {
        self.meets(point.y - margin, point.y + margin)
            && self
                .push_out(DVec2::new(point.x, point.z), margin)
                .is_some()
    }

    /// Where a circle of `radius` at `at` must move to overlap it no more, if it does: straight
    /// away from its side, so that what walks into it slides along it.
    pub(crate) fn push_out(&self, at: DVec2, radius: f64) -> Option<DVec2> {
        let offset = at - self.center;
        match self.shape {
            Shape::Box { half, along } => {
                let inside = within(along, offset);
                let away = inside - inside.clamp(-half, half);
                let distance = away.length();
                // Its middle inside is an overlap whatever its size, a point's too.
                if distance >= radius && distance > 0.0 {
                    return None;
                }
                let out = if distance > 1e-9 {
                    inside + away * ((radius - distance) / distance)
                } else {
                    // Its middle is inside: out through the nearest side.
                    let depth = half - inside.abs();
                    if depth.x < depth.y {
                        DVec2::new(inside.x.signum() * (half.x + radius), inside.y)
                    } else {
                        DVec2::new(inside.x, inside.y.signum() * (half.y + radius))
                    }
                };
                Some(self.center + without(along, out))
            }
            Shape::Cylinder { radius: own } => {
                let (distance, reach) = (offset.length(), own + radius);
                if distance >= reach {
                    None
                } else if distance > 1e-9 {
                    Some(self.center + offset * (reach / distance))
                } else {
                    Some(self.center + DVec2::new(reach, 0.0))
                }
            }
        }
    }
}

/// The colliders of `world` where they stand, those hidden left out, as nothing is there. The order
/// is that of their places, not of the world's storage, which a save loaded changes.
pub fn obstacles(world: &World) -> Vec<Obstacle> {
    obstacles_that(world, |_, _| true)
}

/// Those of the [`obstacles`] of `world` that may stand within `margin` metres of `at` on the
/// ground, whatever their height.
pub fn obstacles_near(world: &World, at: DVec2, margin: f64) -> Vec<Obstacle> {
    obstacles_that(world, |entity, collider| {
        is_near(world, entity, collider, at, margin)
    })
}

/// Those of the [`obstacles`] of `world` whose entity is `root` or below it.
pub(crate) fn obstacles_below(world: &World, root: Entity) -> Vec<Obstacle> {
    obstacles_that(world, |entity, _| is_below(world, entity, root))
}

/// The [`obstacles_near`] `at` but those whose entity is `root` or below it.
pub(crate) fn obstacles_near_but(
    world: &World,
    at: DVec2,
    margin: f64,
    root: Entity,
) -> Vec<Obstacle> {
    obstacles_that(world, |entity, collider| {
        is_near(world, entity, collider, at, margin) && !is_below(world, entity, root)
    })
}

/// Whether `entity` is `root` or below it.
fn is_below(world: &World, entity: Entity, root: Entity) -> bool {
    std::iter::successors(Some(entity), |&entity| world.parent(entity)).any(|at| at == root)
}

/// Whether the circle around the `collider` of `entity`, however it is turned, comes within `margin`
/// metres of `at`: most of a place is far, and this costs less than to say where each thing stands.
fn is_near(world: &World, entity: Entity, collider: &Collider, at: DVec2, margin: f64) -> bool {
    let Some(placed) = world.global_transform(entity) else {
        return false;
    };
    let across = match *collider {
        Collider::Box { half_x, half_z, .. } => hypot(f64::from(half_x), f64::from(half_z)),
        Collider::Cylinder { radius, .. } => radius.into(),
    };
    let reach = across * f64::from(placed.scale.abs()) + margin;
    let away = DVec2::new(placed.translation.x, placed.translation.z) - at;
    away.length_squared() <= reach * reach
}

fn obstacles_that(world: &World, keep: impl Fn(Entity, &Collider) -> bool) -> Vec<Obstacle> {
    let mut found: Vec<Obstacle> = world
        .query::<&Collider>()
        .filter(|&(entity, collider)| !world.is_hidden(entity) && keep(entity, collider))
        .filter_map(|(entity, collider)| {
            let placed = world.global_transform(entity)?;
            let scale = f64::from(placed.scale.abs());
            let axis = placed.rotation * slime_math::Vec3::X;
            let (sin, cos) = sin_cos(atan2(f64::from(axis.z), f64::from(axis.x)));
            let (shape, height) = match *collider {
                Collider::Box {
                    half_x,
                    half_z,
                    height,
                } => (
                    Shape::Box {
                        half: DVec2::new(half_x.into(), half_z.into()) * scale,
                        along: DVec2::new(cos, sin),
                    },
                    height,
                ),
                Collider::Cylinder { radius, height } => (
                    Shape::Cylinder {
                        radius: f64::from(radius) * scale,
                    },
                    height,
                ),
            };
            Some(Obstacle {
                shape,
                center: DVec2::new(placed.translation.x, placed.translation.z),
                base: placed.translation.y,
                top: placed.translation.y + f64::from(height) * scale,
            })
        })
        .collect();
    found.sort_by(|a, b| {
        // Two that are equal in all of it are the same obstacle.
        let key = |obstacle: &Obstacle| {
            let shape = match obstacle.shape {
                Shape::Box { half, along } => [half.x, half.y, along.x, along.y],
                Shape::Cylinder { radius } => [radius, 0.0, 0.0, 0.0],
            };
            let place = [obstacle.center.x, obstacle.center.y, obstacle.base];
            (place, obstacle.top, shape)
        };
        let ((place_a, top_a, shape_a), (place_b, top_b, shape_b)) = (key(a), key(b));
        (place_a.iter().chain([&top_a]).chain(&shape_a))
            .zip(place_b.iter().chain([&top_b]).chain(&shape_b))
            .map(|(a, b)| a.total_cmp(b))
            .find(|order| order.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    found
}

/// How high the ground of `world` is at `at`, in metres; `None` in a world without [`Bounds`].
pub fn ground_height(world: &World, at: DVec2) -> Option<f64> {
    let (entity, _) = world.query::<&Bounds>().next()?;
    let level = world.global_transform(entity)?.translation.y;
    let rise = world
        .query::<&Relief>()
        .next()
        .and_then(|(entity, relief)| {
            let first = world.global_transform(entity)?.translation;
            Some(relief.rise(at - DVec2::new(first.x, first.z)))
        });
    Some(level + rise.unwrap_or(0.0))
}

/// The nearest place to `at` within the ground of `world`, a circle of `radius` whole; `at` in a
/// world without [`Bounds`].
pub(crate) fn within_bounds(world: &World, at: DVec2, radius: f64) -> DVec2 {
    let Some((entity, bounds)) = world.query::<&Bounds>().next() else {
        return at;
    };
    let center = world
        .global_transform(entity)
        .map_or(DVec2::ZERO, |placed| {
            DVec2::new(placed.translation.x, placed.translation.z)
        });
    let half = DVec2::new(bounds.half_x.into(), bounds.half_z.into());
    let half = (half - DVec2::new(radius, radius)).max(DVec2::ZERO);
    center + (at - center).clamp(-half, half)
}

#[cfg(test)]
mod tests {
    use slime_math::Quat;
    use slime_world::{Hidden, Transform};

    use super::*;

    /// The one obstacle of a world that holds `collider` at `transform`.
    fn obstacle(collider: Collider, transform: Transform) -> Obstacle {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, transform);
        world.insert(entity, collider);
        world.update_transforms();
        let found = obstacles(&world);
        assert_eq!(found.len(), 1);
        found[0]
    }

    const WALL: Collider = Collider::Box {
        half_x: 2.0,
        half_z: 0.5,
        height: 3.0,
    };

    /// The height of the ground at `at`, of a world whose ground is at 1 m and holds a grid that
    /// starts at 10, 20.
    fn height_at(columns: u32, heights: &[f32], at: DVec2) -> f64 {
        let mut world = World::new();
        let ground = world.spawn();
        world.insert(ground, Transform::from_translation(DVec3::Y));
        let (half_x, half_z) = (50.0, 50.0);
        world.insert(ground, Bounds { half_x, half_z });
        let relief = world.spawn();
        let first = DVec3::new(10.0, 0.0, 20.0);
        world.insert(relief, Transform::from_translation(first));
        world.insert(
            relief,
            Relief {
                step: 2.0,
                columns,
                heights: heights.to_vec(),
            },
        );
        world.update_transforms();
        ground_height(&world, at).expect("a ground")
    }

    #[test]
    fn the_ground_is_smooth_between_its_heights_and_flat_around_them() {
        let heights = [0.0, 1.0, 3.0, -4.0, 0.0, 0.0];
        for (x, z, expected) in [
            (10.0, 20.0, 1.0),
            (14.0, 20.0, 4.0),
            (10.0, 22.0, -3.0),
            (13.0, 20.0, 3.0),
            (10.0, 21.0, -1.0),
            (11.0, 21.0, 0.25),
            (14.0, 22.0, 1.0),
            (9.9, 21.0, 1.0),
            (12.0, 22.1, 1.0),
        ] {
            let height = height_at(3, &heights, DVec2::new(x, z));
            assert!((height - expected).abs() < 1e-6, "{x}, {z}: {height}");
        }
    }

    #[test]
    fn a_grid_that_is_not_whole_is_read_as_far_as_it_goes() {
        let inside = DVec2::new(11.0, 21.0);
        for (columns, count) in [(0, 9), (1, 9), (4, 7), (u32::MAX, 9), (3, 0)] {
            assert_eq!(height_at(columns, &vec![5.0; count], inside), 1.0);
        }
        assert_eq!(height_at(4, &[5.0; 11], inside), 6.0);
    }

    #[test]
    fn what_is_near_is_what_can_be_met_there() {
        let mut world = World::new();
        for (number, half_x) in [0.1, 0.8, 3.0, 9.0].into_iter().enumerate() {
            let wall = world.spawn();
            let turned = Quat::from_rotation_y(number as f32);
            world.insert(
                wall,
                Transform {
                    rotation: turned,
                    ..Transform::from_translation(DVec3::new(number as f64 * 4.0, 0.0, 1.0))
                },
            );
            let (half_z, height) = (0.2, 1.0);
            world.insert(
                wall,
                Collider::Box {
                    half_x,
                    half_z,
                    height,
                },
            );
        }
        world.update_transforms();
        let all = obstacles(&world);
        assert_eq!(all.len(), 4);
        for x in -30..60 {
            let at = DVec2::new(f64::from(x) * 0.5, 0.5);
            let near = obstacles_near(&world, at, 0.5);
            let met = |of: &[Obstacle]| of.iter().filter(|one| one.is_near(at, 0.5)).count();
            assert_eq!(met(&near), met(&all), "at {at}");
        }
        assert!(obstacles_near(&world, DVec2::new(-20.0, 0.0), 0.5).is_empty());
    }

    #[test]
    fn a_circle_leaves_a_box_by_its_nearest_side_whichever_way_the_box_is_turned() {
        let wall = obstacle(
            WALL,
            Transform::from_translation(DVec3::new(10.0, 0.0, 0.0)),
        );
        let out = wall.push_out(DVec2::new(10.5, 0.7), 0.4).expect("overlaps");
        assert!(out.abs_diff_eq(DVec2::new(10.5, 0.9), 1e-9), "{out}");
        assert_eq!(wall.push_out(DVec2::new(10.5, 0.95), 0.4), None);
        // Its middle inside the box.
        let out = wall.push_out(DVec2::new(11.8, 0.1), 0.4).expect("inside");
        assert!(out.abs_diff_eq(DVec2::new(12.4, 0.1), 1e-9), "{out}");
        // A quarter turn: its long side lies along z.
        let turned = Transform {
            rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            ..Transform::IDENTITY
        };
        let wall = obstacle(WALL, turned);
        assert_eq!(wall.push_out(DVec2::new(1.5, 0.0), 0.4), None);
        let out = wall.push_out(DVec2::new(0.7, 1.5), 0.4).expect("overlaps");
        assert!(out.abs_diff_eq(DVec2::new(0.9, 1.5), 1e-6), "{out}");
    }

    #[test]
    fn a_circle_leaves_a_cylinder_straight_away_from_its_axis() {
        let post = Collider::Cylinder {
            radius: 1.0,
            height: 2.0,
        };
        let post = obstacle(post, Transform::IDENTITY);
        let out = post.push_out(DVec2::new(0.6, 0.8), 0.5).expect("overlaps");
        assert!(out.abs_diff_eq(DVec2::new(0.9, 1.2), 1e-9), "{out}");
        let out = post.push_out(DVec2::ZERO, 0.5).expect("at its axis");
        assert!((out.length() - 1.5).abs() < 1e-9);
        assert_eq!(post.push_out(DVec2::new(1.5, 0.0), 0.5), None);
    }

    #[test]
    fn a_collider_is_scaled_with_its_entity_and_rises_from_its_origin() {
        let transform = Transform {
            translation: DVec3::new(0.0, 2.0, 0.0),
            scale: 2.0,
            stretch: slime_math::Vec3::splat(5.0),
            ..Transform::IDENTITY
        };
        let wall = obstacle(WALL, transform);
        assert!(wall.push_out(DVec2::new(4.2, 0.0), 0.4).is_some());
        assert!(wall.push_out(DVec2::new(4.5, 0.0), 0.4).is_none());
        assert!(!wall.meets(0.0, 1.8), "one walks under it");
        assert!(wall.meets(7.9, 9.0) && !wall.meets(8.1, 9.0));
        assert!(wall.holds(DVec3::new(0.0, 5.0, 0.0), 0.1));
        assert!(!wall.holds(DVec3::new(0.0, 1.5, 0.0), 0.1));
        assert!(wall.holds(DVec3::new(0.0, 5.0, 0.0), 0.0), "a point inside");
        assert!(!wall.holds(DVec3::new(0.0, 5.0, 1.1), 0.0));
    }

    #[test]
    fn a_hidden_collider_stands_in_no_ones_way() {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, Transform::IDENTITY);
        world.insert(entity, WALL);
        world.insert(entity, Hidden);
        assert_eq!(obstacles(&world), []);
    }

    #[test]
    fn the_ground_ends_at_its_bounds() {
        let mut world = World::new();
        let ground = world.spawn();
        world.insert(
            ground,
            Transform::from_translation(DVec3::new(5.0, 0.0, 0.0)),
        );
        world.insert(
            ground,
            Bounds {
                half_x: 3.0,
                half_z: 2.0,
            },
        );
        world.update_transforms();
        let kept = within_bounds(&world, DVec2::new(0.0, 9.0), 0.5);
        assert_eq!(kept, DVec2::new(2.5, 1.5));
        // Narrower than the circle: its middle.
        assert_eq!(within_bounds(&world, DVec2::new(0.0, 9.0), 7.0).x, 5.0);
    }
}
