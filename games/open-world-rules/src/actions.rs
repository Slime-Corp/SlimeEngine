//! What the player can do, by name. Which key does each is the program's.

use slime_math::Vec2;
use slime_sim::{Action, Input};

/// Walking to the right of where the player looks, from −1 to 1.
pub const RIGHT: Action = Action::new("right");
/// Walking where the player looks, from −1 to 1.
pub const FORWARD: Action = Action::new("forward");
/// Which way the player looks, in radians, as [`Look::yaw`](crate::Look::yaw).
pub const LOOK: Action = Action::new("look");
/// Using what stands within reach.
pub const USE: Action = Action::new("use");
/// Starting a new run.
pub const RESTART: Action = Action::new("restart");
/// Saving the run.
pub const SAVE: Action = Action::new("save");
/// Loading the run saved.
pub const LOAD: Action = Action::new("load");
/// Quitting the game.
pub const QUIT: Action = Action::new("quit");

/// Where the player asks to move: x to the right, y forward, each from −1 to 1.
pub(crate) fn movement(input: &Input) -> Vec2 {
    Vec2::new(input.value(RIGHT), input.value(FORWARD))
}
