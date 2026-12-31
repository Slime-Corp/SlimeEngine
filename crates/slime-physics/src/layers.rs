//! What a question looks at.

use std::ops::{BitAnd, BitOr, Not};

/// Some of 32 *layers*, a bit for each: those that a [`Part`](crate::Part) or a [`Wall`](crate::Wall) is in, or those that a question looks at. It sees what is in
/// one of its layers at least.
///
/// What each layer is for is the game's to say: walls, people, what light goes through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Layers(pub u32);

impl Layers {
    /// None: what is in none is seen by no question.
    pub const NONE: Self = Self(0);
    /// The first one, in which is what says nothing else.
    pub const USUAL: Self = Self(1);
    /// Every one.
    pub const ALL: Self = Self(u32::MAX);

    /// Whether they have one in common.
    #[inline]
    #[must_use]
    pub const fn meet(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for Layers {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl BitAnd for Layers {
    type Output = Self;

    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

impl Not for Layers {
    type Output = Self;

    fn not(self) -> Self {
        Self(!self.0)
    }
}
