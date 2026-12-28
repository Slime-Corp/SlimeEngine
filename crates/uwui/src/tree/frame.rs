//! A window's frame that uwui draws where the platform draws none: its bar, its title and buttons,
//! and the edges that resize it; what a point of the window is, for the platform; and what a press
//! on the frame asks of it
//! (`docs/adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md`).
//!
//! The frame is a root of the interface's own, the lowest of its target, kept apart from the stack
//! of the program's roots: no modal root stops it, it is never the window's root, F6 and Tab never
//! reach it, and a press on it takes no focus. The program's roots lie in the target's content
//! area, below the bar; its layers lie over the bar too, a menu or a dialog, and take the points
//! that their boxes hold there, but a tooltip, which lets them through.
//!
//! The frame decides the window's shape
//! (`docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md`):
//! margins around the window within the target's image, which hold the window's shadow and the
//! edges that resize it, and its rounded corners. The *window's rect* is the target less the
//! margins; everything but the frame's shadow lies within it, and is drawn within its corners.

use std::time::Duration;

use crate::input::{ButtonState, CursorShape, MouseButton, Pointer};
use crate::time::Instant;

use super::field::DRAG_THRESHOLD;
use super::{Element, ElementId, Key, Kind, LayoutDirection, Role, RootSettings, Ui};
use crate::Rect;
use crate::display::{ShadowPrimitive, WindowPrimitive};
use crate::host::{
    BAR_HEIGHT, Edge, Margins, PointKind, TargetId, TargetSize, WINDOW_BACKGROUND, WINDOW_OUTLINE,
    WINDOW_RADIUS, WINDOW_SHADOW, WINDOW_SHADOW_BLUR, WINDOW_SHADOW_Y, WindowButton, WindowFrame,
    WindowRequest, WindowShape,
};
use crate::style::{Align, Dimension, FlexDirection, Justify};
use crate::theme::TokenValues;

/// A button's width and height, in logical pixels.
const BUTTON: f32 = 28.0;
/// The width of the band along each side without a margin that resizes a solid frame's window, in
/// logical pixels, over the window's own pixels.
const EDGE: f32 = 4.0;
/// How far a solid frame's corner reaches along each of its sides, in logical pixels.
const CORNER: f32 = 16.0;
/// How far the edges reach into a margin from the window, in logical pixels, GTK's figure: the
/// margin beyond lets the pointer through to what lies behind.
const REACH: f32 = 12.0;
/// How far a corner reaches along each of its sides from the window's corner, in logical pixels,
/// where the sides have margins.
const CORNER_OUTSIDE: f32 = 24.0;
/// How dark the window's shadow is while it does not hold the focus, against its own: lighter, its
/// margins the same, so that the window never moves as the focus comes and goes.
const INACTIVE_SHADOW: f32 = 0.5;
/// The longest time between two clicks on the caption that make a double click, GTK's default.
const DOUBLE_CLICK: Duration = Duration::from_millis(400);
/// The buttons of the bar, in their order from the line's start to its end, as the desktop's
/// settings name them (GNOME's `button-layout`, after its colon): the desktop's own layout replaces
/// it once the host reads it (`docs/debt.md`).
const BUTTONS: &str = "minimize,maximize,close";

/// The frames of the interface's targets.
#[derive(Default)]
pub(super) struct Frames {
    list: Vec<Frame>,
    /// The revision of the next build of a frame's root.
    revision: u64,
}

/// One target's frame.
struct Frame {
    target: TargetId,
    /// What the host told of the window.
    told: WindowFrame,
    /// The window's shape, as the frame was last built.
    shape: WindowShape,
    /// The frame's root, the lowest of its target.
    root: ElementId,
    /// The press held on the caption, by its pointer, from where.
    pressed: Option<(Pointer, [f32; 2])>,
    /// The last click on the caption, when and where, which a second makes a double click.
    clicked: Option<(Instant, [f32; 2])>,
    /// The buttons whose press the frame took and whose release it takes.
    taken: Vec<MouseButton>,
    /// What the frame asks of the platform, not read yet ([`crate::host::Outputs::window`]).
    requests: Vec<WindowRequest>,
}

