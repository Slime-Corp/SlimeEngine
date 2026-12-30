#![doc = include_str!("../README.md")]

mod body;
mod bounds;
mod collide;
mod colours;
mod contact;
mod hash;
mod near;
mod round;
mod shape;
mod solve;
mod state;
mod step;
mod walls;
mod wide;
mod world;

pub use body::{Body, BodyId, Refused, Surface, Wall};
pub use shape::Shape;
pub use walls::Walls;
pub use world::{Settings, Snapshot, World};
