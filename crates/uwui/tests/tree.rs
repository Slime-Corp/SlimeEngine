//! The tree of elements built, laid out by flexbox and grid, built again and drawn into a display
//! list, without a GPU, its texts in the Latin test font of `tests/fonts`.

use slime_color::LinearColor;
use uwui::Rect;
use uwui::display::Primitive;
use uwui::host::{TargetId, TargetSize, TargetSizeError};
use uwui::style::{Align, Dimension, Display, FlexDirection, Shadow, StyleBuilder, Track};
use uwui::text::{Fonts, TextStyle};
use uwui::theme::{StyleSheet, Theme};
use uwui::tree::{Element, ElementId, ElementState, Key, LayoutDirection, RootSettings, Ui};

/// An interface whose texts are laid out with the Latin test font.
fn ui() -> Ui {
    let path = format!("{}/tests/fonts/NotoSans.ttf", env!("CARGO_MANIFEST_DIR"));
    let mut fonts = Fonts::new();
    fonts
        .register(std::fs::read(path).expect("the test font"))
        .expect("a font");
    Ui::new(fonts)
}

/// A root on the main target, laid out in `direction`.
fn root(direction: LayoutDirection) -> RootSettings {
    RootSettings {
        direction,
        ..RootSettings::on(TargetId::MAIN)
    }
}

/// Gives `ui`'s main target `width` by `height` logical pixels at `scale`.
fn give_size(ui: &mut Ui, width: f32, height: f32, scale: f32) {
    let pixels = [width * scale, height * scale].map(|side| side as u32);
    ui.set_target_size(
        TargetId::MAIN,
        TargetSize::new(pixels, scale).expect("a size"),
    );
}

/// Writes `width` by `height` logical pixels.
fn sized(s: StyleBuilder, width: f32, height: f32) -> StyleBuilder {
    s.width(Dimension::Pixels(width))
        .height(Dimension::Pixels(height))
}

/// Fills the box with `color`.
fn filled(s: StyleBuilder, color: LinearColor) -> StyleBuilder {
    s.background(color)
}

/// Writes the test font.
fn text_look(s: StyleBuilder) -> StyleBuilder {
    s.fonts(vec!["Noto Sans".to_owned()])
}

/// The test font, as the text of a style holds it.
fn test_font() -> TextStyle {
    TextStyle {
        fonts: vec!["Noto Sans".to_owned()],
        ..TextStyle::default()
    }
}

