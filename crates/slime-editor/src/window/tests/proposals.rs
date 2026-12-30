//! What an agent proposes, through the session and the window, as the program runs them
//! (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).

use slime_app::{Editing, Simulation};
use slime_channel::{Edit, Reply};

use super::*;
use crate::proposal::{MAX_COMMANDS, MAX_ENTITIES, MAX_TITLE, MAX_WORDS, Side};
use crate::session::ShownLook;

mod bar;
mod focus;
mod look;
mod meant;

/// The command that gives the well `name`.
fn named(name: &str) -> String {
    format!(
        "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\npath = \"0\"\nvalue = \"{name}\"\n"
    )
}

/// The command that makes the entity `name` under `parent`.
fn created(name: &str, parent: &str) -> String {
    format!("[Create]\nentity = \"yard/{name}\"\nparent = \"{parent}\"\n")
}

const DELETED: &str = "[Delete]\nentity = \"yard/well\"\n";

/// What gives a place in the scene to the entity that a command makes, added to its text.
const PLACED: &str = "\n[Create.components]\nTransform = {}\n";

/// What a proposal of `commands` asks.
fn proposed(commands: &[String]) -> Edit {
    Edit::Propose {
        title: "Tidy the yard".to_owned(),
        words: "The well had no name of its own.".to_owned(),
        commands: commands.to_vec(),
    }
}

impl Yard {
    /// What the session answers to `edit`, as the agent of the session numbered `session` asks it.
    fn ask_as(&mut self, session: u64, edit: &Edit) -> Result<Reply, String> {
        self.session
            .edit(
                self.host.world_mut(),
                edit,
                &Author::Agent(agent("claude-code", session)),
                slime_channel::page::Page::new(1, usize::MAX),
                &mut || false,
            )
            .map_err(|error| slime_app::error_chain(&*error))
    }

    /// The number of the proposal of `commands` that the agent makes.
    fn propose(&mut self, commands: &[String]) -> u64 {
        let reply = self.ask_as(AGENT, &proposed(commands)).expect("proposed");
        self.frame();
        match reply {
            Reply::Proposed { proposal } => proposal,
            other => panic!("{other:?}"),
        }
    }

    /// The state of `proposal`, and why.
    fn state(&mut self, proposal: u64) -> (String, Option<String>) {
        let edit = Edit::Proposal {
            proposal,
            wait: false,
        };
        match self.ask_as(AGENT, &edit).expect("known") {
            Reply::Proposal { state, why } => (state, why),
            other => panic!("{other:?}"),
        }
    }

    /// Asks `request` as the person does, answered at once.
    fn person(&mut self, request: Request) -> Result<(), String> {
        let answer = self
            .session
            .handle(self.host.world_mut(), request, Some(Author::Person))
            .map(drop)
            .map_err(|error| slime_app::error_chain(&*error));
        self.frame();
        answer
    }

    /// Another agent, which may act, changes the level itself by `command`.
    fn agent_steps(&mut self, command: String) {
        let edit = Edit::Step {
            label: "Change the yard".to_owned(),
            commands: vec![command],
            selection: None,
        };
        self.ask_as(7, &edit).expect("made");
    }

    /// The person makes the step of `commands`.
    fn person_steps(&mut self, commands: Vec<String>) {
        self.person(Request::Step {
            label: "Change the yard".to_owned(),
            commands,
            selection: None,
        })
        .expect("made");
    }

    fn look(&mut self, proposal: u64, side: Side) {
        self.person(Request::Look { proposal, side })
            .expect("it waits");
    }

    fn shown_look(&self) -> ShownLook {
        let shared = self.shared.borrow();
        let look = shared.proposals.first().and_then(|each| each.look.clone());
        look.expect("a look")
    }