impl Frames {
    fn of(&self, t: TargetId) -> Option<&Frame> {
        self.list.iter().find(|frame| frame.target == t)
    }

    fn of_mut(&mut self, t: TargetId) -> Option<&mut Frame> {
        self.list.iter_mut().find(|frame| frame.target == t)
    }

    /// Whether `root` is a frame's root.
    pub(super) fn holds(&self, root: ElementId) -> bool {
        self.list.iter().any(|frame| frame.root == root)
    }

    /// Forgets `t`'s frame, whose target goes: its root goes with the target's.
    pub(super) fn forget(&mut self, t: TargetId) {
        self.list.retain(|frame| frame.target != t);
    }

    /// Forgets the frame whose root is `root`, which the program removed: the host's next frame
    /// makes it again.
    pub(super) fn forget_root(&mut self, root: ElementId) {
        self.list.retain(|frame| frame.root != root);
    }
}

impl Ui {
    /// Gives the window that `target` shows a frame of uwui's, as `frame` tells it, or takes it
    /// away, for none: a host gives one where the platform draws no bar, and again whenever what
    /// it tells changes. The frame draws the bar at the top of the window's rect, the window's title
    /// in it and the buttons that the platform allows, and resizes the window by its edges; the
    /// program's roots lie below the bar ([`Ui::window_shape`]). A window that fills its display has neither bar nor edges; a
    /// maximized one no edges, a tiled one none on its tiled sides. A press on the frame asks the
    /// platform through the target's outputs ([`crate::host::Outputs::window`]): a drag on the
    /// caption moves the window, a double click maximizes or restores it, a secondary click shows
    /// the platform's menu of it, a press on an edge resizes it, and each button does what it shows;
    /// within a frame of the platform's own, only the buttons ask anything
    /// ([`WindowFrame::platform_frame`]). A frame given again unchanged does nothing; a target
    /// removed takes none.
    pub fn set_window_frame(&mut self, target: TargetId, frame: Option<WindowFrame>) {
        if self.interaction.is_removed(target) {
            return;
        }
        let Some(told) = frame else {
            let Some(at) = self
                .window_frames
                .list
                .iter()
                .position(|each| each.target == target)
            else {
                return;
            };
            let gone = self.window_frames.list.remove(at);
            self.remove(gone.root);
            self.content_changed(target);
            return;
        };
        let before = self.content_rect(target);
        match self.window_frames.of_mut(target) {
            Some(held) if held.told == told => return,
            Some(held) => held.told = told,
            None => {
                let direction = self
                    .window_root(target)
                    .and_then(|root| self.root_settings(root))
                    .map_or(LayoutDirection::LeftToRight, |root| root.direction);
                let settings = RootSettings {
                    direction,
                    ..RootSettings::on(target)
                };
                let root = self.add_root(Key::from("window-frame"), settings, |s| {
                    s.direction(FlexDirection::Column)
                });
                // The lowest root of its target, below the program's: they draw over it, and its
                // place takes the numbers of none of theirs but once.
                self.roots.retain(|&each| each != root);
                self.roots.insert(0, root);
                for each in self.roots_on(target) {
                    self.mark_place_below(each);
                }
                self.window_frames.list.push(Frame {
                    target,
                    told,
                    shape: WindowShape::default(),
                    root,
                    pressed: None,
                    clicked: None,
                    taken: Vec::new(),
                    requests: Vec::new(),
                });
            }
        }
        self.build_frame(target);
        if self.content_rect(target) != before {
            self.content_changed(target);
        }
    }