#[test]
fn a_flexbox_row_is_laid_out_and_mirrored_from_right_to_left() {
    let mut ui = ui();
    let style = |s: StyleBuilder| {
        s.padding_start(10.0)
            .padding_end(30.0)
            .padding_top(20.0)
            .column_gap(5.0)
            .align_items(Align::Start)
    };
    let mut rects = Vec::new();
    // Each on a target of its own, of its scale.
    let targets = [TargetId(1), TargetId(2), TargetId(3)];
    for (target, (direction, scale)) in targets.into_iter().zip([
        (LayoutDirection::LeftToRight, 1.0),
        (LayoutDirection::RightToLeft, 1.0),
        (LayoutDirection::LeftToRight, 2.0),
    ]) {
        let pixels = [400.0 * scale, 300.0 * scale].map(|side| side as u32);
        ui.set_target_size(target, TargetSize::new(pixels, scale).expect("a size"));
        let settings = RootSettings {
            target,
            ..root(direction)
        };
        let root = ui.add_root("main", settings, style);
        let mut ids = Vec::new();
        ui.build(root, 0, |children| {
            ids.push(children.add(
                "a",
                Element::container().style(|s| sized(s, 50.0, 40.0)),
                |_| {},
            ));
            ids.push(children.add(
                "b",
                Element::container().style(|s| sized(s, 60.0, 40.0)),
                |_| {},
            ));
            let grows = Element::container().style(|s| s.height(Dimension::Pixels(40.0)).grow(1.0));
            ids.push(children.add("c", grows, |_| {}));
        });
        rects.push(ids);
    }
    for target in targets {
        ui.frame(target);
    }
    let at = |ids: &[ElementId]| {
        ids.iter()
            .map(|&id| ui.rect(id).unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        at(&rects[0]),
        [
            Rect::new(10.0, 20.0, 50.0, 40.0),
            Rect::new(65.0, 20.0, 60.0, 40.0),
            Rect::new(130.0, 20.0, 240.0, 40.0),
        ]
    );
    // The start on the right: the padding at the start too.
    assert_eq!(
        at(&rects[1]),
        [
            Rect::new(340.0, 20.0, 50.0, 40.0),
            Rect::new(275.0, 20.0, 60.0, 40.0),
            Rect::new(30.0, 20.0, 240.0, 40.0),
        ]
    );
    assert_eq!(
        at(&rects[2]),
        [
            Rect::new(20.0, 40.0, 100.0, 80.0),
            Rect::new(130.0, 40.0, 120.0, 80.0),
            Rect::new(260.0, 40.0, 480.0, 80.0),
        ]
    );
}

#[test]
fn a_grid_is_laid_out_and_mirrored_from_right_to_left() {
    let mut ui = ui();
    let style = |s: StyleBuilder| {
        s.display(Display::Grid)
            .columns(vec![Track::Pixels(100.0), Track::Fraction(1.0)])
            .rows(vec![Track::Pixels(50.0), Track::Auto])
            .row_gap(10.0)
            .column_gap(20.0)
    };
    let mut rects = Vec::new();
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        give_size(&mut ui, 300.0, 200.0, 1.0);
        let root = ui.add_root("main", root(direction), style);
        let mut ids = Vec::new();
        ui.build(root, 0, |children| {
            ids.push(children.add("a", Element::container(), |_| {}));
            ids.push(children.add("b", Element::container(), |_| {}));
            let across = Element::container().style(|s| {
                s.height(Dimension::Pixels(30.0))
                    .column_start(Some(1))
                    .column_span(2)
            });
            ids.push(children.add("c", across, |_| {}));
        });
        rects.push(ids);
    }
    ui.frame(TargetId::MAIN);
    let at = |ids: &[ElementId]| {
        ids.iter()
            .map(|&id| ui.rect(id).unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        at(&rects[0]),
        [
            Rect::new(0.0, 0.0, 100.0, 50.0),
            Rect::new(120.0, 0.0, 180.0, 50.0),
            Rect::new(0.0, 60.0, 300.0, 30.0),
        ]
    );
    assert_eq!(
        at(&rects[1]),
        [
            Rect::new(200.0, 0.0, 100.0, 50.0),
            Rect::new(0.0, 0.0, 180.0, 50.0),
            Rect::new(0.0, 60.0, 300.0, 30.0),
        ]
    );
}

#[test]
fn a_label_is_as_large_as_its_text_and_breaks_its_lines_in_a_narrow_box() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| {
        s.direction(FlexDirection::Column).align_items(Align::Start)
    });
    let words = "Some words that take more than one line";
    let (mut wide, mut narrow) = (None, None);
    ui.build(root, 0, |children| {
        let look = Element::label(words).style(text_look);
        wide = Some(children.add("wide", look, |_| {}));
        let boxed =
            Element::label(words).style(|s| text_look(s).max_width(Dimension::Pixels(80.0)));
        narrow = Some(children.add("narrow", boxed, |_| {}));
    });
    let (list, _) = ui.frame(TargetId::MAIN);
    let (wide, narrow) = (
        ui.rect(wide.unwrap()).unwrap(),
        ui.rect(narrow.unwrap()).unwrap(),
    );
    let laid = ui
        .fonts_mut()
        .lay_out(words, &test_font(), 1.0, Default::default());
    assert_eq!(
        (wide.width, wide.height),
        (laid.width().ceil(), laid.height().ceil())
    );
    assert!(narrow.width <= 80.0, "{narrow:?}");
    assert!(narrow.height >= 3.0 * wide.height, "{narrow:?} {wide:?}");
    // Each label draws its text at its box's corner, the narrow one broken in its box.
    let texts: Vec<_> = list
        .items()
        .iter()
        .filter_map(|item| match &item.primitive {
            Primitive::Text(text) => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 2);
    assert_eq!(texts[0].origin, [wide.x, wide.y]);
    assert_eq!(texts[1].origin, [narrow.x, narrow.y]);
    assert_eq!(
        texts[1].layout.lines().len() as f32 * wide.height,
        narrow.height
    );
}

