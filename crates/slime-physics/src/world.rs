//! A world of bodies, as a game holds it.

use std::fmt;
use std::time::Duration;

use slime_math::Vec3;

use crate::body::{Body, BodyId, Part, PartId, Refused, checked_pull};
use crate::sight::Sight;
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

    /// Adds a body made of these parts, one at least.
    ///
    /// # Errors
    ///
    /// What is wrong with it or with one of them, by the bounds that [`Body`] and [`Part`] give; [`Refused::Empty`] without a part.
    pub fn add(&mut self, body: Body, parts: &[Part]) -> Result<BodyId, Refused> {
        let parts: Result<Vec<_>, _> = parts.iter().cloned().map(Part::checked).collect();
        self.state.add(&body.checked()?, &parts?)
    }

    /// Removes a body with its parts, and gives where it was; nothing if it was removed before.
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

    /// Changes where a body is and how it goes: to push it, to put it elsewhere. Says whether it is still there.
    ///
    /// # Errors
    ///
    /// What is wrong with what it would be, by the bounds that [`Body`] gives: it stays as it was.
    pub fn set(&mut self, id: BodyId, body: Body) -> Result<bool, Refused> {
        let checked = body.checked()?;
        let rank = self.state.find(id);
        if let Some(rank) = rank {
            self.state.set(rank, &checked, &body);
        }
        Ok(rank.is_some())
    }

    /// The parts of a body, in the order in which they were given; none if it was removed.
    pub fn parts(&self, id: BodyId) -> impl Iterator<Item = (PartId, Part)> {
        let parts = self.state.find(id).map(|body| self.state.parts_of(body));
        let parts = parts.into_iter().flatten();
        parts.map(|rank| {
            (
                self.state.part_id(rank),
                self.state.pieces[rank].part.clone(),
            )
        })
    }

    /// A part as it was given; nothing if it was removed, alone or with its body.
    #[must_use]
    pub fn part(&self, id: PartId) -> Option<Part> {
        let rank = self.state.find_part(id)?;
        Some(self.state.pieces[rank].part.clone())
    }

    /// Adds a part to a body, after those that it has; nothing if the body was removed.
    ///
    /// The part goes as the body does. The body's origin stays where it is, and each of its points as fast: its [`linear_velocity`](Body::linear_velocity) is then that
    /// of its new centre of mass.
    ///
    /// # Errors
    ///
    /// What is wrong with the part, by the bounds that [`Part`] gives: the body stays as it was.
    pub fn add_part(&mut self, id: BodyId, part: Part) -> Result<Option<PartId>, Refused> {
        let part = part.checked()?;
        let body = self.state.find(id);
        body.map(|body| self.state.add_part(body, part)).transpose()
    }

    /// Changes a part: its place in its body, its shape, its mass, its surface, its layers. The body goes on as [`add_part`](Self::add_part) says; it does
    /// not move by a bit if the part only changes its surface or its layers. Says whether it is still there.
    ///
    /// Each point of the body goes on as fast, its new centre of mass too, whatever momentum this makes: a part moved to and fro without end in a body that
    /// spins makes it go ever faster.
    ///
    /// # Errors
    ///
    /// What is wrong with what it would be, by the bounds that [`Part`] gives: it stays as it was.
    pub fn set_part(&mut self, id: PartId, part: Part) -> Result<bool, Refused> {
        let given = part.rotation;
        let checked = part.checked()?;
        let rank = self.state.find_part(id);
        if let Some(rank) = rank {
            self.state.set_part(rank, checked, given);
        }
        Ok(rank.is_some())
    }

    /// Removes a part from its body, and gives it; nothing if it was removed before. What is left goes on as [`add_part`](Self::add_part) says.
    ///
    /// # Errors
    ///
    /// [`Refused::Empty`] for the last part of a body, which [`remove`](Self::remove) removes: it stays.
    pub fn remove_part(&mut self, id: PartId) -> Result<Option<Part>, Refused> {
        let Some(rank) = self.state.find_part(id) else {
            return Ok(None);
        };
        let part = self.state.pieces[rank].part.clone();
        self.state.remove_part(rank)?;
        Ok(Some(part))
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

    /// The bodies as they are now, to ask what a [`Ray`](crate::Ray) meets. What the world does afterwards changes nothing of it.
    #[must_use]
    pub fn look(&self) -> Sight {
        let mut sight = Sight::default();
        self.look_into(&mut sight);
        sight
    }

    /// Makes `sight` what [`look`](Self::look) gives, in the memory that it has. It goes through every body: a game looks once after each step, then asks
    /// all that it has to.
    pub fn look_into(&self, sight: &mut Sight) {
        sight.look(&self.state);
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

    /// One number for all that the next steps and [the answers](Sight) depend on, given the same walls: that of two runs differs as soon as
    /// a bit of theirs does. The layers are in it, though no step reads them.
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
