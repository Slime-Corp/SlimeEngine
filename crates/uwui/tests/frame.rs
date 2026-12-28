//! A window's frame that uwui draws where the platform draws none
//! (`docs/adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md`):
//! the program's roots below its bar; what each point of the window is, its caption, edges and
//! buttons, as the window's states leave them; what a press on it asks of the platform, a move
//! past the drag's threshold, a double click, a secondary click, an edge, each button; the frame
//! working while a modal root is open, taking no focus, never the window's root; and the cursor
//! over its edges. With margins
//! (`docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md`):
//! the window's shape from the frame's tokens and its states; the program's roots, its layers, its
//! notifications and a dialog's backdrop within the window; edges in the margins, points beyond
//! them through, a modal root open too; and the window drawn first in the display list. Within a
//! frame of the platform's own
//! (`docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md`):
//! no margins, the top's edges alone, presses on the caption and edges asking nothing, a menu
//! closed by one still.

use uwui::Rect;
use uwui::action::{Action, ActionKind, Origin};
use uwui::color::Color;
use uwui::display::Primitive;
use uwui::host::{
    BAR_HEIGHT, Edge, Event, Input, Margins, Outputs, PointKind, TargetId, TargetSize, Tiled,
    WINDOW_TOKENS, WindowButton, WindowFrame, WindowRequest,
};
use uwui::input::{
    ButtonState, CursorShape, Key, KeyCode, KeyEvent, MouseButton, NamedKey, Pointer, PointerId,
};
use uwui::preferences::Preferences;
use uwui::style::{Dimension, FlexDirection};
use uwui::text::Fonts;
use uwui::theme::Theme;
use uwui::time::{EventTime, Instant};
use uwui::tree::{
    Along, Element, ElementAction, ElementId, Layer, LayoutDirection, Notification,
    NotificationKind, Place, RootSettings, Side, Ui,
};

const MAIN: TargetId = TargetId::MAIN;
/// The window's size, in logical pixels, at scale 1.
const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 600.0;

/// An interface of the tests' font, its main target 800 by 600 at scale 1, a root on it whose
/// column holds a field, framed as `frame` says, laid out.
fn framed(frame: WindowFrame) -> (Ui, ElementId) {
    let mut fonts = Fonts::new();
    let path = format!("{}/tests/fonts/NotoSans.ttf", env!("CARGO_MANIFEST_DIR"));
    fonts
        .register(std::fs::read(path).expect("the test font"))
        .expect("a font");
    let mut ui = Ui::new(fonts);
    ui.set_target_size(MAIN, TargetSize::new([800, 600], 1.0).expect("a size"));
    let root = ui.add_root("window", RootSettings::on(MAIN), |s| {
        s.direction(FlexDirection::Column)
    });
    ui.build(root, 1, |children| {
        let field = Element::text_field("").style(|s| {
            s.width(Dimension::Pixels(200.0))
                .height(Dimension::Pixels(30.0))
        });
        children.add("field", field, |_| {});
    });
    ui.set_window_frame(MAIN, Some(frame));
    ui.frame(MAIN);
    (ui, root)
}

/// The frame of an active window titled `title`, solid: no margins, its edges a band of the
/// window's own pixels.
fn solid(title: &str) -> WindowFrame {
    let mut frame = WindowFrame::new(title);
    frame.solid = true;
    frame
}

/// The tests' time, `millis` after the interface's start.
fn at(millis: u64) -> EventTime {
    EventTime::simulated(Instant::from_nanos(millis * 1_000_000))
}

/// The pointer moved to `x` and `y`, at `millis`.
fn move_to(ui: &mut Ui, millis: u64, [x, y]: [f32; 2]) {
    let input = Input::PointerMoved {
        pointer: Pointer::MOUSE,
        x,
        y,
    };
    let _ = ui.event(Event::new(MAIN, at(millis), input));
}

/// `button` going `state` at `millis`: whether the interface took it.
fn button(ui: &mut Ui, millis: u64, button: MouseButton, state: ButtonState) -> bool {
    let input = Input::PointerButton {
        pointer: Pointer::MOUSE,
        button,
        state,
    };
    ui.event(Event::new(MAIN, at(millis), input)).taken()
}

/// A click of `which` at `point`, at `millis`.
fn click(ui: &mut Ui, millis: u64, which: MouseButton, point: [f32; 2]) {
    move_to(ui, millis, point);
    assert!(button(ui, millis, which, ButtonState::Pressed));
    assert!(button(ui, millis + 10, which, ButtonState::Released));
}

/// What the frame asked of the platform since the last read.
fn requests(ui: &mut Ui) -> Vec<WindowRequest> {
    ui.outputs(MAIN).window
}

/// The middle of the element at `path`.
fn middle(ui: &Ui, path: &str) -> [f32; 2] {
    let id = ui
        .element_by_path(path)
        .unwrap_or_else(|| panic!("{path} is built"));
    let rect = ui.rect(id).expect("laid out");
    [rect.x + rect.width / 2.0, rect.y + rect.height / 2.0]
}