#[test]
fn a_panel_built_again_keeps_its_elements_and_their_states_by_their_keys() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    let button = |label: &str| Element::button(label);
    let (mut ok, mut cancel) = (None, None);
    ui.build(root, 1, |children| {
        ok = Some(children.add("ok", button("OK"), |_| {}));
        cancel = Some(children.add("cancel", button("Cancel"), |_| {}));
    });
    let (ok, cancel) = (ok.unwrap(), cancel.unwrap());
    let hovered = ElementState {
        hovered: true,
        ..ElementState::default()
    };
    ui.set_state(cancel, hovered);
    let mut help = None;
    let mut kept = None;
    ui.build(root, 2, |children| {
        help = Some(children.add("help", button("Help"), |_| {}));
        kept = Some(children.add("cancel", button("Cancel"), |_| {}));
    });
    assert_eq!(kept, Some(cancel));
    assert_eq!(ui.children(root), [help.unwrap(), cancel]);
    assert_eq!(ui.state(cancel), Some(hovered));
    assert_eq!(
        ui.element(ok),
        None,
        "an element no longer built is removed"
    );
    assert_eq!(ui.path(cancel), Some(vec![Key::from("cancel")]));
    assert_eq!(ui.find(root, &[Key::from("cancel")]), Some(cancel));
    // Another kind under the same key is another element.
    let mut label = None;
    ui.build(root, 3, |children| {
        label = Some(children.add("cancel", Element::label("Cancel"), |_| {}));
    });
    assert_ne!(label, Some(cancel));
    assert_eq!(ui.state(label.unwrap()), Some(ElementState::default()));
    assert_eq!(ui.element(cancel), None);
}

#[test]
#[should_panic(expected = "two siblings of the key `a`")]
fn two_siblings_of_one_key_are_refused() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    ui.build(root, 0, |children| {
        children.add("a", Element::container(), |_| {});
        children.add("a", Element::container(), |_| {});
    });
}

#[test]
fn a_frame_counts_the_elements_that_its_walks_visit() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    ui.build(root, 0, |children| {
        children.add("shown", Element::container(), |children| {
            children.add("inner", Element::container(), |_| {});
        });
        let hidden = Element::container().style(|s| s.display(Display::None));
        children.add("hidden", hidden, |children| {
            children.add("inside", Element::container(), |_| {});
        });
    });
    ui.frame(TargetId::MAIN);
    // Nothing changed: every element walked to find what to draw again, and those shown, with
    // the hidden one but not what it holds, walked again to gather the display list.
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!(
        (stats.elements, stats.painted, stats.visited),
        (5, 0, 5 + 4)
    );
}

#[test]
fn a_frame_where_nothing_changed_lays_out_and_draws_nothing() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    let build = |ui: &mut Ui, revision: u64, color: LinearColor, label: &str| {
        let mut ids = Vec::new();
        ui.build(root, revision, |children| {
            ids.push(children.add(
                "box",
                Element::container().style(|s| filled(s, color)),
                |_| {},
            ));
            let look = Element::label(label).style(text_look);
            ids.push(children.add("label", look, |_| {}));
            ids.push(children.add("button", Element::button("Go"), |_| {}));
        });
        ids
    };
    let red = LinearColor::rgba(1.0, 0.0, 0.0, 1.0);
    let ids = build(&mut ui, 1, red, "Text");
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!(
        (stats.built, stats.layouts, stats.painted, stats.elements),
        (1, 1, 4, 4)
    );
    // Nothing given: nothing done.
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!(
        (stats.built, stats.layouts, stats.lists, stats.painted),
        (0, 0, 0, 0)
    );
    // The same revision: the builder does not run.
    build(&mut ui, 1, red, "Text");
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.built, stats.layouts, stats.painted), (0, 0, 0));
    // Built again the same: nothing laid out nor drawn.
    build(&mut ui, 2, red, "Text");
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.built, stats.layouts, stats.painted), (1, 0, 0));
    // A color: drawn again alone.
    build(&mut ui, 3, LinearColor::WHITE, "Text");
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.layouts, stats.painted), (0, 1));
    // A state: its style made again, the same without rules that select by states, so nothing
    // drawn again.
    ui.set_state(
        ids[2],
        ElementState {
            pressed: true,
            ..ElementState::default()
        },
    );
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.styled, stats.layouts, stats.painted), (1, 0, 0));
    // A text: laid out again, and drawn again where it moved.
    build(&mut ui, 4, LinearColor::WHITE, "A longer text");
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.layouts, stats.painted), (1, 2));
}

