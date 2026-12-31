#![doc = include_str!("../README.md")]

pub mod actions;
pub mod saves;

mod ground;
mod person;
mod place;
mod simulation;
mod station;

pub use ground::{Bounds, Collider, Obstacle, Relief, ground_height, obstacles, obstacles_near};
pub use person::{Look, Person, look, person, step_to};
pub use place::{PLACE, register, start};
pub use simulation::{Notice, OpenWorld, notice};
pub use station::{
    Act, Cable, Door, Fuse, Hoist, Opens, ShownWhen, Station, Time, Use, station, within_reach,
};
