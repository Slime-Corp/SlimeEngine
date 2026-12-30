//! The person's look at a proposal: what it says of the level that changes, what it marks, what it
//! costs, and what goes with it.

use super::*;

/// The command that puts the well at `x` metres.
fn moved(x: f32) -> String {
    format!(
        "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Transform\"\npath = \
         \"translation\"\nvalue = {{ x = {x:?}, y = 0.0, z = 0.0 }}\n"
    )
}

impl Yard {
    /// The person's step of `commands`.
    fn step(&mut self, commands: &[String]) {
        self.person(Request::Step {
            label: "Change the yard".to_owned(),
            commands: commands.to_vec(),
            selection: None,
        })
        .expect("made");
    }

    /// The person runs the operation `name`.
    fn run(&mut self, name: &str) {
        self.person(Request::run(name, &[]))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }

    fn entity(&self, id: &str) -> Option<Entity> {
        self.host.world().find(&id.parse().expect("an identity"))
    }
}

/// What changed of all that a proposal deletes is said, and the answer to the old look keeps
/// nothing: neither a value nor an entity in another's place goes unseen.
#[test]
fn a_change_of_what_is_deleted_is_said_and_asks_again() {
    let mut yard = Yard::new("deleted changes");
    yard.step(&[created("bolt", "yard/well")]);
    let proposal = yard.propose(&[DELETED.to_owned()]);
    yard.look(proposal, Side::Proposed);
    let texts = yard.bar_texts();
    assert!(
        texts.contains(&"deletes yard/well and 1 under it".to_owned()),
        "{texts:?}"
    );
    let mut answer = yard.shown_look().answer;
    let changes = [
        vec![named("the well of the whole village")],
        vec![
            "[Delete]\nentity = \"yard/bolt\"\n".to_owned(),
            created("rope", "yard/well"),
        ],
        vec![created("bucket", "yard/well")],
    ];
    for change in &changes {
        yard.step(change);
        let texts = yard.bar_texts();
        let said = |text: &String| {
            text.starts_with("yard/well") && text.contains("changed")
                || text.starts_with("yard/well: 2 entities")
        };
        assert!(texts.iter().any(said), "{texts:?}");
        let keep = Request::Keep { proposal, answer };
        assert!(yard.person(keep).is_err(), "{change:?}");
        let next = yard.shown_look().answer;
        assert_ne!(next, answer);
        answer = next;
    }
    assert!(yard.entity("yard/bucket").is_some());
}

/// Each change of what the proposal replaces asks again, that of a place, whose values the bar does
/// not write, too; and so does a parent moved, which moves what the proposal makes under it.
#[test]
fn each_change_of_what_the_view_showed_asks_again() {
    let mut yard = Yard::new("asks again");
    let mut answers = Vec::new();
    let proposal = yard.propose(&[moved(5.0)]);
    yard.look(proposal, Side::Proposed);
    answers.push(yard.shown_look().answer);
    for x in [1.0, 2.0] {
        yard.step(&[moved(x)]);
        answers.push(yard.shown_look().answer);
    }
    assert!(
        answers.windows(2).all(|pair| pair[0] != pair[1]),
        "{answers:?}"
    );
    yard.person(Request::Refuse(proposal)).expect("refused");
    let made = "[Create]\nentity = \"yard/bolt\"\nparent = \"yard/well\"\n\n[Create.components]\n\
                Transform = {}\n";
    let proposal = yard.propose(&[made.to_owned()]);
    yard.look(proposal, Side::Proposed);
    let before = yard.shown_look().answer;
    yard.step(&[moved(9.0)]);
    assert_ne!(yard.shown_look().answer, before, "it stands elsewhere");
    let before = yard.shown_look();
    yard.step(&[created("gate", "yard")]);
    assert_eq!(yard.shown_look(), before, "nothing of what it touches");
}