#[test]
fn a_list_of_100_000_rows_builds_lays_out_and_draws_only_the_rows_that_show() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    let mut list = None;
    let mut build = |ui: &mut Ui, revision: u64| {
        ui.build(root, revision, |children| {
            let rows_list = Element::list(100_000, 20.0).style(|s| s.grow(1.0));
            list = Some(children.add("list", rows_list, |rows| {
                for row in rows.rows() {
                    let look = Element::label(format!("Row {row}")).style(text_look);
                    rows.add(row, look, |_| {});
                }
            }));
        });
        list.unwrap()
    };
    // The first frame lays the list out; the next builds the rows that it shows.
    let list = build(&mut ui, 0);
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.children(list).len(), 0);
    // A program that draws only when something changes runs the next frame for them.
    assert!(
        ui.needs_frame(TargetId::MAIN),
        "its rows wait for the builder"
    );
    build(&mut ui, 0);
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.built, stats.layouts, stats.lists), (1, 0, 1));
    assert_eq!(ui.children(list).len(), 15);
    assert!(!ui.needs_frame(TargetId::MAIN));
    assert_eq!(stats.elements, 2 + 15);
    let row = ui.children(list)[3];
    assert_eq!(ui.rect(row), Some(Rect::new(0.0, 60.0, 400.0, 20.0)));
    // Scrolled far: the rows that show then, at their places, cut to the list.
    ui.scroll_to(list, [0.0, 20.0 * 50_000.0 + 10.0]);
    assert!(
        ui.needs_frame(TargetId::MAIN),
        "scrolled, other rows wait for the builder"
    );
    build(&mut ui, 0);
    let (display, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.built, stats.layouts, stats.lists), (1, 0, 1));
    let rows = ui.children(list);
    assert_eq!(rows.len(), 16);
    assert_eq!(
        ui.path(rows[0]),
        Some(vec![Key::from("list"), Key::from(50_000_usize)])
    );
    assert_eq!(ui.rect(rows[0]), Some(Rect::new(0.0, -10.0, 400.0, 20.0)));
    assert_eq!(stats.painted, 16);
    // The rows, cut to the list, then its scroll bar's track and thumb over them.
    assert_eq!(display.len(), 18);
    let cut = Some(Rect::new(0.0, 0.0, 400.0, 300.0));
    assert!(display.items()[..16].iter().all(|item| item.clip == cut));
    // Standing still, it costs nothing.
    build(&mut ui, 0);
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!(
        (stats.built, stats.layouts, stats.lists, stats.painted),
        (0, 0, 0, 0)
    );
    // Past its end, it stops at its last row.
    ui.scroll_to(list, [0.0, 1.0e9]);
    assert_eq!(ui.scroll(list), Some([0.0, 100_000.0 * 20.0 - 300.0]));
    build(&mut ui, 0);
    ui.frame(TargetId::MAIN);
    let rows = ui.children(list);
    assert_eq!(
        ui.path(*rows.last().unwrap()).unwrap()[1],
        Key::from(99_999_usize)
    );
    assert_eq!(
        ui.rect(*rows.last().unwrap()),
        Some(Rect::new(0.0, 280.0, 400.0, 20.0))
    );
}

#[test]
fn a_box_that_scrolls_moves_its_content_cut_to_its_edges_without_laying_it_out() {
    let mut ui = ui();
    let column = |s: StyleBuilder| s.direction(FlexDirection::Column);
    give_size(&mut ui, 200.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), column);
    let mut scroll = None;
    let mut items = Vec::new();
    ui.build(root, 0, |children| {
        let boxed = Element::scroll().style(|s| column(s).height(Dimension::Pixels(100.0)));
        scroll = Some(children.add("scroll", boxed, |children| {
            for index in 0..5_usize {
                let item = Element::container().style(|s| {
                    filled(s, LinearColor::WHITE)
                        .height(Dimension::Pixels(40.0))
                        .shrink(0.0)
                });
                items.push(children.add(index, item, |_| {}));
            }
        }));
    });
    let scroll = scroll.unwrap();
    ui.frame(TargetId::MAIN);
    assert_eq!(ui.rect(scroll), Some(Rect::new(0.0, 0.0, 200.0, 100.0)));
    assert_eq!(ui.rect(items[1]), Some(Rect::new(0.0, 40.0, 200.0, 40.0)));
    ui.scroll_to(scroll, [0.0, 30.0]);
    let (display, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.layouts, stats.painted), (0, 5));
    assert_eq!(ui.rect(items[0]), Some(Rect::new(0.0, -30.0, 200.0, 40.0)));
    // Its items cut to it, then its scroll bar's track and thumb over them.
    let cut = Some(Rect::new(0.0, 0.0, 200.0, 100.0));
    let content = &display.items()[..display.len() - 2];
    assert!(content.iter().all(|item| item.clip == cut));
    // Within its content: 5 items of 40 pixels in a box of 100.
    ui.scroll_to(scroll, [50.0, 500.0]);
    assert_eq!(ui.scroll(scroll), Some([0.0, 100.0]));
}

