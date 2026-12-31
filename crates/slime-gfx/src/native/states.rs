//! The state of each image, and the barriers that take it from one use to the next.

use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

/// What the GPU does with an image, or with buffers. In Vulkan, two uses of one access need the same
/// stages and the same layout; Direct3D 12 will part from the drawn images those that a pass resolves
/// into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Access {
    /// A pass draws into it, as its color, its depth, or what it resolves into.
    Drawn,
    /// Any stage of a draw reads it: a shader, or the fetch of vertices and indices.
    Read,
    CopiedInto,
    CopiedFrom,
    /// Its window shows it. Each submission leaves an image of a window so, since nothing says which is the
    /// last of a frame.
    Shown,
}

impl Access {
    fn writes(self) -> bool {
        matches!(self, Self::Drawn | Self::CopiedInto)
    }
}

/// How a pass or a copy uses an image.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Use<I> {
    pub(crate) image: I,
    pub(crate) access: Access,
    /// Whether it writes the whole image whatever it held, as a pass that clears its target does.
    pub(crate) replaces: bool,
}

/// Ends the uses of `image` by `before`, `None` for an image never used, before those by `after`
/// start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Barrier<I> {
    pub(crate) image: I,
    pub(crate) before: Option<Access>,
    pub(crate) after: Access,
    /// Whether what the image holds is still wanted: a driver may lose it otherwise.
    pub(crate) keeps: bool,
}

/// The barrier that `used` needs after `before`: none between two reads of one access. Two writes
/// need one even of the same access, since nothing else orders them.
fn barrier<I>(before: Option<Access>, used: Use<I>) -> Option<Barrier<I>> {
    let after = used.access;
    (before != Some(after) || after.writes()).then_some(Barrier {
        image: used.image,
        before,
        after,
        keeps: before.is_some() && !used.replaces,
    })
}

/// The images that one recording uses, each with its first use and its last access. What came before
/// the first is known only once the recording is submitted: another may be submitted sooner.
#[derive(Debug)]
pub(crate) struct Recorded<I>(Vec<(Use<I>, Access)>);

impl<I> Default for Recorded<I> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<I: Copy + Eq> Recorded<I> {
    /// The images used.
    pub(crate) fn images(&self) -> impl Iterator<Item = I> {
        self.0.iter().map(|(first, _)| first.image)
    }

    /// Adds the uses of a pass or of a copy, and gives the barriers to record just before it. An
    /// image may be there several times if each use reads, by one access.
    pub(crate) fn add(&mut self, uses: &[Use<I>]) -> Vec<Barrier<I>> {
        let mut barriers = Vec::new();
        for &used in uses {
            match self
                .0
                .iter_mut()
                .find(|(first, _)| first.image == used.image)
            {
                Some((_, last)) => {
                    barriers.extend(barrier(Some(*last), used));
                    *last = used.access;
                }
                None => self.0.push((used, used.access)),
            }
        }
        barriers
    }
}

/// What a submission does before its recording, for the images that this one uses.
#[derive(Debug)]
pub(crate) struct Opening<I> {
    pub(crate) barriers: Vec<Barrier<I>>,
    /// The images to fill with zeros, which nothing wrote and the recording reads or draws over: they
    /// are then [`Access::Drawn`].
    pub(crate) zeroed: Vec<I>,
    pub(crate) after_zeros: Vec<Barrier<I>>,
}

/// The last access of each image, as of the last submission: `None` for one that nothing used yet,
/// and whose memory holds anything.
#[derive(Debug)]
pub(crate) struct States<I>(HashMap<I, Option<Access>>);

impl<I> Default for States<I> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<I: Copy + Debug + Eq + Hash> States<I> {
    /// Follows `image`, just created.
    ///
    /// # Panics
    ///
    /// If an image of this name is followed already.
    pub(crate) fn follow(&mut self, image: I) {
        assert!(!self.0.contains_key(&image), "{image:?} is created twice");
        self.0.insert(image, None);
    }

    /// Forgets `image`, about to be destroyed: its name may serve again.
    pub(crate) fn forget(&mut self, image: I) {
        self.0.remove(&image);
    }

    #[cfg(all(test, not(windows)))]
    pub(crate) fn followed(&self) -> usize {
        self.0.len()
    }

    /// Takes the image of `used` to that use, and gives the barrier that it needs.
    ///
    /// # Panics
    ///
    /// If the image is not followed: its object was destroyed, or never created.
    pub(crate) fn change(&mut self, used: Use<I>) -> Option<Barrier<I>> {
        let last = self
            .0
            .get_mut(&used.image)
            .unwrap_or_else(|| panic!("{:?} is used, and does not exist", used.image));
        barrier(last.replace(used.access), used)
    }

    /// Takes the images that `recorded` uses from the last submission to it, and through it.
    pub(crate) fn open(&mut self, recorded: Recorded<I>) -> Opening<I> {
        let mut opening = Opening {
            barriers: Vec::new(),
            zeroed: Vec::new(),
            after_zeros: Vec::new(),
        };
        for (first, last) in recorded.0 {
            if self.0.get(&first.image) == Some(&None) && !first.replaces {
                opening.barriers.extend(self.change(Use {
                    access: Access::Drawn,
                    replaces: true,
                    ..first
                }));
                opening.zeroed.push(first.image);
                opening.after_zeros.extend(self.change(first));
            } else {
                opening.barriers.extend(self.change(first));
            }
            self.0.insert(first.image, Some(last));
        }
        opening
    }
}