/// At rest, a look makes no copy; a level that changes again and again is followed for a tenth of
/// the editor's time, and shown as it is once it rests; an answer always follows it first.
#[test]
fn a_look_leaves_the_editor_its_time() {
    let mut yard = Yard::new("look rests");
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    let first = yard.model.drawn().expect("drawn");
    let revision = yard.shared.borrow().revision;
    for _ in 0..30 {
        yard.frame();
    }
    assert!(Rc::ptr_eq(&first, &yard.model.drawn().expect("drawn")));
    assert_eq!(yard.shared.borrow().revision, revision);
    // A rest that no machine makes short.
    yard.session.check_proposals_within(Duration::MAX, u32::MAX);
    yard.rename("some well");
    let first = yard.model.drawn().expect("drawn");
    let answer = yard.shown_look().answer;
    yard.rename("old well");
    yard.frame();
    assert!(Rc::ptr_eq(&first, &yard.model.drawn().expect("drawn")));
    assert!(
        yard.shared.borrow().proposals.due().is_some(),
        "a frame asked"
    );
    let keep = Request::Keep { proposal, answer };
    assert!(yard.person(keep).is_err(), "the level is not what was seen");
    assert_eq!(yard.well().as_deref(), Some("old well"));
    assert_ne!(yard.shown_look().answer, answer);
    // Without a rest, or once it ended.
    yard.session.check_proposals_within(Duration::MAX, 0);
    yard.rename("older well");
    yard.look(proposal, Side::Proposed);
    yard.frame();
    assert!(yard.shared.borrow().proposals.due().is_none());
    let moved = "Name.0 of yard/well: “well” when proposed, “older well” now";
    assert!(yard.in_bar(moved).is_some(), "{:?}", yard.bar_texts());
}

/// A check that took long is followed by a rest of the proposals, never of the edits.
#[test]
fn proposals_rest_after_a_check_and_edits_do_not() {
    let mut yard = Yard::new("proposals rest");
    assert_eq!(Editing::proposals_wait(&yard.session), None);
    yard.session.check_proposals_within(Duration::MAX, 9);
    let before = Instant::now();
    yard.propose(&[named("a")]);
    let rests = Editing::proposals_wait(&yard.session).expect("a rest");
    assert!(rests > before);
    assert!(!Editing::edits_wait(&yard.session));
}

/// During a gesture the level shows, and an answer keeps nothing.
#[test]
fn a_gesture_open_keeps_nothing() {
    let mut yard = Yard::new("gesture");
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    let answer = yard.shown_look().answer;
    let command = Command::read(
        &named("dragged"),
        yard.host.world(),
        &mut slime_world::SceneLibrary::new(),
    )
    .expect("a command");
    yard.person(Request::Gesture(vec![command])).expect("begun");
    assert!(yard.model.drawn().is_none());
    assert!(yard.person(Request::Keep { proposal, answer }).is_err());
    yard.person(Request::EndGesture("Drag".to_owned()))
        .expect("ended");
    assert_eq!(yard.state(proposal), ("waiting".to_owned(), None));
    assert_ne!(yard.shown_look().answer, answer);
}

