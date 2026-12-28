//! The layers opened from what is guarded ([`Element::guarded`]): kept from agents as it is, and at
//! hand for the person who works in them.

use crate::input::{ButtonState, MouseButton, NamedKey, ScrollDelta};
use slime_color::LinearColor;
use uwui_agent::interface::Action as AgentAction;

use super::guarded_control_tests::{AGENT, Shown, sized};
use super::{Along, Element, ElementId, ItemMark, Layer, Place, Side};
use crate::action::{Action, ActionKind, FieldValue, Origin};
use crate::display::ImageKey;
use crate::host::{Person as _, TargetId};
use crate::style::{Dimension, FlexDirection, StyleBuilder};

fn beside(element: ElementId, side: Side) -> Layer {
    let place = Place::Beside {
        element,
        side,
        along: Along::Start,
    };
    Layer {
        place,
        modal: false,
        dismiss: true,
    }
}

/// A layer that lies over `element`.
fn layer_over(element: ElementId) -> Layer {
    let place = Place::At {
        over: element,
        point: [0.0, 0.0],
    };
    Layer {
        place,
        modal: false,
        dismiss: true,
    }
}

/// Opens the layer `key`, which holds a button of each name of `buttons`, in a column.
fn open(shown: &mut Shown, key: &str, layer: Layer, buttons: &[&str]) -> ElementId {
    let column = |s: StyleBuilder| s.direction(FlexDirection::Column);
    let root = shown.ui.open_layer(key.to_owned(), layer, column);
    shown.ui.build(root, 1, |children| {
        for &name in buttons {
            children.add(name, sized(Element::button(name)), |_| {});
        }
    });
    shown.frame();
    root
}

/// Opens the layer `key`, a menu of `items`: each its name, whether it opens a submenu, and whether
/// it is guarded.
fn open_menu(shown: &mut Shown, key: &str, layer: Layer, items: &[(&str, bool, bool)]) {
    let root = shown.ui.open_layer(key.to_owned(), layer, |s| s);
    shown.ui.build(root, 1, |children| {
        let menu = Element::menu().style(|s| s.direction(FlexDirection::Column));
        children.add("menu", menu, |menu| {
            for &(name, submenu, guarded) in items {
                let mark = if submenu {
                    ItemMark::Submenu
                } else {
                    ItemMark::None
                };
                let item = sized(Element::menu_item(name, "", mark));
                menu.add(name, if guarded { item.guarded(1) } else { item }, |_| {});
            }
        });
    });
    shown.frame();
}

/// Whether the program reads a press of `id` since the last call.
fn pressed(shown: &mut Shown, id: ElementId) -> bool {
    let mut actions = shown.ui.take_actions().into_iter();
    actions.any(|action| action.element == Some(id) && action.kind == ActionKind::Press)
}

/// The menu of a guarded button, the submenu of its item `A` open for a second, beside `B`, which
/// opens another, and `C`, a command.
fn menu_and_submenu() -> Shown {
    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    shown.wait();
    let layer = beside(shown.it(), Side::Below);
    let items = [("A", true, false), ("B", true, false), ("C", false, false)];
    open_menu(&mut shown, "menu", layer, &items);
    shown.wait();
    let a = shown.at("menu/menu/A");
    shown.click(a);
    assert_eq!(shown.values(), [ActionKind::Press]);
    let layer = beside(a, Side::End);
    open_menu(&mut shown, "sub", layer, &[("one", false, false)]);
    shown.wait();
    shown.wait();
    shown
}

