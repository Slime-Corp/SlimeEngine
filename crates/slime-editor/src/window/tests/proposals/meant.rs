//! A click or a key meant for something else keeps no proposal.

use super::*;
use crate::shared::Notice;

/// Opens the look of a new proposal of `yard`, whose bar takes a press from here, 62 s after its
/// first frame: past the notice of a first run.
fn settled(yard: &mut Yard) -> u64 {
    yard.frame_at(0);
    yard.frame_at(60_000);
    yard.frame_at(60_100);
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    yard.frame_at(61_000);
    yard.frame_at(62_000);
    proposal
}

fn enter(yard: &mut Yard) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        yard.model.ui.key(&KeyEvent {
            physical: KeyCode::Unidentified,
            logical: Key::Named(NamedKey::Enter),
            text: None,
            state,
            repeat: false,
        });
    }
}

/// A click at `at`, without a frame since what lies there changed.
fn click_at(yard: &mut Yard, (x, y): (f32, f32)) {
    yard.model.ui.pointer_moved(x, y);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        yard.model.ui.pointer_button(MouseButton::Left, state);
    }
    yard.frame();
    yard.frame();
}

/// Notices over *Keep* go by themselves as the person clicks the mark that closes them.
#[test]
fn a_notice_that_goes_from_over_keep_leaves_it_waiting() {
    let mut yard = Yard::new("notice over keep");
    yard.size = [480, 640];
    for panel in ["hierarchy", "components", "history", "console"] {
        assert!(yard.model.dock.close(panel));
    }
    let proposal = settled(&mut yard);
    let at = yard.in_bar("Keep").expect("shown");
    let there = |yard: &Yard| yard.model.ui.element_at(TargetId::MAIN, at.0, at.1);
    let keep = there(&yard);
    for _ in 0..2 {
        let text = "agent claude-code left: what it proposed went with it, and nothing changed";
        yard.shared.borrow_mut().notices.push(Notice {
            failure: false,
            text: text.to_owned(),
        });
    }
    yard.frame_at(63_000);
    yard.frame_at(63_016);
    assert_ne!(there(&yard), keep, "the notices lie over it");
    yard.frame_at(68_100);
    assert_eq!(there(&yard), keep, "their time ended");
    click_at(&mut yard, at);
    assert_eq!(yard.state(proposal).0, "waiting");
    yard.frame_at(68_700);
    click_at(&mut yard, at);
    assert_eq!(yard.state(proposal).0, "kept", "half a second after");
}

/// The palette, opened from *Keep*, gives it the focus back as Enter chooses an operation.
#[test]
fn a_second_enter_in_the_palette_keeps_nothing() {
    let mut yard = Yard::new("enter twice");
    let proposal = settled(&mut yard);
    let keep = yard.button("Keep").expect("shown");
    yard.model.ui.set_focus(Some(keep));
    yard.person(Request::run("view.palette", &[]))
        .expect("open");
    yard.frame_at(63_000);
    assert!(yard.model.ui.palette_open());
    for letter in ["w", "i", "r", "e"] {
        yard.key(Key::Character(letter.into()), false);
    }
    yard.frame_at(64_000);
    enter(&mut yard);
    yard.frame_at(64_016);
    assert!(!yard.model.ui.palette_open());
    assert_eq!(yard.model.ui.focus(), Some(keep));
    assert_eq!(yard.state(proposal).0, "waiting");
    yard.frame_at(64_100);
    enter(&mut yard);
    yard.frame();
    yard.frame();
    assert_eq!(
        yard.state(proposal).0,
        "waiting",
        "a second Enter, 84 ms later"
    );
}

