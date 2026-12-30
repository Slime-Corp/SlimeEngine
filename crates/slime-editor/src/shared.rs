//! What the editor's core and its window share, on the thread that runs both: what each says to the
//! other, cut by subject (`docs/adr/0156-the-editors-window-and-its-operations.md`).
//!
//! Each part has one side that changes it, whose modules alone see the methods that do, and the
//! other reads it. Two are queues, which one side fills and the other empties: what the core has the
//! window run, and what the window asks of the core. What the person is told is the exception: both
//! sides fill it ([`Notices`]).

use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;

use slime_channel::Author;
use slime_world::{Command, PersistentId};
use uwui::action::Origin;
use uwui::declaration::Call;

use crate::proposal::Side;
use crate::session::{
    Clipboard, Recent, Revision, ShownHistory, ShownLevel, ShownPlay, ShownProposals,
    WindowOperations,
};
use crate::window::Requests;

/// The value that the core and the window share.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shared(Rc<RefCell<State>>);

impl Shared {
    pub(crate) fn borrow(&self) -> Ref<'_, State> {
        self.0.borrow()
    }

    pub(crate) fn borrow_mut(&self) -> RefMut<'_, State> {
        self.0.borrow_mut()
    }

    /// Has the window tell the person `text`, a failure or not.
    pub(crate) fn tell(&self, failure: bool, text: String) {
        let notice = Notice { failure, text };
        self.0.borrow_mut().notices.push(notice);
    }
}

/// What the core shows the window, and what the window asks of the core.
#[derive(Debug, Default)]
pub(crate) struct State {
    // Changed by the core.
    pub(crate) level: ShownLevel,
    pub(crate) history: ShownHistory,
    pub(crate) play: ShownPlay,
    pub(crate) proposals: ShownProposals,
    pub(crate) clipboard: Clipboard,
    pub(crate) recent: Recent,
    pub(crate) revision: Revision,
    /// Filled by the core, emptied by the window.
    pub(crate) operations: WindowOperations,
    /// Filled by the window, emptied by the core.
    pub(crate) requests: Requests,
    /// Filled by both, emptied by the window.
    pub(crate) notices: Notices,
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

/// Something that the window tells the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    /// Whether it tells of a failure, which stays until the user closes it.
    pub(crate) failure: bool,
    pub(crate) text: String,
}

/// What the person is to be told, the oldest first. Both sides fill it, the one part that both
/// change: the person reads what each tells in the order that it came, which two queues would lose.
#[derive(Debug, Default)]
pub(crate) struct Notices(Vec<Notice>);

impl Notices {
    pub(crate) fn push(&mut self, notice: Notice) {
        self.0.push(notice);
    }

    /// Takes them all, for the window to show.
    pub(crate) fn take(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.0)
    }

    #[cfg(test)]
    pub(crate) fn iter(&self) -> std::slice::Iter<'_, Notice> {
        self.0.iter()
    }
}

/// The most characters of an agent's name that the history panel shows, which leaves the step's
/// name its room.
const AGENT_NAME: usize = 24;

/// `agent claude-code`: the name of `agent`, cleaned and cut to [`AGENT_NAME`] characters, after a
/// word that tells it from what it may say, as it may say anything.
pub(crate) fn named_agent(agent: &slime_channel::Agent) -> String {
    let name = uwui::agents::consent::shown_name(&agent.agent.name);
    match name.char_indices().nth(AGENT_NAME) {
        Some((end, _)) => format!("agent {}…", name[..end].trim_end()),
        None => format!("agent {name}"),
    }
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