/// The person who closes a submenu goes on in its menu at once: by a click on the next item, by a
/// rest on another, by the keys.
#[test]
fn the_person_goes_on_in_a_guarded_menu_as_its_submenu_closes() {
    let mut shown = menu_and_submenu();
    let b = shown.at("menu/menu/B");
    shown.click(b);
    assert!(shown.values().contains(&ActionKind::Press), "a click");

    let mut shown = menu_and_submenu();
    let c = shown.at("menu/menu/C");
    shown.point_at(c);
    shown.frame();
    shown.after(300);
    assert!(
        shown.ui.element_by_path("sub").is_none(),
        "a rest closes it"
    );
    shown.click(c);
    assert!(shown.values().contains(&ActionKind::Press), "a rest");

    let mut shown = menu_and_submenu();
    let one = shown.at("sub/menu/one");
    shown.ui.set_focus(Some(one));
    shown.key(NamedKey::ArrowLeft);
    shown.frame();
    shown.values();
    shown.key(NamedKey::ArrowDown);
    shown.key(NamedKey::ArrowRight);
    assert!(shown.values().contains(&ActionKind::Press), "the keys");

    // Two submenus, one from the other: closed together by a rest on an item of the first menu, or
    // one by one by the click itself.
    for rests in [true, false] {
        let mut shown = menu_and_submenu();
        let a = shown.at("menu/menu/A");
        shown.ui.remove(shown.at("sub"));
        let layer = beside(a, Side::End);
        open_menu(&mut shown, "sub", layer, &[("X", true, false)]);
        let x = shown.at("sub/menu/X");
        let layer = beside(x, Side::End);
        open_menu(&mut shown, "deeper", layer, &[("one", false, false)]);
        shown.wait();
        shown.wait();
        let c = shown.at("menu/menu/C");
        if rests {
            shown.point_at(c);
            shown.frame();
            shown.after(300);
            assert!(shown.ui.element_by_path("sub").is_none(), "both close");
        }
        shown.click(c);
        let told = shown.values();
        assert!(told.contains(&ActionKind::Press), "after a rest: {rests}");
    }
}

/// But the click or the key that closes a menu presses nothing that lies beside the menus: a guarded
/// pane that holds a bar and a button, a popover that holds a menu and one.
#[test]
fn what_closes_a_menu_presses_nothing_beside_it() {
    for by_key in [false, true] {
        let mut shown = Shown::building(600, |children| {
            children.add("pane", Element::container().guarded(1), |pane| {
                pane.add("bar", Element::menu_bar(), |bar| {
                    let item = Element::menu_item("File", "", ItemMark::Submenu);
                    bar.add("File", sized(item), |_| {});
                });
                pane.add("keep", sized(Element::button("Keep")), |_| {});
            });
        });
        shown.wait();
        let (keep, file) = (shown.at("main/pane/keep"), shown.at("main/pane/bar/File"));
        if by_key {
            shown.ui.set_focus(Some(keep));
            shown.key(NamedKey::F10);
            shown.key(NamedKey::Enter);
        } else {
            shown.click(file);
        }
        let layer = beside(file, Side::Below);
        open_menu(&mut shown, "menu", layer, &[("C", false, false)]);
        shown.wait();
        shown.wait();
        shown.values();
        if by_key {
            shown.key(NamedKey::Enter);
            shown.after(100);
            assert_eq!(shown.ui.focus(), Some(keep), "the focus comes back");
            shown.values();
            shown.key(NamedKey::Enter);
        } else {
            shown.click(keep);
        }
        assert!(shown.ui.element_by_path("menu").is_none(), "closed");
        assert!(!pressed(&mut shown, keep), "by a key: {by_key}");
        shown.frame();
        shown.wait();
        shown.click(keep);
        assert!(pressed(&mut shown, keep), "later, by a key: {by_key}");
    }

    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    shown.wait();
    let it = shown.it();
    let popover = |s: StyleBuilder| s.direction(FlexDirection::Column);
    let root = shown
        .ui
        .open_layer("popover", beside(it, Side::Below), popover);
    shown.ui.build(root, 1, |children| {
        children.add("menu", Element::menu(), |menu| {
            let item = Element::menu_item("A", "", ItemMark::Submenu);
            menu.add("A", sized(item), |_| {});
        });
        children.add("keep", sized(Element::button("Keep")), |_| {});
    });
    shown.frame();
    shown.wait();
    let (a, keep) = (shown.at("popover/menu/A"), shown.at("popover/keep"));
    shown.click(a);
    open_menu(
        &mut shown,
        "sub",
        beside(a, Side::End),
        &[("one", false, false)],
    );
    shown.wait();
    shown.wait();
    shown.click(keep);
    assert!(shown.ui.element_by_path("sub").is_none(), "closed");
    assert!(!pressed(&mut shown, keep), "beside a menu in a popover");
}

