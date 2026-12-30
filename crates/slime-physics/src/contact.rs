//! What two boxes near each other keep from one step to the next.

use slime_math::Vec3;

use crate::hash::Hash;

/// The bit of [`Contact::other`] that says that it is a wall.
pub(crate) const WALL: u32 = 1 << 31;

/// Two boxes near each other: a body, and another body or a wall.
///
/// The impulses that held them at the last sub-step are the first guess of the next step's: a pile, whose lowest crates bear the
/// others, is held by what many steps found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Contact {
    /// The body's slot, the lower of the two when the other is a body too.
    pub body: u32,
    /// The other's slot, or a wall's rank with the bit [`WALL`].
    pub other: u32,
    /// Where they touched, up to four times, each in the place that it keeps.
    pub touches: [Touch; 4],
    /// What held them at the last sub-step.
    pub hold: Hold,
    /// What held them over the last steps, the latest counting the most.
    pub usual: Hold,
}

/// What holds two boxes from sliding on each other.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Hold {
    /// Given to the contact's `other`, in the world's axes, in N·s.
    pub friction: Vec3,
    /// Against turning on each other, around the normal, in N·m·s.
    pub twist: f32,
}

/// A point where two boxes touch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Touch {
    /// From the centre of the contact's `body`, along that body's axes.
    pub at: Vec3,
    /// What pushed them apart there, in N·s.
    pub push: f32,
    /// Whether this is a point at all.
    pub touched: bool,
}

impl Contact {
    /// Two boxes that have not touched yet.
    pub fn new(body: u32, other: u32) -> Self {
        Self {
            body,
            other,
            touches: [Touch::default(); 4],
            hold: Hold::default(),
            usual: Hold::default(),
        }
    }

    /// Leaves this share of what held them.
    pub fn weaken(&mut self, share: f32) {
        for touch in &mut self.touches {
            touch.push *= share;
        }
        for hold in [&mut self.hold, &mut self.usual] {
            hold.friction *= share;
            hold.twist *= share;
        }
    }

    /// What orders the contacts, and names one: the body, then the other. One number, which sorts faster than two.
    pub fn pair(&self) -> u64 {
        Self::pair_of(self.body, self.other)
    }

    /// The [`pair`](Self::pair) of these two.
    pub fn pair_of(body: u32, other: u32) -> u64 {
        u64::from(body) << 32 | u64::from(other)
    }

    /// The contact of this [`pair`](Self::pair), of two boxes that have not touched yet.
    pub fn of_pair(pair: u64) -> Self {
        Self::new((pair >> 32) as u32, pair as u32)
    }

    /// The wall's rank, if the other is one.
    pub fn wall(&self) -> Option<u32> {
        (self.other & WALL != 0).then_some(self.other & !WALL)
    }

    pub fn write(&self, hash: &mut Hash) {
        let Self {
            body,
            other,
            touches,
            hold,
            usual,
        } = self;
        hash.word(u64::from(*body) << 32 | u64::from(*other));
        for Touch { at, push, touched } in touches {
            hash.word(u64::from(*touched));
            hash.vector(*at);
            hash.number(*push);
        }
        for Hold { friction, twist } in [hold, usual] {
            hash.vector(*friction);
            hash.number(*twist);
        }
    }
}
