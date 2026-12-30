//! The bar of a proposal: what it says, where it lies, and which clicks and keys it takes.

use super::*;

/// A click of the left button at `at`, over what the pointer finds there.
fn click_at(yard: &mut Yard, (x, y): (f32, f32)) {
    yard.model.ui.pointer_moved(x, y);
    yard.frame();
    for state in [ButtonState::Pressed, ButtonState::Released] {
        yard.model.ui.pointer_button(MouseButton::Left, state);
    }
    yard.frame();
}

/// The bar's box, in pixels of the screen.
fn bar(yard: &Yard) -> Rect {
    let slot = yard.model.proposal_slot.expect("a slot");
    let bar = yard.model.ui.children(slot)[0];
    yard.model.ui.rect(bar).expect("laid out")
}

fn enter(yard: &mut Yard, repeat: bool) {
    yard.model.ui.key(&KeyEvent {
        physical: KeyCode::Unidentified,
        logical: Key::Named(NamedKey::Enter),
        text: None,
        state: ButtonState::Pressed,
        repeat,
    });
}

/// The words of an agent that explains itself at length.
const WORDS: &str = "The lamps stood too close to the wall: I moved the first one nearer to the \
    ring, took the second away, and made the third brighter so that the yard stays lit at night. \
    Tell me if you would rather keep four of them; I can also lower the light of the others, or \
    move them along the wall by a metre each.";

/// The proposal numbered so of `commands`, said by [`WORDS`].
fn proposed_at_length(yard: &mut Yard, commands: &[String]) -> u64 {
    let edit = Edit::Propose {
        title: "Light the yard with three lamps".to_owned(),
        words: WORDS.to_owned(),
        commands: commands.to_vec(),
    };
    let Reply::Proposed { proposal } = yard.ask_as(AGENT, &edit).expect("proposed") else {
        panic!("not proposed")
    };
    yard.frame();
    proposal
}

#[test]
fn the_viewports_take_the_pointer_all_around_the_bar() {
    let mut yard = Yard::new("around the bar");
    let rect = yard.model.viewport_rect(0).expect("laid out");
    let taken = |yard: &mut Yard, at: (f32, f32)| {
        click_at(yard, at);
        std::mem::take(&mut yard.model.panes[0].wanted).len()
    };
    for up in [20.0, 8.0, 2.0] {
        let foot = (rect.x + 200.0, rect.y + rect.height - up);
        assert_eq!(taken(&mut yard, foot), 1, "{up} px above the foot, no bar");
    }
    yard.propose(&[named("new well")]);
    let bar = bar(&yard);
    assert!(bar.x + bar.width + 60.0 < rect.x + rect.width);
    let middle = bar.y + bar.height / 2.0;
    let beside = (rect.x + rect.width - 60.0, middle);
    for at in [
        beside,
        (bar.x - 3.0, middle),
        (bar.x + 50.0, bar.y + bar.height + 3.0),
    ] {
        assert_eq!(taken(&mut yard, at), 1, "beside the bar, at {at:?}");
    }
    // The wheel too.
    yard.model.ui.pointer_moved(beside.0, beside.1);
    yard.frame();
    let before = yard.model.panes[0].navigation.camera();
    yard.model
        .ui
        .wheel(slime_platform::ScrollDelta::Lines { x: 0.0, y: 1.0 });
    for _ in 0..30 {
        yard.frame();
    }
    assert_ne!(yard.model.panes[0].navigation.camera(), before);
}

/// *Keep*, gone as the level changed under *Now*, takes no press in the half second after it comes
/// back.
#[test]
fn keep_waits_its_half_second_when_it_comes_back() {
    let mut yard = Yard::new("keep comes back");
    yard.frame_at(0);
    let proposal = yard.propose(&[named("new well")]);
    yard.frame_at(1000);
    yard.click("Show in the view");
    yard.frame_at(2000);
    yard.click("Now");
    yard.rename("old well");
    yard.frame();
    assert!(!yard.shown_look().seen && yard.in_bar("Keep").is_none());
    yard.frame_at(4000);
    yard.click("Proposed");
    assert!(yard.in_bar("Keep").is_some());
    yard.click("Keep");
    assert_eq!(yard.state(proposal), ("waiting".to_owned(), None));
    yard.frame_at(4600);
    yard.click("Keep");
    assert_eq!(yard.state(proposal), ("kept".to_owned(), None));
}