/// A panel of a guarded element, which the person drags off it: put where it is let go.
#[test]
fn a_panel_dragged_off_what_opened_it_stays_where_it_is_put() {
    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    let place = |over, origin| Place::Floating {
        over,
        origin,
        size: [200.0, 100.0],
    };
    let it = shown.it();
    let layer = Layer {
        place: place(it, [100.0, 20.0]),
        modal: false,
        dismiss: false,
    };
    let root = shown.ui.open_layer("panel", layer, |s| s);
    shown.ui.build(root, 1, |children| {
        let panel =
            Element::floating_panel("Panel", true).style(|s| s.padding(8.0).control_size(20.0));
        children.add("panel", panel, |_| {});
    });
    shown.wait();
    shown.wait();
    let bar = shown.ui.section_header(shown.at("panel/panel"));
    let bar = bar.expect("a panel's bar");
    let (x, y) = (bar.x + bar.width / 2.0, bar.y + bar.height / 2.0);
    shown.ui.pointer_moved(x, y);
    shown.button(ButtonState::Pressed);
    for step in 1..=5 {
        shown.ui.pointer_moved(x + 6.0 * step as f32, y);
        shown.after(16);
    }
    shown.button(ButtonState::Released);
    assert_eq!(shown.ui.layer_place(root), Some(place(it, [130.0, 20.0])));
    assert_eq!(shown.values().len(), 1);
}

/// A popover over the guarded pane that opened it, which grows and shrinks as the person clicks in it:
/// each click acts.
#[test]
fn a_popover_that_changes_over_what_opened_it_takes_each_click() {
    let pane = Element::surface(ImageKey(1)).style(|s| {
        s.width(Dimension::Pixels(700.0))
            .height(Dimension::Pixels(500.0))
            .shrink(0.0)
    });
    let mut shown = Shown::of(600, pane.guarded(1));
    shown.wait();
    let place = Place::At {
        over: shown.it(),
        point: [40.0, 40.0],
    };
    let layer = Layer {
        place,
        modal: false,
        dismiss: true,
    };
    let root = open(&mut shown, "popover", layer, &["add"]);
    shown.wait();
    for (revision, rows) in [(2, 1_u64), (3, 3), (4, 0), (5, 2)] {
        let add = shown.at("popover/add");
        shown.click(add);
        assert_eq!(shown.values(), [ActionKind::Press], "before {rows} rows");
        shown.ui.build(root, revision, |children| {
            children.add("add", sized(Element::button("Add a row")), |_| {});
            for row in 0..rows {
                children.add(row, sized(Element::label("row")), |_| {});
            }
        });
        shown.frame();
        shown.after(100);
    }
}

/// A note that a guarded button opened over itself goes by itself: a click meant for it, or the second
/// of a double click on it, does not press the button, whose next one does.
#[test]
fn a_click_meant_for_a_note_does_not_press_what_opened_it() {
    for clicked in [false, true] {
        let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
        shown.wait();
        let it = shown.it();
        shown.click(it);
        assert_eq!(shown.values(), [ActionKind::Press]);
        let root = open(&mut shown, "note", layer_over(it), &[]);
        shown.ui.build(root, 2, |children| {
            children.add("said", sized(Element::label("Said")), |_| {});
        });
        shown.frame();
        shown.wait();
        shown.wait();
        if clicked {
            let said = shown.at("note/said");
            shown.click(said);
        }
        shown.ui.remove(root);
        if !clicked {
            shown.frame();
            shown.after(100);
        }
        shown.click(it);
        assert_eq!(shown.values(), [], "the note clicked: {clicked}");
        shown.wait();
        shown.wait();
        shown.click(it);
        assert_eq!(shown.values(), [ActionKind::Press], "later");
    }
}