    /// The shape of the window that `target` shows, which its frame decides and its host gives the
    /// platform: its margins, how far its edges reach into them, and its corners' radii, from the
    /// look's tokens of the frame
    /// ([`WINDOW_TOKENS`](crate::host::WINDOW_TOKENS)) and the states that the host told. The
    /// margins hold the window's shadow, as far as it reaches active or not, and the edges' reach,
    /// 12 logical pixels, at least; none while the window is maximized or fills its display, none
    /// on a tiled side, and none, nor rounded corners, in a solid frame, which the host's
    /// [`WindowFrame::solid`] or the user's less transparency
    /// ([`Preferences::reduced_transparency`](crate::preferences::Preferences::reduced_transparency))
    /// asks, nor within a frame of the platform's own ([`WindowFrame::platform_frame`]). A corner is
    /// rounded where both its sides have margins. None for a target without a frame.
    pub fn window_shape(&self, target: TargetId) -> Option<WindowShape> {
        self.window_frames.of(target).map(|frame| frame.shape)
    }

    /// The shape that `told` gives a window, by the frame's tokens in `tokens`.
    fn shape_of(&self, told: &WindowFrame) -> WindowShape {
        let solid = told.solid || told.platform_frame || self.preferences.reduced_transparency;
        if solid || told.maximized || told.fullscreen {
            return WindowShape::default();
        }
        let tokens: &TokenValues = &self.tokens;
        // The canvas draws a shadow three deviations past its box: one and a half times its blur.
        let reach = 1.5 * tokens.length(&WINDOW_SHADOW_BLUR).max(0.0);
        let down = tokens.length(&WINDOW_SHADOW_Y);
        // The outline lies a pixel outside the window.
        let side = |extent: f32| extent.max(1.0).max(REACH).ceil() as u32;
        let margin = |tiled: bool, extent: f32| if tiled { 0 } else { side(extent) };
        let margins = Margins {
            top: margin(told.tiled.top, reach - down),
            bottom: margin(told.tiled.bottom, reach + down),
            left: margin(told.tiled.left, reach),
            right: margin(told.tiled.right, reach),
        };
        let edges = |margin: u32| margin.min(REACH as u32);
        let reach = Margins {
            top: edges(margins.top),
            bottom: edges(margins.bottom),
            left: edges(margins.left),
            right: edges(margins.right),
        };
        let radius = tokens.length(&WINDOW_RADIUS).max(0.0);
        let rounded = |a: u32, b: u32| if a > 0 && b > 0 { radius } else { 0.0 };
        WindowShape {
            margins,
            reach,
            radii: [
                rounded(margins.top, margins.left),
                rounded(margins.top, margins.right),
                rounded(margins.bottom, margins.right),
                rounded(margins.bottom, margins.left),
            ],
        }
    }

    /// The window's rect of `t` at `size`, in logical pixels: the target less its frame's margins;
    /// the whole target without a frame.
    pub(crate) fn window_rect_at(&self, t: TargetId, size: TargetSize) -> Rect {
        let [width, height] = size.logical();
        let margins = self
            .window_frames
            .of(t)
            .map_or(Margins::default(), |frame| frame.shape.margins);
        let (left, top) = (margins.left as f32, margins.top as f32);
        Rect::new(
            left.min(width),
            top.min(height),
            (width - left - margins.right as f32).max(0.0),
            (height - top - margins.bottom as f32).max(0.0),
        )
    }

    /// The window's rect of `t`, in logical pixels, as its roots were last laid out.
    pub(crate) fn window_rect(&self, t: TargetId) -> Rect {
        self.window_rect_at(t, self.laid_out_size(t))
    }

    /// The content area of `t` at `size`, in logical pixels: its window's rect less the frame's
    /// bar, which no window filling its display shows.
    pub(crate) fn content_rect_at(&self, t: TargetId, size: TargetSize) -> Rect {
        let window = self.window_rect_at(t, size);
        let bar = match self.window_frames.of(t) {
            Some(frame) if !frame.told.fullscreen => BAR_HEIGHT.min(window.height),
            _ => 0.0,
        };
        Rect::new(window.x, window.y + bar, window.width, window.height - bar)
    }