/// Every entity of the level that a proposal deletes is marked there, under one that it makes too;
/// what is selected stays outlined on both sides, which the editing keys act on, without handles on
/// the proposed one.
#[test]
fn a_look_marks_what_it_touches_and_keeps_the_selection_outlined() {
    let mut yard = Yard::new("look marks");
    yard.person(Request::Step {
        label: "Make a gate".to_owned(),
        commands: vec![created("gate", "yard")],
        selection: Some(vec!["yard/gate".parse().expect("an identity")]),
    })
    .expect("made");
    let gate = yard.entity("yard/gate").expect("the gate");
    let well = yard.entity("yard/well").expect("the well");
    let proposal = yard.propose(&[
        created("box", "yard"),
        "[Reparent]\nentity = \"yard/well\"\nparent = \"yard/box\"\n".to_owned(),
        "[Delete]\nentity = \"yard/box\"\n".to_owned(),
        created("post", "yard"),
    ]);
    let texts = yard.bar_texts();
    assert!(texts[0].contains("deletes 1 entity"), "{texts:?}");
    let marks = |yard: &Yard| yard.model.marks(0, yard.host.world(), 1.0);
    assert!(marks(&yard).proposed.is_empty());
    yard.look(proposal, Side::Now);
    let now = marks(&yard);
    assert_eq!((now.selection, now.proposed), (vec![gate], vec![well]));
    yard.look(proposal, Side::Proposed);
    let draft = yard.model.drawn().expect("drawn");
    let post = draft.world.find(&"yard/post".parse().expect("an identity"));
    let after = marks(&yard);
    assert_eq!(after.selection, [gate]);
    assert_eq!(after.proposed, [post.expect("made")]);
    assert!(after.handles.is_none());
    // A click on what the proposal makes leaves the selection alone; one beside everything does
    // not; and the level's own is found under its own number.
    let world = yard.host.world();
    let post = after.proposed[0];
    let of = |found: Vec<Entity>| of_the_level(world, Some(&draft), found);
    assert_eq!(of(vec![post]), None);
    assert_eq!(of(Vec::new()), Some(Vec::new()));
    assert_eq!(of(vec![post, gate]), Some(vec![gate]));
    assert_eq!(of_the_level(world, None, vec![gate]), Some(vec![gate]));
    // Another entity of the level under the number of what the proposal made.
    let world = yard.host.world_mut();
    let mut other = world.spawn();
    while other != post {
        world.despawn(other);
        other = world.spawn();
    }
    assert_eq!(
        of_the_level(yard.host.world(), Some(&draft), vec![post]),
        None
    );
}

/// A proposal that changes what the person just made lives through a save, an undo and a redo.
#[test]
fn a_proposal_lives_through_a_save_an_undo_and_a_redo() {
    let mut yard = Yard::new("save undo redo");
    let insert = "[Insert]\nentity = \"yard/bolt\"\ncomponent = \"Name\"\nvalue = \"bolt\"\n";
    yard.step(&[created("bolt", "yard"), insert.to_owned()]);
    let proposal = yard.propose(&[named("the bolt").replace("yard/well", "yard/bolt")]);
    yard.run("file.save");
    yard.look(proposal, Side::Proposed);
    let shown = yard.shown_look();
    assert!(shown.refused.is_none(), "{shown:?}");
    yard.run("file.save");
    assert_eq!(yard.shown_look(), shown, "a save changes nothing of it");
    yard.run("edit.undo");
    let undone = yard.shown_look();
    let why = undone.refused.expect("the bolt is gone");
    assert!(why.starts_with("its change 1: "), "{why}");
    let answer = undone.answer;
    assert!(yard.person(Request::Keep { proposal, answer }).is_err());
    yard.run("edit.redo");
    let again = yard.shown_look();
    assert!(again.refused.is_none() && again.answer > undone.answer);
    let answer = again.answer;
    yard.person(Request::Keep { proposal, answer })
        .expect("kept");
    assert_eq!(yard.state(proposal), ("kept".to_owned(), None));
}

/// Malformed and hostile commands of an agent that only looks are refused, never a crash.
#[test]
fn hostile_commands_never_crash_the_editor() {
    let mut yard = Yard::new("hostile");
    let deep = 20_000;
    let value = |value: &str| {
        format!(
            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \
             {value}\n"
        )
    };
    let hostile = [
        value(&format!("{}1{}", "[".repeat(deep), "]".repeat(deep))),
        value(&format!("{}1{}", "{a=".repeat(deep), "}".repeat(deep))),
        value(&format!("{{ {}a = 1 }}", "a.".repeat(deep))),
        format!("{}a = 1\n", "a.".repeat(deep)),
        format!("[Create{}]\n", ".a".repeat(deep)),
        format!("[[Create{}]]\n", ".a".repeat(deep)),
        named("x").replace("\"0\"", &format!("\"{}\"", "0.".repeat(deep))),
        created(&format!("a{}", "/a".repeat(deep)), "yard"),
        "[Reparent]\nentity = \"yard/well\"\nparent = \"yard/well\"\n".to_owned(),
        "[Reparent]\nentity = \"yard/well\"\n".to_owned(),
        moved(0.0).replace("x = 0.0", "x = nan"),
        "[Remove]\nentity = \"yard\"\ncomponent = \"Transform\"\n".to_owned(),
        "[Restore]\n".to_owned(),
        " ".repeat(200_000),
    ];
    for (at, command) in hostile.into_iter().enumerate() {
        // Refused or not, whatever it is: the editor goes on, and shows it.
        if let Ok(Reply::Proposed { proposal }) = yard.ask_as(AGENT, &proposed(&[command])) {
            yard.look(proposal, Side::Proposed);
            yard.person(Request::Refuse(proposal)).expect("refused");
        }
        yard.frame();
        assert_eq!(yard.well().as_deref(), Some("well"), "command {at}");
    }
    // As many entities as commands, each under the one before.
    let nested: Vec<String> = (0..MAX_COMMANDS)
        .map(|at| match at {
            0 => created("n0", "yard"),
            at => created(&format!("n{at}"), &format!("yard/n{}", at - 1)),
        })
        .collect();
    let proposal = yard.propose(&nested);
    yard.look(proposal, Side::Proposed);
    assert!(yard.shown_look().refused.is_none());
}