/// But a note of a guarded button that goes keeps nothing waiting in another layer of the button's.
#[test]
fn a_note_that_goes_leaves_the_other_layers_of_its_opener_at_hand() {
    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    shown.wait();
    let it = shown.it();
    shown.click(it);
    let note = open(&mut shown, "note", layer_over(it), &[]);
    shown.ui.build(note, 2, |children| {
        children.add("said", sized(Element::label("Said")), |_| {});
    });
    open(&mut shown, "popover", beside(it, Side::End), &["keep"]);
    shown.wait();
    shown.wait();
    shown.ui.remove(note);
    let keep = shown.at("popover/keep");
    shown.click(keep);
    assert!(pressed(&mut shown, keep), "before the next frame");
    shown.frame();
    shown.click(keep);
    assert!(pressed(&mut shown, keep), "after it");
}

/// Nor does a note give the guarded surface that it uncovered any part of a press, the menu of the
/// second button, or the wheel, while the surface may have been pressed for it.
#[test]
fn what_is_meant_for_a_note_reaches_no_surface_under_it() {
    let surface = sized(Element::surface(ImageKey(1))).guarded(1);
    let mut shown = Shown::of(600, surface);
    shown.wait();
    let it = shown.it();
    let root = open(&mut shown, "note", layer_over(it), &[]);
    shown.ui.build(root, 2, |children| {
        children.add("said", sized(Element::label("Said")), |_| {});
    });
    shown.frame();
    shown.wait();
    shown.wait();
    shown.ui.remove(root);
    shown.frame();
    for later in [false, true] {
        shown.click(it);
        for state in [ButtonState::Pressed, ButtonState::Released] {
            shown.ui.pointer_button(MouseButton::Right, state);
        }
        shown.ui.wheel(ScrollDelta::Lines { x: 0.0, y: 1.0 });
        assert_eq!(shown.values().is_empty(), !later, "later: {later}");
        shown.wait();
    }

    // The second button asks for no menu either, on what is no surface.
    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    shown.wait();
    let it = shown.it();
    shown.click(it);
    shown.values();
    let root = open(&mut shown, "note", layer_over(it), &[]);
    shown.ui.build(root, 2, |children| {
        children.add("said", sized(Element::label("Said")), |_| {});
    });
    shown.frame();
    shown.wait();
    shown.wait();
    shown.ui.remove(root);
    shown.point_at(it);
    for told in [0, 1] {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            shown.ui.pointer_button(MouseButton::Right, state);
        }
        assert_eq!(shown.values().len(), told);
        shown.frame();
        shown.wait();
    }
}

/// What opened a layer is gone, the layer there until the next frame: no agent acts in it, since it
/// may have been guarded; and it is told so.
#[test]
fn no_agent_acts_in_a_layer_whose_opener_is_gone() {
    let choice = Element::choice(["Nobody", "Everything"], 1);
    let code = AgentAction::SetValue {
        value: "#00ff00".to_owned(),
    };
    for (control, path, action) in [
        (
            Element::button("Answer"),
            "popover/keep",
            AgentAction::Press,
        ),
        (choice, "choices/options/#0", AgentAction::Press),
        (
            Element::color_well(LinearColor::BLACK),
            "colors/picker/code",
            code,
        ),
    ] {
        let mut shown = Shown::of(600, sized(control).guarded(1));
        shown.wait();
        let it = shown.it();
        if path == "popover/keep" {
            open(&mut shown, "popover", beside(it, Side::Below), &["keep"]);
        } else {
            shown.click(it);
            shown.frame();
        }
        shown.wait();
        shown.values();
        let main = shown.root;
        shown.ui.build(main, 2, |_| {});
        let (id, focus) = (shown.at(path), shown.ui.focus());
        shown.ui.as_origin(Origin::Agent(AGENT), |ui| {
            ui.set_focus(if focus == Some(id) { None } else { Some(id) });
            ui.set_value(id, "#00ff00");
            ui.act(Action {
                element: Some(id),
                kind: ActionKind::Press,
                origin: Origin::Agent(AGENT),
            });
        });
        assert_eq!(shown.ui.focus(), focus, "{path}");
        let fault = shown.asked(path, action).expect_err(path);
        assert!(fault.message.contains("is gone"), "{path}: {fault:?}");
        // Nor through the focus that the layer holds.
        shown.ui.set_focus(Some(id));
        if shown.ui.focus() == Some(id) {
            for action in [AgentAction::Accept, AgentAction::Next, AgentAction::Cancel] {
                shown.asked("", action).expect_err(path);
            }
        }
        assert_eq!(shown.values(), [], "{path}");
        shown.frame();
        assert!(shown.ui.element_by_path(path).is_none(), "{path}");
    }
}

