//! What a window's part of the interface means, given to the screen readers that read the window,
//! and what they ask of it given back to the interface: the host's side of
//! `uwui-accesskit`, whose tree the windowing layer's adapters serve
//! (`docs/adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md`).
//!
//! An update is made only while one reads: after a frame of the interface, which alone lays its
//! elements out, once one asks for the tree, or once the window's own node changed.

use uwui::host::TargetId;
use uwui::time::Instant;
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

    /// Does what a screen reader asks, as the person's own act at `now`.
    pub(crate) fn act(&self, ui: &mut Ui, request: &ActionRequest, now: Instant) {
        self.tree.act(ui, request, now);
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

#[cfg(test)]
mod tests {
    use uwui::host::TargetSize;
    use uwui::text::Fonts;
    use uwui::tree::{Element, ElementId, RootSettings};

    use super::*;

    /// An interface whose window holds one button, laid out by no frame yet, and its root.
    fn interface() -> (Ui, ElementId) {
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new([400, 300], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
        ui.build(root, 0, |children| {
            children.add("go", Element::button("Go"), |_| {});
        });
        (ui, root)
    }

    fn window(title: &str) -> WindowNode {
        WindowNode {
            title: title.to_owned(),
            bounds: Rect::new(0.0, 0.0, 400.0, 300.0),
            space: Affine::IDENTITY,
        }
    }

    /// The names that `update` gives.
    fn names(update: &TreeUpdate) -> Vec<&str> {
        let nodes = update.nodes.iter();
        nodes.filter_map(|(_, node)| node.label()).collect()
    }

    #[test]
    fn a_window_asked_before_its_first_frame_is_told_whole_after_it() {
        let (mut ui, _) = interface();
        let mut readers = Readers::new(TargetId::MAIN);
        // No one reads it: nothing is told, whatever is drawn.
        readers.framed();
        assert_eq!(readers.update(&mut ui, window("one")), None);

        let mut readers = Readers::new(TargetId::MAIN);
        readers.told(&mut ui, Reads::Tree);
        assert_eq!(readers.update(&mut ui, window("one")), None);
        ui.frame(TargetId::MAIN);
        readers.framed();
        let whole = readers.update(&mut ui, window("one")).expect("the tree");
        assert!(whole.tree.is_some());
        assert_eq!(names(&whole), ["one", "Go"]);
        // Nothing ran since.
        assert_eq!(readers.update(&mut ui, window("one")), None);
        // Asked again by another reader, at rest: whole again, without a frame.
        readers.told(&mut ui, Reads::Tree);
        let again = readers.update(&mut ui, window("one")).expect("the tree");
        assert_eq!(names(&again), ["one", "Go"]);
    }

    #[test]
    fn a_window_whose_title_box_or_scale_changes_at_rest_is_told_again() {
        let (mut ui, _) = interface();
        let mut readers = Readers::new(TargetId::MAIN);
        readers.told(&mut ui, Reads::Tree);
        ui.frame(TargetId::MAIN);
        readers.framed();
        assert!(readers.update(&mut ui, window("one")).is_some());
        let mut now = window("two");
        let renamed = readers.update(&mut ui, now.clone()).expect("its title");
        assert!(renamed.tree.is_none());
        assert_eq!(names(&renamed), ["two"]);
        now.bounds = Rect::new(24.0, 24.0, 376.0, 276.0);
        let moved = readers.update(&mut ui, now.clone()).expect("its box");
        assert_eq!(moved.nodes[0].1.bounds(), Some(now.bounds));
        now.space = Affine::scale(0.5);
        let scaled = readers.update(&mut ui, now.clone()).expect("its scale");
        assert_eq!(scaled.nodes[0].1.transform(), Some(&now.space));
        assert_eq!(readers.update(&mut ui, now), None);
    }

    /// The interface holds 64 readers of its meaning at once: a window that closes, or that no one
    /// reads any more, leaves its own.
    #[test]
    fn what_reads_no_more_is_let_go_of_the_interface() {
        let (mut ui, _) = interface();
        ui.frame(TargetId::MAIN);
        for each in 0..200 {
            let mut readers = Readers::new(TargetId::MAIN);
            readers.framed();
            readers.told(&mut ui, Reads::Tree);
            assert!(
                readers.update(&mut ui, window("one")).is_some(),
                "the interface holds no more reader after {each}"
            );
            if each % 2 == 0 {
                readers.told(&mut ui, Reads::Gone);
            } else {
                readers.closes(&mut ui);
            }
            readers.framed();
            assert_eq!(readers.update(&mut ui, window("two")), None);
        }
    }
}