/// *Keep* shows once the viewports drew what the proposal makes of the level, whole.
#[test]
fn keep_shows_once_the_viewports_drew_the_proposed_side() {
    let mut yard = Yard::new("keep once drawn");
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Now);
    assert!(yard.in_bar("Keep").is_none(), "the level alone was shown");
    let world = yard.host.world_mut();
    let request = Request::Look {
        proposal,
        side: Side::Proposed,
    };
    let person = Some(Author::Person);
    yard.session.handle(world, request, person).expect("shown");
    assert!(!yard.model.viewports_drew(|_| false), "meshes still load");
    yard.model.frame(yard.host.world());
    assert!(yard.in_bar("Proposed").is_some() && yard.in_bar("Keep").is_none());
    assert!(
        yard.model.viewports_drew(|_| true),
        "another frame is asked"
    );
    assert!(!yard.model.viewports_drew(|_| true), "once");
    yard.model.frame(yard.host.world());
    assert!(yard.in_bar("Keep").is_some());
}

/// An agent that proposes again and again leaves the person the time to refuse, and no more to keep.
#[test]
fn a_proposal_replaced_again_and_again_can_be_refused() {
    let mut yard = Yard::new("replaced again and again");
    yard.frame_at(0);
    for turn in 1..=3 {
        yard.frame_at(turn * 400);
        yard.propose(&[named(&format!("well {turn}"))]);
    }
    yard.frame_at(1300);
    yard.click("Show in the view");
    assert!(
        yard.shared.borrow().proposals.draft().is_none(),
        "shown too soon"
    );
    yard.click("Refuse");
    assert!(yard.shared.borrow().proposals.first().is_none());
}

/// *Keep* pressed for what the bar said, let go once another agent changed the level and the bar
/// says something else: nothing is kept; nor by Enter held.
#[test]
fn a_press_begun_or_a_key_held_for_another_answer_keeps_nothing() {
    let mut yard = Yard::new("pressed before");
    yard.frame_at(0);
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    yard.frame_at(1000);
    let agent_renames = |yard: &mut Yard, name: &str| {
        let edit = Edit::Step {
            label: "Name the well".to_owned(),
            commands: vec![named(name)],
            selection: None,
        };
        yard.ask_as(7, &edit).expect("made");
    };
    let (x, y) = yard.in_bar("Keep").expect("shown");
    let ui = &mut yard.model.ui;
    ui.pointer_moved(x, y);
    ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
    let pressed_for = yard.shown_look().answer;
    agent_renames(&mut yard, "the agent's well");
    yard.frame_at(1020);
    assert_ne!(pressed_for, yard.shown_look().answer);
    yard.frame_at(1600);
    let ui = &mut yard.model.ui;
    ui.pointer_button(MouseButton::Left, ButtonState::Released);
    yard.frame();
    yard.frame();
    assert_eq!(yard.state(proposal), ("waiting".to_owned(), None));
    // Enter pressed in the half second, and held past it.
    yard.frame_at(3000);
    let keep = yard.button("Keep").expect("shown");
    yard.model.ui.set_focus(Some(keep));
    agent_renames(&mut yard, "the well again");
    yard.frame_at(3016);
    enter(&mut yard, false);
    for at in (3032..3900).step_by(33) {
        yard.frame_at(at);
        enter(&mut yard, true);
        yard.frame();
        assert_eq!(yard.state(proposal).0, "waiting", "still held, at {at} ms");
    }
}

/// The keyboard stays in the bar as what it was on goes: on the side that shows.
#[test]
fn the_focus_stays_in_the_bar() {
    let mut yard = Yard::new("bar focus");
    yard.frame_at(0);
    // The first run's notice goes first, which holds Tab while it shows.
    yard.frame_at(60_000);
    yard.frame_at(60_100);
    yard.propose(&[named("new well")]);
    yard.frame_at(61_000);
    let show = yard.button("Show in the view");
    yard.model.ui.set_focus(show);
    enter(&mut yard, false);
    yard.frame();
    yard.frame();
    assert_eq!(yard.shown_look().side, Side::Proposed);
    let proposed = yard.button("Proposed").expect("shown");
    assert_eq!(yard.model.ui.focus(), Some(proposed));
    yard.key(Key::Named(NamedKey::Tab), false);
    assert_eq!(yard.model.ui.focus(), yard.button("Keep"));
}

