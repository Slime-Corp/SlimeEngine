//! What is guarded kept from agents, and from what the person did for something else, in every
//! control and in the layers that it opens ([`Element::guarded`]): a control writes what it holds
//! only where the program is told.

use std::time::Duration;

use slime_color::LinearColor;
use slime_input::{ButtonState, Ime, Key, KeyCode, KeyEvent, Modifiers, MouseButton, NamedKey};
use uwui_agent::Fault;
use uwui_agent::interface::{Action as AgentAction, Request};
use uwui_agent::page::Page;

use super::{Along, Element, ElementId, Layer, PERSON_ROOT_DELAY, Place, RootSettings, Side, Ui};
use crate::action::{Action, ActionKind, FieldValue, Origin};
use crate::display::ImageKey;
use crate::host::{Person as _, TargetId, TargetSize};
use crate::style::Dimension;
use crate::text::Fonts;
use crate::time::{FrameShown, Instant};

/// When the tests first show the interface: past the clock's zero.
const SHOWN: Instant = Instant::from_nanos(1_000_000_000);

/// The number of the agent's session.
pub(super) const AGENT: u64 = 7;

/// An interface of one root, `main`, whose clock the test moves.
pub(super) struct Shown {
    pub(super) ui: Ui,
    pub(super) root: ElementId,
    now: Duration,
}

impl Shown {
    /// A window as tall as `height`, of `element` alone, named `it`.
    pub(super) fn of(height: u32, element: Element) -> Self {
        Self::building(height, |children| {
            children.add("it", element, |_| {});
        })
    }

