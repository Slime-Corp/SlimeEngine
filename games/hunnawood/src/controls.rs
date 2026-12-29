//! What the player can do, as named actions, which key does each, and what the actions ask of the
//! hero
//! (`docs/adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md`). Keys
//! are named by their position on the keyboard, so that W, A, S and D are Z, Q, S and D on a French
//! layout.

use slime_app::{Action, Controls, Input};
use slime_math::Vec2;
use slime_platform::KeyCode;

use crate::look::TURN_SPEED;

/// Walking to the right of where the player looks, from −1 to 1.
pub const RIGHT: Action = Action::new("right");
/// Walking where the player looks, from −1 to 1.
pub const FORWARD: Action = Action::new("forward");
/// Which way the player looks, in radians, as [`Look::yaw`](crate::look::Look::yaw).
pub const LOOK: Action = Action::new("look");
/// Resting by the campfire.
pub const REST: Action = Action::new("rest");
/// Starting the run again.
pub const RESTART: Action = Action::new("restart");
/// Saving the run.
pub const SAVE: Action = Action::new("save");
/// Loading the run saved.
pub const LOAD: Action = Action::new("load");
/// Quitting the game.
pub const QUIT: Action = Action::new("quit");

/// Which key does what.
pub fn table() -> Controls {
    Controls::new()
        .axis(RIGHT, KeyCode::KeyD, KeyCode::KeyA)
        .axis(FORWARD, KeyCode::KeyW, KeyCode::KeyS)
        .turn(LOOK, KeyCode::ArrowLeft, KeyCode::ArrowRight, TURN_SPEED)
        .button(REST, KeyCode::KeyE)
        .button(RESTART, KeyCode::KeyR)
        .button(SAVE, KeyCode::F5)
        .button(LOAD, KeyCode::F9)
        .button(QUIT, KeyCode::Escape)
}

/// Where the player asks to move: x to the right, y forward, each from −1 to 1.
pub fn movement(input: &Input) -> Vec2 {
    Vec2::new(input.value(RIGHT), input.value(FORWARD))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_key_does_what_the_game_says_it_does() {
        for (key, action, value) in [
            (KeyCode::KeyD, RIGHT, 1.0),
            (KeyCode::KeyA, RIGHT, -1.0),
            (KeyCode::KeyW, FORWARD, 1.0),
            (KeyCode::KeyS, FORWARD, -1.0),
            // A look that grows turns to the left.
            (KeyCode::ArrowLeft, LOOK, TURN_SPEED),
            (KeyCode::ArrowRight, LOOK, -TURN_SPEED),
            (KeyCode::KeyE, REST, 1.0),
            (KeyCode::KeyR, RESTART, 1.0),
            (KeyCode::F5, SAVE, 1.0),
            (KeyCode::F9, LOAD, 1.0),
            (KeyCode::Escape, QUIT, 1.0),
        ] {
            assert_eq!(table().value(action, &[key.into()]), value, "{action}");
        }
    }
}