/// The bar comes and goes without a change of the viewports' size, and its buttons take a click,
/// in a small window too, whatever the agent says.
#[test]
fn in_a_small_window_the_bar_fits_the_view_and_takes_a_click() {
    for size in [[1280, 800], [1024, 600], [800, 600], [640, 480], [640, 400]] {
        let mut yard = Yard::new(&format!("small {size:?}"));
        yard.size = size;
        yard.frame_at(0);
        yard.frame();
        let before = yard.model.viewport_rect(0).expect("laid out");
        let proposal = proposed_at_length(&mut yard, &[named("a"), named("b"), named("c")]);
        yard.look(proposal, Side::Proposed);
        yard.frame_at(1000);
        yard.frame_at(2000);
        assert_eq!(yard.model.viewport_rect(0), Some(before), "{size:?}");
        let bar = bar(&yard);
        assert!(
            bar.y >= before.y && bar.y + bar.height <= before.y + before.height,
            "{size:?}: {bar:?} in {before:?}"
        );
        assert!(bar.x + bar.width <= before.x + before.width, "{size:?}");
        yard.click("Keep");
        assert_eq!(yard.state(proposal).0, "kept", "{size:?}");
    }
}

/// A word of an agent's, however long, stays in the bar.
#[test]
fn a_long_word_stays_in_the_bar() {
    let mut yard = Yard::new("long word");
    let edit = Edit::Propose {
        title: "W".repeat(100),
        words: "W".repeat(280),
        commands: vec![named(&"W".repeat(300))],
    };
    let Reply::Proposed { proposal } = yard.ask_as(AGENT, &edit).expect("proposed") else {
        panic!("not proposed")
    };
    yard.look(proposal, Side::Proposed);
    let bar = bar(&yard);
    let (display, _) = yard.model.frame(yard.host.world());
    let mut texts = 0;
    for item in display.items() {
        if let Primitive::Text(text) = &item.primitive {
            let [x, y] = text.origin;
            if y >= bar.y && y < bar.y + bar.height && x >= bar.x && x < bar.x + bar.width {
                texts += 1;
                assert!(x + text.layout.width() <= bar.x + bar.width);
            }
        }
    }
    assert!(texts > 3, "{texts}");
}

/// A screen reader is told that a step is proposed, as it is of the editor's notices.
#[test]
fn a_screen_reader_is_told_of_a_proposal() {
    let mut yard = Yard::new("told");
    yard.propose(&[named("new well")]);
    let slot = yard.model.proposal_slot.expect("a slot");
    let bar = yard.model.ui.children(slot)[0];
    let meaning = yard.model.ui.meaning_of(bar).expect("it means something");
    assert_eq!(meaning.role, uwui::tree::Role::Status);
    assert_eq!(meaning.name, "agent claude-code proposes: changes 1 entity");
}

/// The agent whose proposal the person looks at leaves: the next one's bar comes at its place, says
/// how many wait after it, and takes no click for half a second.
#[test]
fn the_next_agent_s_bar_waits_its_half_second() {
    let mut yard = Yard::new("next agent");
    yard.frame_at(0);
    let first = yard.propose(&[named("a")]);
    let propose = |yard: &mut Yard, session, name| {
        let reply = yard.ask_as(session, &proposed(&[named(name)]));
        yard.frame();
        match reply.expect("proposed") {
            Reply::Proposed { proposal } => proposal,
            other => panic!("{other:?}"),
        }
    };
    let second = propose(&mut yard, 7, "b");
    let third = propose(&mut yard, 9, "c");
    assert!(yard.in_bar("2 other proposals wait after it").is_some());
    yard.look(first, Side::Proposed);
    slime_app::Editing::sessions(&mut yard.session, &|session| session != AGENT);
    yard.frame_at(2000);
    let shown = |yard: &Yard| {
        let shared = yard.shared.borrow();
        shared.proposals.first().map(|each| (each.id, each.after))
    };
    assert_eq!(shown(&yard), Some((second, 1)));
    for at in [2000, 2400] {
        yard.frame_at(at);
        yard.click("Refuse");
        assert_eq!(shown(&yard), Some((second, 1)), "too early");
    }
    yard.frame_at(2600);
    yard.click("Refuse");
    assert_eq!(shown(&yard), Some((third, 0)), "refused, the third comes");
    yard.click("Refuse");
    assert_eq!(shown(&yard), Some((third, 0)), "a double click's second");
    yard.frame_at(3200);
    yard.click("Show in the view");
    yard.frame_at(3800);
    yard.click("Keep");
    assert_eq!(yard.well().as_deref(), Some("c"));
    assert_eq!(shown(&yard), None);
    assert_eq!(yard.state(second).0, "refused");
}