#[test]
fn the_programs_roots_lie_below_the_bar_which_takes_the_frames_points() {
    let (mut ui, root) = framed(solid("A title"));
    let rect = ui.rect(root).expect("laid out");
    let bar = BAR_HEIGHT;
    assert_eq!((rect.y, rect.height), (bar, HEIGHT - bar));
    assert_eq!(rect.width, WIDTH);
    assert_eq!(ui.point_kind(MAIN, 300.0, 10.0), PointKind::Caption);
    assert_eq!(ui.point_kind(MAIN, 400.0, 400.0), PointKind::Through);
    assert_eq!(
        ui.point_kind(MAIN, 20.0, bar + 10.0),
        PointKind::Interface,
        "the field below the bar"
    );
    for (point, edge) in [
        ([1.0, 300.0], Edge::Left),
        ([WIDTH - 1.0, 300.0], Edge::Right),
        ([300.0, 1.0], Edge::Top),
        ([300.0, HEIGHT - 1.0], Edge::Bottom),
        ([2.0, 2.0], Edge::TopLeft),
        ([10.0, 2.0], Edge::TopLeft),
        ([WIDTH - 2.0, 10.0], Edge::TopRight),
        ([2.0, HEIGHT - 10.0], Edge::BottomLeft),
        ([WIDTH - 10.0, HEIGHT - 2.0], Edge::BottomRight),
    ] {
        assert_eq!(
            ui.point_kind(MAIN, point[0], point[1]),
            PointKind::Edge(edge),
            "{point:?}"
        );
    }
    for (path, button) in [
        ("window-frame/bar/minimize", WindowButton::Minimize),
        ("window-frame/bar/maximize", WindowButton::Maximize),
        ("window-frame/bar/close", WindowButton::Close),
    ] {
        let [x, y] = middle(&ui, path);
        assert_eq!(ui.point_kind(MAIN, x, y), PointKind::Button(button));
    }
    // The buttons at the bar's end, in their order, the close button last.
    let close = middle(&ui, "window-frame/bar/close");
    let minimize = middle(&ui, "window-frame/bar/minimize");
    assert!(minimize[0] < close[0] && close[0] > WIDTH - 50.0);
    // The frame taken away, the root fills the window again.
    ui.set_window_frame(MAIN, None);
    ui.frame(MAIN);
    assert_eq!(ui.rect(root).expect("laid out").y, 0.0);
    assert_eq!(ui.point_kind(MAIN, 300.0, 10.0), PointKind::Through);
    let _ = requests(&mut ui);
}

#[test]
fn a_maximized_window_has_no_edges_a_tiled_side_none_and_a_full_screen_no_bar() {
    let mut maximized = solid("t");
    maximized.maximized = true;
    let (ui, _) = framed(maximized);
    assert_eq!(ui.point_kind(MAIN, 1.0, 300.0), PointKind::Through);
    assert_eq!(ui.point_kind(MAIN, 300.0, 1.0), PointKind::Caption);
    assert!(ui.element_by_path("window-frame/bar/restore").is_some());
    assert!(ui.element_by_path("window-frame/bar/maximize").is_none());

    let mut tiled = solid("t");
    tiled.tiled = Tiled {
        left: true,
        top: true,
        ..Tiled::default()
    };
    let (ui, _) = framed(tiled);
    assert_eq!(ui.point_kind(MAIN, 1.0, 300.0), PointKind::Through);
    assert_eq!(ui.point_kind(MAIN, 300.0, 1.0), PointKind::Caption);
    assert_eq!(ui.point_kind(MAIN, 2.0, 2.0), PointKind::Caption);
    assert_eq!(
        ui.point_kind(MAIN, WIDTH - 1.0, 300.0),
        PointKind::Edge(Edge::Right)
    );

    let mut full = solid("t");
    full.fullscreen = true;
    let (ui, root) = framed(full);
    assert_eq!(ui.rect(root).expect("laid out").y, 0.0);
    assert_eq!(ui.point_kind(MAIN, 300.0, 10.0), PointKind::Through);
    assert_eq!(ui.point_kind(MAIN, 1.0, 300.0), PointKind::Through);
}

#[test]
fn the_buttons_follow_what_the_platform_allows() {
    let mut frame = solid("t");
    frame.minimize = false;
    frame.maximize = false;
    let (ui, _) = framed(frame);
    assert!(ui.element_by_path("window-frame/bar/minimize").is_none());
    assert!(ui.element_by_path("window-frame/bar/maximize").is_none());
    assert!(ui.element_by_path("window-frame/bar/close").is_some());
}

#[test]
fn a_drag_on_the_caption_past_the_threshold_asks_a_move() {
    let (mut ui, _) = framed(solid("t"));
    move_to(&mut ui, 0, [300.0, 10.0]);
    assert!(button(&mut ui, 0, MouseButton::Left, ButtonState::Pressed));
    move_to(&mut ui, 5, [301.0, 11.0]);
    assert_eq!(requests(&mut ui), [], "within the threshold");
    move_to(&mut ui, 10, [310.0, 14.0]);
    assert_eq!(
        requests(&mut ui),
        [WindowRequest::Move {
            pointer: Pointer::MOUSE
        }]
    );
    // The platform takes the press: its release, if it comes, asks nothing and counts no click.
    move_to(&mut ui, 15, [330.0, 20.0]);
    assert!(!button(
        &mut ui,
        20,
        MouseButton::Left,
        ButtonState::Released
    ));
    click(&mut ui, 100, MouseButton::Left, [330.0, 20.0]);
    assert_eq!(requests(&mut ui), [], "one click after a move");
}