    /// The content area of `t`, in logical pixels, as its roots were last laid out.
    pub(crate) fn content_rect(&self, t: TargetId) -> Rect {
        self.content_rect_at(t, self.laid_out_size(t))
    }

    /// Makes every frame again from what the host told, after the look's tokens or the user's
    /// preferences changed: their shapes may have.
    pub(super) fn reshape_frames(&mut self) {
        let targets: Vec<TargetId> = self.window_frames.list.iter().map(|f| f.target).collect();
        for t in targets {
            let before = self.content_rect(t);
            self.build_frame(t);
            if self.content_rect(t) != before {
                self.content_changed(t);
            }
        }
    }

    /// What `t`'s frame draws before every item of its target, the window's rect and its shadows
    /// in the target's physical pixels, at the scale that its roots were laid out at; none for a
    /// target without a frame.
    pub(crate) fn window_primitive(&self, t: TargetId) -> Option<WindowPrimitive> {
        let frame = self.window_frames.of(t)?;
        let size = self.laid_out_size(t);
        let scale = size.scale();
        let [width, height] = size.pixels().map(|side| side as f32);
        let rect = self.window_rect(t).scaled(scale);
        let tokens = &self.tokens;
        let mut shadow = tokens.color(&WINDOW_SHADOW);
        if !frame.told.active {
            shadow = shadow.with_alpha(shadow.alpha() * INACTIVE_SHADOW);
        }
        let radii = frame.shape.radii.map(|radius| radius * scale);
        let cast = |color, offset, blur, spread| ShadowPrimitive {
            rect,
            radii,
            color,
            offset,
            blur,
            spread,
            covered: true,
        };
        // Opaque whatever the themes give: the window's color fills what its margins do not.
        let background = tokens.color(&WINDOW_BACKGROUND).with_alpha(1.0);
        Some(WindowPrimitive {
            rect,
            radii,
            background,
            shadow: cast(
                shadow,
                [0.0, tokens.length(&WINDOW_SHADOW_Y) * scale],
                tokens.length(&WINDOW_SHADOW_BLUR).max(0.0) * scale,
                0.0,
            ),
            outline: cast(tokens.color(&WINDOW_OUTLINE), [0.0; 2], 0.0, scale),
            bounds: Rect::new(0.0, 0.0, width, height),
        })
    }

    /// Lays out again the program's roots on `t`, whose content area changed.
    fn content_changed(&mut self, t: TargetId) {
        for root in self.roots_on(t) {
            if !self.window_frames.holds(root) {
                self.mark_layout(root);
                self.mark_place_below(root);
            }
        }
        self.changed_on(t);
    }

