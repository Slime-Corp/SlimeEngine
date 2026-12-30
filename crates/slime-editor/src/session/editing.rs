//! The session as the development channel drives it: agents' edits, the operations that they run,
//! and the pages of the journal, which change nothing and pass by the one handler of the core.

use std::time::Instant;

use slime_app::{AppError, Editing};
use slime_channel::page::Page;
use slime_channel::{AgentLimit, Author, Edit, Named, Reply, actions, written_in_words};
use slime_world::{Command, PersistentId, World};
use uwui::agents::actions::Offer;
use uwui::declaration::Call;

use super::play::Playing;
use super::{NOT_OPENED, Session, history, proposals};
use crate::editor::Editor;
use crate::journal;
use crate::operation::{self, Changes, Operation};
use crate::shared::{Request, named_agent};

/// The request that the development channel's `edit` makes.
fn request_of(edit: &Edit) -> Result<Request, AppError> {
    let identities = |texts: &[String]| -> Result<Vec<PersistentId>, AppError> {
        texts
            .iter()
            .map(|text| {
                text.parse::<PersistentId>()
                    .map_err(|error| AppError::from(error.to_string()))
            })
            .collect()
    };
    Ok(match edit {
        Edit::Step {
            label,
            commands,
            selection,
        } => Request::Step {
            label: label.clone(),
            commands: commands.clone(),
            selection: selection.as_deref().map(identities).transpose()?,
        },
        Edit::Undo => Request::Undo,
        Edit::Redo => Request::Redo,
        Edit::History => Request::History,
        Edit::Journal { .. } => {
            return Err("a page of the journal is read apart from the editor's requests".into());
        }
        Edit::Select { selection } => Request::Select(identities(selection)?),
        Edit::Write => Request::Write,
        Edit::Played => Request::Played,
        Edit::Propose {
            title,
            words,
            commands,
        } => Request::Propose {
            title: title.clone(),
            words: words.clone(),
            commands: commands.clone(),
        },
        Edit::Proposal { proposal, .. } => Request::Proposal(*proposal),
    })
}

impl Session {
    /// The journal that the editor keeps.
    fn kept_journal(&self) -> Result<&journal::Journal, AppError> {
        self.editor
            .as_ref()
            .ok_or(NOT_OPENED)?
            .kept_journal()
            .ok_or_else(|| "the editor keeps no journal".into())
    }

    /// The page of the journal from `cursor` within `page` and `bytes`
    /// ([`journal::Journal::page`]); a fault as [`Reply::Failed`].
    fn journal_page(
        &self,
        cursor: Option<&str>,
        bytes: Option<u64>,
        page: Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Reply, AppError> {
        Ok(self
            .kept_journal()?
            .page(cursor, page.within(None, bytes), time_up)
            .map_or_else(Reply::from, |page| Reply::Journal {
                text: page.text,
                next: page.next,
                end: page.end,
                lossy: page.lossy,
            }))
    }
}

impl Editing for Session {
    /// A command that a tool sends is a step of the editor's history, its author's.
    fn apply_for(
        &mut self,
        world: &mut World,
        command: &Command,
        author: &Author,
    ) -> Result<(), AppError> {
        let label = format!("{} {}", command.kind(), command.entity());
        let request = Request::Apply {
            label,
            commands: vec![command.clone()],
            selection: None,
        };
        match self.handle(world, request, Some(author.clone())) {
            // The step is made: the program stops, as `broke` says.
            Err(_) if self.broken.is_some() => Ok(()),
            made => made.map(|_| ()),
        }
    }

    /// An agent's requests wait while a person's gesture is under way, and from the press that
    /// starts one, whose request the window sent but the core has not answered yet
    /// (`docs/adr/0161-the-open-step-and-the-handles.md`).
    fn edits_wait(&self) -> bool {
        self.editor.as_ref().is_some_and(Editor::in_gesture)
            || self.shared.borrow().requests.has_gesture()
    }

    /// A check that took long is followed by a rest, so that agents never take the editor's thread
    /// by proposing.
    fn proposals_wait(&self) -> Option<Instant> {
        self.proposals.rests()
    }

    /// What an agent proposed goes with its session: nobody would learn the person's answer. The
    /// person who was looking at it is told why the viewports show the level again.
    fn sessions(&mut self, here: &dyn Fn(u64) -> bool) {
        self.agents.keep(here);
        let before = self.proposals.waiting().len();
        if let Some(proposal) = self.proposals.sessions(here) {
            let by = named_agent(&proposal.agent);
            let text = format!("{by} left: what it proposed went with it, and nothing changed");
            self.shared.tell(false, text);
        }
        if self.proposals.waiting().len() != before {
            self.forget_scenes();
            self.publish();
        }
    }