#[test]
fn a_double_click_on_the_caption_maximizes_and_restores() {
    let (mut ui, _) = framed(solid("t"));
    click(&mut ui, 0, MouseButton::Left, [300.0, 10.0]);
    assert_eq!(requests(&mut ui), []);
    click(&mut ui, 200, MouseButton::Left, [301.0, 10.0]);
    assert_eq!(requests(&mut ui), [WindowRequest::Maximize]);
    // A third click starts again.
    click(&mut ui, 300, MouseButton::Left, [301.0, 10.0]);
    assert_eq!(requests(&mut ui), []);
    // Two clicks too far apart in time make none.
    click(&mut ui, 1_000, MouseButton::Left, [301.0, 10.0]);
    assert_eq!(requests(&mut ui), []);

    let mut maximized = solid("t");
    maximized.maximized = true;
    ui.set_window_frame(MAIN, Some(maximized));
    ui.frame(MAIN);
    click(&mut ui, 2_000, MouseButton::Left, [300.0, 10.0]);
    click(&mut ui, 2_100, MouseButton::Left, [300.0, 10.0]);
    assert_eq!(requests(&mut ui), [WindowRequest::Restore]);

    let mut fixed = solid("t");
    fixed.maximize = false;
    ui.set_window_frame(MAIN, Some(fixed));
    ui.frame(MAIN);
    click(&mut ui, 3_000, MouseButton::Left, [300.0, 10.0]);
    click(&mut ui, 3_100, MouseButton::Left, [300.0, 10.0]);
    assert_eq!(
        requests(&mut ui),
        [],
        "a window that the platform does not maximize"
    );
}

#[test]
fn a_secondary_click_on_the_caption_asks_the_menu_and_a_press_on_an_edge_a_resize() {
    let (mut ui, _) = framed(solid("t"));
    move_to(&mut ui, 0, [300.0, 10.0]);
    assert!(button(&mut ui, 0, MouseButton::Right, ButtonState::Pressed));
    assert_eq!(
        requests(&mut ui),
        [WindowRequest::Menu {
            pointer: Pointer::MOUSE,
            at: [300.0, 10.0]
        }]
    );
    assert!(button(
        &mut ui,
        5,
        MouseButton::Right,
        ButtonState::Released
    ));
    move_to(&mut ui, 10, [WIDTH - 2.0, HEIGHT - 2.0]);
    assert!(button(&mut ui, 10, MouseButton::Left, ButtonState::Pressed));
    assert_eq!(
        requests(&mut ui),
        [WindowRequest::Resize {
            pointer: Pointer::MOUSE,
            edge: Edge::BottomRight
        }]
    );

    let mut menuless = solid("t");
    menuless.menu = false;
    ui.set_window_frame(MAIN, Some(menuless));
    move_to(&mut ui, 20, [300.0, 10.0]);
    assert!(button(
        &mut ui,
        20,
        MouseButton::Right,
        ButtonState::Pressed
    ));
    assert_eq!(
        requests(&mut ui),
        [],
        "a platform without a menu of the window"
    );
}

#[test]
fn each_button_asks_what_it_shows_on_its_release_over_it() {
    let (mut ui, _) = framed(solid("t"));
    for (path, asked) in [
        ("window-frame/bar/minimize", WindowRequest::Minimize),
        ("window-frame/bar/maximize", WindowRequest::Maximize),
        ("window-frame/bar/close", WindowRequest::Close),
    ] {
        let point = middle(&ui, path);
        click(&mut ui, 0, MouseButton::Left, point);
        assert_eq!(requests(&mut ui), [asked], "{path}");
    }
    // A press let go away from its button asks nothing.
    let close = middle(&ui, "window-frame/bar/close");
    move_to(&mut ui, 1_000, close);
    assert!(button(
        &mut ui,
        1_000,
        MouseButton::Left,
        ButtonState::Pressed
    ));
    move_to(&mut ui, 1_010, [400.0, 300.0]);
    assert!(button(
        &mut ui,
        1_020,
        MouseButton::Left,
        ButtonState::Released
    ));
    assert_eq!(requests(&mut ui), []);
    // A maximized window's button restores it.
    let mut maximized = solid("t");
    maximized.maximized = true;
    ui.set_window_frame(MAIN, Some(maximized));
    ui.frame(MAIN);
    let restore = middle(&ui, "window-frame/bar/restore");
    click(&mut ui, 2_000, MouseButton::Left, restore);
    assert_eq!(requests(&mut ui), [WindowRequest::Restore]);
}

