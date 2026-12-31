//! What the engine's own backends decide without a driver (`docs/rules/engine/gpu-order.md`): the
//! state of each image and the barriers that follow from it, the numbers of the submissions, how long
//! a dropped object lives, where a write takes its place, and which memory each object gets.
//!
//! Nothing here calls the GPU: a backend gives its own names of things ([`Handles`]), and is told what
//! to record, and what to destroy when. Compiled for the tests alone until the first backend uses it
//! (N5 of `docs/plan/n.md`), wgpu drawing until then.
//!
//! All that threads share is behind locks: the two of [`submissions`], and the one that a backend puts
//! around its [`memory`], never held with them. There is no atomic, nor anything read outside a lock, so
//! that the tests take the steps of several threads in a random order that can be run again, without a
//! library that explores the orders of the machine's memory.

use std::fmt::Debug;
use std::hash::Hash;

mod memory;
mod staging;
mod states;
mod submissions;
mod writes;

#[cfg(test)]
mod tests;

/// How a backend names what its commands use. A name may serve again once its object is destroyed, as
/// a driver's do.
pub(crate) trait Handles: Sized {
    /// An image.
    type Image: Copy + Debug + Eq + Hash;
    /// A buffer.
    type Buffer: Copy + Debug + Eq + Hash;
    /// What is destroyed once the GPU has finished with it: an image, a buffer, a group of bindings,
    /// a pipeline, with the memory that it holds.
    type Object: Debug;
}