/// The person has the submenu of a guarded item open: an agent's press of another item of the menu,
/// which no guard holds, leaves it open.
#[test]
fn no_agent_closes_the_submenu_of_a_guarded_item() {
    for other in ["B", "C"] {
        let mut shown = Shown::of(600, sized(Element::button("Menu")));
        let layer = beside(shown.it(), Side::Below);
        let items = [("A", true, true), ("B", true, false), ("C", false, false)];
        open_menu(&mut shown, "menu", layer, &items);
        shown.wait();
        let a = shown.at("menu/menu/A");
        shown.click(a);
        assert_eq!(shown.values(), [ActionKind::Press]);
        open_menu(
            &mut shown,
            "sub",
            beside(a, Side::End),
            &[("one", false, false)],
        );
        shown.wait();
        shown.ui.set_focus(None);
        // Whatever it is answered: the other item is its own to press.
        let _ = shown.asked(&format!("menu/menu/{other}"), AgentAction::Press);
        assert!(shown.ui.element_by_path("sub").is_some(), "{other}");
        let told = shown.values();
        assert!(!told.contains(&ActionKind::Dismissed), "{other}: {told:?}");
    }
}

/// One picker is open at a time: an agent is told that the person's stays, rather than that it opened
/// another.
#[test]
fn an_agent_is_told_that_a_guarded_picker_stays_open() {
    let mut shown = Shown::building(600, |children| {
        let well = || sized(Element::color_well(LinearColor::BLACK));
        children.add("it", well().guarded(1), |_| {});
        children.add("other", well(), |_| {});
    });
    shown.wait();
    let it = shown.it();
    shown.click(it);
    shown.frame();
    shown.ui.set_focus(None);
    let fault = shown.asked("main/other", AgentAction::Press);
    let fault = fault.expect_err("refused");
    assert!(fault.message.contains("another color well"), "{fault:?}");
    assert!(shown.ui.state(it).expect("built").expanded);
    shown.click(it);
    shown.frame();
    assert_eq!(shown.asked("main/other", AgentAction::Press), Ok(()));
}

/// An agent that opens and closes its own list again and again does not keep the person from
/// answering.
#[test]
fn an_agent_s_own_list_keeps_nothing_waiting() {
    let mut shown = Shown::building(600, |children| {
        children.add("it", sized(Element::button("Keep")).guarded(1), |_| {});
        let list = Element::choice(["a", "b"], 0);
        children.add("other", sized(list), |_| {});
    });
    shown.wait();
    let it = shown.it();
    for _ in 0..3 {
        for _ in ["opens", "closes"] {
            assert_eq!(shown.asked("main/other", AgentAction::Press), Ok(()));
            shown.after(50);
        }
        shown.click(it);
        assert_eq!(shown.values(), [ActionKind::Press]);
    }
}

/// But the person's focus that comes back to what is guarded as an agent closes the layer that held
/// it: their next key was meant for that layer.
#[test]
fn a_key_meant_for_a_layer_that_an_agent_closed_answers_nothing() {
    let mut shown = Shown::building(600, |children| {
        children.add("it", sized(Element::button("Keep")).guarded(1), |_| {});
        children.add("other", sized(Element::button("Other")), |_| {});
    });
    shown.wait();
    let (it, other) = (shown.it(), shown.at("main/other"));
    shown.ui.set_focus(Some(it));
    let root = open(
        &mut shown,
        "popover",
        beside(other, Side::Below),
        &["close"],
    );
    let close = shown.at("popover/close");
    shown.ui.set_focus(Some(close));
    shown.wait();
    shown
        .ui
        .as_origin(Origin::Agent(AGENT), |ui| ui.close_layer(root, true));
    assert_eq!(shown.ui.focus(), Some(it), "the focus comes back");
    shown.values();
    shown.key(NamedKey::Enter);
    assert_eq!(shown.values(), []);
    shown.wait();
    shown.key(NamedKey::Enter);
    assert_eq!(shown.values(), [ActionKind::Press]);
}