    pub(super) fn building(height: u32, build: impl FnOnce(&mut super::Children<'_>)) -> Self {
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new([800, height], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
        ui.build(root, 1, build);
        let mut shown = Self {
            ui,
            root,
            now: Duration::ZERO,
        };
        shown.frame();
        shown
    }

    pub(super) fn frame(&mut self) {
        self.ui
            .set_frame_shown(TargetId::MAIN, FrameShown::simulated(SHOWN + self.now));
        self.ui.frame(TargetId::MAIN);
    }

    /// A frame, `milliseconds` later.
    pub(super) fn after(&mut self, milliseconds: u64) {
        self.now += Duration::from_millis(milliseconds);
        self.frame();
    }

    /// The half second of what is guarded passes.
    pub(super) fn wait(&mut self) {
        self.now += PERSON_ROOT_DELAY;
        self.frame();
    }

    pub(super) fn at(&self, path: &str) -> ElementId {
        self.ui.element_by_path(path).expect("built")
    }

    pub(super) fn it(&self) -> ElementId {
        self.at("main/it")
    }

    /// The person's press of `id`, as a key gives it.
    pub(super) fn press(&mut self, id: ElementId) {
        self.ui.act(Action {
            element: Some(id),
            kind: ActionKind::Press,
            origin: Origin::Person,
        });
        self.frame();
    }

    /// The pointer comes over the middle of `id`, which it gives.
    pub(super) fn point_at(&mut self, id: ElementId) -> [f32; 2] {
        let rect = self.ui.rect(id).expect("laid out");
        let [x, y] = [rect.x + rect.width / 2.0, rect.y + rect.height / 2.0];
        self.ui.pointer_moved(x, y);
        [x, y]
    }

    /// Gives the main button to the interface; gives whether it took it.
    pub(super) fn button(&mut self, state: ButtonState) -> bool {
        self.ui.pointer_button(MouseButton::Left, state)
    }

    /// The person's click in the middle of `id`.
    pub(super) fn click(&mut self, id: ElementId) {
        self.point_at(id);
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.button(state);
        }
    }

    pub(super) fn key(&mut self, named: NamedKey) {
        self.ui.key(&KeyEvent {
            physical: KeyCode::Unidentified,
            logical: Key::Named(named),
            text: None,
            state: ButtonState::Pressed,
            repeat: false,
        });
    }

    /// The key that types `letter`.
    fn letter(&mut self, letter: char) {
        self.ui.key(&KeyEvent {
            physical: KeyCode::Unidentified,
            logical: Key::Character(letter.to_string()),
            text: Some(letter.to_string()),
            state: ButtonState::Pressed,
            repeat: false,
        });
    }

    /// What the agent is answered when it asks `action` of the element at `path`.
    pub(super) fn asked(&mut self, path: &str, action: AgentAction) -> Result<(), Fault> {
        let request = Request::Act {
            element: path.to_owned(),
            action,
        };
        let page = Page::new(100, 1 << 20);
        crate::agents::answer(&mut self.ui, &request, AGENT, page, || false).map(drop)
    }

    /// Asserts that the agent is refused `action` on the element at `path`, which is guarded.
    pub(super) fn refused(&mut self, path: &str, action: AgentAction) {
        self.at(path);
        let fault = self.asked(path, action).expect_err(path);
        assert_eq!(fault.code, Fault::REFUSED);
        assert!(fault.message.contains("the person alone"), "{fault:?}");
    }

    /// The values that the program reads since the last call.
    pub(super) fn values(&mut self) -> Vec<ActionKind> {
        let actions = self.ui.take_actions().into_iter();
        actions.map(|action| action.kind).collect()
    }
}

/// The program told of `value`, changed then committed.
fn told(value: &FieldValue) -> [ActionKind; 2] {
    [ActionKind::Changed, ActionKind::Committed].map(|kind| kind(value.clone()))
}

pub(super) fn sized(element: Element) -> Element {
    element.style(|s| {
        s.width(Dimension::Pixels(200.0))
            .height(Dimension::Pixels(40.0))
            .shrink(0.0)
    })
}

fn choice() -> Element {
    sized(Element::choice(["Nobody", "Everything"], 1)).guarded(1)
}

const OPTION: &str = "choices/options/#0";

/// A list to choose from that is the person's alone, its options open: no agent chooses one.
#[test]
fn no_agent_chooses_in_the_open_list_of_a_guarded_choice() {
    let mut shown = Shown::of(600, choice());
    shown.wait();
    let level = shown.it();
    shown.press(level);
    shown.refused(OPTION, AgentAction::Press);
    shown.refused(OPTION, AgentAction::Focus);
    let option = shown.at(OPTION);
    shown.ui.act(Action {
        element: Some(option),
        kind: ActionKind::Press,
        origin: Origin::Agent(AGENT),
    });
    assert_eq!(shown.ui.chosen(level), Some(1));
    assert_eq!(shown.values(), []);
    assert!(shown.ui.is_guarded(option), "read as the person's");
}

/// The person chooses there as in any list, by the pointer and by the keys, though the list that
/// closes makes the choice wait again.
#[test]
fn the_person_chooses_in_the_list_of_a_guarded_choice() {
    // The second window has no room beside the choice: its list lies over it.
    for (height, by_keys) in [(600, false), (600, true), (60, false), (60, true)] {
        let mut shown = Shown::of(height, choice());
        shown.wait();
        let level = shown.it();
        if by_keys {
            shown.press(level);
            shown.key(NamedKey::ArrowUp);
            shown.key(NamedKey::Enter);
        } else {
            shown.click(level);
            shown.frame();
            let option = shown.at(OPTION);
            shown.click(option);
        }
        let told = told(&FieldValue::Chosen(0));
        assert_eq!(shown.values(), told, "{height}, by the keys: {by_keys}");
        assert_eq!(shown.ui.chosen(level), Some(0));
        assert!(shown.ui.element_by_path(OPTION).is_none(), "it closed");
    }
}

/// The picker of a color well that is the person's alone, open: no agent sets a channel, the code,
/// nor moves a part, nor closes it.
#[test]
fn no_agent_picks_in_the_open_picker_of_a_guarded_color_well() {
    let red = LinearColor::rgb(1.0, 0.0, 0.0);
    let mut shown = Shown::building(600, |children| {
        children.add("it", sized(Element::color_well(red)).guarded(1), |_| {});
        children.add("other", sized(Element::color_well(red)), |_| {});
    });
    shown.wait();
    let well = shown.it();
    shown.click(well);
    shown.frame();
    let set = |value: &str| AgentAction::SetValue {
        value: value.to_owned(),
    };
    shown.refused("colors/picker/code", set("#00ff00"));
    shown.refused("colors/picker/#0/G", set("1"));
    // Nor by what the program does in its name.
    let (code, square) = (
        shown.at("colors/picker/code"),
        shown.at("colors/picker/square"),
    );
    shown.ui.as_origin(Origin::Agent(AGENT), |ui| {
        assert!(!ui.set_value(code, "#00ff00"));
        let [x, y] = ui
            .rect(square)
            .map(|rect| [rect.x, rect.y])
            .expect("laid out");
        ui.part_drag(square, x, y);
    });
    assert_eq!(shown.values(), []);
    assert_eq!(shown.ui.color(well), Some(red));
    // Another well has a picker of its own, which would close this one.
    let _ = shown.asked("main/other", AgentAction::Press);
    shown.ui.set_focus(None);
    let _ = shown.asked("", AgentAction::Cancel);
    assert_eq!(shown.at("colors/picker/code"), code, "still open");
}

/// The person picks there as in any picker: a part held, a field, and what was typed as it closes.
#[test]
fn the_person_picks_in_the_picker_of_a_guarded_color_well() {
    let red = LinearColor::rgb(1.0, 0.0, 0.0);
    let green = LinearColor::rgb(0.0, 1.0, 0.0);
    let mut shown = Shown::of(600, sized(Element::color_well(red)).guarded(1));
    shown.wait();
    let well = shown.it();
    shown.click(well);
    shown.frame();
    let square = shown.at("colors/picker/square");
    shown.click(square);
    let picked = shown.ui.color(well).expect("a well");
    assert_ne!(picked, red);
    assert_eq!(shown.values(), told(&FieldValue::Color(picked)));
    let code = shown.at("colors/picker/code");
    assert!(shown.ui.set_value(code, "#00ff00"));
    assert_eq!(shown.values(), told(&FieldValue::Color(green)));
    // Typed, then Escape: closing commits it before the well waits again.
    shown.ui.set_focus(Some(code));
    assert!(shown.ui.restore_typed(code, "#ff0000"));
    shown.key(NamedKey::Escape);
    assert!(shown.ui.element_by_path("colors").is_none(), "it closed");
    assert_eq!(shown.values(), told(&FieldValue::Color(red)));
    assert_eq!(shown.ui.color(well), Some(red));
}

/// A menu that the program opens beside a guarded button is the button's: no agent presses its
/// items, whatever the menus opened from there.
#[test]
fn no_agent_presses_in_the_menu_of_a_guarded_button() {
    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    shown.wait();
    let mut opener = shown.it();
    for key in ["menu", "submenu"] {
        let place = Place::Beside {
            element: opener,
            side: Side::Below,
            along: Along::Start,
        };
        let layer = Layer {
            place,
            modal: false,
            dismiss: true,
        };
        let root = shown.ui.open_layer(key, layer, |s| s);
        shown.ui.build(root, 1, |children| {
            opener = children.add("keep", sized(Element::button("Keep")), |_| {});
        });
        shown.frame();
        shown.refused(&format!("{key}/keep"), AgentAction::Press);
    }
    shown.click(opener);
    assert_eq!(
        shown.values(),
        [ActionKind::Press],
        "the person's own click"
    );
}

/// Two layers placed over each other, which the next frame closes, end no walk.
#[test]
fn layers_placed_over_each_other_are_walked_once() {
    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    let at = |over| Place::At {
        over,
        point: [0.0; 2],
    };
    let [one, other] = ["one", "other"].map(|key| {
        let layer = Layer {
            place: at(shown.root),
            modal: false,
            dismiss: false,
        };
        shown.ui.open_layer(key, layer, |s| s)
    });
    shown.ui.set_layer_place(one, at(other));
    shown.ui.set_layer_place(other, at(one));
    assert!(!shown.ui.is_guarded(one));
}

/// Every control that takes a value: one given while it waits, or by an agent, changes nothing that
/// it shows, and the program is told nothing; the person's, once the wait is over, does both.
#[test]
fn no_control_shows_a_value_that_the_program_is_not_told() {
    let controls: [(&str, Element, &str); 8] = [
        (
            "a choice",
            Element::choice(["Nobody", "Everything"], 1),
            "0",
        ),
        (
            "a color well",
            Element::color_well(LinearColor::BLACK),
            "#ff0000",
        ),
        ("a slider", Element::slider(0.0, 0.0, 10.0, 1.0), "4"),
        ("a splitter", Element::splitter(true, 0.5), "0.25"),
        ("two panels", Element::split(true, 0.5), "0.25"),
        ("a field", Element::text_field("before"), "after"),
        ("a field of numbers", Element::number_field(1.0, 1.0), "2"),
        ("a secret", Element::secret_field(""), "after"),
    ];
    for (name, control, value) in controls {
        let mut shown = Shown::of(600, sized(control).guarded(1));
        let it = shown.it();
        let holds = |ui: &Ui| ui.meaning_of(it).and_then(|meaning| meaning.value);
        let before = holds(&shown.ui);
        assert!(!shown.ui.set_value(it, value), "{name}, too early");
        shown.wait();
        shown.ui.as_origin(Origin::Agent(AGENT), |ui| {
            assert!(!ui.set_value(it, value), "{name}, by an agent");
        });
        assert_eq!(holds(&shown.ui), before, "{name}");
        assert_eq!(shown.values(), [], "{name}");
        assert!(shown.ui.set_value(it, value), "{name}, the person's");
        let told = shown.values();
        // Two panels are the interface's own: the program reads their share.
        if name == "two panels" {
            assert_eq!(told, [], "{name}");
        } else {
            assert_eq!(told.len(), 2, "{name}: {told:?}");
        }
    }
}

/// The keys that move a control do nothing either while it waits.
#[test]
fn no_key_moves_a_control_that_waits() {
    let segments = |children: &mut super::Children<'_>| {
        children.add("it", Element::segments(0).guarded(1), |bar| {
            for title in ["One", "Two"] {
                bar.add(title, sized(Element::segment(title)), |_| {});
            }
        });
    };
    let mut shown = Shown::building(600, segments);
    let (bar, one) = (shown.it(), shown.at("main/it/One"));
    shown.ui.set_focus(Some(one));
    shown.key(NamedKey::ArrowRight);
    shown.ui.choose_tab(bar, 1);
    assert_eq!((shown.ui.chosen(bar), shown.values()), (Some(0), vec![]));
    shown.wait();
    shown.key(NamedKey::ArrowRight);
    let two = told(&FieldValue::Chosen(1)).to_vec();
    assert_eq!((shown.ui.chosen(bar), shown.values()), (Some(1), two));