/// Rows of 20 pixels in a box of 100 that scrolls, each a box and a text: the list holds those that
/// show, the shadow and the text of a row that itself does not where they reach into the box, and
/// each row again once it scrolls into view.
#[test]
fn what_a_box_that_scrolls_hides_whole_is_not_in_the_display_list() {
    let mut ui = ui();
    give_size(&mut ui, 200.0, 100.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    let cast = Shadow {
        color: LinearColor::BLACK,
        offset: [0.0, 12.0],
        blur: 0.0,
        ..Shadow::default()
    };
    let mut scroll = None;
    ui.build(root, 0, |children| {
        let area =
            Element::scroll().style(|s| sized(s, 200.0, 100.0).direction(FlexDirection::Column));
        scroll = Some(children.add("area", area, |children| {
            for index in 0..50_usize {
                let row = Element::container().style(|s| {
                    let s = filled(sized(s, 180.0, 20.0), LinearColor::WHITE).shrink(0.0);
                    if index == 4 { s.shadow(Some(cast)) } else { s }
                });
                children.add(index, row, |children| {
                    let look = |s| {
                        // The text of row 6, of 60 pixels, leaves its row by some two rows.
                        let s = text_look(s);
                        if index == 6 { s.font_size(60.0) } else { s }
                    };
                    children.add(
                        "name",
                        Element::label(format!("Row {index}")).style(look),
                        |_| {},
                    );
                });
            }
        }));
    });
    let scroll = scroll.expect("the box");
    // How many boxes and shadows the list holds, and its texts.
    let shown = |ui: &mut Ui, offset: f32| {
        ui.scroll_to(scroll, [0.0, offset]);
        let (list, _) = ui.frame(TargetId::MAIN);
        let (mut boxes, mut shadows, mut texts) = (0, 0, Vec::new());
        for item in list.items() {
            match &item.primitive {
                Primitive::Box(shape) if shape.rect.width == 180.0 => boxes += 1,
                Primitive::Shadow(_) => shadows += 1,
                Primitive::Text(text) => texts.push(text.layout.text().to_owned()),
                _ => {}
            }
        }
        (boxes, shadows, texts)
    };
    let (boxes, shadows, texts) = shown(&mut ui, 0.0);
    assert_eq!((boxes, shadows), (5, 1));
    assert!(texts.len() < 10, "{texts:?}");
    assert!((0..5).all(|row| texts.contains(&format!("Row {row}"))));
    // Row 4 is above the box, its shadow still in it.
    assert_eq!(shown(&mut ui, 105.0).1, 1);
    assert_eq!(shown(&mut ui, 112.0).1, 0);
    // Row 6 is above the box, its text still in it.
    let (boxes, _, texts) = shown(&mut ui, 145.0);
    assert_eq!(boxes, 6);
    assert!(texts.contains(&"Row 6".to_owned()), "{texts:?}");
    let (boxes, _, texts) = shown(&mut ui, 900.0);
    assert_eq!(boxes, 5);
    assert!((45..50).all(|row| texts.contains(&format!("Row {row}"))));
    assert!(!texts.contains(&"Row 0".to_owned()));
}

#[test]
fn the_display_list_draws_each_element_before_its_children_as_its_state_and_direction_say() {
    let mut ui = ui();
    let blue = LinearColor::rgba(0.0, 0.0, 1.0, 1.0);
    let green = LinearColor::rgba(0.0, 1.0, 0.0, 1.0);
    let corners = |s: StyleBuilder| {
        s.background(blue)
            .radius_top_start(1.0)
            .radius_top_end(2.0)
            .radius_bottom_end(3.0)
            .radius_bottom_start(4.0)
            .shadow(Some(Shadow {
                color: LinearColor::rgba(0.0, 0.0, 0.0, 0.5),
                offset: [3.0, 5.0],
                blur: 4.0,
                spread: 1.0,
            }))
    };
    let sheet = StyleSheet::from_text(
        "buttons.style",
        "button {\n    select kind=Button\n    paint background=$blue\n}\n\
         hovered {\n    select kind=Button { states Hovered; }\n    paint background=\"#00ff00\"\n}\n",
    );
    let theme = Theme::from_text("plain.theme", "color {\n    blue \"#0000ff\"\n}\n");
    ui.set_style(&[sheet], std::slice::from_ref(&theme))
        .expect("a style sheet and a theme");
    let mut drawn = Vec::new();
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        give_size(&mut ui, 200.0, 100.0, 2.0);
        let root = ui.add_root("main", root(direction), |s| {
            filled(s, LinearColor::WHITE).align_items(Align::Start)
        });
        let mut button = None;
        ui.build(root, 0, |children| {
            let panel = Element::container().style(|s| corners(sized(s, 100.0, 50.0)));
            children.add("panel", panel, |children| {
                // Its fill from the rules, which style its states.
                let go = Element::button("Go").style(text_look);
                button = Some(children.add("button", go, |_| {}));
                let hidden = Element::container().style(|s| filled(s, blue).display(Display::None));
                children.add("hidden", hidden, |_| {});
            });
        });
        ui.set_state(
            button.unwrap(),
            ElementState {
                hovered: true,
                ..ElementState::default()
            },
        );
        drawn.push(button.unwrap());
    }
    let (display, _) = ui.frame(TargetId::MAIN);
    let items: Vec<_> = display.items().iter().map(|item| &item.primitive).collect();
    // Per root: its box, the panel's shadow and box, the button's box and text.
    assert_eq!(items.len(), 10);
    for (root, items) in items.chunks(5).enumerate() {
        let Primitive::Box(background) = items[0] else {
            panic!("the root's box first: {:?}", items[0]);
        };
        assert_eq!(background.rect, Rect::new(0.0, 0.0, 400.0, 200.0));
        let (Primitive::Shadow(shadow), Primitive::Box(panel)) = (items[1], items[2]) else {
            panic!("the panel's shadow, then its box: {items:?}");
        };
        let Primitive::Box(button) = items[3] else {
            panic!("the button's box: {:?}", items[3]);
        };
        assert_eq!(button.fill, green, "the hovered button");
        assert!(matches!(items[4], Primitive::Text(_)));
        assert_eq!(Some(button.rect), ui.rect(drawn[root]));
        if root == 0 {
            assert_eq!(panel.rect, Rect::new(0.0, 0.0, 200.0, 100.0));
            assert_eq!(panel.radii, [2.0, 4.0, 6.0, 8.0]);
            assert_eq!(shadow.offset, [6.0, 10.0]);
        } else {
            // The start on the right: the corners and the shadow mirrored.
            assert_eq!(panel.rect, Rect::new(200.0, 0.0, 200.0, 100.0));
            assert_eq!(panel.radii, [4.0, 2.0, 8.0, 6.0]);
            assert_eq!(shadow.offset, [-6.0, 10.0]);
        }
        assert_eq!((shadow.blur, shadow.spread), (8.0, 2.0));
    }
}