/// A look at the limits that a proposal is held to: tried again past twice the time of a check, it
/// is refused rather than followed.
#[test]
fn a_look_that_takes_too_long_keeps_nothing() {
    let mut yard = Yard::new("look too long");
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    yard.session.check_proposals_within(Duration::ZERO, 0);
    yard.rename("old well");
    yard.look(proposal, Side::Proposed);
    let look = yard.shown_look();
    let why = look.refused.expect("too long");
    assert!(why.contains("too long"), "{why}");
    assert!(yard.in_bar("Keep").is_none());
}

/// What a proposal that is refused, by the editor or by the person, brought into the editor's
/// library of scenes goes with it, not what one kept brought; another that waits and needs it
/// reads it again.
#[test]
fn a_proposal_that_goes_leaves_no_scene_in_the_library() {
    let mut yard = Yard::new("scenes go");
    // A post among the cooked data, which the level does not place.
    let id = slime_assets::AssetId::from_u128(7);
    let post = slime_assets::CookedScene {
        name: "post".to_owned(),
        nodes: Vec::new(),
    };
    let cooked = yard.directory.join("cooked");
    fs::write(cooked.join("post.scene"), post.to_bytes()).expect("written");
    let mut manifest = slime_assets::Manifest::new();
    let entry = slime_assets::ManifestEntry {
        kind: slime_assets::AssetKind::SCENE,
        file: "post.scene".to_owned(),
        size: post.to_bytes().len() as u64,
        needs: Vec::new(),
        source: "post.glb".to_owned(),
    };
    manifest.insert(id, entry);
    fs::write(
        cooked.join(slime_assets::MANIFEST_FILE),
        manifest.to_bytes(),
    )
    .expect("written");
    let assets = slime_assets::CookedAssets::open(&cooked).expect("the cooked data");
    let scenes = Simulation::scenes(&mut yard.session).expect("a library");
    scenes.reload(assets);
    let place = |name: &str| {
        format!("[Place]\nentity = \"yard/{name}\"\nparent = \"yard\"\nprefab = \"{id}\"\n")
    };
    let held = |yard: &mut Yard| {
        Simulation::scenes(&mut yard.session)
            .expect("a library")
            .held()
    };
    let before = held(&mut yard);
    let missing = "[Delete]\nentity = \"yard/none\"\n".to_owned();
    let refused = yard.ask_as(AGENT, &proposed(&[place("a"), missing]));
    assert!(refused.is_err());
    yard.frame();
    assert_eq!(held(&mut yard), before, "refused by the editor");
    let first = yard.propose(&[place("a")]);
    let with = held(&mut yard);
    assert!(with.len() > before.len(), "the scene was read");
    let other = match yard.ask_as(7, &proposed(&[place("b")])).expect("proposed") {
        Reply::Proposed { proposal } => proposal,
        other => panic!("{other:?}"),
    };
    // The other found it there, which goes: its look reads it again.
    yard.person(Request::Refuse(first)).expect("refused");
    assert_eq!(held(&mut yard), before, "refused by the person");
    yard.look(other, Side::Proposed);
    assert!(yard.shown_look().refused.is_none());
    assert_eq!(held(&mut yard), with, "read again");
    yard.person(Request::Refuse(other)).expect("refused");
    assert_eq!(held(&mut yard), before, "refused by the person");
    let kept = yard.propose(&[place("c")]);
    yard.look(kept, Side::Proposed);
    let answer = yard.shown_look().answer;
    yard.person(Request::Keep {
        proposal: kept,
        answer,
    })
    .expect("kept");
    assert_eq!(held(&mut yard), with);
}