#[test]
fn the_frame_works_under_a_modal_root_takes_no_focus_and_is_not_the_windows_root() {
    let (mut ui, root) = framed(solid("t"));
    let field = ui.element_by_path("window/field").expect("the field");
    ui.set_focus(Some(field));
    // A press on a button of the bar leaves the focus where it was.
    let minimize = middle(&ui, "window-frame/bar/minimize");
    click(&mut ui, 0, MouseButton::Left, minimize);
    assert_eq!(requests(&mut ui), [WindowRequest::Minimize]);
    assert_eq!(ui.focus(), Some(field));
    // A modal layer over the window's root: the bar still moves and closes the window.
    let layer = Layer {
        place: Place::At {
            over: root,
            point: [100.0, 100.0],
        },
        modal: true,
        dismiss: false,
    };
    let _ = ui.open_layer("dialog", layer, |s| {
        s.width(Dimension::Pixels(200.0))
            .height(Dimension::Pixels(100.0))
    });
    ui.frame(MAIN);
    assert_eq!(ui.point_kind(MAIN, 300.0, 10.0), PointKind::Caption);
    let close = middle(&ui, "window-frame/bar/close");
    click(&mut ui, 1_000, MouseButton::Left, close);
    assert_eq!(requests(&mut ui), [WindowRequest::Close]);
    move_to(&mut ui, 2_000, [300.0, 10.0]);
    assert!(button(
        &mut ui,
        2_000,
        MouseButton::Left,
        ButtonState::Pressed
    ));
    move_to(&mut ui, 2_010, [320.0, 10.0]);
    assert_eq!(
        requests(&mut ui),
        [WindowRequest::Move {
            pointer: Pointer::MOUSE
        }]
    );
}

/// A screen reader that focuses a button before it presses it would take the focus out of the
/// field that the person writes in, which would commit it.
#[test]
fn the_bar_is_read_once_and_its_buttons_are_pressed_without_the_focus() {
    let (mut ui, _) = framed(solid("A title"));
    let field = ui.element_by_path("window/field");
    ui.set_focus(field);
    let close = ui.element_by_path("window-frame/bar/close").expect("built");
    let meaning = ui.meaning_of(close).expect("a button");
    assert_eq!(meaning.actions, [ElementAction::Press]);
    ui.set_focus(Some(close));
    assert_eq!(ui.focus(), field);
    let press = Action {
        element: Some(close),
        kind: ActionKind::Press,
        origin: Origin::Person,
    };
    ui.act(press);
    assert_eq!(requests(&mut ui), [WindowRequest::Close]);
    assert_eq!(ui.focus(), field);
    // The bar says the title: the text that draws it is not read again.
    let bar = ui.element_by_path("window-frame/bar").expect("built");
    assert_eq!(ui.meaning_of(bar).expect("a group").name, "A title");
    let title = ui.element_by_path("window-frame/bar/caption/title");
    assert_eq!(ui.meaning_of(title.expect("built")), None);
}

#[test]
fn a_layer_over_the_bar_takes_its_points() {
    let (mut ui, _) = framed(solid("t"));
    // A layer above the field, at the content's top, lies over the bar.
    let field = ui.element_by_path("window/field").expect("the field");
    let layer = Layer {
        place: Place::Beside {
            element: field,
            side: Side::Above,
            along: Along::Start,
        },
        modal: false,
        dismiss: false,
    };
    let _ = ui.open_layer("menu", layer, |s| {
        s.width(Dimension::Pixels(150.0))
            .height(Dimension::Pixels(30.0))
    });
    ui.frame(MAIN);
    assert_eq!(ui.point_kind(MAIN, 20.0, 20.0), PointKind::Interface);
    assert_eq!(ui.point_kind(MAIN, 500.0, 10.0), PointKind::Caption);
}

#[test]
fn the_cursor_shows_each_edges_arrows() {
    let (mut ui, _) = framed(solid("t"));
    for (point, shape) in [
        ([1.0, 300.0], CursorShape::ResizeHorizontal),
        ([300.0, HEIGHT - 1.0], CursorShape::ResizeVertical),
        ([2.0, 2.0], CursorShape::ResizeDiagonalDown),
        ([WIDTH - 2.0, 2.0], CursorShape::ResizeDiagonalUp),
        ([300.0, 10.0], CursorShape::Default),
    ] {
        move_to(&mut ui, 0, point);
        // Each point shows another shape than the one before, which the outputs tell.
        let Outputs { cursor, .. } = ui.outputs(MAIN);
        assert_eq!(cursor, Some(shape), "{point:?}");
    }
}

#[test]
fn a_removed_target_forgets_its_frame() {
    let (mut ui, _) = framed(solid("t"));
    let other = TargetId(4);
    ui.set_target_size(other, TargetSize::new([400, 300], 1.0).expect("a size"));
    let _ = ui.add_root("other", RootSettings::on(other), |s| s);
    ui.set_window_frame(other, Some(solid("other")));
    ui.frame(other);
    assert_eq!(ui.point_kind(other, 200.0, 10.0), PointKind::Caption);
    ui.remove_target(other);
    assert_eq!(ui.point_kind(other, 200.0, 10.0), PointKind::Through);
    ui.set_window_frame(other, Some(solid("other")));
    assert_eq!(ui.point_kind(MAIN, 300.0, 10.0), PointKind::Caption);
}