    let slider = sized(Element::slider(0.0, 0.0, 10.0, 1.0)).guarded(1);
    let mut shown = Shown::of(600, slider);
    let it = shown.it();
    shown.ui.set_focus(Some(it));
    for (key, value) in [(NamedKey::End, 0.0), (NamedKey::ArrowRight, 0.0)] {
        shown.key(key);
        assert_eq!(shown.ui.slider_value(it), Some(value));
    }
    assert_eq!(shown.values(), []);

    let mut shown = Shown::of(600, sized(Element::split(true, 0.5)).guarded(1));
    let it = shown.it();
    shown.ui.set_focus(Some(it));
    shown.key(NamedKey::Home);
    assert_eq!(shown.ui.split_share(it), Some(0.5));
}

/// Nor do the keys of a choice open its list or choose, while it waits.
#[test]
fn no_key_opens_a_choice_that_waits_nor_chooses_in_it() {
    for (alt, named) in [
        (false, NamedKey::Enter),
        (false, NamedKey::Space),
        (false, NamedKey::F4),
        (true, NamedKey::ArrowDown),
        (false, NamedKey::ArrowUp),
        (false, NamedKey::Home),
    ] {
        let mut shown = Shown::of(600, choice());
        let it = shown.it();
        shown.ui.set_focus(Some(it));
        let mut modifiers = Modifiers::default();
        modifiers.alt = alt;
        shown.ui.modifiers(modifiers);
        shown.key(named);
        let open = shown.ui.state(it).expect("built").expanded;
        assert_eq!((open, shown.ui.chosen(it)), (false, Some(1)), "{named:?}");
        assert_eq!(shown.values(), [], "{named:?}");
        shown.wait();
        shown.key(named);
        let open = shown.ui.state(it).expect("built").expanded;
        assert!(open || shown.ui.chosen(it) == Some(0), "{named:?}, later");
    }
}

