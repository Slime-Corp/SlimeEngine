//! A world of bodies, as a game holds it.

use std::fmt;
use std::time::Duration;

use slime_math::Vec3;

use crate::body::{Body, BodyId, Refused, checked_pull};
use crate::state::State;
use crate::step::Scratch;
use crate::walls::Walls;

/// The shortest and the longest that a step may last.
const DURATIONS: std::ops::RangeInclusive<Duration> =
    Duration::from_micros(100)..=Duration::from_millis(100);

/// What a [`World`] is made with, for good.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// What pulls every body, in m/s², at most 10⁴ along each axis.
    pub pull: Vec3,
    /// How long each step lasts, from 0.1 ms to 0.1 s. Longer than a thirtieth of a second, a pile holds less well; at 0.1 s,
    /// ten crates fall.
    pub step: Duration,
}

impl Default for Settings {
    /// The Earth's pull, down the axis y, and 60 steps a second.
    fn default() -> Self {
        Self {
            pull: Vec3::new(0.0, -9.81, 0.0),
            step: Duration::from_secs(1) / 60,
        }
    }
}

/// Bodies that fall, strike, slide and pile, a step at a time.
///
/// What a step gives depends on the world's state and on the walls alone, to the last bit, on every system.
#[derive(Debug)]
pub struct World {
    state: State,
    scratch: Scratch,
}

/// A whole world at a moment: what was given, where all is, and what holds what. The walls are not in it.
pub struct Snapshot {
    state: State,
}

impl World {
    /// A world without a body.
    ///
    /// # Errors
    ///
    /// [`Refused::Pull`] or [`Refused::Step`], for a setting outside of its bounds.
    pub fn new(settings: Settings) -> Result<Self, Refused> {
        let pull = checked_pull(settings.pull)?;
        if !DURATIONS.contains(&settings.step) {
            return Err(Refused::Step);
        }
        Ok(Self {
            state: State::new(pull, settings.step.as_secs_f64()),
            scratch: Scratch::default(),
        })
    }

    /// Adds a body.
    ///
    /// # Errors
    ///
    /// What is wrong with it, by the bounds that [`Body`] gives.
    pub fn add(&mut self, body: Body) -> Result<BodyId, Refused> {
        self.state.add(&body.checked()?)
    }

    /// Removes a body, and gives it as it was; nothing if it was removed before.
    pub fn remove(&mut self, id: BodyId) -> Option<Body> {
        let rank = self.state.find(id)?;
        let body = self.state.body(rank);
        self.state.remove(rank);
        Some(body)
    }

    /// A body as it is now; nothing if it was removed.
    #[must_use]
    pub fn body(&self, id: BodyId) -> Option<Body> {
        self.state.find(id).map(|rank| self.state.body(rank))
    }

    /// Changes a body: to push it, to put it elsewhere, to make it heavier. Says whether it is still there.
    ///
    /// # Errors
    ///
    /// What is wrong with what it would be, by the bounds that [`Body`] gives: it stays as it was.
    pub fn set(&mut self, id: BodyId, body: Body) -> Result<bool, Refused> {
        let body = body.checked()?;
        let rank = self.state.find(id);
        if let Some(rank) = rank {
            self.state.set(rank, &body);
        }
        Ok(rank.is_some())
    }

    /// The bodies, in an order that is the same for the same history.
    pub fn bodies(&self) -> impl ExactSizeIterator<Item = (BodyId, Body)> {
        (0..self.state.poses.len()).map(|rank| (self.state.id(rank), self.state.body(rank)))
    }

    /// Moves the bodies by one step, among these walls. They may be others than at the last step: what rested on one that is gone falls.
    ///
    /// The calling thread does it, with the threads of the engine's pool that are free: as many as the bodies are worth.
    pub fn step(&mut self, walls: &Walls) {
        self.step_on(usize::MAX, walls);
    }

    /// As [`step`](Self::step), on so many threads at most, the calling one included. Their count changes how long a step takes, and
    /// not one bit of what it gives.
    pub fn step_on(&mut self, threads: usize, walls: &Walls) {
        self.scratch.step(&mut self.state, walls, threads);
    }

    /// The world as it is now.
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        let mut snapshot = Snapshot {
            state: State::new(self.state.pull, self.state.duration),
        };
        self.snapshot_into(&mut snapshot);
        snapshot
    }

    /// Makes `snapshot` the world as it is now, in the memory that it has: a game that keeps the last ones asks for no more.
    pub fn snapshot_into(&self, snapshot: &mut Snapshot) {
        snapshot.state.copy(&self.state);
    }

    /// Puts the world back as it was, this one or another: it then runs on to the same bits, given the same walls. The memory that the
    /// world has is used again.
    pub fn restore(&mut self, snapshot: &Snapshot) {
        self.state.copy(&snapshot.state);
    }

    /// One number for all that the next steps depend on, given the same walls: that of two runs differs as soon as a bit of theirs does.
    #[must_use]
    pub fn hash(&self) -> u64 {
        self.state.hash()
    }
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Snapshot")
            .field("bodies", &self.state.poses.len())
            .finish_non_exhaustive()
    }
}