/// An interface of the tests' font, its main target 800 by 600 at scale 1, a root of labels alone
/// on it, laid out `direction`, framed.
fn labelled(direction: LayoutDirection) -> Ui {
    let mut fonts = Fonts::new();
    let path = format!("{}/tests/fonts/NotoSans.ttf", env!("CARGO_MANIFEST_DIR"));
    fonts
        .register(std::fs::read(path).expect("the test font"))
        .expect("a font");
    let mut ui = Ui::new(fonts);
    ui.set_target_size(MAIN, TargetSize::new([800, 600], 1.0).expect("a size"));
    let settings = RootSettings {
        direction,
        ..RootSettings::on(MAIN)
    };
    let root = ui.add_root("window", settings, |s| s.direction(FlexDirection::Column));
    ui.build(root, 1, |children| {
        children.add("text", Element::label("Nothing takes the focus"), |_| {});
    });
    ui.set_window_frame(MAIN, Some(solid("t")));
    ui.frame(MAIN);
    ui
}

/// `named` pressed then let go.
fn key(ui: &mut Ui, named: NamedKey, code: KeyCode) {
    let text = match named {
        NamedKey::Tab => Some("\t".to_owned()),
        NamedKey::Space => Some(" ".to_owned()),
        _ => None,
    };
    for state in [ButtonState::Pressed, ButtonState::Released] {
        let event = KeyEvent {
            physical: code,
            logical: Key::Named(named),
            text: text.clone().filter(|_| state == ButtonState::Pressed),
            state,
            repeat: false,
        };
        let _ = ui.event(Event::new(MAIN, at(0), Input::Key(&event)));
    }
}

#[test]
fn tab_never_reaches_the_bars_buttons() {
    let mut ui = labelled(LayoutDirection::LeftToRight);
    for _ in 0..4 {
        key(&mut ui, NamedKey::Tab, KeyCode::Tab);
        assert_eq!(ui.focus(), None, "nothing of the window takes the focus");
    }
    key(&mut ui, NamedKey::Space, KeyCode::Space);
    assert_eq!(requests(&mut ui), []);
}

#[test]
fn the_buttons_lie_at_the_bars_start_from_right_to_left() {
    let ui = labelled(LayoutDirection::RightToLeft);
    let close = middle(&ui, "window-frame/bar/close");
    let minimize = middle(&ui, "window-frame/bar/minimize");
    assert!(
        close[0] < 50.0 && close[0] < minimize[0],
        "{close:?} {minimize:?}"
    );
}

#[test]
fn a_modal_layer_over_the_bar_takes_the_points_of_its_box() {
    let (mut ui, root) = framed(solid("t"));
    let layer = Layer {
        place: Place::Floating {
            over: root,
            origin: [100.0, 0.0],
            size: [200.0, 100.0],
        },
        modal: true,
        dismiss: false,
    };
    let dialog = ui.open_layer("dialog", layer, |s| {
        s.width(Dimension::Pixels(200.0))
            .height(Dimension::Pixels(100.0))
    });
    ui.frame(MAIN);
    // A floating layer lies below the bar.
    let rect = ui.rect(dialog).expect("laid out");
    assert!(rect.y >= BAR_HEIGHT, "{rect:?}");
    let layer = Layer {
        place: Place::At {
            over: root,
            point: [100.0, 0.0],
        },
        modal: true,
        dismiss: false,
    };
    let _ = ui.open_layer("dialog-at", layer, |s| {
        s.width(Dimension::Pixels(200.0))
            .height(Dimension::Pixels(100.0))
    });
    ui.frame(MAIN);
    // One at a point within the content area too: the bar keeps its points.
    assert_eq!(ui.point_kind(MAIN, 150.0, 10.0), PointKind::Caption);
}

#[test]
fn the_notifications_lie_below_the_bar() {
    let mut fonts = Fonts::new();
    let path = format!("{}/tests/fonts/NotoSans.ttf", env!("CARGO_MANIFEST_DIR"));
    fonts
        .register(std::fs::read(path).expect("the test font"))
        .expect("a font");
    let mut ui = Ui::new(fonts);
    ui.set_target_size(MAIN, TargetSize::new([480, 200], 1.0).expect("a size"));
    let _ = ui.add_root("window", RootSettings::on(MAIN), |s| s);
    ui.set_window_frame(MAIN, Some(solid("t")));
    for number in 0..5 {
        ui.notify(Notification {
            kind: NotificationKind::Information,
            text: format!("Notification {number}"),
            ..Notification::default()
        });
    }
    ui.frame(MAIN);
    ui.frame(MAIN);
    let stack = ui
        .element_by_path("notifications")
        .expect("the stack of notifications");
    let rect = ui.rect(stack).expect("laid out");
    assert!(rect.y >= BAR_HEIGHT, "{rect:?}");
}

#[test]
fn a_secondary_press_on_a_button_asks_nothing_of_anyone() {
    let (mut ui, _) = framed(solid("t"));
    let close = middle(&ui, "window-frame/bar/close");
    click(&mut ui, 0, MouseButton::Right, close);
    assert_eq!(requests(&mut ui), []);
    let menus: Vec<_> = ui
        .take_actions()
        .into_iter()
        .filter(|action| matches!(action.kind, ActionKind::ContextMenu { .. }))
        .collect();
    assert!(menus.is_empty(), "{menus:?}");
}

