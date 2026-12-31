//! Which key does what. Keys are named by their place on the keyboard: W, A, S and D are Z, Q, S and D
//! on a French one.

use open_world_rules::actions::{FORWARD, LOAD, LOOK, QUIT, RESTART, RIGHT, SAVE, USE};
use slime_app::Controls;
use slime_platform::KeyCode;

/// How fast the arrow keys turn where the player looks, in radians a second.
const TURN_SPEED: f32 = 1.8;

/// Which key does what.
pub fn table() -> Controls {
    Controls::new()
        .axis(RIGHT, KeyCode::KeyD, KeyCode::KeyA)
        .axis(FORWARD, KeyCode::KeyW, KeyCode::KeyS)
        .turn(LOOK, KeyCode::ArrowLeft, KeyCode::ArrowRight, TURN_SPEED)
        .button(USE, KeyCode::KeyE)
        .button(RESTART, KeyCode::KeyR)
        .button(SAVE, KeyCode::F5)
        .button(LOAD, KeyCode::F9)
        .button(QUIT, KeyCode::Escape)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_key_does_what_the_readme_says() {
        for (key, action, value) in [
            (KeyCode::KeyD, RIGHT, 1.0),
            (KeyCode::KeyA, RIGHT, -1.0),
            (KeyCode::KeyW, FORWARD, 1.0),
            (KeyCode::KeyS, FORWARD, -1.0),
            // A look that grows turns to the left.
            (KeyCode::ArrowLeft, LOOK, TURN_SPEED),
            (KeyCode::ArrowRight, LOOK, -TURN_SPEED),
            (KeyCode::KeyE, USE, 1.0),
            (KeyCode::KeyR, RESTART, 1.0),
            (KeyCode::F5, SAVE, 1.0),
            (KeyCode::F9, LOAD, 1.0),
            (KeyCode::Escape, QUIT, 1.0),
        ] {
            assert_eq!(table().value(action, &[key.into()]), value, "{action}");
        }
    }
}
