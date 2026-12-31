#![doc = include_str!("../README.md")]

mod body;
mod bounds;
mod collide;
mod colours;
mod contact;
mod hash;
mod joined;
mod layers;
mod matter;
mod near;
mod ray;
mod round;
mod shape;
mod sight;
mod slots;
mod solve;
mod state;
mod step;
mod walls;
mod wide;
mod world;

pub use body::{Body, BodyId, Part, PartId, Refused, Surface, Wall};
pub use layers::Layers;
pub use ray::Ray;
pub use shape::Shape;
pub use sight::{Filter, Hit, Sight, Struck};
pub use walls::Walls;
pub use world::{Settings, Snapshot, World};