#[test]
fn a_press_elsewhere_ends_a_double_click() {
    let (mut ui, _) = framed(solid("t"));
    click(&mut ui, 0, MouseButton::Left, [300.0, 10.0]);
    move_to(&mut ui, 50, [400.0, 300.0]);
    let _ = button(&mut ui, 50, MouseButton::Left, ButtonState::Pressed);
    let _ = button(&mut ui, 60, MouseButton::Left, ButtonState::Released);
    click(&mut ui, 100, MouseButton::Left, [300.0, 10.0]);
    assert_eq!(requests(&mut ui), []);
}

#[test]
fn a_finger_on_the_caption_moves_the_window_with_it() {
    let (mut ui, _) = framed(solid("t"));
    let finger = Pointer::finger(PointerId(3));
    for input in [
        Input::PointerMoved {
            pointer: finger,
            x: 300.0,
            y: 10.0,
        },
        Input::PointerButton {
            pointer: finger,
            button: MouseButton::Left,
            state: ButtonState::Pressed,
        },
        Input::PointerMoved {
            pointer: finger,
            x: 330.0,
            y: 20.0,
        },
    ] {
        let _ = ui.event(Event::new(MAIN, at(0), input));
    }
    assert_eq!(requests(&mut ui), [WindowRequest::Move { pointer: finger }]);
}

#[test]
fn a_frame_removed_by_the_program_is_made_again() {
    let (mut ui, _) = framed(solid("t"));
    let frame = ui.element_by_path("window-frame").expect("the frame");
    ui.remove(frame);
    ui.set_window_frame(MAIN, Some(solid("t")));
    ui.frame(MAIN);
    assert_eq!(ui.point_kind(MAIN, 300.0, 10.0), PointKind::Caption);
}

/// The margins that the frame's tokens give at their fallbacks: a blur of 16, which the canvas
/// draws one and a half times as far, 24 pixels, 2 pixels down.
const FALLBACK: Margins = Margins {
    top: 22,
    bottom: 26,
    left: 24,
    right: 24,
};

#[test]
fn the_frames_tokens_and_the_windows_states_give_its_shape() {
    let (mut ui, _) = framed(WindowFrame::new("t"));
    let shape = ui.window_shape(MAIN).expect("a frame");
    assert_eq!(shape.margins, FALLBACK);
    // The edges reach 12 pixels into each margin; the pointer passes through beyond.
    let reach = Margins {
        top: 12,
        bottom: 12,
        left: 12,
        right: 12,
    };
    assert_eq!(shape.reach, reach);
    assert_eq!(shape.radii, [12.0; 4]);
    assert!(shape.translucent());
    // A tiled left side has no margin, nor its corners a radius.
    let mut tiled = WindowFrame::new("t");
    tiled.tiled = Tiled {
        left: true,
        ..Tiled::default()
    };
    ui.set_window_frame(MAIN, Some(tiled));
    let shape = ui.window_shape(MAIN).expect("a frame");
    assert_eq!(
        shape.margins,
        Margins {
            left: 0,
            ..FALLBACK
        }
    );
    assert_eq!(shape.reach, Margins { left: 0, ..reach });
    assert_eq!(shape.radii, [0.0, 12.0, 12.0, 0.0]);
    // Maximized, fullscreen, solid, or under less transparency: none.
    let mut maximized = WindowFrame::new("t");
    maximized.maximized = true;
    let mut full = WindowFrame::new("t");
    full.fullscreen = true;
    for frame in [maximized, full, solid("t")] {
        ui.set_window_frame(MAIN, Some(frame));
        let shape = ui.window_shape(MAIN).expect("a frame");
        assert!(!shape.translucent(), "{shape:?}");
        assert_eq!(shape.reach, Margins::default());
    }
    ui.set_window_frame(MAIN, Some(WindowFrame::new("t")));
    ui.set_preferences(Preferences {
        reduced_transparency: true,
        ..Preferences::default()
    });
    assert!(!ui.window_shape(MAIN).expect("a frame").translucent());
    ui.set_preferences(Preferences::default());
    assert_eq!(ui.window_shape(MAIN).expect("a frame").margins, FALLBACK);
    // The look's tokens, once declared: a blur of 8 holds within the edges' reach, 12.
    ui.declare_tokens(&WINDOW_TOKENS).expect("declared");
    let theme = Theme::from_text(
        "frame.theme.kdl",
        "version 1\nlength { window_shadow_blur 8; window_shadow_y 0; window_radius 6 }\n",
    );
    ui.set_style(&[], &[theme]).expect("a theme");
    let shape = ui.window_shape(MAIN).expect("a frame");
    assert_eq!(
        shape.margins,
        Margins {
            top: 12,
            bottom: 12,
            left: 12,
            right: 12
        }
    );
    assert_eq!(shape.radii, [6.0; 4]);
}

