//! What each agent that drives the editor knows of it: the history and the selection as it saw them
//! last, and what it copied. An agent is told to read them again before it undoes a step or changes
//! what is selected, when the person or another agent changed them meanwhile
//! (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`).

use std::collections::HashMap;

use slime_app::AppError;
use slime_world::PersistentId;
use uwui::action::Origin;

/// Where the editor's history stands: how many levels were opened in place of the first, and how
/// many times the steps done or undone changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Moment {
    pub(crate) opened: u64,
    pub(crate) history: u64,
}

/// What an agent saw last, and what it copied. One that saw nothing yet knows an editor whose
/// history is empty, and where nothing is selected.
#[derive(Debug, Default)]
struct Seen {
    history: Moment,
    /// What was selected, and how many levels had been opened then: another level may hold
    /// entities of the same identities.
    selection: (u64, Vec<PersistentId>),
    /// What it copied last, which it alone pastes: the person's clipboard is theirs.
    clipboard: Option<String>,
}

/// What the agents know, by the numbers of their sessions; those that nobody knows any more, by 0.
#[derive(Debug, Default)]
pub(crate) struct Agents {
    seen: HashMap<u64, Seen>,
}

impl Agents {
    /// What `origin` knows, if it is an agent.
    fn of(&mut self, origin: Origin) -> Option<&mut Seen> {
        match origin {
            Origin::Agent(session) => Some(self.seen.entry(session).or_default()),
            _ => None,
        }
    }

    /// Refuses `origin` what moves through the history, which stands at `now`, if it is an agent
    /// that saw it otherwise.
    pub(crate) fn knows_the_history(
        &mut self,
        origin: Origin,
        now: Moment,
    ) -> Result<(), AppError> {
        match self.of(origin) {
            Some(seen) if seen.history != now => Err(
                "the steps of the editor's history changed since the agent that asks read it last: \
                 it reads it again first, then asks for what it still wants"
                    .into(),
            ),
            _ => Ok(()),
        }
    }

    /// Refuses `origin` what changes or copies what is selected, `now`, in the level opened after
    /// `opened` others, if it is an agent that saw something else selected.
    pub(crate) fn knows_the_selection(
        &mut self,
        origin: Origin,
        opened: u64,
        now: &[PersistentId],
    ) -> Result<(), AppError> {
        match self.of(origin) {
            Some(seen) if (seen.selection.0, &*seen.selection.1) != (opened, now) => Err(
                "what is selected is not what the agent that asks selected or read last: it reads \
                 the editor's history again first, which says it, or selects again"
                    .into(),
            ),
            _ => Ok(()),
        }
    }

    /// `origin` read the history, which stands at `now`.
    pub(crate) fn read_the_history(&mut self, origin: Origin, now: Moment) {
        if let Some(seen) = self.of(origin) {
            seen.history = now;
        }
    }

    /// `origin` moved the history from `before` to `now`, which it knows if it knew it before.
    pub(crate) fn moved_the_history(&mut self, origin: Origin, before: Moment, now: Moment) {
        if let Some(seen) = self.of(origin)
            && seen.history == before
        {
            seen.history = now;
        }
    }

    /// `origin` read or chose what is selected, `now`, in the level opened after `opened` others.
    pub(crate) fn saw_the_selection(&mut self, origin: Origin, opened: u64, now: &[PersistentId]) {
        if let Some(seen) = self.of(origin) {
            seen.selection = (opened, now.to_vec());
        }
    }

    /// Keeps `text`, which `origin` copied, for it alone; gives it back when it is the person's.
    pub(crate) fn copied(&mut self, origin: Origin, text: String) -> Option<String> {
        match self.of(origin) {
            Some(seen) => {
                seen.clipboard = Some(text);
                None
            }
            None => Some(text),
        }
    }

    /// What `origin`, an agent, copied last.
    pub(crate) fn clipboard(&mut self, origin: Origin) -> Option<String> {
        self.of(origin)?.clipboard.clone()
    }

    /// Forgets the agents whose sessions are gone, as `here` says.
    pub(crate) fn keep(&mut self, here: &dyn Fn(u64) -> bool) {
        self.seen.retain(|&session, _| here(session));
    }
}