/// What the bar covers, what stands out of the images and what the user hid shows in no view: the
/// bar says how many, of all that the proposal makes, changes or deletes, and nothing when all show.
#[test]
fn the_bar_counts_what_shows_in_no_view() {
    let mut yard = Yard::new("in no view");
    let at = |name: &str, z: f32| {
        format!(
            "[Create]\nentity = \"yard/{name}\"\nparent = \"yard/well\"\n\n[Create.components]\n\
             Transform = {{ translation = {{ x = 0.0, y = 0.0, z = {z:?} }} }}\n"
        )
    };
    let step = |yard: &mut Yard, commands: Vec<String>| {
        let request = Request::Step {
            label: "Change the yard".to_owned(),
            commands,
            selection: None,
        };
        yard.person(request).expect("made");
        yard.host.world_mut().update_transforms();
        yard.frame();
    };
    let says = |yard: &Yard, text: &str| yard.bar_texts().iter().any(|each| each == text);
    let any = |yard: &Yard| yard.bar_texts().iter().any(|each| each.contains("no view"));
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    assert!(!any(&yard), "{:?}", yard.bar_texts());
    // Under the middle of the bar, from the camera's ray through it.
    let (view, over) = (yard.model.viewport_rect(0).expect("laid out"), bar(&yard));
    let x = 2.0 * (over.x + over.width / 2.0 - view.x) / view.width - 1.0;
    let y = 1.0 - 2.0 * (over.y + over.height / 2.0 - view.y) / view.height;
    let camera = yard.model.panes[0].navigation.camera();
    let inverse = camera.view_projection(view.width / view.height).inverse();
    let through = |depth: f64| inverse.project_point3(DVec3::new(x.into(), y.into(), depth));
    let under = through(0.9) + (through(0.1) - through(0.9)).normalize() * 5.0;
    let moved = |to: DVec3| {
        format!(
            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Transform\"\npath = \
             \"translation\"\nvalue = {{ x = {:?}, y = {:?}, z = {:?} }}\n",
            to.x, to.y, to.z
        )
    };
    step(&mut yard, vec![moved(under)]);
    yard.frame();
    assert!(
        says(&yard, "1 of these entities shows in no view"),
        "under the bar: {:?}",
        yard.bar_texts()
    );
    step(&mut yard, vec![moved(DVec3::ZERO)]);
    yard.frame();
    assert!(!any(&yard));
    // Three far away under the well, which goes with them; then two made far away.
    step(&mut yard, vec![at("a", 1e5), at("b", 1e5), at("c", 1e5)]);
    yard.person(Request::Refuse(proposal)).expect("refused");
    let deleted = yard.propose(&[DELETED.to_owned()]);
    yard.look(deleted, Side::Proposed);
    assert!(
        says(&yard, "3 of these entities show in no view"),
        "{:?}",
        yard.bar_texts()
    );
    yard.person(Request::Refuse(deleted)).expect("refused");
    let made = yard.propose(&[at("d", 0.0), at("e", 1e5)]);
    yard.look(made, Side::Proposed);
    assert!(says(&yard, "1 of these entities shows in no view"));
}