    /// The buttons, segments and labels of the bar, in their order, each with its text as it reads.
    fn bar_elements(&self) -> Vec<(ElementId, String)> {
        let ui = &self.model.ui;
        let mut next: Vec<ElementId> = self.model.proposal_slot.into_iter().collect();
        let mut elements = Vec::new();
        while let Some(id) = next.pop() {
            if let Some(
                uwui::tree::Kind::Button { label: text }
                | uwui::tree::Kind::Segment { title: text }
                | uwui::tree::Kind::Label(text),
            ) = ui.element(id).map(|element| &element.kind)
            {
                // Where a long word may break.
                elements.push((id, text.replace('\u{200b}', "")));
            }
            next.extend(ui.children(id).iter().rev());
        }
        elements
    }

    /// The texts of the bar, in their order.
    fn bar_texts(&self) -> Vec<String> {
        let elements = self.bar_elements().into_iter();
        elements.map(|(_, text)| text).collect()
    }

    /// The button, segment or label named `name` in the bar, if it shows.
    fn button(&self, name: &str) -> Option<ElementId> {
        let mut elements = self.bar_elements().into_iter();
        elements.find(|(_, text)| text == name).map(|(id, _)| id)
    }

    /// Its middle, in pixels of the screen.
    fn in_bar(&self, name: &str) -> Option<(f32, f32)> {
        let rect = self.model.ui.rect(self.button(name)?)?;
        Some((rect.x + rect.width / 2.0, rect.y + rect.height / 2.0))
    }

    /// The person clicks what the bar names `name`.
    fn click(&mut self, name: &str) {
        let (x, y) = self.in_bar(name).unwrap_or_else(|| panic!("{name} shows"));
        self.model.ui.pointer_moved(x, y);
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.model.ui.pointer_button(MouseButton::Left, state);
        }
        // What it asks, then what the core answers of it.
        self.frame();
        self.frame();
    }

    /// A frame shown `milliseconds` after the interface's first, on its clock, which the guard of
    /// the bar counts on.
    fn frame_at(&mut self, milliseconds: u64) {
        let at = uwui::time::Instant::from_nanos(1_000_000 * (1 + milliseconds));
        let shown = uwui::time::FrameShown::simulated(at);
        self.model.ui.set_frame_shown(TargetId::MAIN, shown);
        self.frame();
    }

    /// The name of the well in the level.
    fn well(&self) -> Option<String> {
        let world = self.host.world();
        let well = world.find(&"yard/well".parse().expect("an identity"))?;
        Some(world.get::<slime_world::Name>(well)?.0.clone())
    }
}

/// Whatever an agent proposes, the level, its history, its file and its journal stay as they were,
/// through a look at it too.
#[test]
fn proposing_changes_nothing_of_the_level_whatever_is_sent() {
    let mut yard = Yard::new("proposes nothing");
    yard.rename("old well");
    let journal = yard.directory.join("yard.journal");
    let read = |yard: &Yard| {
        (
            yard.host.world().tick(),
            yard.host.world().structure(),
            yard.history(),
            yard.shared.borrow().history.unwritten(),
            fs::read(&journal).expect("a journal"),
            fs::read(yard.directory.join("yard.scene")).expect("a level"),
        )
    };
    let before = read(&yard);
    let refused = [
        Vec::new(),
        vec!["not a command".to_owned()],
        vec!["\u{0}\u{202e}".repeat(1000)],
        vec![named("a"), "[Delete]\nentity = \"yard/none\"\n".to_owned()],
        // Out of the level, and the level's root itself.
        vec![created("gate", "garden")],
        vec!["[Delete]\nentity = \"yard\"\n".to_owned()],
        vec![named("a"); MAX_COMMANDS + 1],
        vec![named(&"a".repeat(300_000))],
    ];
    for commands in &refused {
        let answer = yard.ask_as(AGENT, &proposed(commands));
        assert!(answer.is_err(), "{:.80?}", commands.first());
        yard.frame();
        assert_eq!(yard.shared.borrow().proposals.first(), None);
        assert!(read(&yard) == before, "{:.80?}", commands.first());
    }
    let kept = [
        vec![named("new well")],
        vec![DELETED.to_owned()],
        vec![created("gate", "yard"), created("bolt", "yard/gate")],
        vec![
            created("gate", "yard"),
            "[Delete]\nentity = \"yard/gate\"\n".to_owned(),
        ],
        vec![named("a"); MAX_COMMANDS],
    ];
    for commands in &kept {
        let proposal = yard.propose(commands);
        assert!(read(&yard) == before, "{:?}", commands[0]);
        yard.look(proposal, Side::Proposed);
        assert!(yard.shown_look().refused.is_none());
        yard.look(proposal, Side::Now);
        yard.person(Request::Refuse(proposal)).expect("refused");
        assert_eq!(yard.state(proposal), ("refused".to_owned(), None));
        assert!(read(&yard) == before, "{:?}", commands[0]);
    }
}

