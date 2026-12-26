//! What the editor's core and its window share: what the core writes for the window to show, and
//! the requests that the window makes of the core
//! (`docs/adr/0156-the-editors-window-and-its-operations.md`).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use slime_assets::{AssetId, CookedAssets};
use slime_channel::Author;
use slime_world::{Command, PersistentId};
use uwui::action::Origin;
use uwui::declaration::Call;

use crate::eyes::Eyes;
use crate::history::HistoryStep;
use crate::operation::Operation;
use crate::program::Lighting;
use crate::proposal::{Draft, Side, one_line};

/// The value that the core and the window share, on the thread that runs both.
pub(crate) type Shared = Rc<RefCell<State>>;

/// What the core shows the window, and what the window asks of the core.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// The name of the editor's program, which the window's title says.
    pub(crate) program: &'static str,
    /// Whether the program has a window, which runs the window's operations.
    pub(crate) window: bool,
    /// Whether the window opens the system's dialogs: not in a program that a tool started with a
    /// token, whose agent gives paths and could not see a dialog on its own compositor
    /// (`docs/adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md`).
    pub(crate) dialogs: bool,
    /// The level's scene file, once it is open.
    pub(crate) level: Option<PathBuf>,
    /// The cooked data whose meshes the level places, which the viewport loads, once a level is
    /// open.
    pub(crate) assets: Option<CookedAssets>,
    /// How the viewport lights the level.
    pub(crate) lighting: Option<Lighting>,
    /// How many levels were opened in place of the first, each in a world of its own, which the
    /// window's world panel follows.
    pub(crate) opened: u64,
    /// The steps done, the oldest first, and the steps undone, the next to do again first.
    pub(crate) done: Vec<ShownStep>,
    pub(crate) undone: Vec<ShownStep>,
    /// How many steps the level's file does not hold ([`Editor::unwritten`](crate::Editor::unwritten)).
    pub(crate) unwritten: usize,
    /// What is selected.
    pub(crate) selection: Vec<PersistentId>,
    /// Whether the person is typing in a field that what is selected, or the level, fills or may
    /// take away: a name in the hierarchy, a value of the components panel; not a search. The core
    /// keeps the agents from changing either meanwhile.
    pub(crate) typing: bool,
    /// The levels opened last, the last first, by their whole paths.
    pub(crate) recent: Vec<PathBuf>,
    /// The file of the user's state directory that keeps which keys the user chose, Blender's way
    /// or not; none in tests and without a state directory.
    pub(crate) keys: Option<PathBuf>,
    /// The file of the user's state directory that keeps the flying speed last used in each level
    /// (`crate::speeds`); none in tests and without a state directory.
    pub(crate) speeds: Option<PathBuf>,
    /// The file of the user's state directory that keeps the window's layout
    /// (`docs/adr/0174-layouts-kept-floating-panels-and-closed-panels.md`); none in tests, the
    /// image tests among them, and without a state directory; and none from the window's start, so
    /// that nothing writes over it, when the project's default cannot be read, the file can be
    /// neither read nor set aside, or it holds a layout of a later format.
    pub(crate) layout: Option<PathBuf>,
    /// The project's default layout, which the program gives ([`Program::layout`]); none for the
    /// editor's own.
    ///
    /// [`Program::layout`]: crate::Program::layout
    pub(crate) default_layout: Option<&'static str>,
    /// Counted up each time the core changes what the window shows, and as the window shows
    /// another number of viewports (`view.split`): the window builds its interface again then.
    pub(crate) revision: u64,
    /// What the window tells the user, as the core said it: the first run's hint, a request that
    /// failed.
    pub(crate) notices: Vec<Notice>,
    /// The window's operations that the core was asked to run, which the window runs, each with who
    /// asked it.
    pub(crate) window_operations: VecDeque<(Call, Option<Author>)>,
    /// The prefabs that the level can place, the cooked data's scenes but the level, each by its
    /// asset ID and its name, the source file that it was cooked from, in their order, listed as
    /// the level opens (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
    pub(crate) prefabs: Vec<(AssetId, String)>,
    /// Counted up each time the steps done or undone change, which the history panel follows.
    pub(crate) history: u64,
    /// The game that Play runs, as the toolbar shows it (`docs/adr/0164-play.md`).
    pub(crate) play: Playing,
    /// What Play's build of the game stands at, which the toolbar marks
    /// (`docs/adr/0166-building-the-game-again.md`).
    pub(crate) build: BuildMark,
    /// The last lines of the log of the game that Play ran, the oldest first, at most
    /// [`CONSOLE_LINES`], which the console shows; none before Play first ran.
    pub(crate) console: VecDeque<String>,
    /// Counted up each time lines come to the console, which it follows.
    pub(crate) console_revision: u64,
    /// Whether Play ran since the program started: the window shows the console then.
    pub(crate) played: bool,
    /// What the person copied last ([`Editor::copy`](crate::Editor::copy)), which they paste
    /// without a window, and which the window puts on the system's clipboard
    /// (`docs/adr/0162-creating-copying-and-arranging.md`).
    pub(crate) clipboard: Option<String>,
    /// How many copies the person made, counted up at each, so that the window puts each on the
    /// system's clipboard once.
    pub(crate) copies: u64,
    /// What the window asks of the core, which the core answers at its next update.
    pub(crate) requests: VecDeque<Asked>,
    /// The step that an agent proposes and that the person answers first, as the bar at the foot
    /// of the viewports shows it.
    pub(crate) proposal: Option<ShownProposal>,
    /// While the person looks at a proposal that can be applied, the side of it that the viewports
    /// show, and the copy of the level that it was tried on, which they draw on its proposed side.
    pub(crate) draft: Option<(Side, Rc<Draft>)>,
    /// When the core shows that proposal as the level is now, while what the viewports show of it
    /// is behind: the window asks for a frame then.
    pub(crate) draft_due: Option<Instant>,
    /// What the user hid and locked in the level open, forgotten when another opens
    /// (`docs/adr/0169-the-eye-and-the-lock.md`).
    pub(crate) eyes: Eyes,
}