/// A click beside an open menu closes it, and nothing else, were it on *Keep*.
#[test]
fn a_click_that_closes_a_menu_keeps_nothing() {
    let mut yard = Yard::new("closes a menu");
    let proposal = settled(&mut yard);
    let menu = yard.model.bar[0].0;
    let rect = yard.model.ui.rect(menu).expect("laid out");
    click_at(&mut yard, (rect.x + 4.0, rect.y + 4.0));
    yard.frame_at(63_000);
    assert!(!yard.model.items.is_empty(), "the menu is open");
    let at = yard.in_bar("Keep").expect("shown");
    click_at(&mut yard, at);
    assert!(yard.model.items.is_empty(), "the click closed it");
    assert_eq!(yard.state(proposal).0, "waiting");
}

/// Enter meant for *Keep*, as the level comes to refuse the proposal, does not refuse it either.
#[test]
fn enter_meant_for_keep_refuses_nothing() {
    let mut yard = Yard::new("enter refuses");
    let proposal = settled(&mut yard);
    let keep = yard.button("Keep").expect("shown");
    yard.model.ui.set_focus(Some(keep));
    yard.agent_steps(DELETED.to_owned());
    yard.frame_at(62_016);
    assert!(yard.shown_look().refused.is_some());
    enter(&mut yard);
    yard.frame();
    yard.frame();
    assert_eq!(yard.state(proposal).0, "waiting");
}

/// A side pressed too early changes neither what the bar shows nor the look.
#[test]
fn a_side_pressed_too_early_changes_nothing() {
    let mut yard = Yard::new("side too early");
    yard.frame_at(0);
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    let chosen = |yard: &Yard| {
        let id = yard.button("Proposed").expect("shown");
        yard.model.ui.state(id).expect("there").selected
    };
    yard.frame_at(200);
    yard.click("Now");
    assert!(chosen(&yard) && yard.shown_look().side == Side::Proposed);
    yard.frame_at(1000);
    yard.click("Now");
    assert!(!chosen(&yard) && yard.shown_look().side == Side::Now);
}

/// *Keep* comes long after the sides, the meshes having loaded late: it waits its own half second.
#[test]
fn keep_that_comes_late_waits() {
    let mut yard = Yard::new("keep comes late");
    yard.frame_at(0);
    let proposal = yard.propose(&[named("new well")]);
    let request = Request::Look {
        proposal,
        side: Side::Proposed,
    };
    let world = yard.host.world_mut();
    yard.session
        .handle(world, request, Some(Author::Person))
        .expect("shown");
    let at = |yard: &mut Yard, milliseconds: u64, whole: bool| {
        let at = uwui::time::Instant::from_nanos(1_000_000 * (1 + milliseconds));
        let shown = uwui::time::FrameShown::simulated(at);
        yard.model.ui.set_frame_shown(TargetId::MAIN, shown);
        yard.host
            .frame(&mut yard.session, std::time::Duration::from_millis(16));
        yard.model.act(yard.host.world(), who);
        yard.model.frame(yard.host.world());
        yard.model.viewports_drew(|_| whole);
    };
    for milliseconds in (0..3000).step_by(100) {
        at(&mut yard, milliseconds, false);
        assert!(yard.in_bar("Keep").is_none());
    }
    at(&mut yard, 3000, true);
    at(&mut yard, 3016, true);
    let (x, y) = yard.in_bar("Keep").expect("the meshes came");
    yard.model.ui.pointer_moved(x, y);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        yard.model.ui.pointer_button(MouseButton::Left, state);
    }
    at(&mut yard, 3032, true);
    at(&mut yard, 3048, true);
    assert_eq!(yard.state(proposal).0, "waiting");
}

/// Nothing asks for a frame once the bar takes a press.
#[test]
fn a_bar_at_rest_asks_for_no_frame() {
    let mut yard = Yard::new("frames at rest");
    settled(&mut yard);
    for at in [62_016, 62_032] {
        yard.frame_at(at);
    }
    assert!(!yard.model.ui.needs_frame(TargetId::MAIN));
    assert_eq!(yard.shared.borrow().proposals.due(), None);
    assert!(!yard.model.viewports_drew(|_| true));
}
