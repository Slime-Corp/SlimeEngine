//! Where one may walk: what stands in the way ([`Collider`]) and where the ground ends
//! ([`Bounds`]). The ground is flat, at the height where the person stands; relief comes with the
//! engine's physics, which will take this module's place.
//!
//! Places on the ground are x and z in metres: x to the east, z to the south.

use slime_math::{DVec2, DVec3, atan2, sin_cos};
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

/// The ground that one may walk, a rectangle around its entity's origin, along the world's axes.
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
                if distance >= radius {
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
    obstacles_that(world, |_| true)
}

/// Those of the [`obstacles`] of `world` whose entity is `root` or below it.
pub(crate) fn obstacles_below(world: &World, root: Entity) -> Vec<Obstacle> {
    obstacles_that(world, |entity| {
        std::iter::successors(Some(entity), |&entity| world.parent(entity)).any(|at| at == root)
    })
}

fn obstacles_that(world: &World, keep: impl Fn(Entity) -> bool) -> Vec<Obstacle> {
    let mut found: Vec<Obstacle> = world
        .query::<&Collider>()
        .filter(|&(entity, _)| !world.is_hidden(entity) && keep(entity))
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
        let key = |obstacle: &Obstacle| [obstacle.center.x, obstacle.center.y, obstacle.base];
        let [a, b] = [key(a), key(b)];
        a.iter()
            .zip(&b)
            .map(|(a, b)| a.total_cmp(b))
            .find(|order| order.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    found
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