    /// Builds `t`'s frame again from what the host told: the bar, its caption with the title, and
    /// its buttons, none while the window fills its display.
    fn build_frame(&mut self, t: TargetId) {
        let Some(frame) = self.window_frames.of(t) else {
            return;
        };
        let told = frame.told.clone();
        let root = frame.root;
        let shape = self.shape_of(&told);
        if let Some(frame) = self.window_frames.of_mut(t) {
            frame.shape = shape;
        }
        let rtl = self
            .root_settings(root)
            .is_some_and(|settings| settings.direction == LayoutDirection::RightToLeft);
        let margins = shape.margins;
        let (start, end) = if rtl {
            (margins.right, margins.left)
        } else {
            (margins.left, margins.right)
        };
        self.window_frames.revision += 1;
        let revision = self.window_frames.revision;
        self.build(root, revision, |children| {
            if told.fullscreen {
                return;
            }
            let mut bar = Element::container()
                .class("window-bar")
                .style(|s| {
                    s.height(Dimension::Pixels(BAR_HEIGHT))
                        .align_items(Align::Center)
                        .margin_top(margins.top as f32)
                        .margin_start(start as f32)
                        .margin_end(end as f32)
                })
                .named(told.title.as_str());
            if !told.active {
                bar = bar.class("inactive");
            }
            children.add("bar", bar, |bar| {
                let caption = Element::container().class("window-caption").style(|s| {
                    s.grow(1.0)
                        .min_width(Dimension::Pixels(0.0))
                        .justify(Justify::Center)
                });
                bar.add("caption", caption, |caption| {
                    // The window and its bar say it: a label more would repeat it.
                    let title = Element::label(told.title.as_str())
                        .class("window-title")
                        .role(Role::GenericContainer)
                        .style(|s| s.min_width(Dimension::Pixels(0.0)).shrink(1.0));
                    caption.add("title", title, |_| {});
                });
                for name in BUTTONS.split(',') {
                    let (button, class, named) = match name {
                        "minimize" if told.minimize => {
                            (WindowButton::Minimize, "minimize", "Minimize")
                        }
                        "maximize" if told.maximize && told.maximized => {
                            (WindowButton::Maximize, "restore", "Restore")
                        }
                        "maximize" if told.maximize => {
                            (WindowButton::Maximize, "maximize", "Maximize")
                        }
                        "close" => (WindowButton::Close, "close", "Close"),
                        _ => continue,
                    };
                    let element = Element::of(Kind::WindowButton {
                        button,
                        restore: told.maximized,
                    })
                    .class(class)
                    .named(named)
                    .style(|s| {
                        s.width(Dimension::Pixels(BUTTON))
                            .height(Dimension::Pixels(BUTTON))
                    });
                    bar.add(class, element, |_| {});
                }
            });
        });
    }

    /// What the point `x` and `y` of `t`, in its physical pixels, is of the frame: an edge, a
    /// button or the caption; `Through` in the margins beyond the edges' reach; none in the content
    /// area, or for a target without a frame. The edges come first, the bar below them.
    pub(super) fn frame_point(&self, t: TargetId, x: f32, y: f32) -> Option<PointKind> {
        let frame = self.window_frames.of(t)?;
        if frame.told.fullscreen {
            return None;
        }
        let scale = self.laid_out_size(t).scale();
        let rect = self.window_rect(t).scaled(scale);
        let window = [rect.x, rect.y, rect.x + rect.width, rect.y + rect.height];
        if let Some(edge) = edge_at(&frame.told, frame.shape.margins, [x, y], window, scale) {
            return Some(PointKind::Edge(edge));
        }
        if x < window[0] || y < window[1] || x >= window[2] || y >= window[3] {
            return Some(PointKind::Through);
        }
        if y >= window[1] + BAR_HEIGHT * scale {
            return None;
        }
        let mut at = self.hit(frame.root, x, y);
        while let Some(id) = at {
            let node = self.node(id)?;
            if let Kind::WindowButton { button, .. } = node.element.kind {
                return Some(PointKind::Button(button));
            }
            at = node.parent;
        }
        Some(PointKind::Caption)
    }

    /// What the point `x` and `y` of `target`, in its physical pixels, is for the platform: a
    /// part of the window's frame, the interface's, or neither, which the host lets through. A
    /// layer, a menu or a dialog, takes the points that its box holds over the frame, a tooltip
    /// none; no modal root stops the frame elsewhere. Elsewhere a point is the interface's by the rule by which a
    /// press there is taken: what it draws there, what takes the pointer there, a button, a field
    /// or a surface, or any point while a modal root of `target` is open. A target that the
    /// interface does not know lets every point through. Windows asks it of each point, to tell
    /// its caption, edges and buttons from its client's
    /// (`docs/adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md`).
    pub fn point_kind(&self, target: TargetId, x: f32, y: f32) -> PointKind {
        if !self.interaction.knows(target) {
            return PointKind::Through;
        }
        if self.layer_holds(target, x, y) {
            return PointKind::Interface;
        }
        if let Some(kind) = self.frame_point(target, x, y) {
            return kind;
        }
        if self.takes_press_at(target, x, y) {
            PointKind::Interface
        } else {
            PointKind::Through
        }
    }