#[test]
fn the_programs_roots_layers_and_notifications_lie_within_the_window() {
    let (mut ui, root) = framed(WindowFrame::new("t"));
    ui.frame(MAIN);
    let (left, top) = (FALLBACK.left as f32, FALLBACK.top as f32);
    let window = Rect::new(
        left,
        top,
        WIDTH - left - FALLBACK.right as f32,
        HEIGHT - top - FALLBACK.bottom as f32,
    );
    // The program's root below the bar, within the window.
    let rect = ui.rect(root).expect("laid out");
    assert_eq!(
        rect,
        Rect::new(
            window.x,
            window.y + BAR_HEIGHT,
            window.width,
            window.height - BAR_HEIGHT
        )
    );
    // The bar at the window's top.
    let bar = ui
        .element_by_path("window-frame/bar")
        .and_then(|bar| ui.rect(bar))
        .expect("the bar");
    assert_eq!(
        (bar.x, bar.y, bar.width),
        (window.x, window.y, window.width)
    );
    // A menu at the window's bottom right turns back within it; notifications there too.
    let layer = Layer {
        place: Place::At {
            over: root,
            point: [WIDTH - 30.0, HEIGHT - 30.0],
        },
        modal: true,
        dismiss: false,
    };
    let menu = ui.open_layer("menu", layer, |s| {
        s.width(Dimension::Pixels(200.0))
            .height(Dimension::Pixels(100.0))
            .backdrop(Color::linear(0.0, 0.0, 0.0).with_alpha(0.5))
    });
    ui.notify(Notification {
        kind: NotificationKind::Information,
        text: "Saved".to_owned(),
        ..Notification::default()
    });
    ui.frame(MAIN);
    ui.frame(MAIN);
    let within = |rect: Rect| {
        rect.x >= window.x
            && rect.y >= window.y
            && rect.x + rect.width <= window.x + window.width
            && rect.y + rect.height <= window.y + window.height
    };
    let menu = ui.rect(menu).expect("laid out");
    assert!(within(menu), "{menu:?}");
    let notices = ui
        .element_by_path("notifications")
        .and_then(|stack| ui.rect(stack))
        .expect("the notifications");
    assert!(within(notices), "{notices:?}");
    // The modal menu's backdrop covers the window, not its margins.
    let (list, _) = ui.frame(MAIN);
    let drawn = list.window().expect("the window drawn first");
    assert_eq!(drawn.rect, window);
    let backdrops: Vec<Rect> = list
        .items()
        .iter()
        .filter_map(|item| match &item.primitive {
            Primitive::Box(shape) if shape.fill == Color::linear(0.0, 0.0, 0.0).with_alpha(0.5) => {
                Some(shape.rect)
            }
            _ => None,
        })
        .collect();
    assert_eq!(backdrops, [window]);
}

#[test]
fn edges_lie_in_the_margins_and_beyond_their_reach_points_pass_through() {
    let (mut ui, root) = framed(WindowFrame::new("t"));
    let (left, top) = (FALLBACK.left as f32, FALLBACK.top as f32);
    let (right, bottom) = (
        WIDTH - FALLBACK.right as f32,
        HEIGHT - FALLBACK.bottom as f32,
    );
    for (point, kind) in [
        ([left - 6.0, 300.0], PointKind::Edge(Edge::Left)),
        ([right + 11.0, 300.0], PointKind::Edge(Edge::Right)),
        ([300.0, top - 1.0], PointKind::Edge(Edge::Top)),
        ([300.0, bottom + 5.0], PointKind::Edge(Edge::Bottom)),
        ([left - 4.0, top - 4.0], PointKind::Edge(Edge::TopLeft)),
        ([left + 20.0, top - 4.0], PointKind::Edge(Edge::TopLeft)),
        (
            [right + 4.0, bottom - 20.0],
            PointKind::Edge(Edge::BottomRight),
        ),
        // Beyond the edges' reach, 12 pixels: the shadow lets the pointer through.
        ([left - 13.0, 300.0], PointKind::Through),
        ([2.0, 2.0], PointKind::Through),
        // Inside the window, no band of its own pixels: the bar, the program's field.
        ([left + 1.0, 300.0], PointKind::Through),
        ([300.0, top + 2.0], PointKind::Caption),
    ] {
        assert_eq!(ui.point_kind(MAIN, point[0], point[1]), kind, "{point:?}");
    }
    // A press in the margin, on an edge, resizes.
    move_to(&mut ui, 0, [left - 6.0, 300.0]);
    assert!(button(&mut ui, 0, MouseButton::Left, ButtonState::Pressed));
    assert_eq!(
        requests(&mut ui),
        [WindowRequest::Resize {
            pointer: Pointer::MOUSE,
            edge: Edge::Left
        }]
    );
    // A modal root open makes every point of the window the interface's, but not the margins.
    let layer = Layer {
        place: Place::At {
            over: root,
            point: [200.0, 200.0],
        },
        modal: true,
        dismiss: false,
    };
    let _ = ui.open_layer("dialog", layer, |s| {
        s.width(Dimension::Pixels(100.0))
            .height(Dimension::Pixels(50.0))
    });
    ui.frame(MAIN);
    assert_eq!(ui.point_kind(MAIN, left + 1.0, 400.0), PointKind::Interface);
    assert_eq!(ui.point_kind(MAIN, 2.0, 2.0), PointKind::Through);
    assert_eq!(
        ui.point_kind(MAIN, left - 6.0, 300.0),
        PointKind::Edge(Edge::Left)
    );
}