/// The person comes to a bar's menu from what is guarded, by F10: an agent that closes the menu sends
/// their next Enter to nothing; and where it cannot close it, it leaves them the focus.
#[test]
fn an_agent_in_a_bar_s_menu_sends_no_key_to_what_is_guarded() {
    for guarded_submenu in [false, true] {
        let mut shown = Shown::building(600, |children| {
            children.add("bar", Element::menu_bar(), |bar| {
                let item = Element::menu_item("File", "", ItemMark::Submenu);
                bar.add("File", sized(item), |_| {});
            });
            children.add("keep", sized(Element::button("Keep")).guarded(1), |_| {});
        });
        shown.wait();
        let (keep, file) = (shown.at("main/keep"), shown.at("main/bar/File"));
        shown.ui.set_focus(Some(keep));
        shown.key(NamedKey::F10);
        shown.key(NamedKey::Enter);
        // To the side of the bar, over nothing that is guarded.
        let layer = beside(file, Side::End);
        let items = [("A", true, guarded_submenu), ("C", false, false)];
        open_menu(&mut shown, "menu", layer, &items);
        shown.wait();
        shown.wait();
        if guarded_submenu {
            shown.key(NamedKey::ArrowRight);
            let a = shown.at("menu/menu/A");
            open_menu(
                &mut shown,
                "sub",
                beside(a, Side::End),
                &[("one", false, false)],
            );
            shown.wait();
            shown.wait();
        }
        let focus = shown.ui.focus();
        let _ = shown.asked("menu/menu/C", AgentAction::Press);
        shown.after(100);
        shown.values();
        let expected = if guarded_submenu { focus } else { Some(keep) };
        assert_eq!(shown.ui.focus(), expected, "guarded: {guarded_submenu}");
        shown.key(NamedKey::Enter);
        assert!(!pressed(&mut shown, keep), "guarded: {guarded_submenu}");
    }
}

/// A click meant for a list that lies over what is guarded, which an agent has just closed, before the
/// next frame: it answers nothing.
#[test]
fn a_click_meant_for_a_layer_that_an_agent_closed_answers_nothing() {
    let mut shown = Shown::building(600, |children| {
        let column = Element::container().style(|s| s.direction(FlexDirection::Column));
        children.add("column", column, |children| {
            let list = Element::choice(["a", "b", "c"], 0);
            children.add("other", sized(list), |_| {});
            children.add("keep", sized(Element::button("Keep")).guarded(1), |_| {});
        });
    });
    shown.wait();
    let press = AgentAction::Press;
    assert_eq!(shown.asked("main/column/other", press.clone()), Ok(()));
    shown.frame();
    shown.wait();
    shown.wait();
    let keep = shown.at("main/column/keep");
    let [x, y] = shown.point_at(keep);
    assert_ne!(shown.ui.element_at(TargetId::MAIN, x, y), Some(keep));
    assert_eq!(shown.asked("main/column/other", press), Ok(()));
    shown.click(keep);
    assert!(!pressed(&mut shown, keep));
    shown.wait();
    shown.wait();
    shown.click(keep);
    assert!(pressed(&mut shown, keep), "later");
}

/// Another answer asked waits in the menus too, whose submenu closed long before.
#[test]
fn a_menu_spared_waits_as_another_answer_is_asked() {
    let mut shown = menu_and_submenu();
    let one = shown.at("sub/menu/one");
    shown.ui.set_focus(Some(one));
    shown.key(NamedKey::ArrowLeft);
    shown.wait();
    shown.wait();
    let (main, c) = (shown.root, shown.at("menu/menu/C"));
    shown.ui.build(main, 2, |children| {
        children.add("it", sized(Element::button("Answer")).guarded(2), |_| {});
    });
    shown.values();
    shown.click(c);
    assert!(
        !pressed(&mut shown, c),
        "before a frame shows what is asked"
    );
}