/// What the pointer drags stays where it was as its element waits again: the handle of two panels, the
/// number of a field.
#[test]
fn nothing_dragged_moves_once_its_element_waits_again() {
    let split = Element::split(true, 0.5).style(|s| s.control_size(20.0));
    for (name, element) in [
        ("two panels", split),
        ("a number", Element::number_field(1.0, 1.0)),
    ] {
        let mut shown = Shown::building(600, |children| {
            children.add("it", sized(element).guarded(1), |panels| {
                if name == "two panels" {
                    for side in ["one", "two"] {
                        panels.add(side, Element::container(), |_| {});
                    }
                }
            });
        });
        shown.wait();
        let it = shown.it();
        let holds = |ui: &Ui| (ui.split_share(it), ui.field_text(it).map(str::to_owned));
        let before = holds(&shown.ui);
        let [x, y] = shown.point_at(it);
        shown.button(ButtonState::Pressed);
        shown.ui.pointer_moved(x + 10.0, y);
        let dragged = holds(&shown.ui);
        assert_ne!(dragged, before, "{name}");
        shown.ui.guards_wait_again(TargetId::MAIN, None);
        shown.ui.pointer_moved(x + 60.0, y);
        assert_eq!(holds(&shown.ui), dragged, "{name}");
    }
}

