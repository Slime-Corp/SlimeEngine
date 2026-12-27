//! What screen readers ask of a window, and the tree that they read of it: part of the layer's
//! core, which knows no platform. AccessKit's adapters serve the platforms' own services, AT-SPI on
//! Linux (`readers/unix.rs`) and UI Automation on Windows (`windows/reader.rs`); macOS' layer has
//! none yet (`docs/adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md`).
//!
//! A screen reader asks at any time: on Linux from a thread of the adapter's, on Windows from UI
//! Automation's threads and within the window's procedure. What it asks is kept ([`Asked`]) and the
//! loop woken; the host hears it at its next turn ([`crate::WindowHappened::reader`]) and answers by
//! an update of the tree ([`crate::Layer::update_reader`]). Until then, the adapter shows the window
//! without what it holds on Windows, and no window on Linux.
//!
//! Three rules keep a fault of AccessKit's from spreading:
//!
//! - The lock of [`Asked`] is never held while an adapter is called; the adapter's own is held as it
//!   calls [`Asked`], so that the two are always taken in one order. A lock poisoned is taken still.
//! - What decides whether an update must be whole is read within the adapter's lock, by the closure
//!   that gives the update ([`Asked::due`]): a reader may ask again while the host makes one.
//! - The adapters' handlers do nothing that can panic.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::Waker;

use accesskit::{
    ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Node, NodeId, Role,
    TreeId, TreeInfo, TreeUpdate,
};

#[cfg(target_os = "linux")]
mod unix;
#[cfg(target_os = "linux")]
pub(crate) use unix::Reader;

/// The most actions of screen readers that wait for the host's turn: more than a person asks
/// between two turns, and few enough that a client that floods the program fills nothing.
const ACTIONS: usize = 256;

/// What screen readers asked of a window since the host's last turn.
#[derive(Debug, Default, PartialEq)]
pub struct ReaderAsked {
    /// Whether one reads the window from now on, or none any more: the last word, if any came.
    pub reads: Option<Reads>,
    /// What they asked to do, in their order: a press, the focus, a value set. At most 256 wait
    /// for a turn; past them, the later ones are dropped.
    pub actions: Vec<ActionRequest>,
}

/// Whether a screen reader reads a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reads {
    /// One began to: the host gives the window's whole tree as soon as it can
    /// ([`crate::Layer::update_reader`]), then what changes.
    Tree,
    /// None does any more: the host gives no update until the tree is asked again. Windows never
    /// tells it.
    Gone,
}

/// What screen readers ask of one window, kept until the host's turn takes it: the adapter's three
/// handlers, whose clones share it.
#[derive(Clone)]
pub(crate) struct Asked {
    told: Arc<Mutex<Told>>,
    /// Turns the loop.
    waker: Waker,
}

#[derive(Default)]
struct Told {
    asked: ReaderAsked,
    /// Whether the adapter waits for a whole tree: from its ask until one is given.
    whole_due: bool,
    /// Whether actions were dropped, which is told once.
    dropped: bool,
}

impl Asked {
    pub(crate) fn new(waker: Waker) -> Self {
        Self {
            told: Arc::default(),
            waker,
        }
    }

    fn told(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What was asked since the last call, if anything was.
    pub(crate) fn take(&self) -> Option<ReaderAsked> {
        let asked = std::mem::take(&mut self.told().asked);
        (asked.reads.is_some() || !asked.actions.is_empty()).then_some(asked)
    }

    /// The update that the adapter is given for `update`: itself, unless the adapter waits for a
    /// whole tree and it is not one, which AccessKit refuses by a panic. The window alone is then
    /// given, and the whole tree follows, as it was asked. Called within the adapter's lock.
    pub(crate) fn due(&self, update: TreeUpdate) -> TreeUpdate {
        let mut told = self.told();
        if update.tree.is_some() {
            told.whole_due = false;
        } else if told.whole_due {
            return lone_window();
        }
        update
    }
}

impl ActivationHandler for Asked {
    /// None: the host gives the tree at its next turn.
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        {
            let mut told = self.told();
            told.asked.reads = Some(Reads::Tree);
            told.whole_due = true;
        }
        self.waker.wake_by_ref();
        None
    }
}

impl DeactivationHandler for Asked {
    fn deactivate_accessibility(&mut self) {
        {
            let mut told = self.told();
            told.asked.reads = Some(Reads::Gone);
            told.whole_due = false;
        }
        self.waker.wake_by_ref();
    }
}