#[test]
fn a_root_at_another_scale_is_laid_out_again_in_its_pixels() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let settings = root(LayoutDirection::LeftToRight);
    let root = ui.add_root("main", settings, |s| s);
    let mut panel = None;
    ui.build(root, 0, |children| {
        panel = Some(children.add(
            "panel",
            Element::container().style(|s| sized(s, 100.0, 50.0)),
            |_| {},
        ));
    });
    ui.frame(TargetId::MAIN);
    give_size(&mut ui, 400.0, 300.0, 1.5);
    let (_, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.layouts, stats.painted), (1, 2));
    assert_eq!(
        ui.rect(panel.unwrap()),
        Some(Rect::new(0.0, 0.0, 150.0, 75.0))
    );
    ui.remove(panel.unwrap());
    assert_eq!(ui.element(panel.unwrap()), None);
    assert_eq!(ui.len(), 1);
}

#[test]
fn a_panel_in_a_slot_is_built_by_its_own_revision_and_kept_when_its_parent_is_built_again() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    let mut panel = None;
    let mut build_root = |ui: &mut Ui, revision: u64| {
        ui.build(root, revision, |children| {
            panel = Some(children.add_slot("panel", Element::container()));
        });
        panel.unwrap()
    };
    let panel = build_root(&mut ui, 0);
    let built = std::cell::Cell::new(0);
    let build_panel = |ui: &mut Ui, revision: u64| {
        ui.build(panel, revision, |children| {
            built.set(built.get() + 1);
            children.add("label", Element::label("Panel"), |_| {});
        });
    };
    build_panel(&mut ui, 0);
    build_panel(&mut ui, 0);
    assert_eq!(built.get(), 1);
    let label = ui.children(panel)[0];
    assert_eq!(build_root(&mut ui, 1), panel);
    assert_eq!(ui.children(panel), [label]);
    build_panel(&mut ui, 1);
    assert_eq!(built.get(), 2);
    assert_eq!(ui.children(panel), [label]);
}

