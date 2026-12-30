#![doc = include_str!("../README.md")]

pub mod actions;
pub mod saves;

mod ground;
mod person;
mod place;
mod simulation;
mod station;

pub use ground::{Bounds, Collider, Obstacle, obstacles};
pub use person::{Look, Person, look, person};
pub use place::{PLACE, register, start};
pub use simulation::{Notice, OpenWorld, notice};
pub use station::{Act, Cable, Fuse, Hoist, ShownWhen, Station, Time, Use, station, within_reach};