impl State {
    /// The operations that find nothing to do now or may, by their names, each with why it cannot
    /// run, none when it can: what the window's menus grey and agents are told.
    pub(crate) fn unavailable(&self) -> [(&'static str, Option<&'static str>); 2] {
        let why = |steps: &[ShownStep], why| steps.is_empty().then_some(why);
        [
            (
                Operation::EditUndo.name(),
                why(&self.done, "no step is done"),
            ),
            (
                Operation::EditRedo.name(),
                why(&self.undone, "no step is undone"),
            ),
        ]
    }
}

/// What the actions of `author` on the window's interface are of: an author that nobody knows is an
/// agent of no session, and never taken for the person.
pub(crate) fn origin_of(author: Option<&Author>) -> Origin {
    match author {
        Some(Author::Person) => Origin::Person,
        Some(Author::Agent(agent)) => Origin::Agent(agent.session),
        _ => Origin::Agent(0),
    }
}

/// How many lines of the game's log the console keeps.
pub(crate) const CONSOLE_LINES: usize = 500;

/// Where Play stands (`docs/adr/0164-play.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Playing {
    /// No game runs.
    #[default]
    Stopped,
    /// The game starts, and has not said where it listens yet.
    Starting,
    /// The game runs, its time paused or not, at a speed.
    Running { paused: bool, speed: f64 },
}

/// What Play's build of the game stands at, which the toolbar marks
/// (`docs/adr/0166-building-the-game-again.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum BuildMark {
    /// No build runs, and the last one built the game.
    #[default]
    None,
    /// cargo builds the game.
    Building,
    /// cargo could not build the game, which plays on its last build.
    Failed,
    /// cargo built the game again, as its code changed, and the game started again.
    BuiltAgain,
}

/// Something that the window tells the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    /// Whether it tells of a failure, which stays until the user closes it.
    pub(crate) failure: bool,
    pub(crate) text: String,
}

/// The most characters of an agent's name that the history panel shows, which leaves the step's
/// name its room.
const AGENT_NAME: usize = 24;

/// A step of the history as its panel shows it.
#[derive(Clone, Debug)]
pub(crate) struct ShownStep {
    /// Its name.
    pub(crate) label: String,
    /// Who made it; none when it is not known.
    pub(crate) author: Option<Author>,
}

/// `agent claude-code`: the name of `agent`, cleaned and cut to [`AGENT_NAME`] characters, after a
/// word that tells it from what it may say, as it may say anything.
pub(crate) fn named_agent(agent: &slime_channel::Agent) -> String {
    let name = uwui::agents::consent::shown_name(&agent.agent.name);
    match name.char_indices().nth(AGENT_NAME) {
        Some((end, _)) => format!("agent {}…", name[..end].trim_end()),
        None => format!("agent {name}"),
    }
}

