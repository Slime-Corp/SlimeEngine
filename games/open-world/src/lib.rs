#![doc = include_str!("../README.md")]

pub mod assets;
pub mod controls;

mod camera;
mod light;
mod line;
mod screen;

// How the game lights its place by day, which its editor lights it with too.
pub use light::{BLOOM, DAY_EXPOSURE, DAY_SKY};
pub use screen::Screen;