    /// Whether a layer of `t` holds the point `x` and `y`, where its box lies: it lies over the
    /// frame there; a modal one stops the frame nowhere else. A tooltip lets the point through.
    pub(super) fn layer_holds(&self, t: TargetId, x: f32, y: f32) -> bool {
        let tooltip = self.interaction.of(t).tooltip;
        self.roots_on(t).into_iter().rev().any(|root| {
            Some(root) != tooltip
                && self.node(root).is_some_and(|node| node.layer.is_some())
                && self.hit(root, x, y).is_some()
        })
    }

    /// A press of `button` at `x` and `y` of `t` on its frame's caption or edge: a primary press on
    /// an edge asks a resize at once, one on the caption is held until it drags, which asks a
    /// move, or is let go, which counts a click; a secondary press on the caption asks the
    /// platform's menu. Gives whether the frame took it; a press on a button is left to the
    /// buttons.
    pub(super) fn frame_press(
        &mut self,
        t: TargetId,
        pointer: Pointer,
        button: MouseButton,
        [x, y]: [f32; 2],
    ) -> bool {
        let kind = if self.layer_holds(t, x, y) {
            None
        } else {
            self.frame_point(t, x, y)
        };
        let Some(frame) = self.window_frames.of_mut(t) else {
            return false;
        };
        // A press anywhere but on the caption ends a double click.
        if kind != Some(PointKind::Caption) {
            frame.clicked = None;
        }
        if matches!(kind, Some(PointKind::Caption | PointKind::Edge(_))) {
            frame.taken.retain(|&each| each != button);
            frame.taken.push(button);
            // The platform moves, resizes and gives its menu itself: the press asks nothing.
            if frame.told.platform_frame {
                frame.clicked = None;
                return true;
            }
        }
        match (kind, button) {
            (Some(PointKind::Edge(edge)), MouseButton::Left) => {
                // The platform takes the press: its release, if it comes, is no click.
                frame.requests.push(WindowRequest::Resize { pointer, edge });
                frame.clicked = None;
                frame.taken.retain(|&each| each != MouseButton::Left);
                true
            }
            (Some(PointKind::Caption), MouseButton::Left) => {
                frame.pressed = Some((pointer, [x, y]));
                true
            }
            (Some(PointKind::Caption), MouseButton::Right) => {
                if frame.told.menu {
                    frame.requests.push(WindowRequest::Menu {
                        pointer,
                        at: [x, y],
                    });
                }
                frame.clicked = None;
                true
            }
            (Some(PointKind::Caption | PointKind::Edge(_)), _) => true,
            // A button acts on the primary button alone, the others taken and asking nothing.
            (Some(PointKind::Button(_)), MouseButton::Left) => false,
            (Some(PointKind::Button(_)), _) => {
                frame.taken.retain(|&each| each != button);
                frame.taken.push(button);
                true
            }
            _ => false,
        }
    }

    /// The pointer held on `t`'s caption moved to `x` and `y`: past the drag's threshold, it asks a
    /// move. Gives whether it asked one, which the host serves at once, while the press holds.
    pub(super) fn frame_drag(&mut self, t: TargetId, [x, y]: [f32; 2]) -> bool {
        let Some(frame) = self.window_frames.of_mut(t) else {
            return false;
        };
        let Some((pointer, [from_x, from_y])) = frame.pressed else {
            return false;
        };
        if (x - from_x).hypot(y - from_y) <= DRAG_THRESHOLD {
            return false;
        }
        frame.pressed = None;
        frame.clicked = None;
        frame.taken.retain(|&each| each != MouseButton::Left);
        frame.requests.push(WindowRequest::Move { pointer });
        true
    }