/// What stands beside a menu waits as a submenu closes, though an item of a bar opened their layer.
#[test]
fn what_stands_beside_a_menu_waits_whatever_opened_their_layer() {
    let mut shown = Shown::building(600, |children| {
        children.add("bar", Element::menu_bar(), |bar| {
            let item = Element::menu_item("File", "", ItemMark::Submenu);
            bar.add("File", sized(item).guarded(1), |_| {});
        });
    });
    shown.wait();
    let file = shown.at("main/bar/File");
    shown.click(file);
    let column = |s: StyleBuilder| s.direction(FlexDirection::Column);
    let layer = beside(file, Side::Below);
    let root = shown.ui.open_layer("popover", layer, column);
    shown.ui.build(root, 1, |children| {
        children.add("menu", Element::menu(), |menu| {
            let item = Element::menu_item("X", "", ItemMark::Submenu);
            menu.add("X", sized(item), |_| {});
        });
        children.add("keep", sized(Element::button("Keep")), |_| {});
    });
    shown.frame();
    shown.wait();
    let (x, keep) = (shown.at("popover/menu/X"), shown.at("popover/keep"));
    shown.click(x);
    open_menu(
        &mut shown,
        "sub",
        beside(x, Side::End),
        &[("one", false, false)],
    );
    shown.wait();
    shown.wait();
    shown.click(keep);
    assert!(shown.ui.element_by_path("sub").is_none(), "closed");
    assert!(!pressed(&mut shown, keep));
}

/// Submenus closed one after the other by the keys, faster than half a second: each key acts.
#[test]
fn the_keys_of_a_person_quick_in_submenus_all_act() {
    let mut shown = menu_and_submenu();
    let a = shown.at("menu/menu/A");
    let one = shown.at("sub/menu/one");
    shown.ui.set_focus(Some(one));
    shown.key(NamedKey::ArrowLeft);
    shown.after(80);
    shown.key(NamedKey::ArrowRight);
    open_menu(
        &mut shown,
        "sub",
        beside(a, Side::End),
        &[("X", true, false)],
    );
    shown.after(80);
    let x = shown.at("sub/menu/X");
    shown.key(NamedKey::ArrowRight);
    open_menu(
        &mut shown,
        "deeper",
        beside(x, Side::End),
        &[("one", false, false)],
    );
    shown.after(80);
    shown.key(NamedKey::ArrowLeft);
    shown.after(80);
    shown.values();
    shown.key(NamedKey::ArrowRight);
    assert!(pressed(&mut shown, x));
}

/// A layer that goes keeps waiting what it covered, before the next frame, a modal one all that lies
/// below it, and nothing that lies above it.
#[test]
fn a_layer_that_goes_keeps_waiting_what_lay_below_it_alone() {
    for modal in [false, true] {
        for guard_above in [false, true] {
            let mut shown = Shown::building(600, |children| {
                let keep = sized(Element::button("Keep"));
                children.add("keep", keep.guarded(1), |_| {});
            });
            let main = shown.root;
            // Over the window's button, or, modal, beside it.
            let point = if modal { [300.0, 100.0] } else { [0.0, 0.0] };
            let layer = Layer {
                place: Place::At { over: main, point },
                modal,
                dismiss: false,
            };
            let note = open(&mut shown, "note", layer, &[]);
            shown.ui.build(note, 2, |children| {
                children.add("said", sized(Element::label("Said")), |_| {});
            });
            let path = if guard_above {
                let root = open(&mut shown, "above", layer, &[]);
                shown.ui.build(root, 2, |children| {
                    let keep = sized(Element::button("Keep"));
                    children.add("keep", keep.guarded(1), |_| {});
                });
                "above/keep"
            } else {
                "main/keep"
            };
            shown.frame();
            shown.wait();
            shown.wait();
            let keep = shown.at(path);
            shown.ui.remove(note);
            shown.click(keep);
            let told = pressed(&mut shown, keep);
            assert_eq!(told, guard_above, "modal: {modal}");
        }
    }
}