/// A channel and a code committed in the picker of a well that waits by the time the program reads:
/// the well tells nothing, and they show its color again.
#[test]
fn a_channel_and_a_code_refused_show_the_color_again() {
    let red = LinearColor::rgb(1.0, 0.0, 0.0);
    for (path, typed, shows) in [
        ("colors/picker/#0/G", "01", "0"),
        ("colors/picker/code", "#ffff00", "#ff0000"),
    ] {
        let mut shown = Shown::of(600, sized(Element::color_well(red)).guarded(1));
        shown.wait();
        let it = shown.it();
        shown.click(it);
        shown.frame();
        let field = shown.at(path);
        assert_eq!(shown.ui.field_text(field), Some(shows), "{path}, at first");
        shown.ui.set_focus(Some(field));
        if !shown.ui.restore_typed(field, typed) {
            // Without a font, a letter comes after what the field of numbers holds.
            shown.letter('1');
        }
        assert_eq!(shown.ui.field_text(field), Some(typed), "{path}");
        shown.key(NamedKey::Enter);
        shown.ui.guards_wait_again(TargetId::MAIN, None);
        assert_eq!(shown.values(), [], "{path}");
        shown.frame();
        assert_eq!(shown.ui.field_text(field), Some(shows), "{path}");
        assert_eq!(shown.ui.color(it), Some(red), "{path}");
    }
}

/// What only the interface keeps, a fold, a tab, the share of two panels, and a text given back: the
/// program sets it at any time, an agent never where the person is asked.
#[test]
fn an_agent_sets_nothing_through_the_program_s_own_calls() {
    let mut shown = Shown::building(600, |children| {
        children.add(
            "section",
            sized(Element::section("S", true)).guarded(1),
            |_| {},
        );
        children.add("split", sized(Element::split(true, 0.5)).guarded(1), |_| {});
        children.add("tabs", Element::tab_bar(0).guarded(1), |bar| {
            for title in ["One", "Two"] {
                bar.add(title, sized(Element::tab(title)), |_| {});
            }
        });
        children.add("field", sized(Element::text_field("a")).guarded(1), |_| {});
    });
    let [section, split, tabs, field] =
        ["section", "split", "tabs", "field"].map(|name| shown.at(&format!("main/{name}")));
    let set = |ui: &mut Ui| {
        ui.set_open(section, false);
        ui.choose_tab(tabs, 1);
        [ui.set_share(split, 0.25), ui.restore_typed(field, "b")]
    };
    let holds = |ui: &Ui| {
        let open = ui.state(section).expect("built").expanded;
        let text = ui.field_text(field).map(str::to_owned);
        (open, ui.split_share(split), ui.chosen(tabs), text)
    };
    let before = holds(&shown.ui);
    let agent = Origin::Agent(AGENT);
    assert_eq!(shown.ui.as_origin(agent, set), [false; 2]);
    assert_eq!(holds(&shown.ui), before);
    // Its own, as the elements first show.
    assert_eq!(set(&mut shown.ui), [true; 2]);
    let after = (false, Some(0.25), Some(1), Some("b".to_owned()));
    assert_eq!(holds(&shown.ui), after);
}

