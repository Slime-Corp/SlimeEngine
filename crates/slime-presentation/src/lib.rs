#![doc = include_str!("../README.md")]

mod loading;
mod presentation;
mod shaders;
mod show;
mod stage;
#[cfg(test)]
mod tests;

pub use presentation::{WorldOptions, WorldPresentation};
pub use show::{Picture, Seen, Show};
pub use stage::{Drawing, Stage};