/// Writes a growth to fill its parent's main axis.
fn grows(s: StyleBuilder) -> StyleBuilder {
    s.grow(1.0)
}

#[test]
fn a_list_in_a_slot_builds_its_rows_with_its_own_builder_and_lays_out_only_them() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    let (root_built, rows_built) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
    let frame = |ui: &mut Ui, revision: u64, row_height: f32, label: &str| {
        let mut list = None;
        ui.build(root, revision, |children| {
            root_built.set(root_built.get() + 1);
            list = Some(children.add_slot("list", Element::list(1_000, row_height).style(grows)));
        });
        let list = list.unwrap_or_else(|| ui.children(root)[0]);
        ui.build(list, revision, |rows| {
            rows_built.set(rows_built.get() + 1);
            for row in rows.rows() {
                rows.add(row, Element::container(), |children| {
                    let text = if row == 3 { label } else { "Row" };
                    let look = Element::label(text).style(text_look);
                    children.add("name", look, |_| {});
                });
            }
        });
        (list, ui.frame(TargetId::MAIN).1)
    };
    frame(&mut ui, 0, 20.0, "Row");
    let (list, stats) = frame(&mut ui, 0, 20.0, "Row");
    assert_eq!((root_built.get(), rows_built.get()), (1, 2));
    assert_eq!(ui.children(list).len(), 15);
    assert_eq!((stats.layouts, stats.lists), (0, 1));
    // A change deep in a row lays out the list's rows alone.
    let (_, stats) = frame(&mut ui, 1, 20.0, "A longer row");
    assert_eq!((stats.layouts, stats.lists), (0, 1));
    // Rows of another height: those kept take it.
    frame(&mut ui, 2, 30.0, "Row");
    let (_, stats) = frame(&mut ui, 2, 30.0, "Row");
    assert_eq!(stats.layouts, 0);
    assert_eq!(ui.children(list).len(), 10);
    let row = ui.children(list)[1];
    assert_eq!(ui.rect(row), Some(Rect::new(0.0, 30.0, 400.0, 30.0)));
}

#[test]
fn a_list_in_the_rows_of_another_shows_its_rows_after_the_other_scrolls() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    let mut outer = None;
    let mut frame = |ui: &mut Ui| {
        ui.build(root, 0, |children| {
            outer = Some(
                children.add("outer", Element::list(50, 100.0).style(grows), |rows| {
                    for row in rows.rows() {
                        rows.add(row, Element::container(), |children| {
                            children.add("inner", Element::list(10, 20.0).style(grows), |rows| {
                                for row in rows.rows() {
                                    let element = Element::container()
                                        .style(|s| filled(s, LinearColor::WHITE));
                                    rows.add(row, element, |_| {});
                                }
                            });
                        });
                    }
                }),
            );
        });
        ui.frame(TargetId::MAIN);
        outer.unwrap()
    };
    for _ in 0..3 {
        frame(&mut ui);
    }
    let outer = frame(&mut ui);
    ui.scroll_to(outer, [0.0, 250.0]);
    for _ in 0..3 {
        frame(&mut ui);
    }
    let rows = ui.children(outer).to_vec();
    assert_eq!(rows.len(), 4, "rows 2 to 5 show");
    for row in rows {
        let inner = ui.children(row)[0];
        let inner_rows = ui.children(inner);
        assert_eq!(
            inner_rows.len(),
            5,
            "each inner list shows 5 rows of 20 pixels"
        );
        let (outer_rect, first) = (ui.rect(row).unwrap(), ui.rect(inner_rows[0]).unwrap());
        assert_eq!(first, Rect::new(0.0, outer_rect.y, 400.0, 20.0));
    }
}

#[test]
fn what_an_element_whose_display_is_none_holds_takes_no_space() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::LeftToRight), |s| s);
    let (mut hidden, mut child) = (None, None);
    ui.build(root, 0, |children| {
        let boxed = Element::container().style(|s| sized(s, 100.0, 100.0).display(Display::None));
        hidden = Some(children.add("hidden", boxed, |children| {
            let label = Element::label("Hidden").style(|s| text_look(sized(s, 50.0, 40.0)));
            child = Some(children.add("child", label, |_| {}));
        }));
    });
    let (list, _) = ui.frame(TargetId::MAIN);
    assert!(list.is_empty());
    for id in [hidden.unwrap(), child.unwrap()] {
        let rect = ui.rect(id).unwrap();
        assert_eq!((rect.width, rect.height), (0.0, 0.0));
    }
}