/// Layers placed beside items of their own, or of each other, by a program's mistake: the next frame
/// closes them.
#[test]
fn menus_that_open_each_other_close_at_the_next_frame() {
    let mut shown = Shown::of(600, sized(Element::button("Open")));
    let it = shown.it();
    for (name, side) in [("one", Side::Below), ("two", Side::End)] {
        open_menu(&mut shown, name, beside(it, side), &[("A", true, false)]);
    }
    let items = ["one/menu/A", "two/menu/A"].map(|path| shown.at(path));
    let [one, two] = ["one", "two"].map(|path| shown.at(path));
    shown
        .ui
        .set_layer_place(one, beside(items[1], Side::End).place);
    shown
        .ui
        .set_layer_place(two, beside(items[0], Side::End).place);
    shown.key(NamedKey::Escape);
    shown.frame();
    let mut left = ["one", "two"].into_iter();
    assert!(left.all(|path| shown.ui.element_by_path(path).is_none()));
}

/// A popover that closes over a well tells first what was typed in the well's picker.
#[test]
fn a_popover_that_closes_tells_what_was_typed_in_its_picker() {
    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    shown.wait();
    let layer = beside(shown.it(), Side::Below);
    let root = open(&mut shown, "popover", layer, &[]);
    shown.ui.build(root, 2, |children| {
        let well = Element::color_well(LinearColor::rgb(1.0, 0.0, 0.0));
        children.add("well", sized(well), |_| {});
    });
    shown.frame();
    shown.wait();
    let well = shown.at("popover/well");
    shown.click(well);
    shown.frame();
    let code = shown.at("colors/picker/code");
    shown.ui.set_focus(Some(code));
    assert!(shown.ui.restore_typed(code, "#00ff00"));
    shown.values();
    shown.ui.close_layer(root, true);
    let green = FieldValue::Color(LinearColor::rgb(0.0, 1.0, 0.0));
    let told = shown.values();
    assert!(told.contains(&ActionKind::Committed(green)), "{told:?}");
}

/// A menu that a submenu's closing spared waits as any other for what comes after: what covered the
/// button that opened it goes, or the button moves.
#[test]
fn a_menu_spared_waits_for_what_comes_after() {
    for how in ["a note over the button goes", "the button moves"] {
        let mut shown = menu_and_submenu();
        let one = shown.at("sub/menu/one");
        shown.ui.set_focus(Some(one));
        shown.key(NamedKey::ArrowLeft);
        shown.wait();
        shown.wait();
        let (main, c) = (shown.root, shown.at("menu/menu/C"));
        if how == "the button moves" {
            shown.ui.build(main, 2, |children| {
                children.add("before", sized(Element::label("Before")), |_| {});
                children.add("it", sized(Element::button("Answer")).guarded(1), |_| {});
            });
            shown.frame();
        } else {
            // Nothing in it takes the focus.
            let note = open(&mut shown, "note", layer_over(main), &[]);
            shown.ui.build(note, 2, |children| {
                children.add("said", sized(Element::label("Said")), |_| {});
            });
            shown.frame();
            shown.wait();
            shown.wait();
            shown.ui.remove(note);
        }
        shown.values();
        shown.click(c);
        assert!(!pressed(&mut shown, c), "{how}");
    }
}

/// The program closes a popover while the person is in a list that it holds: their next key, once the
/// focus is back on what is guarded, answers nothing.
#[test]
fn a_key_meant_for_a_list_in_a_popover_that_goes_answers_nothing() {
    let mut shown = Shown::building(600, |children| {
        children.add("other", sized(Element::button("Other")), |_| {});
        children.add("keep", sized(Element::button("Keep")).guarded(1), |_| {});
    });
    shown.wait();
    let (keep, other) = (shown.at("main/keep"), shown.at("main/other"));
    shown.ui.set_focus(Some(keep));
    let root = open(&mut shown, "popover", beside(other, Side::Below), &[]);
    shown.ui.build(root, 2, |children| {
        let list = Element::choice(["a", "b"], 0);
        children.add("list", sized(list), |_| {});
    });
    shown.frame();
    let list = shown.at("popover/list");
    shown.ui.set_focus(Some(list));
    shown.key(NamedKey::Enter);
    shown.frame();
    shown.wait();
    let chosen = shown.at("choices/options/#0");
    assert_eq!(shown.ui.focus(), Some(chosen));
    shown.ui.remove(root);
    assert_eq!(shown.ui.focus(), Some(keep), "the focus comes back");
    shown.values();
    shown.key(NamedKey::Enter);
    assert!(!pressed(&mut shown, keep));
}