    /// The editor's operations, those that find nothing to undo or to do again unavailable.
    fn actions(&self) -> Option<Offer<'_>> {
        let shared = self.shared.borrow();
        let unavailable = shared
            .history
            .unavailable()
            .into_iter()
            .filter_map(|(name, why)| {
                let why = why?;
                Some((name.to_owned(), why.to_owned()))
            });
        Some(Offer {
            actions: operation::actions(),
            windowed: self.windowed,
            unavailable: unavailable.collect(),
        })
    }

    /// What came of an operation: `started` for what the game that plays is asked, which it does or
    /// refuses later, and for the program that quits; `given` for one that the window runs at its next frame,
    /// which alone knows; the steps moved through the history, each with who made it, as an agent
    /// may have undone another's.
    fn run(
        &mut self,
        world: &mut World,
        call: Call,
        author: &Author,
    ) -> Result<actions::Reply, AppError> {
        let operation = Operation::of(&call);
        let queued = self.shared.borrow().operations.len();
        let done = self.editor.as_ref().map_or(0, |each| each.done().len());
        let reply = self.handle(world, Request::Run(call), Some(author.clone()))?;
        let shared = self.shared.borrow();
        let outcome = match operation {
            Some(Operation::FileQuit) => actions::STARTED,
            Some(operation) if operation.changes() == Changes::Play => actions::STARTED,
            _ if shared.operations.len() > queued => actions::GIVEN,
            _ => actions::DONE,
        };
        let mut says = match (reply, operation, shared.play.stands()) {
            (
                Reply::Written {
                    left_out,
                    files,
                    waiting,
                    apart,
                },
                ..,
            ) => written_in_words(&left_out, &files, &waiting, &apart),
            (_, Some(Operation::PlayPause), Playing::Running { paused, .. }) => {
                vec![if paused { "it pauses" } else { "it resumes" }.to_owned()]
            }
            _ => Vec::new(),
        };
        let mut steps = Vec::new();
        if operation.is_some_and(|operation| operation.changes() == Changes::History)
            && let Some(editor) = &self.editor
        {
            let others;
            (steps, others) = history::moved(editor, done, author);
            if others > 0 {
                says.push(format!("{others} other steps moved before these"));
            }
        }
        Ok(actions::Reply::Ran {
            outcome: outcome.to_owned(),
            says,
            steps,
        })
    }

    /// The game that the editor plays gives an agent no more than the editor does: it is told what
    /// the person took away here, once it answers if it builds or starts. What the person gives
    /// back here, they give there at its own mark
    /// (`docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md`).
    fn limit_agent(&mut self, agent: &Named, client: &Named, to: AgentLimit) {
        self.play.limit_agent(agent, client, to);
    }

    fn edit(
        &mut self,
        world: &mut World,
        edit: &Edit,
        author: &Author,
        page: Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Reply, AppError> {
        // A page of the journal changes nothing that the window shows: it is read without
        // publishing to it. One asked with `wait` reaches `wait`; here, it is answered at once.
        if let Edit::Journal { cursor, bytes, .. } = edit {
            return self.journal_page(cursor.as_deref(), *bytes, page, time_up);
        }
        // Nor does reading what became of a proposal.
        if let Edit::Proposal { proposal, .. } = edit {
            return proposals::state(&self.proposals, *proposal);
        }
        let request = request_of(edit)?;
        self.handle(world, request, Some(author.clone()))
    }

    /// A page of the journal from its end with `wait` is answered once the editor wrote past it,
    /// read as `edit` reads one, which the channel asks again in each frame; a proposal with
    /// `wait`, once it no longer waits, or the level refuses it.
    fn wait(
        &self,
        edit: &Edit,
        page: Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Option<Reply>, AppError> {
        let (cursor, bytes, wait) = match edit {
            Edit::Journal {
                cursor,
                bytes,
                wait,
            } => (cursor, bytes, wait),
            Edit::Proposal { proposal, wait } => {
                let reply = proposals::state(&self.proposals, *proposal)?;
                let waits =
                    matches!(&reply, Reply::Proposal { state, why: None } if state == "waiting");
                return Ok((!(*wait && waits)).then_some(reply));
            }
            _ => return Err("only a page of the journal and a proposal wait".into()),
        };
        if *wait && let Some(cursor) = cursor {
            match self.kept_journal()?.at_end(cursor, page.program) {
                Ok(true) => return Ok(None),
                Ok(false) => {}
                Err(fault) => return Ok(Some(Reply::from(fault))),
            }
        }
        self.journal_page(cursor.as_deref(), *bytes, page, time_up)
            .map(Some)
    }
}