/// What the person types in a field that waits is theirs: Enter commits nothing yet, and loses
/// nothing.
#[test]
fn a_field_that_waits_keeps_what_was_typed_for_a_later_commit() {
    let mut shown = Shown::of(600, sized(Element::text_field("")).guarded(1));
    let field = shown.it();
    shown.ui.set_focus(Some(field));
    assert!(shown.ui.restore_typed(field, "typed"));
    shown.key(NamedKey::Enter);
    assert_eq!(shown.values(), []);
    assert_eq!(shown.ui.field_text(field), Some("typed"));
    shown.wait();
    shown.key(NamedKey::Enter);
    let typed = FieldValue::Text("typed".to_owned());
    assert_eq!(shown.values(), [ActionKind::Committed(typed)]);
}

/// What an input method composes in a field that waits is kept as typed when the focus leaves it,
/// its input ended, and committed with the rest once the field takes actions.
#[test]
fn a_field_that_waits_keeps_what_was_composed_as_the_focus_leaves() {
    let mut shown = Shown::of(600, sized(Element::text_field("")).guarded(1));
    let field = shown.it();
    shown.ui.set_focus(Some(field));
    let composed = Ime::Preedit {
        text: "か".to_owned(),
        cursor: None,
    };
    assert!(shown.ui.ime(&composed));
    shown.ui.set_focus(None);
    assert_eq!(shown.values(), []);
    assert_eq!(shown.ui.field_text(field), Some("か"));
    shown.wait();
    shown.ui.set_focus(Some(field));
    // The keys are the field's again, not the input method's.
    shown.key(NamedKey::Enter);
    let kept = FieldValue::Text("か".to_owned());
    assert_eq!(shown.values(), [ActionKind::Committed(kept)]);
}

/// A drag that the program would not be told of drops nothing.
#[test]
fn nothing_guarded_is_dropped_or_dropped_on() {
    for guarded in ["source", "target"] {
        let mut shown = Shown::building(600, |children| {
            for name in ["source", "target"] {
                let mut element = sized(Element::button(name)).draggable().drop_target();
                if name == guarded {
                    element = element.guarded(1);
                }
                children.add(name, element, |_| {});
            }
        });
        shown.wait();
        let (source, target) = (shown.at("main/source"), shown.at("main/target"));
        let dropped = |ui: &mut Ui| ui.drop(source, target, 0.5);
        assert!(!shown.ui.as_origin(Origin::Agent(AGENT), dropped));
        assert_eq!(shown.values(), []);
        assert!(dropped(&mut shown.ui), "the person's");
        assert_eq!(shown.values().len(), 1);
    }
}

