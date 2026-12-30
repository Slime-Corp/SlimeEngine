//! Threads that stay awake from one work to the next, for what is cut in many short stages.

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, TryLockError};

use crate::shared::{self, Panic, SharedWork};
use crate::{Patience, compute};

/// The threads of a call of [`team`](crate::team): the one that called, and those of the pool that
/// joined it.
pub struct Team<'a> {
    given: &'a Given,
    /// How many threads of the pool may come.
    helpers: usize,
}

/// What a team's thread gives to those that follow it.
#[derive(Default)]
pub(crate) struct Given {
    last: Mutex<Option<Arc<SharedWork>>>,
    /// How many works were given so far.
    count: AtomicUsize,
    over: AtomicBool,
}

/// Tells the threads that follow, as it is dropped, that nothing more comes.
pub(crate) struct OverOnDrop<'a>(pub &'a Given);

impl Drop for OverOnDrop<'_> {
    fn drop(&mut self) {
        self.0.over.store(true, Ordering::Release);
    }
}

impl Given {
    fn give(&self, work: &Arc<SharedWork>) {
        *crate::lock(&self.last) = Some(Arc::clone(work));
        self.count.fetch_add(1, Ordering::Release);
    }

    /// Takes part in each work given, until the team is over. One that ended before this thread saw it
    /// is missed, and has no item left.
    pub(crate) fn follow(&self) {
        let mut seen = 0;
        let mut patience = Patience::default();
        while !self.over.load(Ordering::Acquire) {
            let count = self.count.load(Ordering::Acquire);
            if count == seen {
                patience.wait();
                continue;
            }
            // Never asleep on the lock: another thread holds it for the time of a copy.
            let last = match self.last.try_lock() {
                Ok(last) => last.clone(),
                Err(TryLockError::Poisoned(last)) => last.into_inner().clone(),
                Err(TryLockError::WouldBlock) => {
                    patience.wait();
                    continue;
                }
            };
            seen = count;
            patience = Patience::default();
            if let Some(work) = last {
                work.help();
            }
        }
    }
}

/// How far the items of a round are.
#[derive(Default)]
// Two lines of the cache, which processors fetch together: a thread that ends a round does not slow those
// that begin the next.
#[repr(align(128))]
struct Round {
    /// The next item to take.
    next: AtomicUsize,
    /// How many are done.
    done: AtomicUsize,
}

impl<'a> Team<'a> {
    pub(crate) fn new(given: &'a Given, helpers: usize) -> Self {
        Self { given, helpers }
    }

    /// As [`map`](crate::map), on the threads of the team.
    ///
    /// # Panics
    ///
    /// As [`map`](crate::map).
    pub fn map<I, T, F>(&self, items: I, work: F) -> Vec<T>
    where
        I: IntoIterator<Item: Send>,
        T: Send,
        F: Fn(I::Item) -> T + Sync,
    {
        compute(items, work, |count, item| self.share(count, item))
    }

    /// Calls `work(round, item)` for each item of each round, a round once the one before it is done: `counts` gives the
    /// number of items of each. Between two rounds, no thread sleeps nor is woken.
    ///
    /// What the items of a round wrote is seen by all those of the next. Two items of one round run at once, in any order.
    ///
    /// # Panics
    ///
    /// If an item panics: that panic again, once no thread uses `work` any more. The rounds that follow
    /// may not have run.
    pub fn rounds(&self, counts: &[usize], work: impl Fn(usize, usize) + Sync) {
        let rounds: Vec<Round> = counts.iter().map(|_| Round::default()).collect();
        let broken = AtomicBool::new(false);
        // Each thread goes through the rounds: one that comes late finds those done, and passes.
        let take_part = |_| {
            for (index, (round, &count)) in rounds.iter().zip(counts).enumerate() {
                loop {
                    let item = round.next.fetch_add(1, Ordering::Relaxed);
                    if item >= count {
                        break;
                    }
                    if let Err(panic) = panic::catch_unwind(AssertUnwindSafe(|| work(index, item)))
                    {
                        // The others leave too, rather than wait for an item that nobody ends.
                        broken.store(true, Ordering::Release);
                        panic::resume_unwind(panic);
                    }
                    round.done.fetch_add(1, Ordering::Release);
                }
                let mut patience = Patience::default();
                // `Acquire`, with the `Release` of each item done.
                while round.done.load(Ordering::Acquire) < count {
                    if broken.load(Ordering::Acquire) {
                        return;
                    }
                    patience.wait();
                }
            }
        };
        if let Err(panic) = self.share(self.helpers + 1, &take_part) {
            panic::resume_unwind(panic);
        }
    }

    fn share(&self, count: usize, item: &(dyn Fn(usize) + Sync)) -> Result<(), Panic> {
        shared::share(count, item, |work| {
            if self.helpers > 0 && count > 1 {
                self.given.give(work);
            }
        })
    }
}
