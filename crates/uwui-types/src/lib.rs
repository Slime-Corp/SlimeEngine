#![doc = include_str!("../README.md")]
// A public enumeration may gain cases without breaking a program; one closed by nature says why
// it is not marked (ADR-0282).
#![warn(clippy::exhaustive_enums)]

pub mod color;
pub mod input;
pub mod time;