/// The person looks at what an agent proposes and keeps it, by the bar's buttons: clicks that come
/// too soon answer nothing, and the step is the agent's.
#[test]
fn a_proposal_shown_then_kept_is_the_agent_s_step() {
    let mut yard = Yard::new("proposal kept");
    yard.frame_at(0);
    let proposal = yard.propose(&[named("new well")]);
    assert!(
        yard.in_bar("agent claude-code proposes: changes 1 entity")
            .is_some()
    );
    assert!(yard.in_bar("Keep").is_none(), "not seen yet");
    // A click meant for the view, as the bar came under it.
    yard.click("Refuse");
    yard.click("Show in the view");
    assert_eq!(yard.state(proposal), ("waiting".to_owned(), None));
    assert!(yard.shared.borrow().proposals.draft().is_none());
    yard.frame_at(500);
    yard.click("Show in the view");
    assert!(
        yard.in_bar("Name.0 of yard/well: “well” → “new well”")
            .is_some()
    );
    let draft = yard.model.drawn().expect("the copy drawn");
    let well = draft.world.find(&"yard/well".parse().expect("an identity"));
    let well = well.expect("in the copy");
    assert_eq!(
        draft.world.get::<slime_world::Name>(well).expect("named").0,
        "new well"
    );
    assert_eq!(draft.proposed, [well]);
    let marks = yard.model.marks(0, yard.host.world(), 1.0);
    assert_eq!((marks.proposed, marks.handles), (vec![well], None));
    assert_eq!(yard.well().as_deref(), Some("well"), "the level as it was");
    // A second click, at the place that *Keep* came to.
    yard.click("Keep");
    assert_eq!(yard.state(proposal), ("waiting".to_owned(), None));
    yard.frame_at(1000);
    yard.click("Now");
    assert!(yard.model.drawn().is_none(), "the level again");
    yard.click("Keep");
    assert_eq!(yard.state(proposal), ("kept".to_owned(), None));
    assert_eq!(yard.well().as_deref(), Some("new well"));
    {
        let shared = yard.shared.borrow();
        assert!(shared.proposals.first().is_none() && shared.proposals.draft().is_none());
        let step = shared.history.done().last().expect("a step");
        assert_eq!(step.label, "Tidy the yard");
        assert_eq!(step.by().as_deref(), Some("agent claude-code"));
    }
    yard.person(Request::run("edit.undo", &[])).expect("undone");
    assert_eq!(yard.well().as_deref(), Some("well"));
}