#[test]
fn a_platforms_frame_keeps_no_margins_resizes_by_the_top_alone_and_asks_nothing() {
    let mut told = WindowFrame::new("t");
    told.platform_frame = true;
    let (mut ui, root) = framed(told.clone());
    let shape = ui.window_shape(MAIN).expect("a frame");
    assert!(!shape.translucent(), "{shape:?}");
    assert_eq!(shape.reach, Margins::default());
    // The top's band, with its corners; the platform's borders resize the other sides.
    assert_eq!(ui.point_kind(MAIN, 300.0, 2.0), PointKind::Edge(Edge::Top));
    assert_eq!(
        ui.point_kind(MAIN, 5.0, 2.0),
        PointKind::Edge(Edge::TopLeft)
    );
    assert_eq!(
        ui.point_kind(MAIN, WIDTH - 5.0, 2.0),
        PointKind::Edge(Edge::TopRight)
    );
    for side in [
        [1.0, 10.0],
        [1.0, 300.0],
        [WIDTH - 1.0, 300.0],
        [400.0, HEIGHT - 1.0],
    ] {
        assert!(
            !matches!(ui.point_kind(MAIN, side[0], side[1]), PointKind::Edge(_)),
            "{side:?}"
        );
    }
    assert_eq!(ui.point_kind(MAIN, 300.0, 20.0), PointKind::Caption);
    // A drag, a double click and a secondary click on the caption, and a press on the top edge,
    // are the platform's: taken, they ask nothing.
    move_to(&mut ui, 0, [300.0, 20.0]);
    assert!(button(&mut ui, 0, MouseButton::Left, ButtonState::Pressed));
    move_to(&mut ui, 5, [380.0, 20.0]);
    assert!(button(
        &mut ui,
        10,
        MouseButton::Left,
        ButtonState::Released
    ));
    click(&mut ui, 100, MouseButton::Left, [300.0, 20.0]);
    click(&mut ui, 200, MouseButton::Left, [300.0, 20.0]);
    click(&mut ui, 300, MouseButton::Right, [300.0, 20.0]);
    click(&mut ui, 400, MouseButton::Left, [300.0, 2.0]);
    assert_eq!(requests(&mut ui), []);
    // The buttons still ask what they show.
    let maximize = middle(&ui, "window-frame/bar/maximize");
    click(&mut ui, 500, MouseButton::Left, maximize);
    assert_eq!(requests(&mut ui), [WindowRequest::Maximize]);
    // A press on the caption closes a menu open elsewhere, as any press outside it does.
    let layer = Layer {
        place: Place::At {
            over: root,
            point: [100.0, 100.0],
        },
        modal: false,
        dismiss: true,
    };
    let menu = ui.open_layer("menu", layer, |s| {
        s.width(Dimension::Pixels(150.0))
            .height(Dimension::Pixels(30.0))
    });
    ui.frame(MAIN);
    assert!(ui.root_settings(menu).is_some());
    click(&mut ui, 1000, MouseButton::Left, [300.0, 20.0]);
    ui.frame(MAIN);
    assert!(ui.root_settings(menu).is_none(), "the menu stays open");
    assert_eq!(requests(&mut ui), []);
    // Maximized: no edge.
    told.maximized = true;
    ui.set_window_frame(MAIN, Some(told));
    ui.frame(MAIN);
    assert_eq!(ui.point_kind(MAIN, 300.0, 2.0), PointKind::Caption);
}

#[test]
fn the_window_is_drawn_first_its_shadow_lighter_while_inactive() {
    let (mut ui, _) = framed(WindowFrame::new("t"));
    let (list, _) = ui.frame(MAIN);
    let drawn = *list.window().expect("the window drawn first");
    assert_eq!(drawn.bounds, Rect::new(0.0, 0.0, WIDTH, HEIGHT));
    assert_eq!(drawn.radii, [12.0; 4]);
    assert_eq!(drawn.shadow.blur, 16.0);
    assert_eq!(drawn.shadow.offset, [0.0, 2.0]);
    assert_eq!(drawn.background.alpha(), 1.0);
    let mut inactive = WindowFrame::new("t");
    inactive.active = false;
    ui.set_window_frame(MAIN, Some(inactive));
    let (list, _) = ui.frame(MAIN);
    let dimmed = list.window().expect("drawn").shadow.color;
    assert_eq!(dimmed.alpha(), drawn.shadow.color.alpha() * 0.5);
    // Its margins stay: the window never moves as the focus comes and goes.
    assert_eq!(ui.window_shape(MAIN).expect("a frame").margins, FALLBACK);
    // A solid frame's window fills the image, cleared with its color, without a shadow's room.
    ui.set_window_frame(MAIN, Some(solid("t")));
    let (list, _) = ui.frame(MAIN);
    let drawn = list.window().expect("drawn");
    assert_eq!(drawn.rect, Rect::new(0.0, 0.0, WIDTH, HEIGHT));
    assert_eq!(drawn.radii, [0.0; 4]);
    // The frame's color at its token's fallback, opaque.
    assert_eq!(drawn.background, Color::linear(0.008, 0.008, 0.01));
}
