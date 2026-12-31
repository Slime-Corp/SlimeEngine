//! The camera: behind the person's right shoulder and a little above, looking where the player looks. The engine's own
//! cameras take its place at M7.9.

use open_world_rules::{Look, Obstacle};
use slime_math::{DVec2, DVec3, sin_cos};
use slime_render::Camera;

/// How far the camera is from the point it looks at, in metres, when nothing stands in between.
const DISTANCE: f64 = 4.0;
/// How steeply it looks down, in radians.
const PITCH: f64 = 0.24;
/// How high above the person's feet the point it looks at is, in metres.
const HEIGHT: f64 = 1.6;
/// How far to the right of the person that point is, in metres, so that they do not hide what the
/// player looks at.
const ASIDE: f64 = 0.55;
/// Nearer than this to the point it looks at, in metres, it rises, to look over the person's head
/// rather than from inside it.
const NEAR: f64 = 0.9;
/// How far it rises when it touches that point, in metres.
const RISE: f64 = 0.8;
/// How far it keeps from what stands around, in metres.
const MARGIN: f64 = 0.25;
/// The steps at which the line from the person to the camera is asked, in metres.
const SAMPLE: f64 = 0.05;

/// How far around the person what stands may be in the camera's way, in metres on the ground.
pub(crate) const AROUND: f64 = DISTANCE + ASIDE + MARGIN;

/// How far one goes from `from` along `way`, of length 1, `most` metres at most, before one of
/// `obstacles`, or the ground, whose height `ground` says, is in the way. One passes a post, but never stops inside it: a lamp behind the
/// person would else press the camera against their head.
fn clear(
    from: DVec3,
    way: DVec3,
    most: f64,
    obstacles: &[Obstacle],
    ground: &impl Fn(DVec2) -> f64,
) -> f64 {
    let mut clear = 0.0;
    for sample in 1..=(most / SAMPLE).round() as u32 {
        let along = f64::from(sample) * SAMPLE;
        let at = from + way * along;
        if at.y < ground(DVec2::new(at.x, at.z)) + MARGIN {
            break;
        }
        let mut held = obstacles
            .iter()
            .filter(|obstacle| obstacle.holds(at, MARGIN));
        match held.next() {
            None => clear = along,
            Some(first) if first.is_thin() && held.all(Obstacle::is_thin) => {}
            Some(_) => break,
        }
    }
    clear
}

/// The camera behind the person whose feet are at `feet`, along `look`: nearer when one of
/// `obstacles`, or the ground, whose height `ground` says, stands between them, so that it is never
/// inside one.
pub(crate) fn follow(
    look: Look,
    feet: DVec3,
    obstacles: &[Obstacle],
    ground: &impl Fn(DVec2) -> f64,
) -> Camera {
    let (forward, right) = look.ground_axes();
    let right = DVec3::new(right.x.into(), 0.0, right.y.into());
    let above = feet + DVec3::Y * HEIGHT;
    let target = above + right * clear(above, right, ASIDE, obstacles, ground);
    let (sin, cos) = sin_cos(PITCH);
    let back = DVec3::new(
        -f64::from(forward.x) * cos,
        sin,
        -f64::from(forward.y) * cos,
    );
    // Against a wall it still has a direction to look along.
    let behind = clear(target, back, DISTANCE, obstacles, ground).max(SAMPLE);
    let eye = target + back * behind;
    let rise = clear(
        eye,
        DVec3::Y,
        RISE * (1.0 - behind / NEAR).max(0.0),
        obstacles,
        ground,
    );
    Camera {
        eye: eye + DVec3::Y * rise,
        target: target + DVec3::Y * rise,
        ..Camera::default()
    }
}

#[cfg(test)]
mod tests {
    use open_world_rules::{Collider, obstacles};
    use slime_world::{Transform, World};

    use super::*;

    const NORTH: Look = Look { yaw: 0.0 };
    const FLAT: fn(DVec2) -> f64 = |_| 0.0;

    /// A wall as wide as one wants, `height` metres high, `south` metres behind the origin.
    fn wall(south: f64, height: f32) -> Vec<Obstacle> {
        behind(south, 10.0, 0.5, height)
    }

    /// A box behind the origin, its middle `south` metres from it.
    fn behind(south: f64, half_x: f32, half_z: f32, height: f32) -> Vec<Obstacle> {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(
            entity,
            Transform::from_translation(DVec3::new(0.0, 0.0, south)),
        );
        world.insert(
            entity,
            Collider::Box {
                half_x,
                half_z,
                height,
            },
        );
        world.update_transforms();
        obstacles(&world)
    }

    #[test]
    fn the_camera_is_behind_and_above_the_person_and_looks_where_the_player_looks() {
        let camera = follow(NORTH, DVec3::ZERO, &[], &FLAT);
        let along = camera.target - camera.eye;
        assert!((along.length() - DISTANCE).abs() < 1e-6);
        assert!(along.x.abs() < 1e-6 && along.y < 0.0 && along.z < 0.0);
        assert!(
            (camera.target.x - ASIDE).abs() < 1e-6,
            "over the right shoulder"
        );
    }

    #[test]
    fn the_camera_comes_nearer_in_front_of_a_wall_and_passes_over_a_low_one() {
        let far = follow(NORTH, DVec3::ZERO, &wall(3.0, 1.0), &FLAT);
        assert!((far.eye.distance(far.target) - DISTANCE).abs() < 1e-6);
        for south in [3.0, 0.9] {
            let wall = wall(south, 6.0);
            let camera = follow(NORTH, DVec3::ZERO, &wall, &FLAT);
            assert!(camera.eye.z < south - 0.5, "{south}: {:?}", camera.eye);
            assert!(camera.eye != camera.target);
        }
    }

    #[test]
    fn the_camera_rises_over_the_person_whom_a_wall_presses_it_against() {
        let camera = follow(NORTH, DVec3::ZERO, &wall(0.8, 6.0), &FLAT);
        assert!(camera.eye.y > 2.1, "{:?}", camera.eye);
        let along = camera.target - camera.eye;
        assert!(along.z < 0.0 && along.y < 0.0, "it looks the same way");
    }

    #[test]
    fn the_camera_passes_a_post_and_never_stops_inside_it() {
        for south in [0.6, 2.0, 3.8] {
            let mut post = behind(south, 0.6, 0.12, 6.5);
            assert!(
                follow(NORTH, DVec3::ZERO, &post, &FLAT).eye.z < south,
                "a panel stops it"
            );
            post = behind(south, 0.12, 0.12, 6.5);
            // Before the person rather than aside, for the camera's line to cross it.
            let feet = DVec3::new(-ASIDE, 0.0, 0.0);
            let camera = follow(NORTH, feet, &post, &FLAT);
            assert!(camera.eye.distance(camera.target) > 3.2, "{south}");
            assert!(!post.iter().any(|post| post.holds(camera.eye, MARGIN)));
        }
    }

    #[test]
    fn the_camera_stays_above_a_bank_that_the_person_walks_down() {
        for steep in [0.3, 0.6, 0.9] {
            let bank = |at: DVec2| at.y.max(0.0) * steep;
            let camera = follow(NORTH, DVec3::ZERO, &[], &bank);
            let over = camera.eye.y - bank(DVec2::new(camera.eye.x, camera.eye.z));
            assert!(over > MARGIN - SAMPLE, "{steep}: {over}");
            assert!(camera.eye.z > 1.0, "{steep}: {:?}", camera.eye);
        }
    }
}