impl ShownStep {
    /// Makes `shown` show `steps`, in their order, and says whether it changed: the first of them
    /// that it shows already stay, and those past them alone are copied, as the core asks after
    /// each request, however long the history.
    pub(crate) fn follow<'h>(
        shown: &mut Vec<Self>,
        steps: impl Iterator<Item = HistoryStep<'h>>,
    ) -> bool {
        let mut steps = steps.peekable();
        let mut kept = 0;
        while let (Some(shown), Some(step)) = (shown.get(kept), steps.peek())
            && shown.label == step.label
            && shown.author == step.made.author
        {
            kept += 1;
            steps.next();
        }
        if kept == shown.len() && steps.peek().is_none() {
            return false;
        }
        shown.truncate(kept);
        shown.extend(steps.map(Self::from));
        true
    }

    /// Its name as the panel shows it: on one line where it fits, cleaned and cut as an agent's
    /// name is, since an agent chooses it as freely, and must not push out of sight who made the
    /// step nor draw a row of its own.
    pub(crate) fn name(&self) -> String {
        one_line(&self.label)
    }

    /// What the panel says of its author: `agent claude-code` ([`named_agent`]); or that the
    /// author is not known; nothing for the person, whose steps the panel leaves bare.
    pub(crate) fn by(&self) -> Option<String> {
        match &self.author {
            Some(Author::Person) => None,
            Some(Author::Agent(agent)) => Some(named_agent(agent)),
            Some(_) | None => Some("unknown author".to_owned()),
        }
    }
}

impl From<HistoryStep<'_>> for ShownStep {
    fn from(step: HistoryStep<'_>) -> Self {
        Self {
            label: step.label.to_owned(),
            author: step.made.author.clone(),
        }
    }
}

/// A step that an agent proposes, as the window shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShownProposal {
    /// Its number, and that of its agent's session.
    pub(crate) id: u64,
    pub(crate) session: u64,
    /// Who proposes it, `agent claude-code`, and how many proposals of other agents wait after it.
    pub(crate) by: String,
    pub(crate) after: usize,
    /// What it does, in the editor's own words; then its title and what the agent says of it,
    /// cleaned.
    pub(crate) effects: String,
    pub(crate) title: String,
    pub(crate) words: String,
    /// What its first commands do, in the editor's own words too, and how many follow them.
    pub(crate) first: Vec<String>,
    pub(crate) more: usize,
    /// What the level holds now that it did not as the proposal was made, of what it changes.
    pub(crate) moved: Vec<String>,
    /// The person's look at it, if it is open.
    pub(crate) look: Option<ShownLook>,
}

/// The person's look at a proposal, as the window shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShownLook {
    pub(crate) side: Side,
    /// Why the level as it is now refuses the proposal, if it does.
    pub(crate) refused: Option<String>,
    /// What the person answers, and whether they chose its proposed side: *Keep* shows once the
    /// viewports drew it.
    pub(crate) answer: u64,
    pub(crate) seen: bool,
}

/// What the window asks of the core, and for whom: the person, or an agent that acts on the
/// window's interface or asked it to run an operation; none for an agent that is no longer known.
#[derive(Debug)]
pub(crate) struct Asked {
    pub(crate) request: Request,
    pub(crate) by: Option<Author>,
}

impl Asked {
    /// `request`, which the person makes.
    pub(crate) fn by_person(request: Request) -> Self {
        Self {
            request,
            by: Some(Author::Person),
        }
    }
}

/// What a person, through the window, or an agent, through the development channel, asks of the
/// core; one handler answers each ([`Session::handle`](crate::session::Session::handle)).
#[derive(Debug)]
pub(crate) enum Request {
    /// A step of commands given as text, whole or not at all, which selects `selection` after it
    /// if it is given.
    Step {
        label: String,
        commands: Vec<String>,
        selection: Option<Vec<PersistentId>>,
    },
    /// A step of commands given as values, whole or not at all, which selects `selection` after it
    /// if it is given: what the window's world panel changes, and what the operations make.
    Apply {
        label: String,
        commands: Vec<Command>,
        selection: Option<Vec<PersistentId>>,
    },
    /// Commands copied, pasted as a step labelled `label`
    /// ([`Editor::paste`](crate::Editor::paste)):
    /// what the window read on the system's clipboard, or what the editor copied.
    Paste {
        label: String,
        text: String,
    },
    Undo,
    Redo,
    /// The level, the history and the selection.
    History,
    /// What is selected, which is not a step.
    Select(Vec<PersistentId>),
    /// An entity hidden or shown again, which is not a step
    /// (`docs/adr/0169-the-eye-and-the-lock.md`).
    Hide {
        entity: PersistentId,
        hidden: bool,
    },
    /// An entity locked or unlocked, which is not a step.
    Lock {
        entity: PersistentId,
        locked: bool,
    },
    /// The level written back to its file.
    Write,
    /// Where the game that Play runs listens, and its token.
    Played,
    /// An operation to run.
    Run(Call),
    /// The commands of a person's gesture at this frame, applied live in place of those before
    /// ([`Editor::gesture`](crate::Editor::gesture)); the window's alone.
    Gesture(Vec<Command>),
    /// The gesture ended: what it applied last becomes one step, labelled so.
    EndGesture(String),
    /// The gesture cancelled, as Escape cancels it.
    CancelGesture,
    /// A step that an agent proposes, which waits for the person's answer.
    Propose {
        title: String,
        words: String,
        commands: Vec<String>,
    },
    /// What became of a proposal, by its number.
    Proposal(u64),
    /// A side of a proposal shown in the viewports; the person's alone, as the two after it.
    Look {
        proposal: u64,
        side: Side,
    },
    /// A proposal kept as the look showed it, numbered `answer`.
    Keep {
        proposal: u64,
        answer: u64,
    },
    /// A proposal refused.
    Refuse(u64),
}