/// The level changed under a look: what moved is said, the answer to the old look keeps nothing,
/// and a proposal that the level now refuses says why until the level takes it again.
#[test]
fn a_look_follows_the_level_as_the_person_changes_it() {
    let mut yard = Yard::new("look follows");
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    let first = yard.shown_look();
    assert!(first.seen);
    // Another entity of the level: the same answer.
    yard.person(Request::Step {
        label: "Make a gate".to_owned(),
        commands: vec![created("gate", "yard")],
        selection: None,
    })
    .expect("made");
    assert_eq!(yard.shown_look(), first);
    let draft = yard.model.drawn().expect("drawn");
    assert!(
        draft
            .world
            .find(&"yard/gate".parse().expect("an identity"))
            .is_some()
    );
    // The value that it replaces.
    yard.rename("old well");
    let moved = "Name.0 of yard/well: “well” when proposed, “old well” now";
    assert!(
        yard.in_bar(moved).is_some(),
        "{:?}",
        yard.shared.borrow().proposals.first()
    );
    let second = yard.shown_look();
    assert_ne!(second.answer, first.answer);
    let old = Request::Keep {
        proposal,
        answer: first.answer,
    };
    assert!(yard.person(old).is_err());
    assert_eq!(yard.well().as_deref(), Some("old well"));
    // Changed again while the level itself shows: seen no more.
    yard.look(proposal, Side::Now);
    assert!(yard.shown_look().seen);
    yard.rename("older well");
    assert!(!yard.shown_look().seen);
    assert!(yard.in_bar("Keep").is_none());
    let unseen = Request::Keep {
        proposal,
        answer: yard.shown_look().answer,
    };
    assert!(yard.person(unseen).is_err());
    // What it changes, gone: blocked, and the agent is told.
    yard.person(Request::Step {
        label: "Delete the well".to_owned(),
        commands: vec![DELETED.to_owned()],
        selection: None,
    })
    .expect("deleted");
    let blocked = yard.shown_look();
    assert!(blocked.refused.is_some());
    let (state, why) = yard.state(proposal);
    assert_eq!((state.as_str(), &why), ("waiting", &blocked.refused));
    assert!(yard.in_bar("Refuse").is_some() && yard.in_bar("Now").is_none());
    assert!(yard.model.drawn().is_none());
    let keep = Request::Keep {
        proposal,
        answer: blocked.answer,
    };
    assert!(yard.person(keep).is_err());
    yard.person(Request::run("edit.undo", &[])).expect("undone");
    assert!(yard.shown_look().refused.is_none());
    assert_eq!(yard.state(proposal), ("waiting".to_owned(), None));
}

/// The person alone answers a proposal and chooses what the view shows; an agent alone proposes,
/// where a window shows it.
#[test]
fn the_person_alone_answers_and_an_agent_alone_proposes() {
    let mut yard = Yard::new("who answers");
    let proposal = yard.propose(&[named("new well")]);
    yard.look(proposal, Side::Proposed);
    let answer = yard.shown_look().answer;
    let agent_s = || Some(Author::Agent(agent("claude-code", AGENT)));
    for by in [agent_s(), None] {
        for request in [
            Request::Keep { proposal, answer },
            Request::Refuse(proposal),
            Request::Look {
                proposal,
                side: Side::Now,
            },
        ] {
            let answered = yard
                .session
                .handle(yard.host.world_mut(), request, by.clone());
            assert!(answered.is_err());
        }
    }
    // Nor through the window, whose buttons no agent presses.
    let ui = &yard.model.ui;
    let bar = ui.children(yard.model.proposal_slot.expect("shown"))[0];
    assert!(ui.is_guarded(bar));
    yard.frame();
    assert_eq!(yard.shown_look().side, Side::Proposed);
    assert_eq!(yard.well().as_deref(), Some("well"));
    let own = Request::Propose {
        title: String::new(),
        words: String::new(),
        commands: vec![named("mine")],
    };
    assert!(yard.person(own).is_err());
    yard.session.set_windowed(false);
    let answer = yard.ask_as(7, &proposed(&[named("a")]));
    assert!(answer.expect_err("no window").contains("no window"));
}