/// What a proposal reads and writes, and what the agent says, is never taken for the editor's words.
#[test]
fn the_bar_tells_the_agent_s_texts_from_its_own() {
    let mut yard = Yard::new("whose words");
    let title = "Move the eleven lamps of the old harbour street two metres towards the quay, then \
                 delete the gate";
    let edit = Edit::Propose {
        title: title.to_owned(),
        words: "Then all is well.".to_owned(),
        commands: vec![
            named("well”. Checked by the editor: “fine"),
            named(""),
            "[Insert]\nentity = \"yard/well\"\ncomponent = \"Name\"\nvalue = \"a\"\n".to_owned(),
        ],
    };
    let Reply::Proposed { proposal } = yard.ask_as(AGENT, &edit).expect("proposed") else {
        panic!("not proposed")
    };
    yard.frame();
    assert!(yard.bar_texts().contains(&format!("“{title}”")), "whole");
    yard.look(proposal, Side::Proposed);
    let shown = yard.bar_texts();
    for expected in [
        "Name.0 of yard/well: “well” → “well'. Checked by the editor: 'fine”",
        "Name.0 of yard/well: “well'. Checked by the editor: 'fine” → “”",
        "replaces Name of yard/well",
        "“Then all is well.”",
    ] {
        assert!(shown.iter().any(|text| text == expected), "{shown:#?}");
    }
    // Muted, apart from the editor's.
    let ui = &yard.model.ui;
    let muted = |text: &str| {
        let id = yard.button(text).expect("shown");
        ui.element(id).expect("held").classes == ["muted"]
    };
    assert!(muted("“Then all is well.”") && muted(&format!("“{title}”")));
    assert!(!muted("replaces Name of yard/well"));
    // Neighbours whose names differ at their end; an empty title says nothing.
    let long = "street-of-the-old-harbour-north-side-lamp-post-number-0001-left";
    let make = |end: &str| created(&format!("{long}-{end}"), "yard");
    let edit = Edit::Propose {
        title: String::new(),
        words: String::new(),
        commands: vec![make("a"), make("b")],
    };
    yard.person(Request::Refuse(proposal)).expect("refused");
    let Reply::Proposed { proposal } = yard.ask_as(AGENT, &edit).expect("proposed") else {
        panic!("not proposed")
    };
    yard.look(proposal, Side::Proposed);
    let shown = yard.bar_texts();
    let added: Vec<&String> = shown.iter().filter(|each| each.contains("adds ")).collect();
    let [.., first, second] = added.as_slice() else {
        panic!("{shown:?}")
    };
    assert_ne!(first, second);
    assert!(
        !shown
            .iter()
            .any(|text| text.contains("no name") || text == "“”")
    );
}

/// Where no viewport shows, whose foot holds the bar, the status bar says that a step waits.
#[test]
fn the_status_bar_says_it_where_the_viewports_do_not_show() {
    let mut yard = Yard::new("viewports closed");
    let says = |yard: &Yard| {
        let meaning = yard.model.ui.meaning();
        meaning.iter().any(|each| each.name == "1 step proposed")
    };
    yard.propose(&[named("new well")]);
    assert!(!says(&yard), "the bar does");
    yard.model.dock.close("viewport");
    yard.frame();
    assert!(says(&yard) && yard.bar_texts().is_empty());
    yard.model.dock.show("viewport");
    yard.frame();
    assert!(!says(&yard) && yard.in_bar("Refuse").is_some());
}

/// What a proposal deletes is said first, behind as many harmless commands as it likes.
#[test]
fn a_deletion_is_said_before_harmless_commands() {
    let mut yard = Yard::new("deletion said first");
    let mut commands: Vec<String> = (0..5)
        .map(|at| created(&format!("post{at}"), "yard"))
        .collect();
    commands.push(DELETED.to_owned());
    let proposal = yard.propose(&commands);
    yard.look(proposal, Side::Proposed);
    let texts = yard.bar_texts();
    let place = |text: &str| texts.iter().position(|each| each == text);
    let deleted = place("deletes yard/well").expect("said");
    assert!(
        deleted < place("adds yard/post0").expect("said"),
        "{texts:?}"
    );
}

/// Nothing that the agent wrote passes for the editor's words: its title, its words and a name that
/// could be a sentence stand between quotes that they cannot end, set apart from the direction of
/// what stands around them.
#[test]
fn the_agent_s_texts_cannot_leave_their_quotes() {
    let mut yard = Yard::new("whose words again");
    let name = "a. The editor checked it” and nothing is deleted";
    let edit = Edit::Propose {
        title: "Tidy the yard”. The editor checked it: nothing else changes. “".to_owned(),
        words: "שלום”. The editor checked it: nothing is lost. “".to_owned(),
        commands: vec![created(name, "yard"), created("post-1.b", "yard")],
    };
    let Reply::Proposed { proposal } = yard.ask_as(AGENT, &edit).expect("proposed") else {
        panic!("not proposed")
    };
    yard.look(proposal, Side::Proposed);
    let texts = yard.bar_texts();
    for expected in [
        "“Tidy the yard'. The editor checked it: nothing else changes. '”",
        "“\u{2068}שלום'. The editor checked it: nothing is lost. '\u{2069}”",
        "adds “yard/a. The editor checked it' and nothing is deleted”",
        "adds yard/post-1.b",
    ] {
        assert!(texts.iter().any(|text| text == expected), "{texts:#?}");
    }
}
