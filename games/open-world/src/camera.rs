//! The camera: behind the person and a little above, looking where the player looks. The engine's own
//! cameras take its place at M7.9.

use open_world_rules::{Look, Obstacle};
use slime_math::{DVec3, sin_cos};
use slime_render::Camera;

/// How far the camera is from the point it looks at, in metres, when nothing stands in between.
const DISTANCE: f64 = 4.5;
/// How steeply it looks down, in radians.
const PITCH: f64 = 0.24;
/// How high above the person's feet the point it looks at is, in metres.
const HEIGHT: f64 = 1.6;
/// How far it keeps from what stands around, in metres.
const MARGIN: f64 = 0.25;
/// The steps at which the line from the person to the camera is asked, in metres.
const SAMPLE: f64 = 0.05;

/// The camera behind the person whose feet are at `feet`, along `look`: nearer when one of
/// `obstacles` stands between them, so that it is never inside one.
pub(crate) fn follow(look: Look, feet: DVec3, obstacles: &[Obstacle]) -> Camera {
    let target = feet + DVec3::Y * HEIGHT;
    let (forward, _) = look.ground_axes();
    let (sin, cos) = sin_cos(PITCH);
    let back = DVec3::new(
        -f64::from(forward.x) * cos,
        sin,
        -f64::from(forward.y) * cos,
    );
    let clear = (1..=(DISTANCE / SAMPLE) as u32)
        .map(|sample| f64::from(sample) * SAMPLE)
        .take_while(|&along| {
            let at = target + back * along;
            !obstacles.iter().any(|obstacle| obstacle.holds(at, MARGIN))
        })
        .last();
    Camera {
        eye: target + back * clear.unwrap_or(SAMPLE),
        target,
        ..Camera::default()
    }
}

#[cfg(test)]
mod tests {
    use open_world_rules::{Collider, obstacles};
    use slime_world::{Transform, World};

    use super::*;

    const NORTH: Look = Look { yaw: 0.0 };

    /// A wall as wide as one wants, `height` metres high, `south` metres behind the origin.
    fn wall(south: f64, height: f32) -> Vec<Obstacle> {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(
            entity,
            Transform::from_translation(DVec3::new(0.0, 0.0, south)),
        );
        world.insert(
            entity,
            Collider::Box {
                half_x: 10.0,
                half_z: 0.5,
                height,
            },
        );
        world.update_transforms();
        obstacles(&world)
    }

    #[test]
    fn the_camera_is_behind_and_above_the_person_and_looks_where_the_player_looks() {
        let camera = follow(NORTH, DVec3::ZERO, &[]);
        let along = camera.target - camera.eye;
        assert!((along.length() - DISTANCE).abs() < 1e-6);
        assert!(along.x.abs() < 1e-6 && along.y < 0.0 && along.z < 0.0);
    }

    #[test]
    fn the_camera_comes_nearer_in_front_of_a_wall_and_passes_over_a_low_one() {
        let far = follow(NORTH, DVec3::ZERO, &wall(3.0, 1.0));
        assert!((far.eye.distance(far.target) - DISTANCE).abs() < 1e-6);
        for south in [3.0, 0.9] {
            let wall = wall(south, 6.0);
            let camera = follow(NORTH, DVec3::ZERO, &wall);
            assert!(camera.eye.z < south - 0.5, "{south}: {:?}", camera.eye);
            assert!(camera.eye != camera.target);
        }
    }
}
