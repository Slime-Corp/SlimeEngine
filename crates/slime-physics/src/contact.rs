//! What two shapes near each other keep from one step to the next.

use slime_math::Vec3;

use crate::collide::Turned;
use crate::hash::Hash;

/// The bit of [`Contact::other`] that says that it is a wall.
pub(crate) const WALL: u32 = 1 << 31;

/// Two shapes near each other: a part of a body, and a part of another or a wall. Two bodies of several parts may have several.
///
/// The impulses that held them at the last sub-step are the first guess of the next step's: a pile, whose lowest crates bear the
/// others, is held by what many steps found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Contact {
    /// The part's slot. When the other is a part too, it is that of the body whose slot is the lower.
    pub part: u32,
    /// The other's slot, or a wall's rank with the bit [`WALL`].
    pub other: u32,
    /// Where they touched, up to four times, each in the place that it keeps.
    pub touches: [Touch; 4],
    /// What held them at the last sub-step.
    pub hold: Hold,
    /// What held them over the last steps, the latest counting the most.
    pub usual: Hold,
    /// What held them from rolling on each other at the last sub-step, if one is round: given to `other`, in the world's axes, in N·m·s.
    pub rolling: Vec3,
}

/// How a contact is solved: by how many points it may have, a push at each costing as much whether there is one or not.
///
/// It follows from the two shapes alone. Contacts of unlike kinds are not solved at once: what one does would follow those that it is with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Two boxes.
    #[default]
    Flat,
    /// A capsule, and anything but a ball.
    Long,
    /// A ball, and anything.
    Ball,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Flat, Self::Long, Self::Ball];

    /// That of a shape alone, on a ground.
    pub fn on_ground(shape: &Turned) -> Self {
        if shape.radius == 0.0 {
            Self::Flat
        } else if shape.is_ball() {
            Self::Ball
        } else {
            Self::Long
        }
    }

    pub fn of(first: &Turned, second: &Turned) -> Self {
        if first.radius == 0.0 && second.radius == 0.0 {
            Self::Flat
        } else if first.is_ball() || second.is_ball() {
            Self::Ball
        } else {
            Self::Long
        }
    }

    /// How many points it may have.
    pub fn points(self) -> usize {
        match self {
            Self::Flat => 4,
            Self::Long => 2,
            Self::Ball => 1,
        }
    }
}

/// The two bodies of a contact that is there, as it is solved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Link {
    /// The rank of the body.
    pub body: u32,
    /// The rank of the other body, none for a wall.
    pub other: Option<u32>,
    pub kind: Kind,
}

/// What holds two shapes from sliding on each other.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Hold {
    /// Given to the contact's `other`, in the world's axes, in N·s.
    pub friction: Vec3,
    /// Against turning on each other, around the normal, in N·m·s.
    pub twist: f32,
}

/// A point where two shapes touch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Touch {
    /// From the centre of the contact's `part`, along that part's axes: where the body's centre of mass goes changes nothing to it.
    pub at: Vec3,
    /// What pushed them apart there, in N·s.
    pub push: f32,
    /// Whether this is a point at all.
    pub touched: bool,
}

impl Touch {
    /// A point there, from the centre of the contact's `part` and along that part's axes, which this pushed.
    pub fn new(at: Vec3, push: f32) -> Self {
        Self {
            at,
            push,
            touched: true,
        }
    }
}

impl Hold {
    /// This share of it.
    pub fn share(self, share: f32) -> Self {
        Self {
            friction: self.friction * share,
            twist: self.twist * share,
        }
    }

    /// With another that holds the same two bodies along the same direction.
    pub fn and(self, other: Self) -> Self {
        Self {
            friction: self.friction + other.friction,
            twist: self.twist + other.twist,
        }
    }
}

impl Contact {
    /// Two shapes that have not touched yet.
    pub fn new(part: u32, other: u32) -> Self {
        Self {
            part,
            other,
            touches: [Touch::default(); 4],
            hold: Hold::default(),
            usual: Hold::default(),
            rolling: Vec3::ZERO,
        }
    }

    /// Adds this share of what holds `other` from sliding and turning, which holds the same two bodies.
    pub fn take_share(&mut self, other: &Self, share: f32) {
        self.hold = self.hold.and(other.hold.share(share));
        self.usual = self.usual.and(other.usual.share(share));
    }

    /// Leaves this share of what held them.
    pub fn weaken(&mut self, share: f32) {
        for touch in &mut self.touches {
            touch.push *= share;
        }
        for hold in [&mut self.hold, &mut self.usual] {
            *hold = hold.share(share);
        }
        self.rolling *= share;
    }

    /// The wall's rank, if the other is one.
    pub fn wall(&self) -> Option<u32> {
        (self.other & WALL != 0).then_some(self.other & !WALL)
    }

    pub fn write(&self, hash: &mut Hash) {
        let Self {
            part,
            other,
            touches,
            hold,
            usual,
            rolling,
        } = self;
        hash.word(u64::from(*part) << 32 | u64::from(*other));
        for Touch { at, push, touched } in touches {
            hash.word(u64::from(*touched));
            hash.vector(*at);
            hash.number(*push);
        }
        for Hold { friction, twist } in [hold, usual] {
            hash.vector(*friction);
            hash.number(*twist);
        }
        hash.vector(*rolling);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contact_made_weaker_keeps_that_share_of_all_that_held() {
        let of = |share: f32| {
            let hold = Hold {
                friction: Vec3::new(2.0, 4.0, 8.0) * share,
                twist: 6.0 * share,
            };
            Contact {
                touches: [Touch {
                    at: Vec3::X,
                    push: 12.0 * share,
                    touched: true,
                }; 4],
                hold,
                usual: hold,
                rolling: Vec3::new(10.0, 14.0, 16.0) * share,
                ..Contact::new(1, 2)
            }
        };
        let mut contact = of(1.0);
        contact.weaken(0.25);
        assert_eq!(contact, of(0.25));
    }
}