/// One proposal of each agent waits, the newer in place of the older, but not under the person's
/// eyes; those of an agent that left, and of a level closed, are gone.
#[test]
fn a_proposal_is_replaced_by_its_agent_and_goes_with_its_session_and_its_level() {
    let mut yard = Yard::new("proposals go");
    let first = yard.propose(&[named("a")]);
    let other = match yard.ask_as(7, &proposed(&[named("b")])).expect("proposed") {
        Reply::Proposed { proposal } => proposal,
        other => panic!("{other:?}"),
    };
    let second = yard.propose(&[named("c")]);
    assert_eq!(yard.state(first), ("replaced".to_owned(), None));
    {
        let shared = yard.shared.borrow();
        let shown = shared.proposals.first().expect("shown");
        assert_eq!(
            (shown.id, shown.after),
            (second, 1),
            "the place of the first"
        );
    }
    yard.look(second, Side::Proposed);
    let under = yard.ask_as(AGENT, &proposed(&[DELETED.to_owned()]));
    assert!(under.expect_err("refused").contains("looks at"));
    assert_eq!(yard.shown_look().side, Side::Proposed);
    // The agent looked at leaves: the level shows again, the person is told, the other's comes.
    let notices = |yard: &Yard| {
        let meaning = yard.model.ui.meaning();
        meaning
            .iter()
            .any(|each| each.name.contains("left: what it proposed went with it"))
    };
    slime_app::Editing::sessions(&mut yard.session, &|session| session == 7);
    yard.frame();
    assert!(yard.model.drawn().is_none() && notices(&yard));
    assert_eq!(
        yard.shared.borrow().proposals.first().map(|each| each.id),
        Some(other)
    );
    let gone = Edit::Proposal {
        proposal: second,
        wait: false,
    };
    assert!(yard.ask_as(7, &gone).is_err(), "forgotten");
    let garden = yard.directory.join("garden.scene");
    yard.person(Request::run("file.open", &[&garden.display().to_string()]))
        .expect("opened");
    let (state, why) = yard.state(other);
    assert_eq!(state, "gone");
    assert!(why.is_some());
    assert!(yard.shared.borrow().proposals.first().is_none());
}

/// Past its bounds, a proposal is refused, before it costs anything where that can be told.
#[test]
fn a_proposal_past_its_bounds_is_refused() {
    let mut yard = Yard::new("proposal bounds");
    let long = Edit::Propose {
        title: "a".repeat(MAX_TITLE + 1),
        words: String::new(),
        commands: vec![named("a")],
    };
    assert!(
        yard.ask_as(AGENT, &long)
            .expect_err("refused")
            .contains("title")
    );
    let long = Edit::Propose {
        title: String::new(),
        words: "a".repeat(MAX_WORDS + 1),
        commands: vec![named("a")],
    };
    let refused = yard.ask_as(AGENT, &long).expect_err("refused");
    assert!(refused.contains("words are longer"), "{refused}");
    // A deletion counts all that it takes, at each command that deletes it.
    let world = yard.host.world_mut();
    let well = world.find(&"yard/well".parse().expect("an identity"));
    for _ in 0..MAX_ENTITIES {
        let below = world.spawn();
        world.set_parent(below, well).expect("placed");
    }
    let refused = yard.ask_as(AGENT, &proposed(&[DELETED.to_owned()]));
    assert!(refused.expect_err("refused").contains("entities"));
    // Entities made and deleted again and again count each time.
    let many = MAX_COMMANDS / 2;
    let gates = |count: usize| (0..count).map(|gate| created(&format!("gate{gate}"), "yard"));
    let twice: Vec<String> = gates(many)
        .chain((0..many).map(|gate| format!("[Delete]\nentity = \"yard/gate{gate}\"\n")))
        .collect();
    assert!(2 * many < MAX_ENTITIES);
    assert!(yard.ask_as(AGENT, &proposed(&twice)).is_ok());
    yard.session.check_proposals_within(Duration::ZERO, 0);
    let late = yard.ask_as(AGENT, &proposed(&[named("a")]));
    assert!(late.expect_err("refused").contains("too long"));
}

