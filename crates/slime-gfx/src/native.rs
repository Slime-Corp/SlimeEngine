//! What the engine's own backends decide without a driver (`docs/rules/engine/gpu-order.md`): the
//! state of each image and the barriers that follow from it, the numbers of the submissions, how long
//! a dropped object lives, where a write takes its place, and which memory each object gets.
//!
//! Nothing here calls the GPU: a backend gives its own names of things ([`Handles`]), and is told what
//! to record, and what to destroy when. The first backend is [`vulkan`], which draws what
//! `docs/plan/n.md` says; wgpu draws the rest.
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
pub(crate) mod vulkan;
mod writes;

#[cfg(test)]
mod tests;

/// The backend of the system, by which the rest of the crate names it. Vulkan's everywhere until Direct3D
/// 12's takes its place on Windows, with N11 of `docs/plan/n.md`.
pub(crate) use vulkan as own;

/// Why a backend made or did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// Memory lacks, for this alone: the device goes on.
    OutOfMemory,
    /// The device is lost, and says why.
    Lost,
}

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
