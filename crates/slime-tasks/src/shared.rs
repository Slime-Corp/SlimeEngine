//! Work that several threads share and that borrows from the one that asked for it: the crate's only
//! `unsafe` code.
//!
//! The compiler cannot follow a borrow into a queue that other threads read. What makes it sound is
//! one rule: **whoever takes an item may use the borrow until it has counted that item done, and the
//! thread that lends returns only once every item is counted done.** A thread that comes later finds
//! no item to take, and never looks at the borrow.

use std::any::Any;
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use crate::{Patience, lock};

/// What an item gave as it panicked.
pub(crate) type Panic = Box<dyn Any + Send>;

/// Work cut in items, which threads take one at a time.
pub(crate) struct SharedWork {
    /// Does the item of an index. It lives in the thread that called [`share`], which may be gone
    /// from there once `left` is 0.
    item: Lent,
    count: usize,
    /// The next item to take; `count` or more once all are taken.
    next: AtomicUsize,
    /// How many items are not done yet.
    left: AtomicUsize,
    /// The items that panicked, with what they gave.
    panics: Mutex<Vec<(usize, Panic)>>,
    /// Told, under its lock, when the last item is done.
    done: (Mutex<()>, Condvar),
}

/// A function that another thread lends, without the lifetime of that loan.
struct Lent(*const (dyn Fn(usize) + Sync));

#[expect(
    unsafe_code,
    reason = "a pointer is not `Send` by itself; the function that it names may be called from any thread"
)]
// SAFETY: the function is `Sync`, so that any thread may call it by reference; the pointer gives
// nothing more, and following it asks for a block of its own.
unsafe impl Send for Lent {}
#[expect(
    unsafe_code,
    reason = "a pointer is not `Sync` by itself; the function that it names may be called from any thread"
)]
// SAFETY: as above.
unsafe impl Sync for Lent {}

/// Does the items from 0 to `count`, each once: `offer` gives the work to other threads, which call
/// [`SharedWork::help`] whenever they come, and the calling thread takes items too. Returns once every
/// item is done or has panicked, with what the first in order gave as it panicked.
pub(crate) fn share(
    count: usize,
    item: &(dyn Fn(usize) + Sync),
    offer: impl FnOnce(&Arc<SharedWork>),
) -> Result<(), Panic> {
    #[expect(
        unsafe_code,
        reason = "the loan's end is kept by the count of items done, which the compiler cannot follow"
    )]
    // SAFETY: the two types differ by a lifetime alone, which nothing reads. `SharedWork::help`, the
    // only one to follow the pointer, says why the function is still there when it does.
    let item = Lent(unsafe {
        std::mem::transmute::<*const (dyn Fn(usize) + Sync + '_), *const (dyn Fn(usize) + Sync)>(
            item,
        )
    });
    let work = Arc::new(SharedWork {
        item,
        count,
        next: AtomicUsize::new(0),
        left: AtomicUsize::new(count),
        panics: Mutex::default(),
        done: Default::default(),
    });
    // Waits as it is dropped, so that this function cannot be left before, even if `offer` panics.
    let finished = FinishedOnDrop(&work);
    offer(&work);
    drop(finished);
    let mut panics = std::mem::take(&mut *lock(&work.panics));
    panics.sort_unstable_by_key(|(index, _)| *index);
    let mut panics = panics.into_iter().map(|(_, panic)| panic);
    let first = panics.next();
    panics.for_each(discard);
    first.map_or(Ok(()), Err)
}

/// Drops what a panic gave, which may panic in turn as it is dropped: what that second panic gives is
/// never dropped.
pub(crate) fn discard(panic: Panic) {
    if let Err(second) = panic::catch_unwind(AssertUnwindSafe(|| drop(panic))) {
        std::mem::forget(second);
    }
}

/// Finishes the work as it is dropped: takes the items left, then waits for those of other threads.
struct FinishedOnDrop<'a>(&'a SharedWork);

impl Drop for FinishedOnDrop<'_> {
    fn drop(&mut self) {
        self.0.help();
        // The last items are nearly done, most often: to sleep and be woken would take longer.
        let mut patience = Patience::default();
        while patience.lasts() {
            // `Acquire`, as below.
            if self.0.left.load(Ordering::Acquire) == 0 {
                return;
            }
            patience.wait();
        }
        let (finished, told) = &self.0.done;
        let mut finished = lock(finished);
        // `Acquire`, with the `Release` of each item counted: what the items wrote is seen after.
        while self.0.left.load(Ordering::Acquire) > 0 {
            finished = told
                .wait(finished)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

impl SharedWork {
    /// Whether an item is still to take.
    pub(crate) fn has_items(&self) -> bool {
        self.next.load(Ordering::Relaxed) < self.count
    }

    /// Takes items and does them, until none is left to take. Any thread may call it, at any time,
    /// even once the work is over.
    pub(crate) fn help(&self) {
        while self.has_items() {
            let index = self.next.fetch_add(1, Ordering::Relaxed);
            if index >= self.count {
                return;
            }
            #[expect(
                unsafe_code,
                reason = "the function is lent by a thread that waits for this item"
            )]
            // SAFETY: `fetch_add` gives each index once, so that this item, not counted done yet, holds
            // `left` above 0. `share`, which was lent the function, does not return before `left` is 0:
            // the function is there until the count below.
            let item = unsafe { &*self.item.0 };
            if let Err(panic) = panic::catch_unwind(AssertUnwindSafe(|| item(index))) {
                lock(&self.panics).push((index, panic));
            }
            // From here on, this thread no longer uses what was lent.
            if self.left.fetch_sub(1, Ordering::Release) == 1 {
                // Under the lock, so that the thread that waits is not between its look and its sleep.
                let _finished = lock(&self.done.0);
                self.done.1.notify_all();
            }
        }
    }
}