    /// A release of `button` on `t`: the press held on the caption, let go without a drag, counts
    /// a click, and a second within the double click's time and threshold maximizes or restores
    /// the window. Gives whether the frame took the press.
    pub(super) fn frame_release(&mut self, t: TargetId, button: MouseButton) -> bool {
        let now = self.now;
        let Some(frame) = self.window_frames.of_mut(t) else {
            return false;
        };
        let Some(place) = frame.taken.iter().position(|&each| each == button) else {
            return false;
        };
        frame.taken.swap_remove(place);
        if button != MouseButton::Left {
            return true;
        }
        let Some((_, at)) = frame.pressed.take() else {
            return true;
        };
        let double = frame.clicked.is_some_and(|(when, [x, y])| {
            now.saturating_duration_since(when) <= DOUBLE_CLICK
                && (at[0] - x).hypot(at[1] - y) <= DRAG_THRESHOLD
        });
        if double {
            frame.clicked = None;
            if frame.told.maximize {
                frame.requests.push(if frame.told.maximized {
                    WindowRequest::Restore
                } else {
                    WindowRequest::Maximize
                });
            }
        } else {
            frame.clicked = Some((now, at));
        }
        true
    }

    /// The press held on `t`'s caption is lost, as its pointer leaves or another press comes.
    pub(super) fn frame_press_lost(&mut self, t: TargetId) {
        if let Some(frame) = self.window_frames.of_mut(t) {
            frame.pressed = None;
            frame.taken.clear();
        }
    }

    /// A press of `id`, a button of a frame: it asks the platform what it shows. Gives whether
    /// `id` is such a button.
    pub(super) fn press_frame_button(&mut self, id: ElementId) -> bool {
        let Some(&Kind::WindowButton { button, restore }) =
            self.node(id).map(|node| &node.element.kind)
        else {
            return false;
        };
        let Some(frame) = self
            .target_of(id)
            .and_then(|t| self.window_frames.of_mut(t))
        else {
            return true;
        };
        frame.requests.push(match button {
            WindowButton::Minimize => WindowRequest::Minimize,
            WindowButton::Maximize if restore => WindowRequest::Restore,
            WindowButton::Maximize => WindowRequest::Maximize,
            _ => WindowRequest::Close,
        });
        frame.clicked = None;
        true
    }

    /// `t`'s frame's root, if it has a frame.
    pub(super) fn frame_root(&self, t: TargetId) -> Option<ElementId> {
        self.window_frames.of(t).map(|frame| frame.root)
    }

    /// Whether `id` lies in a frame: it takes no focus, and no modal root stops it.
    pub(super) fn in_frame(&self, id: ElementId) -> bool {
        self.root_of(id)
            .is_some_and(|root| self.window_frames.holds(root))
    }

    /// The shape of the pointer over `t`'s frame at `x` and `y`: an edge's arrows; none elsewhere.
    pub(super) fn frame_cursor(&self, t: TargetId, x: f32, y: f32) -> Option<CursorShape> {
        if self.layer_holds(t, x, y) {
            return None;
        }
        match self.frame_point(t, x, y)? {
            PointKind::Edge(Edge::Top | Edge::Bottom) => Some(CursorShape::ResizeVertical),
            PointKind::Edge(Edge::Left | Edge::Right) => Some(CursorShape::ResizeHorizontal),
            PointKind::Edge(Edge::TopLeft | Edge::BottomRight) => {
                Some(CursorShape::ResizeDiagonalDown)
            }
            PointKind::Edge(Edge::TopRight | Edge::BottomLeft) => {
                Some(CursorShape::ResizeDiagonalUp)
            }
            _ => None,
        }
    }

    /// What `t`'s frame asked of the platform since the host last read it, taken.
    pub(super) fn take_frame_requests(&mut self, t: TargetId) -> Vec<WindowRequest> {
        self.window_frames
            .of_mut(t)
            .map(|frame| std::mem::take(&mut frame.requests))
            .unwrap_or_default()
    }