impl ActionHandler for Asked {
    fn do_action(&mut self, request: ActionRequest) {
        let first_dropped = {
            let mut told = self.told();
            if told.asked.actions.len() < ACTIONS {
                told.asked.actions.push(request);
                false
            } else {
                !std::mem::replace(&mut told.dropped, true)
            }
        };
        if first_dropped {
            tracing::warn!("screen readers ask more than the program can do: the rest is dropped");
        }
        self.waker.wake_by_ref();
    }
}

/// A tree of the window's node alone: until the whole one comes, and as a window closes.
pub(crate) fn lone_window() -> TreeUpdate {
    // The number that `uwui-accesskit` gives the window's node.
    let window = NodeId(0);
    TreeUpdate {
        nodes: vec![(window, Node::new(Role::Window))],
        tree: Some(TreeInfo::new(window)),
        tree_id: TreeId::ROOT,
        focus: window,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::Wake;

    use accesskit::Action;

    use super::*;

    #[derive(Default)]
    struct Wakes(AtomicUsize);

    impl Wake for Wakes {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn asked() -> (Asked, Arc<Wakes>) {
        let wakes = Arc::new(Wakes::default());
        (Asked::new(Waker::from(Arc::clone(&wakes))), wakes)
    }

    fn press(node: u64) -> ActionRequest {
        ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: NodeId(node),
            data: None,
        }
    }

    /// An update of what changed, which is no whole tree.
    fn changes() -> TreeUpdate {
        TreeUpdate {
            nodes: vec![(NodeId(7), Node::new(Role::Button))],
            tree: None,
            tree_id: TreeId::ROOT,
            focus: NodeId(7),
        }
    }

    #[test]
    fn what_readers_ask_wakes_the_loop_and_is_taken_once_in_its_order() {
        let (asked, wakes) = asked();
        assert_eq!(asked.take(), None);
        let mut handler = asked.clone();
        assert!(handler.request_initial_tree().is_none());
        handler.do_action(press(3));
        handler.do_action(press(1));
        assert_eq!(wakes.0.load(Ordering::SeqCst), 3);
        let taken = asked.take().expect("asked");
        assert_eq!(taken.reads, Some(Reads::Tree));
        assert_eq!(taken.actions, [press(3), press(1)]);
        assert_eq!(asked.take(), None);
    }

    #[test]
    fn a_reader_that_comes_and_goes_within_a_turn_leaves_its_last_word() {
        let (asked, _) = asked();
        let mut handler = asked.clone();
        handler.request_initial_tree();
        handler.deactivate_accessibility();
        assert_eq!(
            asked.take().and_then(|asked| asked.reads),
            Some(Reads::Gone)
        );
        handler.deactivate_accessibility();
        handler.request_initial_tree();
        assert_eq!(
            asked.take().and_then(|asked| asked.reads),
            Some(Reads::Tree)
        );
    }

    #[test]
    fn a_flood_of_actions_is_bounded_and_the_first_are_kept() {
        let (asked, _) = asked();
        let mut handler = asked.clone();
        for node in 0..=ACTIONS as u64 {
            handler.do_action(press(node));
        }
        let taken = asked.take().expect("asked");
        assert_eq!(taken.actions.len(), ACTIONS);
        assert_eq!(taken.actions[0], press(0));
        // The next turn's are heard again.
        handler.do_action(press(9));
        assert_eq!(
            asked.take().map(|asked| asked.actions),
            Some(vec![press(9)])
        );
    }

    #[test]
    fn the_adapter_that_waits_for_a_whole_tree_is_given_no_other() {
        let (asked, _) = asked();
        // Nothing waits: an update goes as it is.
        assert_eq!(asked.due(changes()), changes());
        let mut handler = asked.clone();
        handler.request_initial_tree();
        // Taken by the host or not, the whole tree is due until one is given.
        asked.take();
        assert_eq!(asked.due(changes()), lone_window());
        assert_eq!(asked.due(changes()), lone_window());
        let whole = TreeUpdate {
            tree: Some(TreeInfo::new(NodeId(7))),
            ..changes()
        };
        assert_eq!(asked.due(whole.clone()), whole);
        assert_eq!(asked.due(changes()), changes());
        // Asked, then no more: nothing is due.
        handler.request_initial_tree();
        handler.deactivate_accessibility();
        assert_eq!(asked.due(changes()), changes());
    }

    #[test]
    fn a_lock_that_a_panic_poisoned_is_taken_still() {
        let (asked, _) = asked();
        let mut handler = asked.clone();
        handler.do_action(press(1));
        let poisoned = asked.clone();
        let panicked = std::thread::spawn(move || {
            let _told = poisoned.told.lock().expect("not poisoned yet");
            panic!("while it holds the lock");
        })
        .join();
        assert!(panicked.is_err());
        assert_eq!(
            asked.take().map(|asked| asked.actions),
            Some(vec![press(1)])
        );
    }
}