#[test]
fn a_root_turned_to_the_other_direction_draws_every_element_again_mirrored() {
    let mut ui = ui();
    give_size(&mut ui, 400.0, 300.0, 1.0);
    let settings = root(LayoutDirection::LeftToRight);
    let root = ui.add_root("main", settings, |s| s);
    ui.build(root, 0, |children| {
        let bar = Element::container().style(|s| {
            filled(s, LinearColor::WHITE)
                .width(Dimension::Share(1.0))
                .height(Dimension::Pixels(50.0))
                .radius_top_start(8.0)
        });
        children.add("bar", bar, |_| {});
    });
    ui.frame(TargetId::MAIN);
    ui.set_root(
        root,
        RootSettings {
            direction: LayoutDirection::RightToLeft,
            ..settings
        },
    );
    let (list, stats) = ui.frame(TargetId::MAIN);
    assert_eq!((stats.layouts, stats.painted), (1, 2));
    let Primitive::Box(bar) = &list.items()[0].primitive else {
        panic!("the bar's box");
    };
    assert_eq!(bar.rect, Rect::new(0.0, 0.0, 400.0, 50.0));
    assert_eq!(
        bar.radii,
        [0.0, 8.0, 0.0, 0.0],
        "its top start corner on the right"
    );
}

#[test]
fn a_target_of_no_scale_or_no_area_is_refused() {
    // A scale so small that the size in logical pixels is past every number.
    for scale in [0.0, -1.0, f32::NAN, f32::INFINITY, 1e-40] {
        assert_eq!(
            TargetSize::new([400, 300], scale),
            Err(TargetSizeError::Scale),
            "{scale}"
        );
    }
    for pixels in [[0, 300], [400, 0], [0, 0]] {
        assert_eq!(
            TargetSize::new(pixels, 1.0),
            Err(TargetSizeError::Empty),
            "{pixels:?}"
        );
    }
    let size = TargetSize::new([300, 150], 1.5).expect("a size");
    assert_eq!(
        (size.pixels(), size.scale(), size.logical()),
        ([300, 150], 1.5, [200.0, 100.0])
    );
}

#[test]
fn a_box_that_scrolls_from_right_to_left_scrolls_from_its_start_and_cuts_inside_its_border() {
    let mut ui = ui();
    give_size(&mut ui, 200.0, 100.0, 1.0);
    let root = ui.add_root("main", root(LayoutDirection::RightToLeft), |s| s);
    let mut scroll = None;
    let mut items = Vec::new();
    ui.build(root, 0, |children| {
        let boxed = Element::scroll().style(|s| {
            sized(s, 100.0, 50.0)
                .border_width(2.0)
                .border_color(LinearColor::WHITE)
        });
        scroll = Some(children.add("scroll", boxed, |children| {
            for index in 0..3_usize {
                let item = Element::container()
                    .style(|s| filled(sized(s, 60.0, 50.0), LinearColor::WHITE).shrink(0.0));
                items.push(children.add(index, item, |_| {}));
            }
        }));
    });
    ui.frame(TargetId::MAIN);
    let scroll = scroll.unwrap();
    assert_eq!(ui.rect(scroll), Some(Rect::new(100.0, 0.0, 100.0, 50.0)));
    ui.scroll_to(scroll, [30.0, 0.0]);
    let (list, _) = ui.frame(TargetId::MAIN);
    // 30 pixels from its start, which is on the right: its first item moved right.
    assert_eq!(ui.rect(items[0]), Some(Rect::new(170.0, 0.0, 60.0, 50.0)));
    let inside = Some(Rect::new(102.0, 2.0, 96.0, 46.0));
    // Its box, its three items cut inside its border, then its scroll bar over them.
    let cut: Vec<_> = list
        .items()
        .iter()
        .skip(1)
        .take(3)
        .map(|item| item.clip)
        .collect();
    assert_eq!(cut, [inside; 3]);
    assert_eq!(list.len(), 6);
    // Within its content: three items of 60 pixels in a box of 100.
    ui.scroll_to(scroll, [500.0, 0.0]);
    assert_eq!(ui.scroll(scroll), Some([80.0, 0.0]));
}