    /// Whether the press of `button`, going `state`, is one that `t`'s frame took or holds.
    pub(super) fn frame_button(
        &mut self,
        t: TargetId,
        pointer: Pointer,
        button: MouseButton,
        state: ButtonState,
    ) -> bool {
        match state {
            ButtonState::Pressed => {
                self.frame_press_lost(t);
                let Some(at) = self.interaction.of(t).pointer else {
                    return false;
                };
                self.frame_press(t, pointer, button, at)
            }
            ButtonState::Released => self.frame_release(t, button),
        }
    }
}

/// The edge of the window whose edges are `window`, left, top, right and bottom, in physical pixels
/// at `scale`, that `at` lies on, as `told` and the frame's `margins` leave them: none while it is
/// maximized or fills its display, none on a tiled side. A side with a margin is resized from it,
/// as far as the edges reach into it; a side without, from a band of the window's own pixels, but
/// a tiled one. A corner reaches along each of its sides. Where the platform keeps a frame of its
/// own, whose borders resize the other sides, the top's band alone, with its corners.
fn edge_at(
    told: &WindowFrame,
    margins: Margins,
    [x, y]: [f32; 2],
    window: [f32; 4],
    scale: f32,
) -> Option<Edge> {
    if told.maximized || told.fullscreen {
        return None;
    }
    let [left, top, right, bottom] = window;
    // Each side's band, outside the window and inside it, and how far its corners reach along it.
    let band = |margin: u32, tiled: bool| {
        if told.platform_frame {
            // The platform's own borders: the top's corners reach along these sides alone.
            (0.0, 0.0, CORNER * scale)
        } else if margin > 0 {
            (
                (margin as f32).min(REACH) * scale,
                0.0,
                CORNER_OUTSIDE * scale,
            )
        } else if tiled {
            (0.0, 0.0, 0.0)
        } else {
            (0.0, EDGE * scale, CORNER * scale)
        }
    };
    let (top_out, top_in, top_corner) = if told.platform_frame {
        (0.0, EDGE * scale, CORNER * scale)
    } else {
        band(margins.top, told.tiled.top)
    };
    let (bottom_out, bottom_in, bottom_corner) = band(margins.bottom, told.tiled.bottom);
    let (left_out, left_in, left_corner) = band(margins.left, told.tiled.left);
    let (right_out, right_in, right_corner) = band(margins.right, told.tiled.right);
    if x < left - left_out
        || x >= right + right_out
        || y < top - top_out
        || y >= bottom + bottom_out
    {
        return None;
    }
    let on_left = (left_out > 0.0 && x < left) || x < left + left_in;
    let on_right = (right_out > 0.0 && x >= right) || x >= right - right_in;
    let on_top = (top_out > 0.0 && y < top) || y < top + top_in;
    let on_bottom = (bottom_out > 0.0 && y >= bottom) || y >= bottom - bottom_in;
    let near_left = left_corner > 0.0 && x < left + left_corner;
    let near_right = right_corner > 0.0 && x >= right - right_corner;
    let near_top = top_corner > 0.0 && y < top + top_corner;
    let near_bottom = bottom_corner > 0.0 && y >= bottom - bottom_corner;
    if (on_top && near_left) || (on_left && near_top) {
        return Some(Edge::TopLeft);
    }
    if (on_top && near_right) || (on_right && near_top) {
        return Some(Edge::TopRight);
    }
    if (on_bottom && near_left) || (on_left && near_bottom) {
        return Some(Edge::BottomLeft);
    }
    if (on_bottom && near_right) || (on_right && near_bottom) {
        return Some(Edge::BottomRight);
    }
    if on_top {
        Some(Edge::Top)
    } else if on_bottom {
        Some(Edge::Bottom)
    } else if on_left {
        Some(Edge::Left)
    } else if on_right {
        Some(Edge::Right)
    } else {
        None
    }
}
