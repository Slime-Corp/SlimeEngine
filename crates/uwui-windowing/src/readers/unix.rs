//! A window's screen readers on Linux: AccessKit's adapter, which serves AT-SPI on D-Bus from one
//! thread of its own for the whole program, whatever the windows. That thread asks nothing where no
//! session bus answers, or while AT-SPI is off, and wakes for neither.
//!
//! Every call into the adapter goes through one door ([`Reader::call`]): should AccessKit panic, its
//! locks are poisoned, and each later call would panic too. The panic is caught and told, and the
//! window's adapter let go: the program goes on, and no screen reader reads it until it starts
//! again.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::task::Waker;

use accesskit::{Rect, TreeUpdate};
use accesskit_unix::Adapter;

use super::{Asked, ReaderAsked, Reads, lone_window};

/// What screen readers read of a window, and ask of it.
pub(crate) struct Reader {
    asked: Asked,
    /// None once AccessKit panicked.
    adapter: Option<Adapter>,
    /// Whether one reads the window, as the layer last took it.
    reads: bool,
}

impl Reader {
    /// Of a window that opens; `waker` turns the loop as a screen reader asks something.
    pub(crate) fn new(waker: Waker) -> Self {
        let asked = Asked::new(waker);
        let handlers = asked.clone();
        let made = catch_unwind(AssertUnwindSafe(|| {
            Adapter::new(handlers.clone(), handlers.clone(), handlers)
        }));
        if made.is_err() {
            tell_lost();
        }
        Self {
            asked,
            adapter: made.ok(),
            reads: false,
        }
    }

    /// Calls the adapter by `call`.
    fn call(&mut self, call: impl FnOnce(&mut Adapter, &Asked)) {
        let Some(adapter) = &mut self.adapter else {
            return;
        };
        let called = catch_unwind(AssertUnwindSafe(|| call(adapter, &self.asked)));
        if called.is_err() {
            // Its end reads the tree that a panic of another window's may have poisoned.
            let lost = self.adapter.take();
            let _ = catch_unwind(AssertUnwindSafe(|| drop(lost)));
            self.reads = false;
            tell_lost();
        }
    }

    /// What was asked since the last call, if anything was.
    pub(crate) fn take(&mut self) -> Option<ReaderAsked> {
        let asked = self.asked.take()?;
        if let Some(reads) = asked.reads {
            self.reads = reads == Reads::Tree;
        }
        Some(asked)
    }

    /// Whether a screen reader reads the window, as last taken.
    pub(crate) fn reads(&self) -> bool {
        self.reads
    }

    /// Gives `update` to those that read.
    pub(crate) fn update(&mut self, update: TreeUpdate) {
        self.call(|adapter, asked| adapter.update_if_active(|| asked.due(update)));
    }

    /// The window has the keyboard, or lost it.
    pub(crate) fn focus(&mut self, focused: bool) {
        self.call(|adapter, _| adapter.update_window_focus_state(focused));
    }

    /// The window lies at `place` of the screen, in its pixels: on X11 alone, since no Wayland
    /// compositor tells it. The frame that a window manager draws around it is not in it.
    pub(crate) fn place(&mut self, place: Rect) {
        self.call(|adapter, _| adapter.set_root_window_bounds(place, place));
    }
}

impl Drop for Reader {
    /// The window's tree goes down to its own node first: the adapter that drops while it is read
    /// leaves what it holds on the bus, and in memory (<https://github.com/AccessKit/accesskit/issues/877>).
    fn drop(&mut self) {
        self.call(|adapter, _| adapter.update_if_active(lone_window));
    }
}

/// Tells that AccessKit panicked: once for a window, whose adapter goes.
fn tell_lost() {
    tracing::error!("AccessKit panicked: no screen reader reads the program until it starts again");
}