/// Nor does the pointer drop a source that waits again, or that asks another answer, since it was
/// pressed.
#[test]
fn a_guarded_source_that_waits_again_as_it_is_dragged_is_not_dropped() {
    let build = |children: &mut super::Children<'_>, answer: u64| {
        let source = sized(Element::button("source")).draggable().guarded(answer);
        children.add("source", source, |_| {});
        let target = sized(Element::button("target")).drop_target();
        children.add("target", target, |_| {});
    };
    for how in ["left alone", "waits again", "asks another answer"] {
        let mut shown = Shown::building(600, |children| build(children, 1));
        shown.wait();
        let [source, target] = ["main/source", "main/target"].map(|path| shown.at(path));
        shown.point_at(source);
        shown.button(ButtonState::Pressed);
        shown.point_at(target);
        shown.frame();
        match how {
            "waits again" => shown.ui.guards_wait_again(TargetId::MAIN, None),
            "asks another answer" => {
                let root = shown.root;
                shown.ui.build(root, 2, |children| build(children, 2));
                shown.frame();
                shown.wait();
                shown.point_at(target);
            }
            _ => {}
        }
        shown.button(ButtonState::Released);
        let told = usize::from(how == "left alone");
        assert_eq!(shown.values().len(), told, "{how}");
    }
}

/// A guarded element that holds another: each counts its own half second.
#[test]
fn a_guarded_element_in_another_counts_its_own_half_second_alone() {
    let build = |children: &mut super::Children<'_>, outer: u64, inner: u64| {
        let holder = Element::container().guarded(outer);
        children.add("it", holder, |children| {
            children.add("inner", sized(Element::button("In")).guarded(inner), |_| {});
            children.add("plain", sized(Element::button("Out")), |_| {});
        });
    };
    for (outer, inner, acts) in [(2, 1, "inner"), (1, 2, "plain")] {
        let mut shown = Shown::building(600, |children| build(children, 1, 1));
        shown.wait();
        let root = shown.root;
        shown
            .ui
            .build(root, 2, |children| build(children, outer, inner));
        shown.frame();
        for name in ["inner", "plain"] {
            let id = shown.at(&format!("main/it/{name}"));
            shown.press(id);
            let told = usize::from(name == acts);
            assert_eq!(shown.values().len(), told, "{name}, {outer}, {inner}");
        }
    }
}

/// A surface pressed too early reads neither the press nor its release, both taken from the host.
#[test]
fn a_surface_that_waits_reads_no_part_of_a_press() {
    let surface = sized(Element::surface(ImageKey(1))).guarded(1);
    let mut shown = Shown::of(600, surface);
    shown.ui.pointer_moved(5.0, 5.0);
    assert!(shown.button(ButtonState::Pressed));
    shown.wait();
    assert!(shown.button(ButtonState::Released));
    assert_eq!(shown.values(), []);
    let it = shown.it();
    shown.click(it);
    assert_eq!(
        shown.values().len(),
        2,
        "a press begun since, and its release"
    );
}

/// A floating panel of a guarded element's, let go while it waits, goes back to where the program
/// has it; an agent places none.
#[test]
fn a_panel_that_waits_stands_where_the_program_has_it() {
    let mut shown = Shown::of(600, sized(Element::button("Answer")).guarded(1));
    let place = |over, origin| Place::Floating {
        over,
        origin,
        size: [200.0, 100.0],
    };
    let it = shown.it();
    let layer = Layer {
        place: place(it, [100.0, 100.0]),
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
    shown.ui.act(Action {
        element: Some(root),
        kind: ActionKind::Placed {
            origin: [0.0, 0.0],
            size: [50.0, 50.0],
        },
        origin: Origin::Agent(AGENT),
    });
    assert_eq!(shown.ui.layer_place(root), Some(layer.place), "by an agent");
    // The window takes the focus as the person drags the panel: the element waits again.
    let header = shown.ui.section_header(shown.at("panel/panel"));
    let header = header.expect("a panel's bar");
    let middle = [
        header.x + header.width / 2.0,
        header.y + header.height / 2.0,
    ];
    for (waits, stands) in [(true, [100.0, 100.0]), (false, [130.0, 100.0])] {
        shown.ui.pointer_moved(middle[0], middle[1]);
        shown.button(ButtonState::Pressed);
        shown.ui.pointer_moved(middle[0] + 30.0, middle[1]);
        if waits {
            shown.ui.guards_wait_again(TargetId::MAIN, None);
        }
        shown.button(ButtonState::Released);
        assert_eq!(shown.ui.layer_place(root), Some(place(it, stands)));
        assert_eq!(shown.values().len(), usize::from(!waits));
        shown.wait();
    }
}