/// Where the viewports do not show, nothing counts as drawn: *Keep* waits, once they come back,
/// until they drew the proposal as it became meanwhile.
#[test]
fn what_no_viewport_drew_is_not_offered() {
    let mut yard = Yard::new("nothing drawn");
    // A frame whose viewports draw nothing whole: their meshes load.
    let frame = |yard: &mut Yard| {
        yard.host
            .frame(&mut yard.session, Duration::from_millis(16));
        yard.model.act(yard.host.world(), who);
        yard.model.frame(yard.host.world());
        yard.model.viewports_drew(|_| false);
    };
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    assert!(yard.in_bar("Keep").is_some());
    yard.model.dock.close("viewport");
    frame(&mut yard);
    frame(&mut yard);
    let before = yard.shown_look().answer;
    yard.agent_steps(named("old well"));
    frame(&mut yard);
    assert_ne!(yard.shown_look().answer, before);
    yard.model.dock.show("viewport");
    frame(&mut yard);
    assert!(yard.in_bar("Refuse").is_some());
    assert!(yard.in_bar("Keep").is_none(), "{:?}", yard.bar_texts());
    yard.frame();
    yard.frame();
    assert!(yard.in_bar("Keep").is_some(), "drawn");
}

/// An entity that the proposal does not touch goes, whose number one that it makes takes: nothing
/// of what it does changed.
#[test]
fn what_it_does_not_touch_asks_nothing_again() {
    let mut yard = Yard::new("unrelated deletion");
    yard.person_steps(vec![created("gate", "yard")]);
    let made = ["a", "b"].map(|name| format!("{}{PLACED}", created(name, "yard")));
    let proposal = yard.propose(&made);
    yard.look(proposal, Side::Proposed);
    let before = yard.shown_look();
    yard.person_steps(vec!["[Delete]\nentity = \"yard/gate\"\n".to_owned()]);
    assert_eq!(yard.shown_look(), before);
}

/// Another agent makes and deletes an entity of its own every tenth of a second: the person still
/// keeps the proposal, which does not touch it.
#[test]
fn an_agent_at_work_beside_it_does_not_hold_it_back() {
    let mut yard = Yard::new("work beside");
    yard.frame_at(0);
    let made = ["a", "b"].map(|name| format!("{}{PLACED}", created(name, "yard")));
    let proposal = yard.propose(&made);
    yard.look(proposal, Side::Proposed);
    let kept = (1..=20).find(|turn| {
        yard.frame_at(100 * turn);
        yard.agent_steps(match turn % 2 {
            1 => created("scratch", "yard"),
            _ => "[Delete]\nentity = \"yard/scratch\"\n".to_owned(),
        });
        yard.frame_at(100 * turn + 10);
        yard.click("Keep");
        yard.state(proposal).0 == "kept"
    });
    assert!(kept.is_some(), "not in two seconds");
}

/// The person moves what a proposal gives another parent: said, and asked again.
#[test]
fn a_parent_changed_is_said_and_asks_again() {
    let mut yard = Yard::new("parent changed");
    yard.person_steps(vec![
        created("gate", "yard"),
        created("post", "yard"),
        created("bolt", "yard/well"),
    ]);
    let under =
        |parent: &str| format!("[Reparent]\nentity = \"yard/bolt\"\nparent = \"yard/{parent}\"\n");
    let proposal = yard.propose(&[under("post")]);
    yard.look(proposal, Side::Proposed);
    let before = yard.shown_look().answer;
    yard.person_steps(vec![under("gate")]);
    assert_ne!(yard.shown_look().answer, before);
    let texts = yard.bar_texts();
    let said = texts.iter().any(|text| text.contains("changed since"));
    assert!(said, "{texts:?}");
}
