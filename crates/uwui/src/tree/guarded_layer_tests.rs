//! The layers opened from what is guarded ([`Element::guarded`]): kept from agents as it is, and at
//! hand for the person who works in them.

use slime_color::LinearColor;
use slime_input::{ButtonState, NamedKey};
use uwui_agent::interface::Action as AgentAction;

use super::guarded_control_tests::{AGENT, Shown, sized};
use super::{Along, Element, ElementId, ItemMark, Layer, Place, Side};
use crate::action::{Action, ActionKind, Origin};
use crate::display::ImageKey;
use crate::host::Person as _;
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
        let place = Place::At {
            over: it,
            point: [0.0, 0.0],
        };
        let layer = Layer {
            place,
            modal: false,
            dismiss: true,
        };
        let root = open(&mut shown, "note", layer, &[]);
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
