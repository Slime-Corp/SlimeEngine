//! What a window's part of the interface means, given to the screen readers that read the window,
//! and what they ask of it given back to the interface: the host's side of
//! `uwui-accesskit`, whose tree the windowing layer's adapters serve
//! (`docs/adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md`).
//!
//! An update is made only while one reads: after a frame of the interface, which alone lays its
//! elements out, once one asks for the tree, or once the window's own node changed.

use uwui::host::TargetId;
use uwui::tree::Ui;
use uwui_accesskit::ScreenReaderTree;
use uwui_accesskit::accesskit::{ActionRequest, Affine, Node, Rect, Role, TreeUpdate};
use uwui_windowing::Reads;

/// What screen readers read of a window.
#[derive(Debug)]
pub(crate) struct Readers {
    /// The tree of the target that the window shows.
    tree: ScreenReaderTree,
    /// Whether one reads the window.
    reads: bool,
    /// Whether the interface had a frame for the window: before its first, nothing is laid out.
    framed: bool,
    /// Whether an update is due whatever the window's node says: a frame ran, or the tree was
    /// asked, since the last one.
    due: bool,
    /// The window's node, as the last update left it.
    told: Option<WindowNode>,
}

/// What the window's node, the root of its tree, says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WindowNode {
    /// The window's title.
    pub(crate) title: String,
    /// The window's box in its image's pixels, the margins of a frame that uwui draws left out.
    pub(crate) bounds: Rect,
    /// How a point of the image is told to screen readers
    /// ([`uwui_windowing::Layer::reader_space`]).
    pub(crate) space: Affine,
}

impl WindowNode {
    fn node(&self) -> Node {
        let mut node = Node::new(Role::Window);
        node.set_label(self.title.as_str());
        node.set_bounds(self.bounds);
        if self.space != Affine::IDENTITY {
            node.set_transform(self.space);
        }
        node
    }
}

impl Readers {
    /// No screen reader reads yet the window that shows `target`.
    pub(crate) fn new(target: TargetId) -> Self {
        Self {
            tree: ScreenReaderTree::new(target),
            reads: false,
            framed: false,
            due: false,
            told: None,
        }
    }

    /// A screen reader reads the window from now on, whose whole tree it waits for, or none does
    /// any more.
    pub(crate) fn told(&mut self, ui: &mut Ui, reads: Reads) {
        self.reads = reads == Reads::Tree;
        if self.reads {
            self.tree.tree_requested();
            self.due = true;
        } else {
            self.tree.deactivated(Some(ui));
        }
    }

    /// Does what a screen reader asks, as the person's own act.
    pub(crate) fn act(&self, ui: &mut Ui, request: &ActionRequest) {
        self.tree.act(ui, request);
    }

    /// A frame of the interface ran for the window.
    pub(crate) fn framed(&mut self) {
        self.framed = true;
        self.due = true;
    }

    /// The window closes: nothing more is told of it, and the interface keeps no change for it.
    pub(crate) fn closes(&mut self, ui: &mut Ui) {
        self.reads = false;
        self.tree.deactivated(Some(ui));
    }

    /// Whether a screen reader reads the window and its interface was laid out: what an update
    /// needs.
    pub(crate) fn ready(&self) -> bool {
        self.reads && self.framed
    }

    /// What to give those that read the window, whose node says `window` now: none where nothing
    /// may have changed since the last update. It must reach them ([`ScreenReaderTree::update`]).
    pub(crate) fn update(&mut self, ui: &mut Ui, window: WindowNode) -> Option<TreeUpdate> {
        let changed = self.told.as_ref() != Some(&window);
        if !self.ready() || !(self.due || changed) {
            return None;
        }
        self.due = false;
        let update = self.tree.update(Some(ui), changed, || window.node())?;
        self.told = Some(window);
        Some(update)
    }
}