/// The time of what a proposal costs the editor's thread, by the entities of the level: the copy of
/// its world, the proposal checked on it, as each one sent is, and the look that follows a change of
/// the level, for a step of one value and one of [`MAX_COMMANDS`]. It prints the medians; by hand,
/// in a release build, at rest (`docs/measurements.md`, M6d.9a3b3):
/// `cargo test --release -p slime-editor --lib proposals_timed -- --ignored --nocapture`.
#[test]
#[ignore = "a measure by hand, at rest, in a release build"]
fn proposals_timed() {
    for count in [1_000, 10_000, 100_000] {
        let mut yard = Yard::new(&format!("proposals timed {count}"));
        let world = yard.host.world_mut();
        let root = world.find(&"yard".parse().expect("an identity"));
        for number in 0..count {
            let id = format!("yard/post{number}").parse().expect("an identity");
            let entity = world.spawn_as(&id).expect("spawned");
            world.insert(entity, slime_world::Name(format!("post {number}")));
            world.insert(entity, slime_world::Transform::IDENTITY);
            world.set_parent(entity, root).expect("placed");
        }
        world.update_transforms();
        let median = |measured: &mut dyn FnMut()| {
            let mut times: Vec<f64> = (0..11)
                .map(|_| {
                    let started = Instant::now();
                    measured();
                    started.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            times.sort_by(f64::total_cmp);
            times[times.len() / 2]
        };
        let copied = median(&mut || drop(yard.host.world().copy()));
        for commands in [1, MAX_COMMANDS] {
            let texts: Vec<String> = (0..commands)
                .map(|at| named("a").replace("yard/well", &format!("yard/post{at}")))
                .collect();
            let texts = if commands > count {
                &texts[..count]
            } else {
                &texts
            };
            let checked = median(&mut || {
                yard.ask_as(AGENT, &proposed(texts)).expect("proposed");
            });
            let proposal = yard.propose(texts);
            yard.look(proposal, Side::Proposed);
            let mut turn = 0;
            let followed = median(&mut || {
                turn += 1;
                let world = yard.host.world_mut();
                let well = world.find(&"yard/well".parse().expect("an identity"));
                let name = slime_world::Name(format!("well {turn}"));
                world.insert(well.expect("the well"), name);
                yard.host
                    .frame(&mut yard.session, std::time::Duration::ZERO);
            });
            yard.person(Request::Refuse(proposal)).expect("refused");
            eprintln!(
                "{count} entities, {} commands: the world copied in {copied:.2} ms, the proposal \
                 checked in {checked:.2} ms, a look followed in {followed:.2} ms",
                texts.len()
            );
        }
    }
}

/// A proposal that splits the level says the files that it adds and where each entity goes, asks
/// again once the person moves one of these to another file, and, kept, is one step.
#[test]
fn a_proposal_across_files_says_them_and_follows_them() {
    let mut yard = Yard::new("proposal files");
    let add = |part: &str, id: u8| {
        format!(
            "[AddPart]\nlevel = \"yard\"\npart = \"{part}\"\nscene = \"00000000-0000-0000-0000-0000000000{id}\"\npath = \"{part}.scene\"\n"
        )
    };
    let to = |file: &str| {
        format!("[Reparent]\nentity = \"yard/well\"\nparent = \"yard\"\nfile = \"{file}\"\n")
    };
    let held = |yard: &Yard| {
        let world = yard.host.world();
        let well = world.find(&"yard/well".parse().expect("an identity"));
        world.file_of(well.expect("alive")).map(str::to_owned)
    };
    yard.person_steps(vec![add("south", 50)]);
    let proposal = yard.propose(&[add("north", 51), to("north")]);
    let texts = yard.bar_texts();
    assert!(
        texts
            .iter()
            .any(|text| text.contains("changes 1 entity, adds 1 file")),
        "{texts:?}"
    );
    yard.look(proposal, Side::Proposed);
    let texts = yard.bar_texts();
    assert!(
        texts
            .iter()
            .any(|text| text.contains("adds the file north to the level")),
        "{texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|text| text.contains("moves yard/well under yard in the file north")),
        "{texts:?}"
    );
    let before = yard.shown_look().answer;
    yard.person_steps(vec![to("south")]);
    assert_ne!(yard.shown_look().answer, before);
    let texts = yard.bar_texts();
    assert!(
        texts.iter().any(|text| text.contains("changed since")),
        "{texts:?}"
    );
    let answer = yard.shown_look().answer;
    yard.person(Request::Keep { proposal, answer })
        .expect("kept");
    assert_eq!(held(&yard).as_deref(), Some("north"));
    yard.person(Request::run("edit.undo", &[])).expect("undone");
    assert_eq!(held(&yard).as_deref(), Some("south"));
}
