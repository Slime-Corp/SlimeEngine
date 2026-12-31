//! What forces a journal to the disk while the editor goes on: a thread of the journal's own,
//! asleep until an entry is written. Done on the editor's thread, each step would wait for the disk,
//! which takes several frames at times.

use std::io;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, JoinHandle};

use slime_app::Waker;

/// How far a journal is on the disk.
#[derive(Default)]
struct State {
    /// The writes handed to the system.
    handed: u64,
    /// Those of them that are on the disk.
    forced: u64,
    /// Why the system refused to force one: what it held may be lost, though a later call says that
    /// all is well, so that nothing is forced after it.
    failed: Option<(io::ErrorKind, String)>,
    /// The run to wake once one failed, which may rest then.
    waker: Option<Waker>,
    /// Whether the thread is to end, once all is forced.
    closing: bool,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    /// The state, which no panic leaves half changed.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'s>(&self, state: MutexGuard<'s, State>) -> MutexGuard<'s, State> {
        self.changed
            .wait(state)
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Forces what is handed, as long as it lasts: all that was handed before a call of `force` is
    /// on the disk after it, so that writes that come fast share one.
    fn run(&self, force: impl Fn() -> io::Result<()>) {
        let mut state = self.state();
        loop {
            while state.handed == state.forced {
                if state.closing {
                    return;
                }
                state = self.wait(state);
            }
            let handed = state.handed;
            drop(state);
            let forced = force();
            state = self.state();
            match forced {
                Ok(()) => state.forced = handed,
                Err(error) => state.failed = Some((error.kind(), error.to_string())),
            }
            self.changed.notify_all();
            if state.failed.is_some() {
                if let Some(waker) = &state.waker {
                    waker.wake();
                }
                return;
            }
        }
    }
}

/// Forces the writes of a file to the disk on a thread of its own, which it ends, everything
/// forced, as it is dropped.
pub(super) struct Forcer {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Forcer {
    /// One that calls `force` after the writes that [`Forcer::handed`] tells it of.
    pub(super) fn new(force: impl Fn() -> io::Result<()> + Send + 'static) -> io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let its = Arc::clone(&shared);
        let thread = Builder::new()
            .name("slime-editor-journal".to_owned())
            .spawn(move || its.run(force))?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    /// Notes a write handed to the system, which is forced as soon as it can be; never waits for the
    /// disk.
    pub(super) fn handed(&self) {
        self.shared.state().handed += 1;
        self.shared.changed.notify_all();
    }

    /// Waits until every write handed is on the disk.
    ///
    /// # Errors
    ///
    /// Why one could not be forced, from then on.
    pub(super) fn wait(&self) -> io::Result<()> {
        let mut state = self.shared.state();
        while state.failed.is_none() && state.forced < state.handed {
            state = self.shared.wait(state);
        }
        match &state.failed {
            Some((kind, why)) => Err(io::Error::new(*kind, why.clone())),
            None => Ok(()),
        }
    }

    /// Wakes `waker`'s run once a write cannot be forced.
    pub(super) fn wakes(&self, waker: Waker) {
        self.shared.state().waker = Some(waker);
    }

    /// How many writes were handed to it.
    #[cfg(test)]
    pub(super) fn count(&self) -> u64 {
        self.shared.state().handed
    }

    /// Why a write could not be forced, once one could not.
    pub(super) fn failed(&self) -> Option<String> {
        self.shared
            .state()
            .failed
            .as_ref()
            .map(|(_, why)| why.clone())
    }
}

impl Drop for Forcer {
    fn drop(&mut self) {
        self.shared.state().closing = true;
        self.shared.changed.notify_all();
        if let Some(thread) = self.thread.take() {
            // It ends by itself: a panic there was told already.
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc;

    use super::*;

    /// A write that comes while another is forced is not on the disk with it: it is forced after.
    #[test]
    fn a_write_handed_while_another_is_forced_is_forced_after_it() {
        let (begins, begun) = mpsc::channel();
        let (ends, ended) = mpsc::channel();
        let forcer = Forcer::new(move || {
            begins.send(()).expect("the test listens");
            ended.recv().map_err(io::Error::other)
        })
        .expect("a thread");
        forcer.handed();
        begun.recv().expect("forced without being asked to wait");
        // Two more meanwhile, which share one call.
        forcer.handed();
        forcer.handed();
        ends.send(()).expect("the first ends");
        begun.recv().expect("forced again");
        ends.send(()).expect("the second ends");
        forcer.wait().expect("all on the disk");
        assert!(begun.try_recv().is_err(), "nothing more to force");
        let state = forcer.shared.state();
        assert_eq!((state.handed, state.forced), (3, 3));
    }

    #[test]
    fn what_was_handed_is_forced_before_it_is_dropped() {
        let count = Arc::new(AtomicU64::new(0));
        let counted = Arc::clone(&count);
        let forcer = Forcer::new(move || {
            counted.fetch_add(1, Ordering::Relaxed);
            Ok(())
        })
        .expect("a thread");
        forcer.handed();
        drop(forcer);
        assert_eq!(count.load(Ordering::Relaxed), 1);
    }

    /// The system tells a write that it lost once: the next call says that all is well.
    #[test]
    fn a_write_that_could_not_be_forced_is_told_from_then_on() {
        let count = AtomicU64::new(0);
        let forcer = Forcer::new(move || match count.fetch_add(1, Ordering::Relaxed) {
            0 => Err(io::ErrorKind::StorageFull.into()),
            _ => Ok(()),
        })
        .expect("a thread");
        assert_eq!(forcer.failed(), None);
        for _ in 0..2 {
            forcer.handed();
            let error = forcer.wait().expect_err("lost");
            assert_eq!(error.kind(), io::ErrorKind::StorageFull);
            assert!(forcer.failed().is_some());
        }
    }
}