#[cfg(test)]
impl Request {
    /// The operation `name` to run, `words` its arguments.
    pub(crate) fn run(name: &str, words: &[&str]) -> Self {
        let operation = crate::Operation::named(name).expect("an operation");
        let words = words.iter().map(|&word| word.to_owned());
        Self::Run(operation.call_with_words(words).expect("its arguments"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signature::Signature;
    use crate::signature::tests::agent;

    /// An agent cannot name itself so that its steps pass for the person's, or for steps of an
    /// unknown author.
    #[test]
    fn an_agent_s_steps_are_told_as_an_agent_s_whatever_it_names_itself() {
        let by = |name: &str| {
            let step = ShownStep {
                label: "Move".to_owned(),
                author: Some(Author::Agent(agent(name, 1))),
            };
            step.by().expect("an agent's")
        };
        // Braille's blank, which draws nothing.
        for name in ["", "\u{2800}\u{200b}"] {
            assert_eq!(by(name), "agent (no name)");
        }
        assert_eq!(by("unknown author"), "agent unknown author");
    }

    /// A step's name takes one line of bounded length, whatever an agent calls it.
    #[test]
    fn a_step_s_name_is_shown_on_one_line_and_cut() {
        let name = |label: &str| {
            let step = ShownStep {
                label: label.to_owned(),
                author: None,
            };
            step.name()
        };
        assert_eq!(name("Name the well a"), "Name the well a");
        assert_eq!(
            name("Tidy up\n\u{a0}\u{a0} \u{2028}Delete\u{202e} the gate"),
            "Tidy up Delete the gate"
        );
        let long = name(&"W".repeat(400));
        assert_eq!(long.chars().count(), uwui::agents::consent::SHOWN_NAME);
        assert_eq!(name("\n"), "(no name)");
    }

    /// The steps shown follow the history: those shown already stay as they are, not copied, and a
    /// step of the same name by another author is shown again.
    #[test]
    fn the_steps_shown_follow_the_history_and_keep_those_that_stay() {
        let person = Signature::person();
        let agent = Signature::now(Some(Author::Agent(agent("claude-code", 1))));
        let mut shown: Vec<ShownStep> = Vec::new();
        let first = |shown: &[ShownStep]| shown.first().map(|step| step.label.as_ptr());
        // Each history, whether it changes what is shown, and whether the first step shown stays,
        // its text where it was.
        for (now, changes, stays) in [
            (vec![], false, true),
            (vec![("a", &person), ("b", &person)], true, false),
            (vec![("a", &person), ("b", &person)], false, true),
            (
                vec![("a", &person), ("b", &person), ("c", &agent)],
                true,
                true,
            ),
            (vec![("a", &person), ("b", &agent)], true, true),
            (vec![("a", &person)], true, true),
            (vec![("a", &agent)], true, false),
            (vec![], true, false),
        ] {
            let before = first(&shown);
            let steps = now.iter().map(|&(label, made)| HistoryStep {
                label,
                made,
                moved: None,
                recovered: false,
            });
            assert_eq!(ShownStep::follow(&mut shown, steps), changes, "{now:?}");
            if stays {
                assert_eq!(first(&shown), before, "{now:?}");
            }
            assert!(
                shown
                    .iter()
                    .map(|step| (step.label.as_str(), &step.author))
                    .eq(now.iter().map(|&(label, by)| (label, &by.author)))
            );
        }
    }
}
